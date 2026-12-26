//! "Load motion" against what it saved when it walked each track from its head for every key. The
//! digests were taken from that version, a03435fb.

use mds_doc::{Command, Document, GlobalTrack, Track};
use mds_formats::pmx::Pmx;
use mds_formats::text::{FixedSjis, PmxText, Sjis};
use mds_formats::vmd::{BoneKey, CameraKey, IkEntry, IkKey, LightKey, MorphKey, ShadowKey, Vmd};
use std::path::PathBuf;

fn fixture(name: &str) -> Vec<u8> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
    std::fs::read(dir.join(name)).unwrap()
}

/// An xorshift generator: the same numbers in every version.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, below: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 24) as u32 % below
    }

    fn real(&mut self) -> f32 {
        self.roll(2001) as f32 / 100.0 - 10.0
    }

    /// As the keys come from MMD, from other programs, backwards or in no order.
    fn order<T>(&mut self, keys: &mut [T], frame: impl Fn(&T) -> u32) {
        match self.roll(4) {
            0 => {}
            1 => keys.sort_by_key(|k| std::cmp::Reverse(frame(k))),
            2 => keys.sort_by_key(frame),
            _ => (1..keys.len()).for_each(|i| keys.swap(i, self.roll(i as u32 + 1) as usize)),
        }
    }
}

fn name<const N: usize>(raw: &[u8]) -> FixedSjis<N> {
    let mut field = [0; N];
    let n = raw.len().min(N);
    field[..n].copy_from_slice(&raw[..n]);
    FixedSjis {
        raw: field,
        text: String::new(),
    }
}

/// `per_track` keys on each of `bones` and `morphs`, some of them twice, up to `last`.
fn motion(
    dice: &mut Dice,
    bones: &[Vec<u8>],
    morphs: &[Vec<u8>],
    per_track: u32,
    last: u32,
) -> Vmd {
    let mut header = [0; 30];
    header[..25].copy_from_slice(b"Vocaloid Motion Data 0002");
    let mut vmd = Vmd {
        header,
        model_name: Sjis::from_raw(vec![0; 20]),
        bones: Vec::new(),
        morphs: Vec::new(),
        cameras: Some(Vec::new()),
        lights: Some(Vec::new()),
        shadows: Some(Vec::new()),
        ik: Some(Vec::new()),
        trailing: Vec::new(),
    };
    for bone in bones {
        for n in 0..per_track {
            let mut interpolation = [0; 64];
            interpolation.fill_with(|| dice.roll(128) as u8);
            vmd.bones.push(BoneKey {
                name: name(bone),
                frame: if dice.roll(3) == 0 {
                    dice.roll(last)
                } else {
                    n * last / per_track
                },
                position: [dice.real(), dice.real(), dice.real()],
                rotation: [0.1, dice.real() / 100.0, 0.0, 0.9],
                interpolation,
            });
        }
    }
    for morph in morphs {
        for n in 0..per_track {
            vmd.morphs.push(MorphKey {
                name: name(morph),
                frame: if dice.roll(3) == 0 {
                    dice.roll(last)
                } else {
                    n * last / per_track
                },
                value: dice.real(),
            });
        }
    }
    dice.order(&mut vmd.bones, |k| k.frame);
    dice.order(&mut vmd.morphs, |k| k.frame);
    let mut ik = Vec::new();
    for _ in 0..dice.roll(20) {
        ik.push(IkKey {
            frame: dice.roll(last),
            visible: dice.roll(2) as u8,
            entries: bones
                .iter()
                .map(|b| IkEntry {
                    name: name(b),
                    enabled: dice.roll(2) as u8,
                })
                .collect(),
        });
    }
    vmd.ik = Some(ik);
    vmd
}

fn scene_motion(dice: &mut Dice, count: u32, last: u32) -> Vmd {
    let mut vmd = motion(dice, &[], &[], 0, 1);
    let frames = |dice: &mut Dice| -> Vec<u32> {
        let mut frames: Vec<_> = (0..count)
            .map(|n| {
                if dice.roll(3) == 0 {
                    dice.roll(last)
                } else {
                    n * last / count
                }
            })
            .collect();
        dice.order(&mut frames, |f| *f);
        frames
    };
    let cameras = frames(dice).into_iter().map(|frame| CameraKey {
        frame,
        distance: dice.real(),
        eye: [dice.real(); 3],
        target: [dice.real(); 3],
        interpolation: [dice.roll(128) as u8; 24],
        fov: dice.roll(125),
        perspective: dice.roll(2) as u8,
    });
    vmd.cameras = Some(cameras.collect());
    let lights = frames(dice).into_iter().map(|frame| LightKey {
        frame,
        color: [dice.real(); 3],
        direction: [dice.real(); 3],
    });
    vmd.lights = Some(lights.collect());
    let shadows = frames(dice).into_iter().map(|frame| ShadowKey {
        frame,
        mode: dice.roll(3) as u8,
        distance: dice.real(),
    });
    vmd.shadows = Some(shadows.collect());
    vmd
}

/// FNV-1a over everything that the steps leave.
struct Digest(u64);

impl Digest {
    fn add(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3);
        }
    }

    /// Runs `command`, and takes in its error, the bytes of a save and where the next key goes.
    fn step(&mut self, doc: &mut Document, command: Command) {
        let done = doc.apply(command).map_err(|e| e.to_string());
        self.add(format!("{done:?}").as_bytes());
        // Links that lead nowhere do not save, and still have to be as they were.
        match doc.save() {
            Ok(bytes) => self.add(&bytes),
            Err(e) => self.add(e.to_string().as_bytes()),
        }
        for model in &doc.edit.models {
            self.add(&model.search_cursor.to_le_bytes());
        }
    }
}

const EMPTY: Digest = Digest(0xcbf2_9ce4_8422_2325);

fn project() -> Document {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
    Document::load(&fixture("swing600.pmm"), |p| {
        std::fs::read(dir.join(p)).ok()
    })
    .unwrap()
}

fn text(text: &str, encoding: u8) -> PmxText {
    let raw = match encoding {
        0 => text.encode_utf16().flat_map(u16::to_le_bytes).collect(),
        _ => text.as_bytes().to_vec(),
    };
    let text = text.into();
    PmxText { raw, text }
}

/// `chain8_ik.pmx` with a morph after each of its bones and two bones of one name.
fn model() -> Vec<u8> {
    let mut chain = Pmx::read(&fixture("chain8_ik.pmx")).unwrap();
    let morph = Pmx::read(&fixture("morph4.pmx")).unwrap().morphs[0].clone();
    chain.morphs = (0..5)
        .map(|i| {
            let mut morph = morph.clone();
            morph.name = text(&format!("morph{i}"), chain.globals[0]);
            morph
        })
        .collect();
    chain.bones[3].name = chain.bones[2].name.clone();
    chain.write().unwrap()
}

fn names(doc: &Document) -> [Vec<Vec<u8>>; 2] {
    let m = doc.selected_model().unwrap();
    [&m.bone_names, &m.morph_names].map(|names| {
        let mut names: Vec<_> = names.iter().map(|n| n.raw.clone()).collect();
        names.push(b"nobody".to_vec());
        names
    })
}

/// Loads at several frames, over keys that were there, over gaps that a deletion left, and after
/// commands that leave a track with links that do not agree.
fn random(seed: u64) -> u64 {
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut digest = EMPTY;
    let mut doc = project();
    if dice.roll(2) == 0 {
        let load = Command::LoadModel {
            path: "chain.pmx".into(),
            data: model(),
        };
        digest.step(&mut doc, load);
    } else {
        digest.step(&mut doc, Command::SelectModel(dice.roll(4) as u8));
    }
    for _ in 0..5 {
        let [bones, morphs] = names(&doc);
        let command = match dice.roll(8) {
            0..=2 => {
                let last = [40, 700, 5000][dice.roll(3) as usize];
                let count = 1 + dice.roll(60);
                let vmd = motion(&mut dice, &bones, &morphs, count, last);
                Command::LoadMotion(vmd.write().unwrap())
            }
            3 => Command::SetFrame(dice.roll(300)),
            4 => {
                let from = dice.roll(600);
                let track = Track::Bone(dice.roll(bones.len() as u32 - 1));
                let to = from + dice.roll(400);
                digest.step(&mut doc, Command::SelectKeys { track, from, to });
                Command::DeleteSelectedKeys
            }
            5 => Command::DeleteLipFrames,
            6 => Command::Undo,
            _ => {
                let slot = doc.pmm.selected_model_slot;
                digest.step(&mut doc, Command::SelectCameraMode);
                let count = 1 + dice.roll(200);
                let vmd = scene_motion(&mut dice, count, 900);
                digest.step(&mut doc, Command::LoadMotion(vmd.write().unwrap()));
                Command::SelectModel(slot)
            }
        };
        digest.step(&mut doc, command);
    }
    while doc.history_enabled(&Command::Undo) {
        digest.step(&mut doc, Command::Undo);
    }
    while doc.history_enabled(&Command::Redo) {
        digest.step(&mut doc, Command::Redo);
    }
    digest.0
}

#[test]
fn a_motion_leaves_the_bytes_it_always_left() {
    let mut all = EMPTY;
    for seed in 1..=120 {
        all.add(&random(seed).to_le_bytes());
    }
    assert_eq!(format!("{:016x}", all.0), "f3d1b0b8deb66224");
}

/// A pool that fills up keeps what came before, and the next list is loaded all the same.
#[test]
fn a_full_pool_stops_a_list_where_it_always_did() {
    let mut dice = Dice(77);
    let mut digest = EMPTY;
    let mut doc = project();
    let load = Command::LoadModel {
        path: "chain.pmx".into(),
        data: model(),
    };
    digest.step(&mut doc, load);
    let [bones, morphs] = names(&doc);
    for frame in [0, 3000] {
        digest.step(&mut doc, Command::SetFrame(frame));
        let vmd = motion(&mut dice, &bones[..2], &morphs[..4], 4000, 40_000);
        digest.step(&mut doc, Command::LoadMotion(vmd.write().unwrap()));
    }
    digest.step(&mut doc, Command::SelectCameraMode);
    for last in [9_000, 40_000] {
        let vmd = scene_motion(&mut dice, 7000, last);
        digest.step(&mut doc, Command::LoadMotion(vmd.write().unwrap()));
    }
    assert_eq!(format!("{:016x}", digest.0), "168f9646a9d5143c");
}

/// A project from elsewhere may hold links that do not agree. Nothing checks them on the way in.
#[test]
fn tracks_with_broken_links_go_on_as_before() {
    let mut digest = EMPTY;
    for damage in 0..6 {
        let mut dice = Dice(damage + 5);
        let mut doc = project();
        digest.step(&mut doc, Command::SelectModel(3));
        let [bones, morphs] = names(&doc);
        let vmd = motion(&mut dice, &bones, &morphs, 30, 600);
        digest.step(&mut doc, Command::LoadMotion(vmd.write().unwrap()));
        let i = doc.pmm.models.iter().position(|m| m.slot == 3).unwrap();
        let pool = &mut doc.pmm.models[i].bone_keys;
        let used: Vec<u32> = pool.records().iter().map(|r| r.0).collect();
        let key = |n: usize| used[n];
        match damage {
            // Two tracks that end in the same keys.
            0 => pool.get_mut(key(20)).unwrap().next = key(70),
            // Backwards, it is another track.
            1 => pool.get_mut(key(20)).unwrap().previous = key(70),
            // Frames that go back.
            2 => pool.get_mut(key(20)).unwrap().frame = 1,
            // A free record that still leads somewhere.
            3 => {
                let mut free = pool.get(key(20)).unwrap().clone();
                (free.frame, free.next) = (0, key(70));
                pool.insert(used[used.len() - 1] + 1, free).unwrap();
            }
            // A link to nothing.
            4 => pool.get_mut(key(20)).unwrap().next = 500_000,
            // A track that comes to its beginning again.
            _ => pool.get_mut(key(20)).unwrap().next = 1,
        }
        doc.pmm.camera.heads_mut()[0].next = damage as u32;
        for _ in 0..2 {
            let vmd = motion(&mut dice, &bones, &morphs, 30, 900);
            digest.step(&mut doc, Command::LoadMotion(vmd.write().unwrap()));
        }
        digest.step(&mut doc, Command::SelectCameraMode);
        let vmd = scene_motion(&mut dice, 50, 900);
        digest.step(&mut doc, Command::LoadMotion(vmd.write().unwrap()));
        let light = Command::RegisterGlobalKeys(vec![GlobalTrack::Camera]);
        digest.step(&mut doc, light);
    }
    assert_eq!(format!("{:016x}", digest.0), "73c0000c70763f3f");
}

/// Free records that all still lead somewhere: a key that comes in at the end of a track takes the
/// rest of another one with it.
#[test]
fn a_free_record_with_a_link_brings_it_along() {
    let mut digest = EMPTY;
    for seed in 0..4 {
        let mut dice = Dice(seed + 40);
        let mut doc = project();
        digest.step(&mut doc, Command::SelectModel(3));
        let [bones, morphs] = names(&doc);
        let vmd = motion(&mut dice, &bones, &morphs, 30, 600);
        digest.step(&mut doc, Command::LoadMotion(vmd.write().unwrap()));
        let i = doc.pmm.models.iter().position(|m| m.slot == 3).unwrap();
        let pool = &mut doc.pmm.models[i].bone_keys;
        let used: Vec<u32> = pool.records().iter().map(|r| r.0).collect();
        for n in 0..40 {
            let mut free = pool.get(used[20]).unwrap().clone();
            (free.frame, free.next) = (0, used[dice.roll(used.len() as u32) as usize]);
            let last = used[used.len() - 1];
            pool.insert(last + 1 + n, free).unwrap();
        }
        for _ in 0..2 {
            let vmd = motion(&mut dice, &bones, &morphs, 30, 900);
            digest.step(&mut doc, Command::LoadMotion(vmd.write().unwrap()));
        }
    }
    assert_eq!(format!("{:016x}", digest.0), "a6af1b240bc265de");
}

/// Old programs end the file before the IK keys, or before the shadows. The next key then goes where
/// the search for the last list left off, and with an IK section, also an empty one, it does not.
#[test]
fn a_motion_without_its_last_sections_leaves_the_search_where_it_was() {
    let mut digest = EMPTY;
    for seed in 0..40 {
        for end in 0..5 {
            let mut dice = Dice(seed * 5 + end + 900);
            let mut doc = project();
            let load = Command::LoadModel {
                path: "chain.pmx".into(),
                data: model(),
            };
            digest.step(&mut doc, load);
            let [bones, morphs] = names(&doc);
            let last = [40, 700][dice.roll(2) as usize];
            let mut vmd = motion(&mut dice, &bones[..4], &morphs, 1 + seed as u32 / 2, last);
            match end {
                0 => vmd.ik = Some(Vec::new()),
                1 | 2 => vmd.ik = None,
                3 => (vmd.shadows, vmd.ik) = (None, None),
                _ => (vmd.cameras, vmd.lights, vmd.shadows, vmd.ik) = (None, None, None, None),
            }
            let mut data = vmd.write().unwrap();
            if end == 2 {
                // A file that ends inside the number of the IK keys.
                data.extend([1, 0]);
            }
            digest.step(&mut doc, Command::LoadMotion(data));
            for frame in [dice.roll(last), last + 5] {
                digest.step(&mut doc, Command::SetFrame(frame));
                digest.step(&mut doc, Command::SelectBones(vec![1, 2]));
                digest.step(&mut doc, Command::RegisterBoneKeys);
            }
        }
    }
    assert_eq!(format!("{:016x}", digest.0), "e6fbe70c3a5b78b9");
}
