//! The tracks of the document, of any model, under the names a caller gives them.

use super::handles::{fail, matches, Names};
use super::sight::Sight;
use super::Fail;
use crate::ui::timeline::{active, camera_mode, global_tracks, morph_lane};
use mds_agent::args::Arg;
use mds_agent::error::Code;
use mds_agent::spec::{self, Model, MorphSet, Select, SelectPart, TrackGlob, Tracks};
use mds_doc::keys::{AnyKey, Line};
use mds_doc::scope::Scope;
use mds_doc::{Document, GlobalTrack, ModelFile, Track};
use std::collections::{BTreeSet, HashMap, HashSet};

const SCENE: [(&str, GlobalTrack); 4] = [
    ("camera", GlobalTrack::Camera),
    ("light", GlobalTrack::Light),
    ("shadow", GlobalTrack::SelfShadow),
    ("gravity", GlobalTrack::Gravity),
];

/// The tracks of the scene, the accessories in the order of their IDs.
pub fn of_scene(sight: &Sight) -> Vec<Line> {
    let tracks = global_tracks(sight.doc()).into_iter();
    tracks.map(|track| Line { model: None, track }).collect()
}

/// The display track of a model, then its bones and its morphs.
pub fn of_model(sight: &Sight, model: usize) -> Vec<Line> {
    let m = &sight.doc().pmm.models[model];
    let mut tracks = vec![Track::Display];
    tracks.extend((0..m.bone_names.len() as u32).map(Track::Bone));
    tracks.extend((0..m.morph_names.len() as u32).map(Track::Morph));
    let of_it = |track| Line {
        model: Some(model),
        track,
    };
    tracks.into_iter().map(of_it).collect()
}

/// The line of a track that the timeline shows or keeps marks of.
pub fn of_shown(doc: &Document, track: Track) -> Line {
    let model = active(doc).filter(|_| !matches!(track, Track::Global(_)));
    Line { model, track }
}

/// What someone who changes the keys of `line` changes.
pub fn scope(doc: &Document, line: Line) -> Option<Scope> {
    match (line.track, line.model) {
        (Track::Global(GlobalTrack::Camera), _) => Some(Scope::Camera),
        (Track::Global(GlobalTrack::Light), _) => Some(Scope::Light),
        (Track::Global(GlobalTrack::SelfShadow), _) => Some(Scope::SelfShadow),
        (Track::Global(GlobalTrack::Gravity), _) => Some(Scope::Gravity),
        (Track::Global(GlobalTrack::Accessory(slot)), _) => Some(Scope::Accessory(slot)),
        (_, model) => Some(Scope::Model(doc.pmm.models.get(model?)?.slot)),
    }
}

/// The name of a track that finds it again.
pub fn label(sight: &Sight, line: Line) -> String {
    match (line.track, line.model) {
        (Track::Bone(b), Some(m)) => format!("bone:{}", sight.bones(m).label(b as usize)),
        (Track::Morph(n), Some(m)) => format!("morph:{}", sight.morphs(m).label(n as usize)),
        (Track::Global(GlobalTrack::Accessory(slot)), _) => {
            format!("accessory:{}", sight.accessory(slot))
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
    sight: &Sight,
    wanted: &[Tracks],
    at: &str,
    mut one_model: impl FnMut() -> Result<Vec<usize>, Fail>,
) -> Result<Vec<Line>, Fail> {
    let (mut found, mut known) = (Vec::new(), HashSet::new());
    for (i, tracks) in wanted.iter().enumerate() {
        let some = one(sight, tracks, &mut one_model).map_err(|mut e| {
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
        found.extend(some.into_iter().filter(|line| known.insert(*line)));
    }
    Ok(found)
}

fn one(
    sight: &Sight,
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
            let i = sight.handles.find_accessory(sight.doc(), name);
            let i = i.map_err(|e| in_track(e, "accessory:"))?;
            scene(GlobalTrack::Accessory(sight.doc().pmm.accessories[i].slot))
        }
        Tracks::One(spec::Track::Display) => in_models(&|_| Ok(vec![Track::Display])),
        Tracks::One(spec::Track::Bone(bone)) => {
            in_models(&|m| Ok(vec![Track::Bone(find_bone(sight, m, bone)? as u32)]))
        }
        Tracks::One(spec::Track::Morph(morph)) => in_models(&|m| {
            let i = sight.morphs(m).find(&morph.0, morph.number());
            let i = i.map_err(|e| in_track(e, "morph:"))?;
            Ok(vec![Track::Morph(i as u32)])
        }),
        Tracks::Matching(TrackGlob::Accessory(pattern)) => {
            let all = of_scene(sight).into_iter();
            Ok(all
                .filter(|line| accessory_fits(sight, line, pattern))
                .collect())
        }
        Tracks::Matching(TrackGlob::Bone(pattern)) => in_models(&|m| {
            let names = sight.bones(m);
            Ok(fitting(names, |i| names.matches(i, pattern), Track::Bone))
        }),
        Tracks::Matching(TrackGlob::BoneSet(set)) => in_models(&|m| {
            let fits = |i| sight.in_bone_set(m, i, *set);
            Ok(fitting(sight.bones(m), fits, Track::Bone))
        }),
        Tracks::Matching(TrackGlob::Morph(pattern)) => in_models(&|m| {
            let names = sight.morphs(m);
            let fits = |i| names.matches(i, pattern) && !is_base(sight, m, i);
            Ok(fitting(names, fits, Track::Morph))
        }),
        Tracks::Matching(TrackGlob::MorphSet(set)) => in_models(&|m| {
            let fits = |i| in_morph_set(sight, m, i, *set);
            Ok(fitting(sight.morphs(m), fits, Track::Morph))
        }),
    }
}

fn find_bone(sight: &Sight, model: usize, bone: &spec::Bone) -> Result<usize, Fail> {
    let found = sight.bones(model).find(&bone.0, bone.number());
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

fn accessory_fits(sight: &Sight, line: &Line, pattern: &str) -> bool {
    let Track::Global(GlobalTrack::Accessory(slot)) = line.track else {
        return false;
    };
    let mut all = sight.doc().pmm.accessories.iter();
    all.any(|a| a.slot == slot && matches(pattern, &a.name.text))
}

/// The only track that `track` stands for.
pub fn one_track(
    sight: &Sight,
    track: &spec::Track,
    model: &Option<Model>,
    at: &str,
) -> Result<Line, Fail> {
    let mut one_model = || Ok(vec![sight.handles.find_model(sight.doc(), model)?]);
    let found = one(sight, &Tracks::One(track.clone()), &mut one_model);
    let found = found.map_err(|mut e| {
        if e.at.is_empty() {
            e.at = at.into();
        }
        e
    })?;
    Ok(found[0])
}

/// Refuses a model in `at` that none of `lines` is of.
pub fn needs<'l>(
    model: &Option<Model>,
    at: &str,
    mut lines: impl Iterator<Item = &'l Line>,
) -> Result<(), Fail> {
    if model.is_some() && lines.all(|line| line.model.is_none()) {
        let message = "場面の系列だけのときは渡せません";
        return Err(fail(Code::BadArgs, at, message));
    }
    Ok(())
}

/// The first morph of a PMD is the shape that the others start from.
pub fn is_base(sight: &Sight, model: usize, i: usize) -> bool {
    i == 0 && matches!(sight.doc().models[model], ModelFile::Pmd(_))
}

pub fn in_morph_set(sight: &Sight, model: usize, i: usize, set: MorphSet) -> bool {
    let lane = |n| morph_lane(sight.doc(), model, i as u32) == Some(n);
    let kind = |n| match &sight.doc().models[model] {
        ModelFile::Pmx(p) => p.morphs.get(i).is_some_and(|m| m.kind == n),
        _ => false,
    };
    !is_base(sight, model, i)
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

/// A track with those of its keys that a selection holds, each with its place in the pool.
pub type Held<'a> = (Line, Vec<(u32, AnyKey<'a>)>);

/// The keys that `select` holds, by track in the order of the request. A track of which it holds
/// none is there, too.
pub fn keys<'a>(
    sight: &Sight<'a>,
    model: &Option<Model>,
    select: &Select,
) -> Result<Vec<Held<'a>>, Fail> {
    if let Select::Selected = select {
        return marked(sight, model);
    }
    let one_model = || sight.handles.find_model(sight.doc(), model);
    let held = keys_of(sight, select, "select", &one_model)?;
    needs(model, "model", held.iter().map(|(line, _)| line))?;
    Ok(held)
}

/// [`keys`] with the tracks of a model being those of `one_model`, which is asked for only when a
/// track needs it. `at` is the argument.
pub fn keys_of<'a>(
    sight: &Sight<'a>,
    select: &Select,
    at: &str,
    one_model: &dyn Fn() -> Result<usize, Fail>,
) -> Result<Vec<Held<'a>>, Fail> {
    match select {
        Select::Selected => marked(sight, &None),
        Select::Part(part) => {
            let at = |_| format!("{at}.tracks");
            within(sight, std::slice::from_ref(part), &at, one_model)
        }
        Select::Parts(parts) => {
            let at = |i| format!("{at}[{i}].tracks");
            within(sight, parts, &at, one_model)
        }
    }
}

/// What a person marked: of `model`, or else of the side that the window shows.
fn marked<'a>(sight: &Sight<'a>, model: &Option<Model>) -> Result<Vec<Held<'a>>, Fail> {
    let doc = sight.doc();
    let lines = match (model, active(doc)) {
        (Some(_), _) => of_model(sight, sight.handles.find_model(doc, model)?),
        (None, _) if camera_mode(doc) => of_scene(sight),
        (None, Some(m)) => of_model(sight, m),
        (None, None) => Vec::new(),
    };
    let held = lines.into_iter().map(|line| {
        let mut keys = doc.keys_of(line);
        keys.retain(|(_, key)| key.is_marked());
        (line, keys)
    });
    Ok(held.filter(|(_, keys)| !keys.is_empty()).collect())
}

/// Every key that one of `parts` holds, once.
fn within<'a>(
    sight: &Sight<'a>,
    parts: &[SelectPart],
    at: &dyn Fn(usize) -> String,
    one_model: &dyn Fn() -> Result<usize, Fail>,
) -> Result<Vec<Held<'a>>, Fail> {
    let mut lines: Vec<(Line, Vec<usize>)> = Vec::new();
    let mut places = HashMap::new();
    for (i, part) in parts.iter().enumerate() {
        for line in select(sight, &part.tracks, &at(i), || Ok(vec![one_model()?]))? {
            let place = *places.entry(line).or_insert(lines.len());
            match lines.get_mut(place) {
                Some((_, parts)) => parts.push(i),
                None => lines.push((line, vec![i])),
            }
        }
    }
    let frames = |part: &SelectPart| {
        let frames = part.frames.iter().flatten();
        frames.copied().collect::<BTreeSet<i64>>()
    };
    let frames: Vec<_> = parts.iter().map(frames).collect();
    let held = lines.into_iter().map(|(line, of)| {
        let physical = match (line.model, line.track) {
            (Some(m), Track::Bone(b)) => sight.is_physical(m, b as usize),
            _ => false,
        };
        let holds = |key: &AnyKey, i: usize| {
            let (part, frame) = (&parts[i], i64::from(key.frame()));
            let in_time = match part.frames {
                Some(_) => frames[i].contains(&frame),
                None => part.from <= frame && part.to.is_none_or(|to| frame <= to),
            };
            let as_wanted = part.physics.is_none_or(|on| match key {
                AnyKey::Bone(k) => physical && (k.physics_disabled == 0) == on,
                _ => false,
            });
            in_time && as_wanted
        };
        let mut keys = sight.doc().keys_of(line);
        keys.retain(|(_, key)| of.iter().any(|&i| holds(key, i)));
        (line, keys)
    });
    Ok(held.collect())
}
