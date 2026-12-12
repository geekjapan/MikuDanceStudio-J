use mds_scene::trace::Error;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

pub fn write_file(
    path: &Path,
    write: impl FnOnce(&mut File) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut name = path.as_os_str().to_owned();
    name.push(".tmp");
    let temporary = PathBuf::from(name);
    let mut file = File::create_new(&temporary)?;
    let result = write(&mut file);
    drop(file);
    let result = result.and_then(|()| fs::rename(&temporary, path).map_err(Into::into));
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

pub fn same_file(a: &Path, b: &Path) -> bool {
    a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
}
