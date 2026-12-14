use crate::util::read;
use serde_norway::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

const GENERIC: [&str; 22] = [
    "table", "chair", "floor", "ground", "grass", "sky", "room", "desk", "wall", "paper", "day",
    "night", "evening", "morning", "pedro", "maro", "flopaz", "boy", "girl", "robot", "small",
    "big",
];
const SHARED_MOTIFS: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub pick: String,
    pub slot: String,
    pub scene: String,
    pub motifs: Vec<String>,
}

fn stem(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn brief_id(file_stem: &str) -> &str {
    file_stem.rsplit_once("-v").map_or(file_stem, |(id, _)| id)
}

fn round_briefs(edition_dir: &Path) -> HashMap<String, Value> {
    let mut rounds: Vec<PathBuf> = std::fs::read_dir(edition_dir.join("art").join("rounds"))
        .map(|entries| {
            entries
                .filter_map(|e| e.ok().map(|e| e.path().join("briefs.yaml")))
                .collect()
        })
        .unwrap_or_default();
    rounds.sort();
    rounds
        .iter()
        .filter_map(|p| serde_norway::from_str::<Value>(&read(p).ok()?).ok())
        .flat_map(|doc| doc["briefs"].as_sequence().cloned().unwrap_or_default())
        .filter_map(|b| Some((b["id"].as_str()?.to_string(), b)))
        .collect()
}

fn str_of(value: &Value) -> String {
    value.as_str().unwrap_or_default().trim().to_string()
}

fn picks(spec: &Value) -> Vec<(String, String, String)> {
    let articles = spec["articles"].as_sequence().into_iter().flatten();
    let art = articles.flat_map(|a| {
        let id = str_of(&a["id"]);
        [
            (
                str_of(&a["opener_art"]["path"]),
                str_of(&a["opener_art"]["alt_text"]),
                id.clone(),
            ),
            (str_of(&a["tail_art_path"]), String::new(), id),
        ]
    });
    let plates = spec["closing_plates"]
        .as_sequence()
        .into_iter()
        .flatten()
        .map(|p| {
            (
                str_of(&p["art_path"]),
                str_of(&p["title"]),
                "closing".to_string(),
            )
        });
    art.chain(plates)
        .filter(|(path, ..)| !path.is_empty())
        .collect()
}

fn scene_of(path: &str, fallback: String, slot: String, briefs: &HashMap<String, Value>) -> Scene {
    let name = stem(path);
    let id = brief_id(&name).to_string();
    let brief = briefs.get(&id);
    let field = |key: &str| brief.map(|b| str_of(&b[key])).filter(|s| !s.is_empty());
    let scene = field("subject")
        .or_else(|| field("alt_text"))
        .unwrap_or(fallback);
    let motifs = brief
        .and_then(|b| b["motifs"].as_sequence())
        .into_iter()
        .flatten()
        .map(str_of)
        .collect();
    Scene {
        pick: name,
        slot,
        scene: if scene.is_empty() {
            id.replace('-', " ")
        } else {
            scene
        },
        motifs,
    }
}

pub fn of_edition(edition_dir: &Path) -> Vec<Scene> {
    let Some(spec) = read(&edition_dir.join("edition.yaml"))
        .ok()
        .and_then(|t| serde_norway::from_str::<Value>(&t).ok())
    else {
        return Vec::new();
    };
    let briefs = round_briefs(edition_dir);
    picks(&spec)
        .into_iter()
        .map(|(path, fallback, slot)| scene_of(&path, fallback, slot, &briefs))
        .collect()
}

pub fn past(edition_dir: &Path) -> Vec<Scene> {
    let Some(root) = edition_dir.parent() else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root)
        .map(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    dirs.sort();
    let current = edition_dir.canonicalize().ok();
    dirs.iter()
        .filter(|dir| dir.canonicalize().ok() != current)
        .flat_map(|dir| of_edition(dir))
        .collect()
}

fn words(text: &str) -> HashSet<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() > 2 && !GENERIC.contains(w))
        .map(|w| {
            w.strip_suffix('s')
                .filter(|s| s.len() > 2)
                .unwrap_or(w)
                .to_string()
        })
        .collect()
}

pub fn repeat<'a>(motifs: &[String], past: &'a [Scene]) -> Option<(&'a Scene, Vec<String>)> {
    let distinct: Vec<(&String, HashSet<String>)> = motifs
        .iter()
        .map(|m| (m, words(m)))
        .filter(|(_, w)| !w.is_empty())
        .collect();
    past.iter().find_map(|scene| {
        let seen = words(&format!(
            "{} {} {}",
            scene.scene,
            scene.motifs.join(" "),
            scene.pick.replace('-', " ")
        ));
        let shared: Vec<String> = distinct
            .iter()
            .filter(|(_, w)| w.is_subset(&seen))
            .map(|(m, _)| (*m).clone())
            .collect();
        let centerpiece = motifs.first().is_some_and(|m| shared.contains(m));
        (centerpiece || shared.len() >= SHARED_MOTIFS).then_some((scene, shared))
    })
}

pub fn listing(past: &[Scene]) -> String {
    past.iter()
        .map(|s| match s.motifs.is_empty() {
            true => format!("- {}\n", s.scene),
            false => format!("- {} ({})\n", s.scene, s.motifs.join(", ")),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_shared_motifs_with_a_past_scene_is_a_repeat_and_generic_ones_do_not_count() {
        let past = [Scene {
            pick: "closing-pool-ripple-wake-v1".into(),
            slot: "closing".into(),
            scene: "Maro dozing on a float ring in a pool until Flopaz drops one pebble".into(),
            motifs: Vec::new(),
        }];
        let m = |list: &[&str]| list.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        let (hit, shared) = repeat(&m(&["beach", "float rings", "pebble"]), &past).unwrap();
        assert_eq!(hit.pick, "closing-pool-ripple-wake-v1");
        assert_eq!(shared, m(&["float rings", "pebble"]));
        assert!(repeat(&m(&["float rings", "beach", "flippers"]), &past).is_some());
        assert!(repeat(&m(&["beach", "float ring", "flippers"]), &past).is_none());
        assert!(repeat(&m(&["Maro", "small table", "pool"]), &past).is_none());
    }
}
