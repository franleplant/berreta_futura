use lopdf::{dictionary, Document, Object, Stream};
use mag::caller::{create_unique_dir, write_atomic, RepoLock};
use mag::capture::decode_entities;
use mag::impose::{
    booklet_spreads, cover_wrap_plan, impose_a5_on_a4, impose_booklet_marking_blanks, section_plan,
    split_sheets, LoadedPdf,
};
use mag::model::doc::{parse_publication_document, Block};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn fold_saddle_stitch(plan: &[(Option<usize>, Option<usize>)]) -> Vec<Option<usize>> {
    assert_eq!(
        plan.len() % 2,
        0,
        "every physical sheet has a front and a back"
    );
    let sheets = plan.len() / 2;
    let mut leaves = Vec::with_capacity(plan.len() * 2);
    for s in 0..sheets {
        let (_, front_right) = plan[2 * s];
        let (back_left, _) = plan[2 * s + 1];
        leaves.push(front_right);
        leaves.push(back_left);
    }
    for s in (0..sheets).rev() {
        let (_, back_right) = plan[2 * s + 1];
        let (front_left, _) = plan[2 * s];
        leaves.push(back_right);
        leaves.push(front_left);
    }
    leaves
}

#[test]
fn formal_imposition_bijection_holds_for_all_page_counts_4_through_256() {
    for pages in 4..=256 {
        let all_plan = section_plan(pages, "all").unwrap();
        let folded_all = fold_saddle_stitch(&all_plan);
        let padded = pages.div_ceil(4) * 4;
        assert_eq!(folded_all.len(), padded);
        for (idx, slot) in folded_all.iter().enumerate() {
            let expected = (idx < pages).then_some(idx + 1);
            assert_eq!(
                *slot, expected,
                "all booklet page_count={pages} slot={idx} mismatch"
            );
            if let Some(p) = slot {
                assert_eq!(
                    idx % 2 == 0,
                    p % 2 == 1,
                    "odd reader pages must land on recto slots and even on verso"
                );
            }
        }

        let cover = cover_wrap_plan(pages).unwrap();
        assert_eq!(cover, vec![(Some(pages), Some(1))]);

        let interior_plan = section_plan(pages, "interior").unwrap();
        let folded_int = fold_saddle_stitch(&interior_plan);
        assert_eq!(folded_int[0], Some(2), "credits must open interior recto");
        assert_eq!(folded_int[1], None, "verso behind credits stays blank");
        let present: Vec<usize> = folded_int.iter().copied().flatten().collect();
        let expected_pages: Vec<usize> = (2..=pages - 2).collect();
        assert_eq!(
            present,
            expected_pages,
            "interior must preserve pages 2..={exp} once in exact order for P={pages}",
            exp = pages - 2
        );
        let about_idx = folded_int
            .iter()
            .position(|&p| p == Some(pages - 2))
            .unwrap();
        if pages >= 5 {
            assert_eq!(
                about_idx % 2,
                0,
                "final interior page (about) must land on recto for P={pages}"
            );
        }

        let profiles: [fn(usize) -> usize; 4] = [
            |_| 1,
            |p| p * 17 + 1,
            |p| (300usize.saturating_sub(p)) * 13 + 1,
            |p| if p % 7 == 0 { 10_000 } else { 1 },
        ];
        for weight in profiles {
            let parts = split_sheets(&interior_plan, weight);
            if interior_plan.len() <= 24 {
                assert!(parts.is_empty());
            } else {
                assert_eq!(parts.len(), 2);
                assert!(!parts[0].is_empty() && !parts[1].is_empty());
                assert_eq!(parts[0].len() % 2, 0);
                assert_eq!(parts[1].len() % 2, 0);
                let mut recombined = parts[0].clone();
                recombined.extend_from_slice(&parts[1]);
                assert_eq!(recombined, interior_plan);
                assert_eq!(fold_saddle_stitch(&recombined), folded_int);
            }
        }

        let spreads = booklet_spreads(padded);
        let flat: BTreeSet<usize> = spreads.iter().flat_map(|&(l, r)| [l, r]).collect();
        assert_eq!(flat.len(), padded);
    }
}

fn synthetic_a5_pdf(path: &Path, pages: usize) {
    let mut doc = Document::with_version("1.7");
    let pages_id = doc.new_object_id();
    let kids: Vec<Object> = (1..=pages)
        .map(|page| {
            let font = doc.add_object(dictionary! {
                "Type" => "Font",
                "Subtype" => "Type1",
                "BaseFont" => "Helvetica",
            });
            let stream = format!("BT /F1 11 Tf 36 520 Td (Reader page {page}) Tj ET");
            let content = doc.add_object(Stream::new(dictionary! {}, stream.into_bytes()));
            let media: Vec<Object> = vec![0.into(), 0.into(), 420.into(), 595.into()];
            doc.add_object(dictionary! {
                "Type" => "Page",
                "Parent" => pages_id,
                "Contents" => content,
                "MediaBox" => media,
                "Resources" => dictionary! { "Font" => dictionary! { "F1" => font } },
            })
            .into()
        })
        .collect();
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids,
            "Count" => i64::try_from(pages).unwrap(),
        }),
    );
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog);
    doc.save(path).unwrap();
}

fn qpdf_check_if_installed(pdf: &Path) {
    let Ok(out) = Command::new("qpdf").arg("--check").arg(pdf).output() else {
        return;
    };
    let code = out.status.code().unwrap_or(1);
    assert!(
        code == 0 || code == 3,
        "qpdf --check failed on {} (exit {code}): {}",
        pdf.display(),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn single_parse_imposition_marks_doubly_blank_sides_and_passes_qpdf() {
    let dir = std::env::temp_dir().join(format!("mag-verify-pdf-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let reader = dir.join("reader.pdf");
    synthetic_a5_pdf(&reader, 8);

    let loaded = LoadedPdf::load(&reader).unwrap();
    assert_eq!(loaded.page_count(), 8);
    let (all_pdf, all_sides) = loaded.impose_section(&dir.join("all.pdf"), "all").unwrap();
    let (int_pdf, int_sides) = loaded
        .impose_section(&dir.join("interior.pdf"), "interior")
        .unwrap();
    let (cov_pdf, cov_sides) = loaded
        .impose_section(&dir.join("cover.pdf"), "cover")
        .unwrap();
    assert_eq!((all_sides, int_sides, cov_sides), (4, 4, 1));

    let single_all = dir.join("single-all.pdf");
    impose_a5_on_a4(&reader, &single_all, "all").unwrap();
    assert_eq!(
        Document::load(&all_pdf).unwrap().get_pages().len(),
        Document::load(&single_all).unwrap().get_pages().len()
    );

    let blanks = [false, true, true, true, true, true, true, true];
    let blanked = dir.join("blanked.pdf");
    impose_booklet_marking_blanks(&reader, &blanked, &blanks).unwrap();
    let blanked_doc = Document::load(&blanked).unwrap();
    for page_id in blanked_doc.get_pages().into_values() {
        let bytes = blanked_doc.get_page_content(page_id);
        assert!(
            !bytes.is_empty(),
            "no imposed A4 side may ever have an empty content stream"
        );
    }

    for pdf in [&reader, &all_pdf, &int_pdf, &cov_pdf, &blanked] {
        qpdf_check_if_installed(pdf);
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn decode_entities_is_single_pass_and_code_blocks_keep_unicode_operators() {
    assert_eq!(decode_entities("&amp;lt;script&amp;gt;"), "&lt;script&gt;");
    assert_eq!(decode_entities("&amp;#60;"), "&#60;");
    assert_eq!(decode_entities("&amp;#x3c;"), "&#x3c;");
    assert_eq!(
        decode_entities("&lt;div class=&quot;x&quot;&gt;"),
        "<div class=\"x\">"
    );
    assert_eq!(
        decode_entities("&#x1F980; &mdash; &#65;"),
        "\u{1f980} \u{2014} A"
    );

    let md = "Prose with a \u{2212} minus.\n\n```python\nx = a \u{2212} b\ny = '&amp;lt;'\n```\n";
    let doc = parse_publication_document(md).unwrap();
    let Block::Paragraph(inlines) = &doc.blocks[0] else {
        panic!("expected paragraph");
    };
    let prose_str = format!("{inlines:?}");
    assert!(
        !prose_str.contains('\u{2212}'),
        "prose maps U+2212 to bundled-font hyphen-minus"
    );
    let Block::FencedCode { code, .. } = &doc.blocks[1] else {
        panic!("expected code block");
    };
    assert_eq!(code, "x = a \u{2212} b\ny = '&amp;lt;'\n");
}

#[test]
fn repo_lock_write_atomic_and_unique_dir_survive_16_thread_contention() {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("mag-verify-chaos-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let counter_path = dir.join("counter.txt");
    write_atomic(&counter_path, "0").unwrap();
    let shared_target = dir.join("shared.yaml");
    let stem = dir.join("rounds").join("2026-11-28T22-30-00");

    let created = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for tid in 0..16usize {
            let dir = &dir;
            let counter_path = &counter_path;
            let shared_target = &shared_target;
            let stem = &stem;
            let created = &created;
            scope.spawn(move || {
                let unique = create_unique_dir(stem).unwrap();
                created.lock().unwrap().push(unique);
                for iter in 0..25usize {
                    let payload = format!("thread: {tid}\niter: {iter}\n");
                    write_atomic(shared_target, &payload).unwrap();
                    let _guard = RepoLock::acquire_in(dir).unwrap();
                    let current: usize = fs::read_to_string(counter_path)
                        .unwrap()
                        .trim()
                        .parse()
                        .unwrap();
                    write_atomic(counter_path, (current + 1).to_string()).unwrap();
                }
            });
        }
    });

    let final_count: usize = fs::read_to_string(&counter_path)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert_eq!(final_count, 16 * 25);

    let final_yaml: serde_norway::Value =
        serde_norway::from_str(&fs::read_to_string(&shared_target).unwrap()).unwrap();
    assert!(final_yaml.get("thread").is_some() && final_yaml.get("iter").is_some());

    let unique_set: BTreeSet<PathBuf> = created.into_inner().unwrap().into_iter().collect();
    assert_eq!(unique_set.len(), 16);
    for path in &unique_set {
        assert!(path.is_dir());
    }
    let leftovers: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(leftovers.is_empty(), "leftover tmp files: {leftovers:?}");
    let _ = fs::remove_dir_all(&dir);
}
