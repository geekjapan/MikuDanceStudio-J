//! What the copies of a document share, so that keeping one to come back to costs little: the
//! model files and the undo rings here, and the key pools ([`mds_formats::key_pool`]).

use crate::ModelFile;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

/// Shared by its clones until one of them is written.
#[derive(Clone, Debug, Default)]
pub struct Shared<T>(Arc<T>);

impl<T> Deref for Shared<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: Clone> DerefMut for Shared<T> {
    fn deref_mut(&mut self) -> &mut T {
        Arc::make_mut(&mut self.0)
    }
}

impl ModelFile {
    /// Both are the same loaded file, which no edit of either has touched since they were one.
    /// `false` does not mean that the content differs.
    pub fn shares(&self, other: &ModelFile) -> bool {
        match (self, other) {
            (ModelFile::Pmx(a), ModelFile::Pmx(b)) => Arc::ptr_eq(a, b),
            (ModelFile::Pmd(a), ModelFile::Pmd(b)) => Arc::ptr_eq(a, b),
            (ModelFile::Missing, ModelFile::Missing) => true,
            _ => false,
        }
    }
}
