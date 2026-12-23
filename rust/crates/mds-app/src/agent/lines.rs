//! The tracks of the document, of any model, under the names a caller gives them.

use super::handles::{fail, matches, Names};
use super::read::View;
use super::Fail;
use crate::ui::timeline::{global_tracks, morph_lane};
use mds_agent::args::Arg;
use mds_agent::error::Code;
use mds_agent::spec::{self, MorphSet, TrackGlob, Tracks};
use mds_doc::{GlobalTrack, ModelFile, Track};

/// A track, with the index of its model in `pmm.models` if it is one of a model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub model: Option<usize>,
    pub track: Track,
}

const SCENE: [(&str, GlobalTrack); 4] = [
    ("camera", GlobalTrack::Camera),
    ("light", GlobalTrack::Light),
    ("shadow", GlobalTrack::SelfShadow),
    ("gravity", GlobalTrack::Gravity),
];

/// The tracks of the scene, the accessories in the order of their IDs.
pub fn of_scene(view: &View) -> Vec<Line> {
    let tracks = global_tracks(view.doc()).into_iter();
    tracks.map(|track| Line { model: None, track }).collect()
}

/// The display track of a model, then its bones and its morphs.
pub fn of_model(view: &View, model: usize) -> Vec<Line> {
    let m = &view.doc().pmm.models[model];
    let mut tracks = vec![Track::Display];
    tracks.extend((0..m.bone_names.len() as u32).map(Track::Bone));
    tracks.extend((0..m.morph_names.len() as u32).map(Track::Morph));
    let of_it = |track| Line {
        model: Some(model),
        track,
    };
    tracks.into_iter().map(of_it).collect()
}

/// The name of a track that finds it again.
pub fn label(view: &View, line: Line) -> String {
    match (line.track, line.model) {
        (Track::Bone(b), Some(m)) => format!("bone:{}", view.bones(m).label(b as usize)),
        (Track::Morph(n), Some(m)) => format!("morph:{}", view.morphs(m).label(n as usize)),
        (Track::Global(GlobalTrack::Accessory(slot)), _) => {
            format!("accessory:{}", view.accessory(slot))
        }
        (Track::Global(g), _) => {
            let named = SCENE.iter().find(|(_, track)| *track == g);
            named.map_or("", |(name, _)| name).into()
        }
        _ => "display".into(),
    }
}

/// The tracks that a request asks for, each once, in the order of the request. `one_model` is
/// the model they belong to, and is asked for only when a track needs it.
pub fn select(
    view: &View,
    wanted: &[Tracks],
    at: &str,
    mut one_model: impl FnMut() -> Result<Vec<usize>, Fail>,
) -> Result<Vec<Line>, Fail> {
    let mut found: Vec<Line> = Vec::new();
    for (i, tracks) in wanted.iter().enumerate() {
        let some = one(view, tracks, &mut one_model).map_err(|mut e| {
            if e.at.is_empty() {
                e.at = format!("{at}[{i}]");
            }
            e
        })?;
        if some.is_empty() {
            let mut e = fail(
                Code::NotFound,
                &format!("{at}[{i}]"),
                "この型に合う系列がありません",
            );
            *e = e.got(&Tracks::json(tracks));
            return Err(e);
        }
        let new = |line: &Line| !found.contains(line);
        let some: Vec<_> = some.into_iter().filter(new).collect();
        found.extend(some);
    }
    Ok(found)
}

fn one(
    view: &View,
    tracks: &Tracks,
    models: &mut impl FnMut() -> Result<Vec<usize>, Fail>,
) -> Result<Vec<Line>, Fail> {
    let scene = |g| {
        Ok(vec![Line {
            model: None,
            track: Track::Global(g),
        }])
    };
    let mut in_models = |some: &dyn Fn(usize) -> Result<Vec<Track>, Fail>| {
        let (mut lines, mut absent) = (Vec::new(), None::<Fail>);
        for m in models()? {
            let of_it = |track| Line {
                model: Some(m),
                track,
            };
            match some(m) {
                Ok(tracks) => lines.extend(tracks.into_iter().map(of_it)),
                // Of several models, one that has it is enough.
                Err(e) if e.code == Code::NotFound => {
                    absent = absent.filter(|e| !e.candidates.is_empty()).or(Some(e));
                }
                Err(e) => return Err(e),
            }
        }
        match absent {
            Some(e) if lines.is_empty() => Err(e),
            _ => Ok(lines),
        }
    };
    match tracks {
        Tracks::One(spec::Track::Camera) => scene(GlobalTrack::Camera),
        Tracks::One(spec::Track::Light) => scene(GlobalTrack::Light),
        Tracks::One(spec::Track::Shadow) => scene(GlobalTrack::SelfShadow),
        Tracks::One(spec::Track::Gravity) => scene(GlobalTrack::Gravity),
        Tracks::One(spec::Track::Accessory(name)) => {
            let i = view.opened.handles.find_accessory(view.doc(), name);
            let i = i.map_err(|e| in_track(e, "accessory:"))?;
            scene(GlobalTrack::Accessory(view.doc().pmm.accessories[i].slot))
        }
        Tracks::One(spec::Track::Display) => in_models(&|_| Ok(vec![Track::Display])),
        Tracks::One(spec::Track::Bone(bone)) => {
            in_models(&|m| Ok(vec![Track::Bone(find_bone(view, m, bone)? as u32)]))
        }
        Tracks::One(spec::Track::Morph(morph)) => in_models(&|m| {
            let i = view.morphs(m).find(&morph.0, morph.number());
            let i = i.map_err(|e| in_track(e, "morph:"))?;
            Ok(vec![Track::Morph(i as u32)])
        }),
        Tracks::Matching(TrackGlob::Accessory(pattern)) => {
            let all = of_scene(view).into_iter();
            Ok(all
                .filter(|line| accessory_fits(view, line, pattern))
                .collect())
        }
        Tracks::Matching(TrackGlob::Bone(pattern)) => in_models(&|m| {
            let names = view.bones(m);
            Ok(fitting(names, |i| names.matches(i, pattern), Track::Bone))
        }),
        Tracks::Matching(TrackGlob::BoneSet(set)) => in_models(&|m| {
            let fits = |i| view.in_bone_set(m, i, *set);
            Ok(fitting(view.bones(m), fits, Track::Bone))
        }),
        Tracks::Matching(TrackGlob::Morph(pattern)) => in_models(&|m| {
            let names = view.morphs(m);
            let fits = |i| names.matches(i, pattern) && !is_base(view, m, i);
            Ok(fitting(names, fits, Track::Morph))
        }),
        Tracks::Matching(TrackGlob::MorphSet(set)) => in_models(&|m| {
            let fits = |i| in_morph_set(view, m, i, *set);
            Ok(fitting(view.morphs(m), fits, Track::Morph))
        }),
    }
}

fn find_bone(view: &View, model: usize, bone: &spec::Bone) -> Result<usize, Fail> {
    let found = view.bones(model).find(&bone.0, bone.number());
    found.map_err(|e| in_track(e, "bone:"))
}

/// Candidates that can stand where the track stood.
fn in_track(mut e: Fail, head: &str) -> Fail {
    for candidate in &mut e.candidates {
        candidate.insert_str(0, head);
    }
    e
}

fn fitting(names: &Names, fits: impl Fn(usize) -> bool, track: fn(u32) -> Track) -> Vec<Track> {
    let all = (0..names.len()).filter(|&i| fits(i));
    all.map(|i| track(i as u32)).collect()
}

fn accessory_fits(view: &View, line: &Line, pattern: &str) -> bool {
    let Track::Global(GlobalTrack::Accessory(slot)) = line.track else {
        return false;
    };
    let mut all = view.doc().pmm.accessories.iter();
    all.any(|a| a.slot == slot && matches(pattern, &a.name.text))
}

/// The first morph of a PMD is the shape that the others start from.
fn is_base(view: &View, model: usize, i: usize) -> bool {
    i == 0 && matches!(view.doc().models[model], ModelFile::Pmd(_))
}

fn in_morph_set(view: &View, model: usize, i: usize, set: MorphSet) -> bool {
    let lane = |n| morph_lane(view.doc(), model, i as u32) == Some(n);
    let kind = |n| match &view.doc().models[model] {
        ModelFile::Pmx(p) => p.morphs.get(i).is_some_and(|m| m.kind == n),
        _ => false,
    };
    !is_base(view, model, i)
        && match set {
            MorphSet::Eyebrow => lane(0),
            MorphSet::Eye => lane(1),
            MorphSet::Lip => lane(2),
            MorphSet::Other => lane(3),
            MorphSet::Vertex => kind(1),
            MorphSet::Bone => kind(2),
            MorphSet::Uv => kind(3),
        }
}
