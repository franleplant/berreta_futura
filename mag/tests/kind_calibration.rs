use mag::caller::Caller;
use mag::kind::detect_kind;
use std::fs;
use std::path::Path;

const LABELS: [(&str, &str); 31] = [
    ("clarifying-software-factories-d7b60e83", "think_piece"),
    (
        "introducing-the-open-factory-spec-an-open-specif-18fb9160",
        "news",
    ),
    (
        "how-to-build-a-software-factory-that-self-improv-90646b9a",
        "technique",
    ),
    ("unhobbling-agent-harnesses-52c6ac1f", "technique"),
    (
        "the-unreasonable-effectiveness-of-ticketing-syst-55abc20e",
        "think_piece",
    ),
    (
        "the-political-economy-of-multi-agent-governance-42e3253e",
        "technique",
    ),
    ("building-persistent-agents-65af496f", "think_piece"),
    (
        "how-anthropic-s-engineers-turn-ideas-into-ai-age-ef0258c6",
        "technique",
    ),
    (
        "introducing-agent-tokenomics-framework-govern-an-e602ba60",
        "technique",
    ),
    (
        "workload-authorization-grant-an-open-standard-fo-407ecc61",
        "technique",
    ),
    ("introducing-gpt-6-3-astra-1a6b30ba", "model_launch"),
    (
        "the-big-five-ocean-framework-for-catching-silent-0b45fd9c",
        "technique",
    ),
    (
        "a-web-app-for-running-live-transcription-through-8968235e",
        "news",
    ),
    (
        "updating-the-alignment-and-ai-r-d-risk-assessmen-88ab0d83",
        "news",
    ),
    ("your-thoughts-on-ai-7faa9463", "news"),
    (
        "our-prs-doubled-every-45-days-here-s-how-code-re-eb37794d",
        "technique",
    ),
    (
        "automating-reviews-how-astryx-learned-to-trust-a-cc21fec1",
        "technique",
    ),
    (
        "better-testing-for-better-software-project-discu-1b4cc961",
        "think_piece",
    ),
    ("tla-s-sudden-rise-to-stardom-3c37a7e7", "think_piece"),
    (
        "why-simple-theorems-are-enough-for-real-software-39e11e7d",
        "think_piece",
    ),
    (
        "rust-djinn-you-should-specify-your-code-unambigu-631645b6",
        "technique",
    ),
    ("the-last-human-release-of-sqlite-f64db417", "think_piece"),
    (
        "fpga-based-hft-simulator-part-3-software-benchma-696df131",
        "think_piece",
    ),
    (
        "good-writing-with-or-without-an-agent-e4c1c3dc",
        "think_piece",
    ),
    ("attention-really-is-all-you-need-0bc83528", "think_piece"),
    (
        "muse-ember-1-1-pushing-the-intelligence-efficien-fa8309bb",
        "model_launch",
    ),
    ("the-two-frontiers-of-intelligence-bc7858bf", "think_piece"),
    (
        "swe-pretrain-solving-swe-bench-tasks-with-a-22-8-d188f174",
        "news",
    ),
    ("inkling-2-mini-base-948589d0", "model_launch"),
    ("interpreting-inkling-2-mini-b6d3e80f", "news"),
    (
        "pretraining-data-can-play-a-large-role-in-misali-b63372ba",
        "news",
    ),
];

#[test]
#[ignore = "calls fable once per source; run with --ignored from mag/"]
fn fable_sorts_029_and_030_as_the_editor_did() {
    std::env::set_current_dir("..").unwrap();
    let raw = std::env::temp_dir().join("mag-kind-calibration");
    fs::create_dir_all(&raw).unwrap();
    let caller = Caller::new(&raw);
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let handles: Vec<_> = LABELS
            .iter()
            .map(|(id, want)| {
                let caller = &caller;
                scope.spawn(move || {
                    let article = fs::read_to_string(
                        Path::new("library/sources").join(id).join("article.md"),
                    )
                    .unwrap();
                    let got = detect_kind(caller, &format!("kind {id}"), &article)
                        .unwrap_or_else(|e| format!("error: {e:#}"));
                    (got != *want).then(|| format!("{id}: want {want}, got {got}"))
                })
            })
            .collect();
        handles
            .into_iter()
            .filter_map(|h| h.join().unwrap())
            .collect()
    });
    assert!(
        wrong.len() <= 2,
        "fable disagreed with the editor on: {wrong:#?}"
    );
}
