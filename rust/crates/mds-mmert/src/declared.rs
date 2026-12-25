//! The offscreen targets that the assigned effects declare, by their text alone: without a device,
//! a compiler and a frame.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use mds_formats::path::Access;
use mds_mme::sas::{Sas, BACKBUFFER, SEM_OFFSCREEN};

use crate::emm::Assignment;
use crate::host::OffscreenTarget;
use crate::scene::{turn_binding, Offscreen, TurnDraw, TurnObject, NO_OVERRIDES};
use crate::Effect;

/// An object of the scene.
pub struct Object<'a> {
    /// The file name with its extension.
    pub name: &'a str,
    pub materials: i32,
    pub main: &'a Assignment,
}

pub struct Declared {
    /// As [`crate::host::Host::offscreen_targets`] tells them after a frame.
    pub targets: Vec<OffscreenTarget>,
    /// The effects that could not be read.
    pub unread: Vec<PathBuf>,
}

/// An effect as the host loads it.
struct Assigned {
    file: PathBuf,
    owner: usize,
    access: Access,
}

/// The files that were read. The access can refuse one that another could read.
struct Files {
    /// What they say goes to the caller, so a restricted one may read them itself.
    caller: Access,
    known: Vec<(PathBuf, Access, Option<Rc<Sas>>)>,
}

impl Files {
    fn read(&mut self, file: &Path, access: &Access) -> Option<Rc<Sas>> {
        let access = match self.caller == Access::default() {
            true => access,
            false => &self.caller,
        };
        let mut known = self.known.iter();
        if let Some((_, _, sas)) = known.find(|(f, a, _)| f == file && a == access) {
            return sas.clone();
        }
        let root = file.ancestors().last().unwrap_or(Path::new("/"));
        let [width, height] = <[i32; 2]>::from(BACKBUFFER).map(|side| side as u32);
        let size = (width, height);
        let source = access.enter(|| Effect::source(file, root, size, &mut |_| {}));
        let sas = source.ok().map(|(_, sas)| Rc::new(sas));
        let read = (file.into(), access.clone(), sas.clone());
        self.known.push(read);
        sas
    }
}

/// The targets of the effects of `objects`, and of those that draw into these targets.
pub fn declared(
    objects: &[Object],
    offscreen: &Offscreen,
    resolve: &dyn Fn(&str) -> PathBuf,
) -> Declared {
    let mut files = Files {
        caller: Access::current(),
        known: Vec::new(),
    };
    let mut effects: Vec<Assigned> = Vec::new();
    let mut carriers = vec![false; objects.len()];
    for (owner, object) in objects.iter().enumerate() {
        let main = object.main;
        let whole = std::iter::once((-1, &main.effect));
        let all = whole.chain(main.subsets.iter().map(|(&s, p)| (s, p)));
        for (subset, path) in all.filter(|(_, p)| !p.is_empty()) {
            let access = main.access.get(subset);
            let file = access.enter(|| resolve(path));
            if subset < 0 {
                let sas = files.read(&file, &access);
                carriers[owner] = sas.is_some_and(|sas| sas.post_effect);
            }
            add(&mut effects, file, owner, access);
        }
    }
    let mut targets = Vec::new();
    let mut next = 0;
    while next < effects.len() {
        let Assigned {
            file,
            owner,
            access,
        } = &effects[next];
        let (file, owner, access) = (file.clone(), *owner, access.clone());
        next += 1;
        let Some(sas) = files.read(&file, &access) else {
            continue;
        };
        targets.extend(targets_of(&sas, &file, owner, &access, &carriers));
        for r in sas.resources.iter().filter(|r| r.semantic == SEM_OFFSCREEN) {
            let overrides = offscreen.get(&(file.clone(), r.name.clone()));
            for (o, object) in objects.iter().enumerate() {
                let turn = TurnObject {
                    name: object.name,
                    owner: owner == o,
                    render_class: i32::from(carriers[o]),
                    main: object.main,
                    overrides: overrides.and_then(|m| m.get(&o)).unwrap_or(&NO_OVERRIDES),
                    resolve,
                };
                // An accessory has no material that an effect is assigned to.
                for s in 0..object.materials.max(1) {
                    if let (TurnDraw::Effect(with), _, from) = turn_binding(r, &turn, Some(s)) {
                        add(
                            &mut effects,
                            with,
                            o,
                            from.unwrap_or_else(|| access.clone()),
                        );
                    }
                }
            }
        }
    }
    let unread = files.known.into_iter().filter(|(_, _, sas)| sas.is_none());
    Declared {
        targets,
        unread: unread.map(|(file, _, _)| file).collect(),
    }
}

/// An effect that draws into its own target would come again and again.
fn add(effects: &mut Vec<Assigned>, file: PathBuf, owner: usize, access: Access) {
    let known = |e: &Assigned| e.file == file && e.owner == owner && e.access == access;
    if !effects.iter().any(known) {
        effects.push(Assigned {
            file,
            owner,
            access,
        });
    }
}

pub(crate) fn targets_of<'a>(
    sas: &'a Sas,
    file: &'a Path,
    owner: usize,
    access: &'a Access,
    carriers: &'a [bool],
) -> impl Iterator<Item = OffscreenTarget> + 'a {
    let resources = sas.resources.iter();
    let offscreen = resources.filter(|r| r.semantic == SEM_OFFSCREEN);
    offscreen.map(move |r| {
        let description = sas
            .fx
            .params
            .get(r.param)
            .and_then(|p| p.annotation("Description"))
            .and_then(|a| a.get_string())
            .unwrap_or("");
        let rows = r.default_effect.iter().zip(&r.default_effect_files);
        // The effect has the files below the root of the corpus.
        let rows = rows.map(|((pattern, value), file)| {
            let file = file.as_ref().map(|f| f.to_string_lossy().into_owned());
            (pattern.clone(), file.unwrap_or_else(|| value.clone()))
        });
        OffscreenTarget {
            file: file.to_path_buf(),
            name: r.name.clone(),
            description: description.to_string(),
            owner,
            rows: rows.collect(),
            access: access.clone(),
            carriers: carriers.to_vec(),
        }
    })
}
