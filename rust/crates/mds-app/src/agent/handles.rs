//! The names a caller gives to models, accessories, bones and morphs, and the ones it gets.

use super::Fail;
use mds_agent::error::{Code, OpError};
use mds_agent::spec::{Acc, Model};
use mds_doc::{Document, ModelFile};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;

/// `m1` and `a1`: what the models and accessories are called while the session lasts. The names
/// in the scene can repeat, and a slot is used again after its model is gone. One that comes back
/// with an undo is called as before.
#[derive(Clone, Default)]
pub struct Handles {
    /// What was ever `m1`, `m2`, …
    models: Vec<Arc<()>>,
    /// The slot and the file of `a1`, `a2`, …
    accessories: Vec<(u8, String)>,
    /// Those that are there now: the slot, and the place in the list above.
    now: [Vec<(u8, usize)>; 2],
}

/// More would not help a caller to choose.
const CANDIDATES: usize = 20;

pub fn fail(code: Code, at: &str, message: &str) -> Fail {
    let mut e = OpError::new(code, message);
    e.at = at.into();
    Box::new(e)
}

/// The fault of a name that `found` things have.
fn not_one(what: &str, name: &str, found: &[String], near: Vec<String>) -> Fail {
    let (code, message, candidates) = match found {
        [] => (Code::NotFound, "見つからない", near),
        _ => (
            Code::Ambiguous,
            "同じ名前のものが複数ある",
            found.iter().take(CANDIDATES).cloned().collect(),
        ),
    };
    let e = OpError::new(code, format!("{message}{what}です"));
    Box::new(e.got(&json!(name)).candidates(candidates))
}

impl Handles {
    /// Names what is new in `doc`.
    pub fn sync(&mut self, doc: &Document) {
        self.now = Default::default();
        for (m, edit) in doc.pmm.models.iter().zip(&doc.edit.models) {
            let mut known = self.models.iter();
            let known = known.position(|id| Arc::ptr_eq(id, edit.identity()));
            let i = known.unwrap_or(self.models.len());
            if known.is_none() {
                self.models.push(edit.identity().clone());
            }
            self.now[0].push((m.slot, i));
        }
        for a in &doc.pmm.accessories {
            let is = (a.slot, a.path.text.clone());
            let known = self.accessories.iter().position(|was| *was == is);
            let i = known.unwrap_or(self.accessories.len());
            if known.is_none() {
                self.accessories.push(is);
            }
            self.now[1].push((a.slot, i));
        }
    }

    fn number(&self, list: usize, slot: u8) -> Option<usize> {
        let found = self.now[list].iter().find(|(s, _)| *s == slot)?;
        Some(found.1 + 1)
    }

    pub fn model(&self, slot: u8) -> Option<String> {
        Some(format!("m{}", self.number(0, slot)?))
    }

    pub fn accessory(&self, slot: u8) -> Option<String> {
        Some(format!("a{}", self.number(1, slot)?))
    }

    /// The index in `pmm.models` of `model`, or of the only model without one.
    pub fn find_model(&self, doc: &Document, model: &Option<Model>) -> Result<usize, Fail> {
        let models = &doc.pmm.models;
        let all = models.iter().map(|m| (m.slot, m.name.text.as_str()));
        let id = |slot| self.model(slot).unwrap_or_default();
        match model {
            Some(Model(name)) => find(all, name, id, "モデル"),
            None if models.len() == 1 => Ok(0),
            None => {
                let (code, message) = match models.len() {
                    0 => (Code::NotFound, "場面にモデルがありません"),
                    _ => (Code::Ambiguous, "モデルが複数あるので、model で選びます"),
                };
                let ids = models.iter().take(CANDIDATES).map(|m| id(m.slot));
                Err(Box::new(OpError::new(code, message).candidates(ids)))
            }
        }
        .map_err(|mut e| {
            e.at = "model".into();
            e
        })
    }

    /// The index in `pmm.accessories` of `accessory`.
    pub fn find_accessory(&self, doc: &Document, Acc(name): &Acc) -> Result<usize, Fail> {
        let all = doc.pmm.accessories.iter();
        let all = all.map(|a| (a.slot, a.name.text.as_str()));
        let id = |slot| self.accessory(slot).unwrap_or_default();
        find(all, name, id, "アクセサリ")
    }
}

/// The position in `all` of the one with this id or name.
fn find<'a>(
    all: impl Iterator<Item = (u8, &'a str)> + Clone,
    name: &str,
    id: impl Fn(u8) -> String,
    what: &str,
) -> Result<usize, Fail> {
    if let Some(i) = all.clone().position(|(slot, _)| id(slot) == name) {
        return Ok(i);
    }
    let named = all.clone().enumerate().filter(|(_, (_, n))| *n == name);
    let named: Vec<_> = named.map(|(i, (slot, _))| (i, id(slot))).collect();
    match &named[..] {
        [(i, _)] => Ok(*i),
        _ => {
            let ids: Vec<_> = named.into_iter().map(|(_, id)| id).collect();
            let near = all.take(CANDIDATES).map(|(slot, _)| id(slot)).collect();
            Err(not_one(what, name, &ids, near))
        }
    }
}

/// The names of the bones or of the morphs of a model.
pub struct Names<'a> {
    what: &'static str,
    /// From the model file. A PMM keeps only the first 19 bytes of a name.
    full: Vec<&'a str>,
    cut: Vec<&'a str>,
    /// How many have the full name.
    count: HashMap<&'a str, usize>,
}

impl<'a> Names<'a> {
    fn new(what: &'static str, full: Option<Vec<&'a str>>, cut: Vec<&'a str>) -> Names<'a> {
        let full = full.filter(|f| f.len() == cut.len());
        let full = full.unwrap_or_else(|| cut.clone());
        let mut count = HashMap::new();
        for name in &full {
            *count.entry(*name).or_default() += 1;
        }
        Names {
            what,
            full,
            cut,
            count,
        }
    }

    pub fn bones(doc: &'a Document, model: usize) -> Names<'a> {
        let full = match &doc.models[model] {
            ModelFile::Pmx(p) => Some(p.bones.iter().map(|b| b.name.text.as_str()).collect()),
            _ => None,
        };
        let cut = &doc.pmm.models[model].bone_names;
        Names::new(
            "ボーン",
            full,
            cut.iter().map(|n| n.text.as_str()).collect(),
        )
    }

    pub fn morphs(doc: &'a Document, model: usize) -> Names<'a> {
        let full = match &doc.models[model] {
            ModelFile::Pmx(p) => Some(p.morphs.iter().map(|m| m.name.text.as_str()).collect()),
            _ => None,
        };
        let cut = &doc.pmm.models[model].morph_names;
        Names::new(
            "モーフ",
            full,
            cut.iter().map(|n| n.text.as_str()).collect(),
        )
    }

    pub fn len(&self) -> usize {
        self.full.len()
    }

    pub fn full(&self, i: usize) -> &'a str {
        self.full[i]
    }

    /// The name in the PMM, if it is another one.
    pub fn cut(&self, i: usize) -> Option<&'a str> {
        Some(self.cut[i]).filter(|cut| *cut != self.full[i])
    }

    /// What finds exactly this one again, as a bone, as a morph and in a track: its name, or
    /// `#12` when another has the name or when the name would mean something else.
    pub fn label(&self, i: usize) -> String {
        let name = self.full.get(i).copied().unwrap_or_default();
        let other = name.is_empty()
            || name.starts_with(['#', '@'])
            || name.contains('*')
            // The parent of a whole model.
            || name == "root";
        match self.count.get(name) {
            Some(1) if !other => name.into(),
            _ => format!("#{i}"),
        }
    }

    /// The one called `name`, or number `number` if the caller gave one.
    pub fn find(&self, name: &str, number: Option<u32>) -> Result<usize, Fail> {
        if let Some(n) = number {
            let i = n as usize;
            return match i < self.len() {
                true => Ok(i),
                false => Err(not_one(self.what, name, &[], Vec::new())),
            };
        }
        let called = |names: &[&str]| -> Vec<usize> {
            (0..names.len()).filter(|&i| names[i] == name).collect()
        };
        let mut found = called(&self.full);
        if found.is_empty() {
            found = called(&self.cut);
        }
        match found[..] {
            [i] => Ok(i),
            _ => {
                let near = (0..self.len()).filter(|&i| {
                    let known = self.full[i];
                    !known.is_empty() && (known.contains(name) || name.contains(known))
                });
                let near = near.take(5).map(|i| self.label(i)).collect();
                let found: Vec<_> = found.iter().map(|i| format!("#{i}")).collect();
                Err(not_one(self.what, name, &found, near))
            }
        }
    }

    /// Whether `pattern`, with `*` for any text, matches name `i`.
    pub fn matches(&self, i: usize, pattern: &str) -> bool {
        matches(pattern, self.full[i])
    }

    /// For the lists: whether `i` is one of `wanted`, each a name, a pattern or `#12`.
    pub fn wanted(&self, i: usize, wanted: &Option<Vec<String>>) -> bool {
        let one = |w: &String| {
            let number = w.strip_prefix('#').and_then(|n| n.parse().ok());
            number == Some(i) || self.matches(i, w) || self.cut[i] == w
        };
        wanted.as_ref().is_none_or(|w| w.iter().any(one))
    }
}

/// `*` stands for any text, also for none.
pub fn matches(pattern: &str, name: &str) -> bool {
    let Some((head, rest)) = pattern.split_once('*') else {
        return pattern == name;
    };
    let Some(mut left) = name.strip_prefix(head) else {
        return false;
    };
    let mut parts: Vec<&str> = rest.split('*').collect();
    let tail = parts.pop().unwrap_or_default();
    for part in parts {
        match left.find(part) {
            Some(at) => left = &left[at + part.len()..],
            None => return false,
        }
    }
    left.ends_with(tail)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names<'a>(full: &[&'a str], cut: &[&'a str]) -> Names<'a> {
        Names::new("ボーン", Some(full.to_vec()), cut.to_vec())
    }

    #[test]
    fn a_label_finds_what_it_stands_for() {
        let full = [
            "センター",
            "腕",
            "腕",
            "",
            "#1",
            "@physics",
            "a*",
            "root",
            "とても長い名前のボーンひだり",
            "とても長い名前のボーンみぎ",
        ];
        let mut cut = full;
        (cut[8], cut[9]) = ("とても長い名前のボ", "とても長い名前のボ");
        let names = names(&full, &cut);
        for (i, name) in full.iter().enumerate() {
            let label = names.label(i);
            let number = label.strip_prefix('#').map(|n| n.parse().unwrap());
            assert_eq!(names.find(&label, number).unwrap(), i, "{label}");
            assert_eq!(label == *name, [0, 8, 9].contains(&i), "{label}");
        }
        assert_eq!(names.cut(8), Some("とても長い名前のボ"));
        assert_eq!(names.cut(0), None);
    }

    #[test]
    fn a_name_that_is_not_one_thing_gets_candidates() {
        let names = names(
            &["腕", "腕", "左腕", "切れた名前A", "切れた名前B"],
            &["腕", "腕", "左腕", "切れた名前", "切れた"],
        );
        let twice = names.find("腕", None).unwrap_err();
        assert_eq!(twice.code, Code::Ambiguous);
        assert_eq!(twice.candidates, ["#0", "#1"]);
        assert_eq!(names.find("切れた名前", None).unwrap(), 3);
        let near = names.find("左腕捩", None).unwrap_err();
        assert_eq!(near.code, Code::NotFound);
        assert_eq!(near.candidates, ["#0", "#1", "左腕"]);
        assert_eq!(names.find("#5", Some(5)).unwrap_err().code, Code::NotFound);
    }

    #[test]
    fn a_star_stands_for_any_text() {
        for (pattern, name, fits) in [
            ("右*", "右腕", true),
            ("右*", "右", true),
            ("右*", "左右", false),
            ("*指*", "右親指１", true),
            ("*指", "右親指１", false),
            ("右*指*１", "右親指１", true),
            ("右*右", "右", false),
            ("a*a*a", "aa", false),
            ("*", "", true),
            ("右腕", "右腕捩", false),
        ] {
            assert_eq!(matches(pattern, name), fits, "{pattern} {name}");
        }
    }
}
