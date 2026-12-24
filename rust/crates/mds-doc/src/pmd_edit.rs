//! Model edits made in the enhancement dialogs. Both PMX and PMD keep the
//! edits in memory. Only a PMD can be saved with menu 263.

use crate::charset::{control_bytes, fixed_path, sjis};
use crate::{not, Document, Error, ModelFile, PhysicsField};
use mds_formats::path::Access;
use mds_formats::pmd::{English, Extension, Joint, Physics, Pmd, Rigid};
use mds_formats::pmx;
use mds_formats::text::{decode_sjis, FixedSjis, PmxText};
use std::sync::Arc;

/// pmd_load.cpp 538, 610。旧形式でも英名編集と拡張モデル保存に
/// 日本語名、既定トゥーン、空の物理テーブルを用意する。
pub(crate) fn prepare_extensions(p: &mut Pmd) {
    let ext = p.extension.get_or_insert_with(|| Extension {
        english_flag: 0,
        english: None,
        toon_textures: std::array::from_fn(|i| {
            let text = format!("toon{:02}.bmp", i + 1);
            let mut raw = [0; 100];
            raw[..text.len()].copy_from_slice(text.as_bytes());
            FixedSjis { raw, text }
        }),
        physics: None,
    });
    if ext.english.is_none() {
        ext.english_flag = 1;
        ext.english = Some(English {
            name: p.name.clone(),
            comment: p.comment.clone(),
            bone_names: p.bones.iter().map(|b| b.name.clone()).collect(),
            morph_names: p.morphs.iter().skip(1).map(|m| m.name.clone()).collect(),
            group_names: p.bone_groups.clone(),
        });
    }
    let physics = ext.physics.get_or_insert_with(|| Physics {
        rigids: vec![],
        joints: None,
    });
    physics.joints.get_or_insert_with(Vec::new);
}

/// The English name the dialog of menu 259 edits
/// (`CollectEnglishNameEdit`, `src/window/english_name_dialog.cpp` 118-205,
/// and `ApplyEnglishNameDialog` 325-362).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnglishName {
    /// `nameEn`, at most 19 bytes. The PMM saves it too.
    Model,
    /// `commentEn`, at most 255 bytes, without `\r`.
    Comment,
    /// Bone `n`, at most 19 bytes.
    Bone(u32),
    /// Morph `n`, at most 19 bytes. The combo skips slot zero in both formats.
    Morph(u32),
    /// Editable group `n`, after the fixed display groups, at most 49 bytes.
    Group(u32),
}

/// Comment and combo entries of the English name dialog. The model name
/// itself comes from the current project, which can override the model file.
pub struct EnglishNames {
    pub comment: String,
    pub lists: [Vec<String>; 3],
}

impl ModelFile {
    /// `InitEnglishNameDialog` skips morph zero and the fixed display groups.
    /// In pmx_load.cpp editable groups start at PMX frame 2, with or without
    /// the extra Facial group inserted into the runtime table.
    pub fn english_names(&self) -> Option<EnglishNames> {
        match self {
            Self::Pmd(p) => {
                let e = p.extension.as_ref()?.english.as_ref()?;
                Some(EnglishNames {
                    comment: e.comment.text.clone(),
                    lists: [
                        e.bone_names.iter().map(|n| n.text.clone()).collect(),
                        e.morph_names.iter().map(|n| n.text.clone()).collect(),
                        e.group_names.iter().map(|n| n.text.clone()).collect(),
                    ],
                })
            }
            Self::Pmx(p) => Some(EnglishNames {
                comment: p.comment_en.text.clone(),
                lists: [
                    p.bones.iter().map(|b| b.name_en.text.clone()).collect(),
                    if p.frames.iter().flat_map(|f| &f.entries).any(|e| e.0 != 0) {
                        p.morphs
                            .iter()
                            .skip(1)
                            .map(|m| m.name_en.text.clone())
                            .collect()
                    } else {
                        Vec::new()
                    },
                    p.frames
                        .iter()
                        .skip(2)
                        .map(|g| g.name_en.text.clone())
                        .collect(),
                ],
            }),
            Self::Missing => None,
        }
    }
}

/// PMX writers emit the raw bytes, so a changed name needs both representations.
fn pmx_text(text: String, encoding: u8) -> PmxText {
    let raw = if encoding == 0 {
        text.encode_utf16().flat_map(u16::to_le_bytes).collect()
    } else {
        text.as_bytes().to_vec()
    };
    PmxText { raw, text }
}

/// The dialog uses the same fixed-width, bone-relative records for both
/// formats. PMX stores absolute positions, with bone zero as the reference
/// for an unbound rigid body (pmx_load.cpp, rigid body loop).
fn bone_origin(p: &pmx::Pmx, bone: i32) -> Result<[f32; 3], Error> {
    p.bones
        .get(bone.max(0) as usize)
        .map(|b| b.position)
        .ok_or(not("no such rigid body bone"))
}

fn physics_name(name: &PmxText) -> FixedSjis<20> {
    let name = sjis(&name.text, 20);
    let mut raw = [0; 20];
    raw[..name.raw.len()].copy_from_slice(&name.raw);
    FixedSjis {
        raw,
        text: name.text,
    }
}

impl ModelFile {
    /// Copy both lists for editing. A cancelled dialog drops these records.
    pub fn physics_records(&self) -> Result<(Vec<Rigid>, Vec<Joint>), Error> {
        let p = match self {
            Self::Pmd(p) => {
                return Ok(p
                    .extension
                    .as_ref()
                    .and_then(|x| x.physics.as_ref())
                    .map(|x| (x.rigids.clone(), x.joints.clone().unwrap_or_default()))
                    .unwrap_or_default());
            }
            Self::Pmx(p) => p,
            Self::Missing => return Err(not("the model file is missing")),
        };
        let mut rigids = Vec::with_capacity(p.rigids.len());
        for r in &p.rigids {
            let origin = bone_origin(p, r.bone)?;
            rigids.push(Rigid {
                name: physics_name(&r.name),
                bone: i16::try_from(r.bone)
                    .map_err(|_| not("bone index outside the physics editor's range"))?,
                group: r.group,
                mask: r.mask,
                shape: r.shape,
                size: r.size,
                position: std::array::from_fn(|a| r.position[a] - origin[a]),
                rotation: r.rotation,
                mass: r.mass,
                linear_damping: r.linear_damping,
                angular_damping: r.angular_damping,
                restitution: r.restitution,
                friction: r.friction,
                mode: r.mode,
            });
        }
        let joints = p
            .joints
            .iter()
            .flatten()
            .map(|j| Joint {
                name: physics_name(&j.name),
                rigid_a: j.rigid_a as u32,
                rigid_b: j.rigid_b as u32,
                position: j.position,
                rotation: j.rotation,
                translation_min: j.translation_min,
                translation_max: j.translation_max,
                rotation_min: j.rotation_min,
                rotation_max: j.rotation_max,
                spring_translation: j.spring_translation,
                spring_rotation: j.spring_rotation,
            })
            .collect();
        Ok((rigids, joints))
    }
}

/// Keep the original PMX bytes for unedited names, including characters
/// that do not fit in the dialog's 20-byte Shift-JIS fields.
fn edited_name(old: Option<&PmxText>, name: FixedSjis<20>, encoding: u8) -> PmxText {
    match old {
        Some(t) if physics_name(t).text == name.text => t.clone(),
        _ => pmx_text(name.text, encoding),
    }
}

/// What the loaders of both formats refuse: an unbound body takes bone zero.
fn check_physics(bones: usize, rigids: &[Rigid], joints: &[Joint]) -> Result<(), Error> {
    if rigids.iter().any(|r| r.bone.max(0) as usize >= bones) {
        return Err(not("no such rigid body bone"));
    }
    let missing = |i: u32| i as usize >= rigids.len();
    if joints
        .iter()
        .any(|j| missing(j.rigid_a) || missing(j.rigid_b))
    {
        return Err(not("joint references a missing rigid body"));
    }
    Ok(())
}

fn commit_pmx_physics(
    p: &mut Arc<pmx::Pmx>,
    rigids: Vec<Rigid>,
    joints: Vec<Joint>,
    sources: Option<&[Vec<usize>; 2]>,
) -> Result<(), Error> {
    let source = |list: usize, index: usize| match sources {
        Some(ids) => ids[list].get(index).copied(),
        None => Some(index),
    };
    check_physics(p.bones.len(), &rigids, &joints)?;
    let enc = p.globals[0];
    let mut bodies = Vec::with_capacity(rigids.len());
    for (i, r) in rigids.into_iter().enumerate() {
        let old = source(0, i).and_then(|index| p.rigids.get(index));
        let bone = i32::from(r.bone);
        let origin = bone_origin(p, bone)?;
        bodies.push(pmx::Rigid {
            name: edited_name(old.map(|r| &r.name), r.name, enc),
            name_en: old
                .map(|r| r.name_en.clone())
                .unwrap_or_else(|| pmx_text(String::new(), enc)),
            bone,
            group: r.group,
            mask: r.mask,
            shape: r.shape,
            size: r.size,
            position: std::array::from_fn(|a| r.position[a] + origin[a]),
            rotation: r.rotation,
            mass: r.mass,
            linear_damping: r.linear_damping,
            angular_damping: r.angular_damping,
            restitution: r.restitution,
            friction: r.friction,
            mode: r.mode,
        });
    }
    let mut constraints = Vec::with_capacity(joints.len());
    for (i, j) in joints.into_iter().enumerate() {
        let old = source(1, i).and_then(|index| p.joints.as_ref()?.get(index));
        constraints.push(pmx::Joint {
            name: edited_name(old.map(|j| &j.name), j.name, enc),
            name_en: old
                .map(|j| j.name_en.clone())
                .unwrap_or_else(|| pmx_text(String::new(), enc)),
            kind: old.map_or(0, |j| j.kind),
            rigid_a: j.rigid_a as i32,
            rigid_b: j.rigid_b as i32,
            position: j.position,
            rotation: j.rotation,
            translation_min: j.translation_min,
            translation_max: j.translation_max,
            rotation_min: j.rotation_min,
            rotation_max: j.rotation_max,
            spring_translation: j.spring_translation,
            spring_rotation: j.spring_rotation,
        });
    }
    let p = Arc::make_mut(p);
    // A newly added body may need a wider signed PMX rigid index.
    if bodies.len() > 32768 {
        p.globals[7] = 4;
    } else if bodies.len() > 128 {
        p.globals[7] = p.globals[7].max(2);
    }
    p.joints = (!bodies.is_empty()).then_some(constraints);
    p.rigids = bodies;
    Ok(())
}

/// `strcpy_s`: the bytes and a NUL; the rest of the buffer keeps what it
/// held, and the writer saves the whole buffer.
fn strcpy<const N: usize>(f: &mut FixedSjis<N>, bytes: &[u8]) -> Result<(), Error> {
    if bytes.len() >= N {
        return Err(not("a name longer than its buffer (strcpy_s fails)"));
    }
    f.raw[..bytes.len()].copy_from_slice(bytes);
    f.raw[bytes.len()] = 0;
    f.text = decode_sjis(&f.raw);
    Ok(())
}

/// The dialog's text cut to `max` bytes (`buf[max] = 0`).
fn cut(text: &str, max: usize) -> Vec<u8> {
    control_bytes(text, max)
}

impl Document {
    pub(crate) fn selected_pmd(&mut self) -> Result<(usize, &mut Pmd), Error> {
        let i = self.active_model()?;
        match &mut self.models[i] {
            ModelFile::Pmd(p) => Ok((i, Arc::make_mut(p))),
            _ => Err(not(
                "an edit of the PMD writer on a model that is not a PMD",
            )),
        }
    }

    /// The selected PMD, to read: what a failed edit leaves shared with the document's copies.
    pub(crate) fn read_selected_pmd(&self) -> Result<&Pmd, Error> {
        match &self.models[self.active_model()?] {
            ModelFile::Pmd(p) => Ok(p),
            _ => Err(not(
                "an edit of the PMD writer on a model that is not a PMD",
            )),
        }
    }

    /// Whether the selected model has the text `name` names.
    fn check_english_name(&self, name: EnglishName) -> Result<(), Error> {
        let has = |list: usize, n: u32, error| match (n as usize) < list {
            true => Ok(()),
            false => Err(not(error)),
        };
        if let ModelFile::Pmx(p) = &self.models[self.active_model()?] {
            return match name {
                EnglishName::Model | EnglishName::Comment => Ok(()),
                EnglishName::Bone(n) => has(p.bones.len(), n, "no such bone"),
                EnglishName::Morph(n) => {
                    if n == 0 || !p.frames.iter().flat_map(|f| &f.entries).any(|e| e.0 != 0) {
                        return Err(not("no editable morph"));
                    }
                    has(p.morphs.len(), n, "no such morph")
                }
                EnglishName::Group(n) => {
                    has(p.frames.len().saturating_sub(2), n, "no such bone group")
                }
            };
        }
        let e = self.read_selected_pmd()?.extension.as_ref();
        let e = e
            .and_then(|x| x.english.as_ref())
            .ok_or(not("a PMD without English names"))?;
        match name {
            EnglishName::Model | EnglishName::Comment => Ok(()),
            EnglishName::Bone(n) => has(e.bone_names.len(), n, "no such bone"),
            // The base morph has no English name.
            EnglishName::Morph(0) => Err(not("no such morph")),
            EnglishName::Morph(n) => has(e.morph_names.len(), n - 1, "no such morph"),
            EnglishName::Group(n) => has(e.group_names.len(), n, "no such bone group"),
        }
    }

    /// OK and cancel both commit the boxes. The project mirrors only the
    /// model name. Other changes stay with the loaded model.
    pub(crate) fn set_english_name(&mut self, name: EnglishName, text: &str) -> Result<(), Error> {
        let i = self.active_model()?;
        self.check_english_name(name)?;
        self.edit.models[i].file_edited = true;
        let limit = match name {
            EnglishName::Comment => 255,
            EnglishName::Group(_) => 49,
            _ => 19,
        };
        let mut raw = cut(text, limit);
        if name == EnglishName::Comment {
            raw.retain(|&b| b != b'\r');
        }
        if let ModelFile::Pmx(p) = &mut self.models[i] {
            let p = Arc::make_mut(p);
            let target = match name {
                EnglishName::Model => &mut p.name_en,
                EnglishName::Comment => &mut p.comment_en,
                EnglishName::Bone(n) => &mut p.bones[n as usize].name_en,
                EnglishName::Morph(n) => &mut p.morphs[n as usize].name_en,
                EnglishName::Group(n) => &mut p.frames[n as usize + 2].name_en,
            };
            if target.text != text {
                *target = pmx_text(decode_sjis(&raw), p.globals[0]);
            }
        } else {
            let (_, pmd) = self.selected_pmd()?;
            let e = pmd
                .extension
                .as_mut()
                .and_then(|x| x.english.as_mut())
                .ok_or(not("a PMD without English names"))?;
            match name {
                EnglishName::Model => strcpy(&mut e.name, &raw)?,
                EnglishName::Comment => strcpy(&mut e.comment, &raw)?,
                EnglishName::Bone(n) => strcpy(&mut e.bone_names[n as usize], &raw)?,
                EnglishName::Morph(n) => strcpy(&mut e.morph_names[n as usize - 1], &raw)?,
                EnglishName::Group(n) => strcpy(&mut e.group_names[n as usize], &raw)?,
            }
        }
        if name == EnglishName::Model {
            self.pmm.models[i].name_en = mds_formats::text::Sjis::from_raw(raw);
        }
        Ok(())
    }

    /// [`crate::Command::SetToonFileNames`].
    pub(crate) fn set_toon_file_names(&mut self, names: &[String; 10]) -> Result<(), Error> {
        self.put_toons(names, false)
    }

    /// The dialog of the C++ takes a name that is the default of its slot for one that was not
    /// typed, so that nobody gets the default back. With `defaults` it is stored, too.
    pub(crate) fn put_toons(&mut self, names: &[String; 10], defaults: bool) -> Result<(), Error> {
        let x = self.read_selected_pmd()?.extension.as_ref();
        let mut toons = x
            .ok_or(not("a PMD without the toon section"))?
            .toon_textures
            .clone();
        for (i, (name, slot)) in names.iter().zip(&mut toons).enumerate() {
            if !defaults && *name == format!("toon{:02}.bmp", i + 1) {
                continue;
            }
            strcpy(slot, &cut(name, 255))?;
        }
        let model = self.active_model()?;
        self.edit.models[model].file_edited = true;
        let (_, pmd) = self.selected_pmd()?;
        let Some(x) = &mut pmd.extension else {
            return Ok(());
        };
        let old = std::mem::replace(&mut x.toon_textures, toons);
        // An agent may use a name the model has: that file is read already, as the model may.
        let agent = Access::current() != Access::default();
        let materials = pmd.materials.iter();
        let fields = materials.flat_map(|m| m.texture.text.split('*'));
        let known: Vec<&str> = fields.chain(old.iter().map(|t| t.text.as_str())).collect();
        let now = x.toon_textures.iter().zip(&old);
        let changed: Vec<String> = now
            .filter(|(new, old)| new.text != old.text)
            .filter(|(new, _)| !(agent && known.contains(&new.text.as_str())))
            .map(|(new, _)| new.text.clone())
            .collect();
        let slot = self.pmm.models[model].slot;
        for name in changed {
            self.edit.access.named(slot, name);
        }
        Ok(())
    }

    /// [`crate::Command::SetPhysicsModel`]. The skeleton's rigid-body flags
    /// follow the new bodies.
    pub(crate) fn set_physics_model(
        &mut self,
        rigids: Vec<Rigid>,
        joints: Vec<Joint>,
    ) -> Result<(), Error> {
        let i = self.active_model()?;
        match &mut self.models[i] {
            ModelFile::Pmx(p) => {
                commit_pmx_physics(p, rigids, joints, self.edit.physics_sources.as_ref())?
            }
            ModelFile::Pmd(p) => {
                if p.extension.is_none() {
                    return Err(not("a PMD without the toon section"));
                }
                check_physics(p.bones.len(), &rigids, &joints)?;
                if let Some(x) = &mut Arc::make_mut(p).extension {
                    x.physics = Some(mds_formats::pmd::Physics {
                        rigids,
                        joints: Some(joints),
                    });
                }
            }
            ModelFile::Missing => return Err(not("the model file is missing")),
        }
        self.edit.models[i].file_edited = true;
        self.skeletons[i] = crate::model::Skeleton::new(&self.models[i], &self.pmm.models[i]);
        Ok(())
    }

    /// [`crate::Command::EditPhysicsRecord`], `EditModeRecord`
    /// (`frame_modes_bone.cpp` 158-224): `v - dy * step` in double, stored
    /// as a float; the size floor is the float 0.1. The C++ echoes the value
    /// into the dialog's edit box; that box is the caller's.
    pub(crate) fn edit_physics_record(
        &mut self,
        joint: bool,
        index: u32,
        field: PhysicsField,
        axis: u8,
        dy: i32,
    ) -> Result<(), Error> {
        let (rigids, joints) = self
            .edit
            .physics_scratch
            .as_mut()
            .ok_or(not("the physics model dialog is closed"))?;
        let (a, i) = (usize::from(axis), index as usize);
        if a > 2 {
            return Err(not("no such axis"));
        }
        // `kAccDrag` (62) and `kStep`, the float 0.05 widened (195).
        let step = |v: f32, s: f64| (f64::from(v) - f64::from(dy) * s) as f32;
        let (rotation, position) = (0.01, f64::from(0.05f32));
        if joint {
            let j = joints.get_mut(i).ok_or(not("no such joint"))?;
            match field {
                PhysicsField::Rotation => j.rotation[a] = step(j.rotation[a], rotation),
                PhysicsField::Position => j.position[a] = step(j.position[a], position),
                PhysicsField::Size => return Err(not("a joint has no size")),
            }
        } else {
            let r = rigids.get_mut(i).ok_or(not("no such rigid body"))?;
            match field {
                PhysicsField::Rotation => r.rotation[a] = step(r.rotation[a], rotation),
                PhysicsField::Position => r.position[a] = step(r.position[a], position),
                PhysicsField::Size => {
                    let v = step(r.size[a], position);
                    r.size[a] = if v < 0.1 { 0.1 } else { v };
                }
            }
        }
        Ok(())
    }

    /// [`crate::Command::SetModelPath`]: `wcscpy_s(model.path, 0x100, path)`
    /// (`enhance_model_io.cpp` 357), which the PMM saves.
    pub(crate) fn set_model_path(&mut self, slot: u8, path: &str) -> Result<(), Error> {
        let m = self
            .pmm
            .models
            .iter_mut()
            .find(|m| m.slot == slot)
            .ok_or(not("no model in that slot"))?;
        m.path = fixed_path(path);
        Ok(())
    }
}
