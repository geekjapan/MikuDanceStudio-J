//! pmm_load_v2.cpp のモデル照合と名前によるトラックの移し替え。
//! 再選択中は PMM の名前とキーを保持し、続行が決まってから置き換える。
use crate::{add_model, model::Skeleton, not, parse_model, Document, Error, ModelFile};
use mds_edit::Link;
use mds_formats::{
    key_pool::KeyPool,
    pmm::{Model, Pmm},
    text::Sjis,
};
use std::collections::HashMap;

#[derive(Clone)]
pub struct ProjectModel {
    file: ModelFile,
    loaded: Model,
}

impl ProjectModel {
    pub fn read(saved: &Model, replacement: Option<&str>, bytes: &[u8]) -> Result<Self, Error> {
        let path = replacement.unwrap_or(&saved.path.text);
        let file = parse_model(path, bytes)?;
        let mut loaded = add_model::record(saved.slot, path, &file, saved.selection.combo_index)?;
        if replacement.is_none() {
            loaded.path = saved.path.clone();
        }
        Ok(Self { file, loaded })
    }

    pub fn file(&self) -> &ModelFile {
        &self.file
    }

    /// The model as it is without the project.
    pub fn loaded(&self) -> &Model {
        &self.loaded
    }

    /// The bones and the morphs of `saved` whose keys [`ProjectModel::install`] drops.
    pub fn dropped(&self, saved: &Model) -> [Vec<usize>; 2] {
        let lost = |old: &[Sjis], new: &[Sjis]| {
            if old == new {
                return Vec::new();
            }
            let map = names(old, new);
            // The last one of a name takes the track of the others.
            let later = |i: usize| map[i + 1..].contains(&map[i]);
            let lost = (0..old.len()).filter(|&i| map[i].is_none() || later(i));
            lost.collect()
        };
        let new = &self.loaded;
        [
            lost(&saved.bone_names, &new.bone_names),
            lost(&saved.morph_names, &new.morph_names),
        ]
    }

    pub fn matches(&self, saved: &Model) -> bool {
        self.loaded.bone_names == saved.bone_names && self.loaded.morph_names == saved.morph_names
    }

    pub fn install(self, doc: &mut Document, index: usize) -> Result<(), Error> {
        let Self { file, mut loaded } = self;
        let saved = doc
            .pmm
            .models
            .get_mut(index)
            .filter(|m| m.slot == loaded.slot)
            .ok_or(not("missing project model slot"))?;
        let bones = names(&saved.bone_names, &loaded.bone_names);
        let ik = channels(&saved.ik_bones, &loaded.ik_bones, &bones);
        let selectors = channels(&saved.selector_bones, &loaded.selector_bones, &bones);
        if saved.morph_names != loaded.morph_names {
            let morphs = names(&saved.morph_names, &loaded.morph_names);
            tracks(&saved.morph_keys, &mut loaded.morph_keys, &morphs)?;
            copy_into(&saved.morph_pose, &mut loaded.morph_pose, &morphs);
            saved.morph_names = loaded.morph_names;
            saved.morph_keys = loaded.morph_keys;
            saved.morph_pose = loaded.morph_pose;
            saved.selection.selected_morphs = loaded.selection.selected_morphs;
        }
        let moved = saved.bone_names != loaded.bone_names;
        if moved {
            tracks(&saved.bone_keys, &mut loaded.bone_keys, &bones)?;
            copy_into(&saved.bone_pose, &mut loaded.bone_pose, &bones);
            saved.bone_names = loaded.bone_names;
            saved.bone_keys = loaded.bone_keys;
            saved.bone_pose = loaded.bone_pose;
            let sel = &mut saved.selection.selected_bone;
            *sel = mapped(&bones, *sel).unwrap_or(-1);
        }
        for key in saved.display_keys.values_mut() {
            let mut flags = loaded.ik_pose.clone();
            let mut links = vec![[-1, 0]; loaded.selector_pose.len()];
            copy_into(&key.ik_enabled, &mut flags, &ik);
            copy_into(&key.selectors, &mut links, &selectors);
            key.ik_enabled = flags;
            key.selectors = links;
        }
        copy_into(&saved.ik_pose, &mut loaded.ik_pose, &ik);
        copy_into(&saved.selector_pose, &mut loaded.selector_pose, &selectors);
        saved.ik_bones = loaded.ik_bones;
        saved.ik_pose = loaded.ik_pose;
        saved.selector_bones = loaded.selector_bones;
        saved.selector_pose = loaded.selector_pose;
        if saved.group_count != loaded.group_count {
            saved.selection.group_flags = loaded.selection.group_flags;
        } else {
            for flag in &mut saved.selection.group_flags {
                *flag = u8::from(*flag == 1);
            }
        }
        saved.group_count = loaded.group_count;
        saved.selection.group_count_repeat = loaded.group_count;
        saved.path = loaded.path;
        saved.name = loaded.name;
        saved.name_en = loaded.name_en;
        doc.skeletons[index] = Skeleton::new(&file, saved);
        doc.models[index] = file;
        if moved {
            parents(&mut doc.pmm, loaded.slot, &bones);
        }
        Ok(())
    }
}

// 件数が同じなら同位置を優先し、それ以外は最初の同名を使う。
fn names(old: &[Sjis], new: &[Sjis]) -> Vec<Option<usize>> {
    let mut first = HashMap::new();
    for (i, name) in new.iter().enumerate() {
        first.entry(&name.raw).or_insert(i);
    }
    old.iter()
        .enumerate()
        .map(|(i, name)| {
            if old.len() == new.len() && new[i].raw == name.raw {
                Some(i)
            } else {
                first.get(&name.raw).copied()
            }
        })
        .collect()
}

fn mapped(map: &[Option<usize>], index: i32) -> Option<i32> {
    map.get(index as usize).copied().flatten().map(|i| i as i32)
}

fn channels(old: &[i32], new: &[i32], bones: &[Option<usize>]) -> Vec<Option<usize>> {
    old.iter()
        .map(|&i| {
            let id = if i == -1 { -1 } else { mapped(bones, i)? };
            new.iter().position(|&n| n == id)
        })
        .collect()
}

fn copy_into<T: Clone>(old: &[T], new: &mut [T], map: &[Option<usize>]) {
    for (item, dest) in old.iter().zip(map) {
        if let Some(i) = dest {
            new[*i] = item.clone();
        }
    }
}

// 疎なキーの番号は先頭キーの増減分だけずらす。消えたトラックや
// 同名の上書きで到達不能になったレコードは新プールに残さない。
fn tracks<K: Link>(
    old: &KeyPool<K>,
    new: &mut KeyPool<K>,
    map: &[Option<usize>],
) -> Result<(), Error> {
    old.validate_tracks().map_err(Error::Format)?;
    let before = old.heads().len() as u32;
    let after = new.heads().len() as u32;
    let shift = |i| if i == 0 { 0 } else { i - before + after };
    let mut source = vec![None; after as usize];
    for (i, dest) in map.iter().enumerate() {
        if let Some(j) = dest {
            source[*j] = Some(i);
        }
    }
    let mut records = Vec::new();
    for (j, i) in source.into_iter().enumerate() {
        let Some(i) = i else { continue };
        let mut head = old.heads()[i].clone();
        let mut next = head.next();
        head.set_next(shift(next));
        new.heads_mut()[j] = head;
        let mut previous = j as u32;
        while next != 0 {
            let mut key = old.get(next).ok_or(not("missing project key"))?.clone();
            key.set_previous(previous);
            previous = shift(next);
            next = key.next();
            key.set_next(shift(next));
            records.push((previous, key));
        }
    }
    records.sort_unstable_by_key(|r| r.0);
    for (i, key) in records {
        new.insert(i, key).ok_or(not("project key pool full"))?;
    }
    new.validate_tracks().map_err(Error::Format)
}

fn parents(p: &mut Pmm, slot: u8, bones: &[Option<usize>]) {
    let update = |model: i32, bone: &mut i32| {
        if model == i32::from(slot) {
            *bone = mapped(bones, *bone).unwrap_or(0);
        }
    };
    for m in &mut p.models {
        for s in &mut m.selector_pose {
            update(s[2], &mut s[3]);
        }
        for k in m.display_keys.values_mut() {
            for s in &mut k.selectors {
                update(s[0], &mut s[1]);
            }
        }
    }
    update(
        p.appearance.camera_parent_model,
        &mut p.appearance.camera_parent_bone,
    );
    for k in p.camera.values_mut() {
        update(k.parent_model, &mut k.parent_bone);
    }
    for a in &mut p.accessories {
        update(a.state.parent_model, &mut a.state.parent_bone);
        for k in a.keys.values_mut() {
            update(k.parent_model, &mut k.parent_bone);
        }
    }
}
