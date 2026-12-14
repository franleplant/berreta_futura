use crate::caller::{write_atomic, Caller, ModelSpec};
use crate::util::{parallel, prompts_path, read, sha256_hex};
use anyhow::{anyhow, bail, Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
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
    #[arg(
        long,
        alias = "anatomy",
        help = "Also run the integrity gate: broken hands, duplicated characters, impossible scenes (opus, either of two judges rejects)"
    )]
    pub integrity: bool,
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

    fn cache(&self, model: &ModelSpec) -> Result<ReviewCache> {
        ReviewCache::new(
            "style",
            &model.full,
            &self.prompt(Path::new(""))?,
            &self.references,
        )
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
        &format!(
            "style {}",
            image.file_name().unwrap_or_default().to_string_lossy()
        ),
        model,
        &guide.prompt(&image)?,
        &guide.images(&image),
        |r| parse_style(r, &guide.checks),
    )
}

const INTEGRITY_JUDGE: &str = "opus";

const INTEGRITY_PROMPT: &str = "You inspect a generated illustration for defects a careful \
     editor would reject before print. Look at the attached image (if it is not attached, view it \
     with the Read tool at the path below) and work through three lists.\n\n\
     1. figures: every character in the picture (person, robot, animal with a face). Give a short \
     description (hair, clothes, colours) and how many times that same character appears. The \
     same character drawn twice in one scene is a defect even when the two poses differ.\n\
     2. hands: every hand, including robot mitts and hands holding props. Follow its wrist along \
     a visible arm or sleeve to a shoulder and name its owner. A hand is broken when no \
     continuous arm reaches a shoulder, when one character has more than two hands, when an arm \
     leaves the body where no shoulder is, or when fingers are fused, extra, or missing. An arm \
     plausibly hidden behind the body or a prop counts as traced.\n\
     3. defects: anything else that is physically wrong. For every vehicle or machine, say how \
     many wheels it should have, how many are drawn, and where each one meets the body: a wheel \
     must sit on an axle under the body near a corner, so a wheel attached ahead of the nose or \
     behind the tail, a wheel standing loose beside the frame it should be bolted to, a doubled \
     wheel, or a four-wheeled vehicle missing wheels the view should show is a defect that \
     breaks; a part being fitted must line up with the place it goes. For every gate, door, \
     lid, or shutter, say which edge its hinges are on and what they are fixed to: hinges must \
     join the hinged edge to a post, frame, or box, so hinges on the free edge, on the side \
     that swings open, or fixed to nothing is a defect that breaks. Check that bodies face one way (a head turned backwards on \
     a body seen from behind is a defect), that legs and feet reach the body and match each \
     other, that objects rest on something, do not pass through each other or through a body, \
     and are not fused into a figure or the background, that tools and props count right for \
     the action (one rower, two oars, one per side), and that paths, tracks, fences, and tables \
     connect and do not contradict themselves (an object full inside seen one way and empty seen \
     another). Say where each defect is and rate it: breaks (a reader would notice something \
     impossible or wrong) or minor (only on close study, or it still reads clearly). A flaw the \
     scene shows on purpose, such as a crack someone points at, is not a defect. Do not list \
     cartoon proportions or stylistic simplifications.\n\n\
     Include all three lists, using [] for empty lists. Reply with exactly one fenced yaml block:\n```yaml\nfigures:\n- who: short description\n  \
     count: 1\nhands:\n- owner: <character>\n  traced: true | false\n  note: where the arm runs, \
     or what breaks\ndefects:\n- what: where and what is wrong\n  severity: breaks | minor\n```";

#[derive(Deserialize)]
struct IntegrityReply {
    figures: Vec<Figure>,
    hands: Vec<HandTrace>,
    defects: Vec<Defect>,
}

#[derive(Deserialize)]
struct Defect {
    what: String,
    severity: Severity,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Severity {
    Breaks,
    Minor,
}

#[derive(Deserialize)]
struct Figure {
    who: String,
    count: u32,
}

#[derive(Deserialize)]
struct HandTrace {
    traced: bool,
    note: String,
}

pub(crate) fn parse_integrity(reply: &str) -> Result<Option<String>> {
    let doc: IntegrityReply = serde_norway::from_str(yaml_body(reply))
        .context("integrity reply is not the yaml asked for")?;
    let duplicated = doc
        .figures
        .into_iter()
        .filter(|f| f.count > 1)
        .map(|f| format!("{} appears {} times", f.who, f.count));
    let untraced = doc.hands.into_iter().filter(|h| !h.traced).map(|h| h.note);
    let defects = doc
        .defects
        .into_iter()
        .filter(|d| matches!(d.severity, Severity::Breaks))
        .map(|d| d.what);
    let failed: Vec<String> = duplicated.chain(untraced).chain(defects).collect();
    Ok(joined(&failed))
}

fn judge_integrity(caller: &Caller, image: &Path) -> Result<Vec<String>> {
    let model = ModelSpec::parse(INTEGRITY_JUDGE)?;
    let prompt = format!("{INTEGRITY_PROMPT}\n\nImage: {}", image.display());
    Ok(caller
        .call_with_parse_images(
            &format!(
                "integrity {}",
                image.file_name().unwrap_or_default().to_string_lossy()
            ),
            &model,
            &prompt,
            &[image.to_path_buf()],
            parse_integrity,
        )?
        .into_iter()
        .collect())
}

fn either(judge: impl Fn() -> Result<Vec<String>>) -> Result<Vec<String>> {
    let first = judge()?;
    match first.is_empty() {
        true => judge(),
        false => Ok(first),
    }
}

fn integrity_cache() -> Result<ReviewCache> {
    ReviewCache::new("integrity", INTEGRITY_JUDGE, INTEGRITY_PROMPT, &[])
}

pub(crate) fn integrity_verdict(image: &Path) -> Option<String> {
    let cache = integrity_cache().ok()?;
    joined(&cache.lookup(image).ok()??)
}

pub(crate) fn integrity(caller: &Caller, image: &Path) -> Result<Option<String>> {
    let image = image.canonicalize()?;
    let failed =
        integrity_cache()?.review(&image, || either(|| judge_integrity(caller, &image)))?;
    Ok(joined(&failed))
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

fn joined(failed: &[String]) -> Option<String> {
    (!failed.is_empty()).then(|| failed.join("; "))
}

#[derive(serde::Serialize, Deserialize)]
struct Verdict {
    key: String,
    failed: Vec<String>,
}

struct ReviewCache {
    kind: &'static str,
    key: String,
}

impl ReviewCache {
    fn new(kind: &'static str, judge: &str, prompt: &str, references: &[PathBuf]) -> Result<Self> {
        let sheets = references
            .iter()
            .map(|path| std::fs::read(path).map(sha256_hex))
            .collect::<std::io::Result<Vec<_>>>()?;
        let key = sha256_hex(serde_json::to_vec(&(kind, judge, prompt, sheets))?);
        Ok(Self { kind, key })
    }

    fn key_for(&self, image: &Path) -> Result<String> {
        Ok(sha256_hex(format!(
            "{}{}",
            self.key,
            sha256_hex(std::fs::read(image)?)
        )))
    }

    fn path(&self, image: &Path) -> PathBuf {
        image.with_added_extension(format!("{}.yaml", self.kind))
    }

    fn load(&self, image: &Path, key: &str) -> Option<Vec<String>> {
        let verdict: Verdict = serde_norway::from_str(&read(&self.path(image)).ok()?).ok()?;
        (verdict.key == key).then_some(verdict.failed)
    }

    fn lookup(&self, image: &Path) -> Result<Option<Vec<String>>> {
        let image = image.canonicalize()?;
        Ok(self.load(&image, &self.key_for(&image)?))
    }

    fn review(
        &self,
        image: &Path,
        run: impl FnOnce() -> Result<Vec<String>>,
    ) -> Result<Vec<String>> {
        let image = image.canonicalize()?;
        let key = self.key_for(&image)?;
        if let Some(failed) = self.load(&image, &key) {
            return Ok(failed);
        }
        let verdict = Verdict {
            key,
            failed: run()?,
        };
        anyhow::ensure!(
            self.key_for(&image)? == verdict.key,
            "image changed during review: {}",
            image.display()
        );
        write_atomic(self.path(&image), serde_norway::to_string(&verdict)?)?;
        Ok(verdict.failed)
    }

    fn style(&self, image: &Path, judge: impl Fn() -> Result<Vec<String>>) -> Result<Vec<String>> {
        self.review(image, || twice(image, judge))
    }
}

pub(crate) fn gate_picks(edition_dir: &Path, picks: &[PathBuf], direction: &str) -> Result<()> {
    let guide = style_guide(direction)?;
    let judge = ModelSpec::parse(STYLE_JUDGE)?;
    let cache = guide.as_ref().map(|g| g.cache(&judge)).transpose()?;
    println!(
        "checking {} pick(s) for broken anatomy, duplicated characters, and impossible scenes (opus, either of two judges rejects) and house style ({STYLE_JUDGE}, two judges)",
        picks.len()
    );
    let caller = Caller::new(&edition_dir.join("art"));
    let outcomes = parallel(picks, |pick| {
        let broken = integrity(&caller, pick)?.map(|r| format!("broken: {r}"));
        let style = match (&guide, &cache) {
            (Some(g), Some(cache)) => {
                joined(&cache.style(pick, || judge_style(&caller, &judge, g, pick))?)
                    .map(|r| format!("off style: {r}"))
            }
            _ => None,
        };
        Ok(joined(&broken.into_iter().chain(style).collect::<Vec<_>>()))
    });
    let mut bad = Vec::new();
    for (pick, outcome) in picks.iter().zip(outcomes) {
        if let Some(reason) = outcome? {
            bad.push(format!("  {}: {reason}", pick.display()));
        }
    }
    if !bad.is_empty() {
        bail!(
            "these picks fail the art gates; pick another variant in the showcase (BROKEN, OFF-STYLE and OFF-MODEL badges mark the ones to skip; mag art --articles regenerates a slot when every variant fails):\n{}",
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
        let broken = match args.integrity {
            true => integrity(&caller, image)?.map(|r| format!("BROKEN {r}")),
            false => None,
        };
        Ok(joined(&style.into_iter().chain(broken).collect::<Vec<_>>()))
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
    let cache = guide.cache(model)?;
    let mut doc = StyleRound {
        key: cache.key.clone(),
        results: BTreeMap::new(),
    };
    println!(
        "style-check: checking {} image(s), reusing matching pairs of {} votes",
        files.len(),
        model.full
    );
    let caller = Caller::new(round_dir);
    let outcomes = parallel(files, |f| {
        let image = round_dir.join(f);
        cache.style(&image, || judge_style(&caller, model, &guide, &image))
    });
    for (f, outcome) in files.iter().zip(outcomes) {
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

    fn integrity_reply(count: u32, traced: bool, defects: &str) -> String {
        format!(
            "```yaml\nfigures:\n- who: Pedro\n  count: {count}\nhands:\n- owner: Pedro\n  \
             traced: {traced}\n  note: n\ndefects: {defects}\nverdict: clean\nreason: r\n```"
        )
    }

    #[test]
    fn replacing_image_bytes_invalidates_a_cached_vote() {
        let dir = std::env::temp_dir().join(format!("mag-cache-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let image = dir.join("a.png");
        std::fs::write(&image, b"first").unwrap();
        let sheet = dir.join("sheet.png");
        std::fs::write(&sheet, b"ref").unwrap();
        let cache = |model, prompt| {
            ReviewCache::new("style", model, prompt, std::slice::from_ref(&sheet)).unwrap()
        };
        let count = std::cell::Cell::new(0);
        let judge = || {
            count.set(count.get() + 1);
            Ok(vec!["bad".to_string()])
        };
        for _ in 0..2 {
            assert_eq!(
                cache("haiku", "first").style(&image, judge).unwrap(),
                ["bad"]
            );
        }
        assert_eq!(count.get(), 2);
        std::fs::write(&image, b"second").unwrap();
        cache("haiku", "first").style(&image, judge).unwrap();
        assert_eq!(count.get(), 4);
        std::fs::write(&sheet, b"new").unwrap();
        cache("haiku", "first").style(&image, judge).unwrap();
        cache("haiku", "changed").style(&image, judge).unwrap();
        cache("opus", "changed").style(&image, judge).unwrap();
        assert_eq!(count.get(), 10);
        let fresh = cache("opus", "new");
        assert!(fresh.style(&image, || bail!("invalid reply")).is_err());
        assert_eq!(fresh.lookup(&image).unwrap(), None);
        fresh.style(&image, || Ok(Vec::new())).unwrap();
        assert_eq!(fresh.lookup(&image).unwrap(), Some(Vec::new()));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn integrity_requires_all_observations() {
        for bad in [
            "{}",
            "verdict: broken",
            "figures: []\nhands: []",
            &integrity_reply(1, true, "[{what: arm, severity: bogus}]"),
        ] {
            assert!(parse_integrity(bad).is_err(), "{bad}");
        }
        assert_eq!(
            parse_integrity("figures: []\nhands: []\ndefects: []").unwrap(),
            None
        );
    }

    #[test]
    fn integrity_fails_on_listed_problems_and_skips_minor_ones() {
        let check = |count, traced, defects| {
            parse_integrity(&integrity_reply(count, traced, defects)).unwrap()
        };
        assert_eq!(check(1, true, "[]"), None);
        assert_eq!(
            check(2, true, "[]").as_deref(),
            Some("Pedro appears 2 times")
        );
        assert_eq!(check(1, false, "[]").as_deref(), Some("n"));
        assert_eq!(
            check(
                1,
                true,
                "[{what: wheel ahead of the nose, severity: breaks}]"
            )
            .as_deref(),
            Some("wheel ahead of the nose")
        );
        assert_eq!(
            check(1, true, "[{what: faint seam, severity: minor}]"),
            None
        );
        assert!(parse_integrity("hands: nope").is_err());
    }

    #[test]
    fn either_judge_rejecting_rejects() {
        let calls = std::cell::Cell::new(0);
        let failed = either(|| {
            calls.set(calls.get() + 1);
            Ok(match calls.get() {
                2 => vec!["extra hand".to_string()],
                _ => Vec::new(),
            })
        })
        .unwrap();
        assert_eq!(failed, vec!["extra hand".to_string()]);
        assert_eq!(calls.get(), 2);
        let first_rejects = either(|| Ok(vec!["twin".to_string()])).unwrap();
        assert_eq!(first_rejects, vec!["twin".to_string()]);
    }
}
