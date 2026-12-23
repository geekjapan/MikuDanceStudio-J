//! Which [`Access`] each asset of the document was loaded under, for the application's later reads
//! of the files it names: textures, meshes and media again after an edit or a reload.

use mds_formats::path::Access;
use std::collections::BTreeMap;

/// A file the document names. Models and accessories go by their slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Asset {
    Model(u8),
    Accessory(u8),
    Wave,
    Movie,
    Picture,
}

/// The assets of a project have the access it was opened under, those loaded into it their own.
#[derive(Clone, Debug, Default)]
pub struct AssetAccess {
    project: Access,
    loaded: BTreeMap<Asset, Access>,
    /// The textures that a model did not name when it was loaded, by its slot.
    textures: BTreeMap<(u8, String), Access>,
}

impl AssetAccess {
    pub(crate) fn opened() -> AssetAccess {
        AssetAccess {
            project: Access::current(),
            ..AssetAccess::default()
        }
    }

    /// `asset` was loaded just now, in place of what was there.
    pub(crate) fn loaded(&mut self, asset: Asset) {
        self.loaded.insert(asset, Access::current());
        self.textures
            .retain(|(slot, _), _| asset != Asset::Model(*slot));
    }

    /// The names in the model lead to files beside `path` now. The person who saves an agent's
    /// model elsewhere has not chosen those names.
    pub(crate) fn moved(&mut self, model: u8) {
        if Access::current() != Access::default() {
            self.loaded(Asset::Model(model));
        }
    }

    /// `texture` was named in the model just now.
    pub(crate) fn named(&mut self, model: u8, texture: String) {
        self.textures.insert((model, texture), Access::current());
    }

    /// `asset` comes from a copy of this document, `from`, with what it was loaded under there.
    pub(crate) fn take(&mut self, asset: Asset, from: &AssetAccess) {
        match from.loaded.get(&asset) {
            Some(access) => self.loaded.insert(asset, access.clone()),
            None => self.loaded.remove(&asset),
        };
        let own = |(slot, _): &(u8, String)| asset == Asset::Model(*slot);
        self.textures.retain(|name, _| !own(name));
        let textures = from.textures.iter().filter(|(name, _)| own(name));
        let textures = textures.map(|(name, access)| (name.clone(), access.clone()));
        self.textures.extend(textures);
    }

    pub fn of(&self, asset: Asset) -> &Access {
        self.loaded.get(&asset).unwrap_or(&self.project)
    }

    pub fn of_texture(&self, model: u8, name: &str) -> &Access {
        let own = self.textures.get(&(model, name.to_string()));
        own.unwrap_or_else(|| self.of(Asset::Model(model)))
    }

    /// Whether the files the model in `slot` names are read under the same access in both.
    pub fn same_model(&self, other: &AssetAccess, slot: u8) -> bool {
        fn named(a: &AssetAccess, slot: u8) -> impl Iterator<Item = (&(u8, String), &Access)> {
            a.textures
                .iter()
                .filter(move |((model, _), _)| *model == slot)
        }
        let model = Asset::Model(slot);
        self.of(model) == other.of(model) && named(self, slot).eq(named(other, slot))
    }
}
