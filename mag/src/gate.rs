use crate::caller::{write_atomic, Caller, ModelSpec};
use crate::util::{parallel, prompts_path, read};
use anyhow::{anyhow, bail, Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub struct ArtCheckArgs {
    #[arg(required = true, help = "Images to judge")]
    pub images: Vec<PathBuf>,
    #[arg(
        long,
        default_value = "art-directions/story-led-boy-and-robot.yaml",
        help = "Art direction whose style_check and model sheet to judge against"
    )]
    pub direction: PathBuf,
    #[arg(long, help = "Also run the anatomy gate (opus, two judges)")]
    pub anatomy: bool,
    #[arg(long, default_value = STYLE_JUDGE, help = "Vision-capable style judge")]
    pub model: String,
}

pub(crate) const STYLE_JUDGE: &str = "haiku";

#[derive(Debug, Deserialize)]
pub(crate) struct StyleCheck {
    id: String,
    question: String,
    pass: BTreeMap<String, String>,
    fail: BTreeMap<String, String>,
}

pub(crate) struct StyleGuide {
    checks: Vec<StyleCheck>,
    references: Vec<PathBuf>,
}

pub(crate) fn style_guide(direction_text: &str) -> Result<Option<StyleGuide>> {
    #[derive(Deserialize)]
    struct Doc {
        direction: Direction,
    }
    #[derive(Deserialize)]
    struct Direction {
        #[serde(default)]
        style_check: Vec<StyleCheck>,
        #[serde(default)]
        reference_images: Vec<PathBuf>,
    }
    let doc: Doc = serde_norway::from_str(direction_text)
        .context("parsing the art direction for direction.style_check")?;
    let d = doc.direction;
    if d.style_check.is_empty() {
        return Ok(None);
    }
    if d.reference_images.is_empty() {
        bail!("direction.style_check needs direction.reference_images (the model sheet)");
    }
    Ok(Some(StyleGuide {
        checks: d.style_check,
        references: d.reference_images,
    }))
}

impl StyleGuide {
    fn prompt(&self, image: &Path) -> Result<String> {
        let checks: Vec<String> = self
            .checks
            .iter()
            .map(|c| {
                let answers: String = c
                    .pass
                    .iter()
                    .chain(&c.fail)
                    .chain([(
                        &"absent".to_string(),
                        &"the character is not in the picture".to_string(),
                    )])
                    .map(|(k, v)| format!("\n  - {k}: {v}"))
                    .collect();
                format!("- {}: {}{answers}", c.id, c.question)
            })
            .collect();
        let refs: Vec<String> = self
            .references
            .iter()
            .map(|p| p.canonicalize().map(|p| p.display().to_string()))
            .collect::<std::io::Result<_>>()
            .context("the model sheet named in reference_images is missing")?;
        Ok(read(&prompts_path("style-check.md"))?
            .replace("{references}", &refs.join(", "))
            .replace("{image}", &image.display().to_string())
            .replace("{checks}", &checks.join("\n")))
    }

    fn images(&self, image: &Path) -> Vec<PathBuf> {
        self.references
            .iter()
            .cloned()
            .chain([image.to_path_buf()])
            .collect()
    }
}

#[derive(Deserialize)]
struct Answer {
    id: String,
    answer: String,
    evidence: String,
}

pub(crate) fn parse_style(reply: &str, checks: &[StyleCheck]) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Doc {
        answers: Vec<Answer>,
    }
    let doc: Doc = serde_norway::from_str(yaml_body(reply))
        .context("style reply is not the yaml asked for (an answers list)")?;
    let mut failed = Vec::new();
    for c in checks {
        let a = match doc
            .answers
            .iter()
            .filter(|a| a.id == c.id)
            .collect::<Vec<_>>()[..]
        {
            [a] => a,
            _ => bail!("answer question {} exactly once", c.id),
        };
        if a.evidence.trim().is_empty() {
            bail!(
                "{}: evidence is empty; say what in the candidate decides it",
                c.id
            );
        }
        if c.fail.contains_key(&a.answer) {
            failed.push(format!("{} {} ({})", c.id, a.answer, a.evidence.trim()));
        } else if !c.pass.contains_key(&a.answer) && a.answer != "absent" {
            bail!("{}: '{}' is not one of the listed answers", c.id, a.answer);
        }
    }
    Ok(failed)
}

fn yaml_body(reply: &str) -> &str {
    crate::art::YAML_FENCE
        .captures_iter(reply)
        .last()
        .and_then(|c| c.get(1))
        .map_or(reply, |m| m.as_str())
}

pub(crate) fn judge_style(
    caller: &Caller,
    model: &ModelSpec,
    guide: &StyleGuide,
    image: &Path,
) -> Result<Vec<String>> {
    let image = image.canonicalize()?;
    caller.call_with_parse_images(
        &format!("style {}", image.display()),
        model,
        &guide.prompt(&image)?,
        &guide.images(&image),
        |r| parse_style(r, &guide.checks),
    )
}

const ANATOMY_PROMPT: &str = "You check generated illustrations for broken anatomy before they \
     go to print. Look at the attached image (if it is not attached, view it with the Read tool \
     at the path below). List every hand you can see, including hands holding props and robot \
     mitts. For each hand, follow its wrist back along a visible arm or sleeve to a shoulder and \
     name the character it belongs to. A hand is broken when no continuous arm connects it to a \
     shoulder, when one character has more than two hands, when an arm leaves the body somewhere \
     no shoulder is, or when fingers are fused, extra, or missing. Reply with exactly one fenced \
     yaml block:\n```yaml\nhands:\n- owner: <character>\n  traced: true | false\n  note: \
     where the arm runs, or what breaks\nverdict: clean | broken\nreason: one short sentence\n```";

#[derive(Deserialize)]
struct AnatomyReply {
    hands: Vec<HandTrace>,
    verdict: String,
    reason: String,
}

#[derive(Deserialize)]
struct HandTrace {
    traced: bool,
    note: String,
}

pub(crate) fn parse_anatomy(reply: &str) -> Result<Option<String>> {
    let doc: AnatomyReply = serde_norway::from_str(yaml_body(reply))
        .context("anatomy reply is not the yaml asked for")?;
    let untraced: Vec<&str> = doc
        .hands
        .iter()
        .filter(|h| !h.traced)
        .map(|h| h.note.as_str())
        .collect();
    Ok(match (doc.verdict.as_str(), untraced.is_empty()) {
        ("clean", true) => None,
        _ if untraced.is_empty() => Some(doc.reason),
        _ => Some(untraced.join("; ")),
    })
}

fn judge_anatomy(caller: &Caller, image: &Path) -> Result<Option<String>> {
    let model = ModelSpec::parse("opus")?;
    let prompt = format!("{ANATOMY_PROMPT}\n\nImage: {}", image.display());
    caller.call_with_parse_images(
        &format!("anatomy {}", image.display()),
        &model,
        &prompt,
        &[image.to_path_buf()],
        parse_anatomy,
    )
}

fn twice(image: &Path, judge: impl Fn() -> Result<Vec<String>>) -> Result<Vec<String>> {
    let (first, second) = (judge()?, judge()?);
    if first.is_empty() != second.is_empty() {
        println!(
            "  warning: one of two judges doubts {}: {}",
            image.display(),
            first
                .iter()
                .chain(&second)
                .cloned()
                .collect::<Vec<_>>()
                .join("; ")
        );
    }
    Ok(match second.is_empty() {
        true => Vec::new(),
        false => first,
    })
}

fn anatomy_twice(caller: &Caller, image: &Path) -> Result<Option<String>> {
    let image = image.canonicalize()?;
    let judge = || Ok(judge_anatomy(caller, &image)?.into_iter().collect());
    Ok(joined(&twice(&image, judge)?))
}

fn joined(failed: &[String]) -> Option<String> {
    (!failed.is_empty()).then(|| failed.join("; "))
}

fn fingerprint(text: &str) -> u64 {
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

fn cached(
    image: &Path,
    key: &str,
    run: impl Fn() -> Result<Option<String>>,
) -> Result<Option<String>> {
    let cache = image.with_extension(format!("{key}.yaml"));
    if let Ok(text) = read(&cache) {
        return Ok(serde_norway::from_str(&text)?);
    }
    let verdict = run()?;
    write_atomic(&cache, serde_norway::to_string(&verdict)?)?;
    Ok(verdict)
}

pub(crate) fn gate_picks(edition_dir: &Path, picks: &[PathBuf], direction: &str) -> Result<()> {
    let guide = style_guide(direction)?;
    let style_key = guide
        .as_ref()
        .map(|g| g.prompt(Path::new("")))
        .transpose()?
        .map(|p| format!("style-{:08x}", fingerprint(&p) as u32));
    let anatomy_key = format!("anatomy-{:08x}", fingerprint(ANATOMY_PROMPT) as u32);
    println!(
        "checking {} pick(s) for broken anatomy (opus) and house style ({STYLE_JUDGE}), two judges each",
        picks.len()
    );
    let caller = Caller::new(&edition_dir.join("art"));
    let judge = ModelSpec::parse(STYLE_JUDGE)?;
    let outcomes = parallel(picks, |pick| {
        let anatomy = cached(pick, &anatomy_key, || anatomy_twice(&caller, pick))?
            .map(|r| format!("broken anatomy: {r}"));
        let style = match (&guide, &style_key) {
            (Some(g), Some(key)) => cached(pick, key, || {
                Ok(joined(&twice(pick, || {
                    judge_style(&caller, &judge, g, pick)
                })?))
            })?
            .map(|r| format!("off style: {r}")),
            _ => None,
        };
        Ok(joined(
            &anatomy.into_iter().chain(style).collect::<Vec<_>>(),
        ))
    });
    let mut bad = Vec::new();
    for (pick, outcome) in picks.iter().zip(outcomes) {
        if let Some(reason) = outcome? {
            bad.push(format!("  {}: {reason}", pick.display()));
        }
    }
    if !bad.is_empty() {
        bail!(
            "these picks fail the art gates; pick another variant in the showcase (OFF-STYLE and OFF-MODEL badges mark the ones to skip):\n{}",
            bad.join("\n")
        );
    }
    Ok(())
}

pub fn art_check_run(args: &ArtCheckArgs) -> Result<i32> {
    let guide = style_guide(&read(&args.direction)?)?
        .ok_or_else(|| anyhow!("{} has no direction.style_check", args.direction.display()))?;
    let model = ModelSpec::parse(&args.model)?;
    let log_dir = PathBuf::from(".magazine/art-check");
    std::fs::create_dir_all(&log_dir)?;
    let caller = Caller::new(&log_dir);
    let outcomes = parallel(&args.images, |image| {
        let style = joined(&twice(image, || {
            judge_style(&caller, &model, &guide, image)
        })?)
        .map(|r| format!("OFF-STYLE {r}"));
        let anatomy = match args.anatomy {
            true => anatomy_twice(&caller, image)?.map(|r| format!("BROKEN {r}")),
            false => None,
        };
        Ok(joined(
            &style.into_iter().chain(anatomy).collect::<Vec<_>>(),
        ))
    });
    let mut flagged = 0;
    for (image, outcome) in args.images.iter().zip(outcomes) {
        match outcome? {
            Some(reason) => {
                flagged += 1;
                println!("FLAG {}: {reason}", image.display());
            }
            None => println!("pass {}", image.display()),
        }
    }
    println!(
        "{flagged} of {} flagged ({})",
        args.images.len(),
        caller.cost_label()
    );
    Ok(i32::from(flagged > 0))
}

#[derive(Default, serde::Serialize, Deserialize)]
pub(crate) struct StyleRound {
    key: String,
    pub(crate) results: BTreeMap<String, Vec<String>>,
}

pub(crate) fn read_style_round(round_dir: &Path) -> Result<StyleRound> {
    let path = round_dir.join("style-check.yaml");
    match path.exists() {
        true => serde_norway::from_str(&read(&path)?)
            .with_context(|| format!("parsing {}", path.display())),
        false => Ok(StyleRound::default()),
    }
}

pub(crate) fn style_round(
    round_dir: &Path,
    files: &[String],
    direction: &str,
    model: &ModelSpec,
) -> Result<()> {
    let Some(guide) = style_guide(direction)? else {
        return Ok(());
    };
    let key = format!("{:08x}", fingerprint(&guide.prompt(Path::new(""))?) as u32);
    let mut doc = read_style_round(round_dir)?;
    if doc.key != key {
        doc = StyleRound {
            key,
            results: BTreeMap::new(),
        };
    }
    let todo: Vec<&String> = files
        .iter()
        .filter(|f| !doc.results.contains_key(*f))
        .collect();
    println!(
        "style-check: judging {} image(s) against the model sheet, two {} judges each",
        todo.len(),
        model.full
    );
    let caller = Caller::new(round_dir);
    let outcomes = parallel(&todo, |f| {
        let image = round_dir.join(f);
        twice(&image, || judge_style(&caller, model, &guide, &image))
    });
    for (f, outcome) in todo.into_iter().zip(outcomes) {
        match outcome {
            Ok(failed) => {
                doc.results.insert(f.clone(), failed);
            }
            Err(e) => eprintln!("  style-check {f}: {e:#}"),
        }
    }
    for (f, failed) in doc.results.iter().filter(|(_, v)| !v.is_empty()) {
        println!("  OFF-STYLE {f}: {}", failed.join("; "));
    }
    write_atomic(
        round_dir.join("style-check.yaml"),
        serde_norway::to_string(&doc)?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIRECTION: &str = "direction:\n  reference_images: [sheet.png]\n  style_check:\n  \
        - id: top\n    question: what top?\n    pass: {sweater: knit}\n    fail: {tshirt: short sleeves}\n  \
        - id: pouch\n    question: what pouch?\n    pass: {pocket: on the body}\n    fail: {belt_pouch: on a strap}\n";

    fn reply(top: &str, pouch: &str) -> String {
        format!(
            "```yaml\nanswers:\n- id: top\n  answer: {top}\n  evidence: sleeves\n\
             - id: pouch\n  answer: {pouch}\n  evidence: strap\n```"
        )
    }

    #[test]
    fn style_fails_only_on_a_fail_answer() {
        let guide = style_guide(DIRECTION).unwrap().unwrap();
        assert!(parse_style(&reply("sweater", "absent"), &guide.checks)
            .unwrap()
            .is_empty());
        let failed = parse_style(&reply("tshirt", "belt_pouch"), &guide.checks).unwrap();
        assert_eq!(failed, ["top tshirt (sleeves)", "pouch belt_pouch (strap)"]);
    }

    #[test]
    fn style_rejects_unlisted_answers_missing_questions_and_empty_evidence() {
        let guide = style_guide(DIRECTION).unwrap().unwrap();
        let err = parse_style(&reply("hoodie", "pocket"), &guide.checks).unwrap_err();
        assert!(err.to_string().contains("not one of the listed"), "{err}");
        let one = "```yaml\nanswers:\n- {id: top, answer: sweater, evidence: e}\n```";
        let err = parse_style(one, &guide.checks).unwrap_err();
        assert!(err.to_string().contains("pouch exactly once"), "{err}");
        let blank = reply("sweater", "pocket").replace("evidence: strap", "evidence: ' '");
        assert!(parse_style(&blank, &guide.checks).is_err());
    }

    #[test]
    fn style_guide_is_optional_but_needs_a_model_sheet() {
        assert!(style_guide("direction:\n  name: x\n").unwrap().is_none());
        let err = style_guide(&DIRECTION.replace("reference_images: [sheet.png]", "name: x"))
            .err()
            .unwrap();
        assert!(err.to_string().contains("reference_images"), "{err}");
    }

    fn hands(traced: bool, verdict: &str) -> String {
        format!(
            "```yaml\nhands:\n- owner: Pedro\n  traced: {traced}\n  note: n\n\
             verdict: {verdict}\nreason: r\n```"
        )
    }

    #[test]
    fn anatomy_flags_untraced_hands_and_a_broken_verdict() {
        assert_eq!(parse_anatomy(&hands(true, "clean")).unwrap(), None);
        assert_eq!(
            parse_anatomy(&hands(false, "clean")).unwrap().as_deref(),
            Some("n")
        );
        assert_eq!(
            parse_anatomy(&hands(true, "broken")).unwrap().as_deref(),
            Some("r")
        );
        assert!(parse_anatomy("hands: nope").is_err());
    }
}
