//! `file::Outputs`: what an agent's save, picture or recording may do to the files already in the
//! folder. CI runs this on every host, because links and renames differ between them.

use mds_app::file::{OutputError, Outputs, Pending, Written};
use mds_app::record::output_paths;
use mds_app::ui::dialog::{AviFormat, AviSettings};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// A fresh temporary folder for one test, removed at its end.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir =
            std::env::temp_dir().join(format!("mds-app-output-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// Every file of the folder with its contents, by name.
    fn files(&self) -> Vec<(String, String)> {
        let mut files: Vec<_> = fs::read_dir(&self.0)
            .unwrap()
            .map(|f| {
                let f = f.unwrap();
                let name = f.file_name().into_string().unwrap();
                (name, fs::read_to_string(f.path()).unwrap_or_default())
            })
            .collect();
        files.sort();
        files
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn files(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|&(name, text)| (name.into(), text.into()))
        .collect()
}

fn fill(pending: &mut Pending, i: usize, text: &str) {
    pending
        .write(i, |w| {
            w.write_all(text.as_bytes()).map_err(|e| e.to_string())
        })
        .unwrap();
}

/// One file written and published, as a save does it.
fn save(
    outputs: &mut Outputs,
    out: &Path,
    text: &str,
    overwrite: bool,
) -> Result<Written, OutputError> {
    let mut pending = outputs.prepare(vec![out.to_path_buf()], overwrite)?;
    fill(&mut pending, 0, text);
    Ok(outputs.commit_output(pending)?.remove(0))
}

fn exists(paths: &[&PathBuf], needs_grant: bool) -> OutputError {
    OutputError::Exists {
        paths: paths.iter().map(|&p| p.clone()).collect(),
        needs_grant,
    }
}

#[test]
fn a_file_of_someone_else_stays() {
    let dir = Scratch::new("collision");
    let out = dir.path("scene.pmm");
    fs::write(&out, "human").unwrap();
    let mut outputs = Outputs::new(false);
    for overwrite in [false, true] {
        let error = save(&mut outputs, &out, "agent", overwrite).unwrap_err();
        assert_eq!(error, exists(&[&out], true));
    }
    // With the grant, the caller still has to ask.
    let error = save(&mut Outputs::new(true), &out, "agent", false).unwrap_err();
    assert_eq!(error, exists(&[&out], false));
    assert_eq!(dir.files(), files(&[("scene.pmm", "human")]));
}

#[test]
fn a_name_taken_while_writing_stays_with_its_owner() {
    let dir = Scratch::new("race");
    let out = dir.path("scene.pmm");
    let mut outputs = Outputs::new(false);
    let mut pending = outputs.prepare(vec![out.clone()], true).unwrap();
    fill(&mut pending, 0, "agent");
    assert!(!out.exists(), "nothing appears before the commit");
    fs::write(&out, "human").unwrap();
    let error = outputs.commit_output(pending).unwrap_err();
    assert_eq!(error, exists(&[&out], true));
    assert_eq!(dir.files(), files(&[("scene.pmm", "human")]));
}

#[test]
fn the_session_replaces_only_what_it_wrote() {
    let dir = Scratch::new("own");
    let out = dir.path("scene.pmm");
    let mut outputs = Outputs::new(false);
    let written = save(&mut outputs, &out, "one", false).unwrap();
    assert_eq!((&written.path, &written.backup), (&out, &None));
    let error = save(&mut outputs, &out, "two", false).unwrap_err();
    assert_eq!(error, exists(&[&out], false));
    for text in ["two", "three"] {
        assert_eq!(save(&mut outputs, &out, text, true).unwrap().backup, None);
        assert_eq!(dir.files(), files(&[("scene.pmm", text)]));
    }
    // Another session did not write it.
    let error = save(&mut Outputs::new(false), &out, "other", true).unwrap_err();
    assert_eq!(error, exists(&[&out], true));
    // Same length, so only the time tells.
    std::thread::sleep(Duration::from_millis(50));
    fs::write(&out, "human").unwrap();
    let error = save(&mut outputs, &out, "agent", true).unwrap_err();
    assert_eq!(error, exists(&[&out], true));
    assert_eq!(dir.files(), files(&[("scene.pmm", "human")]));
}

#[test]
fn a_file_put_in_place_of_the_sessions_is_not_its_own() {
    let dir = Scratch::new("impostor");
    let [out, other] = ["scene.pmm", "other.pmm"].map(|n| dir.path(n));
    let mut outputs = Outputs::new(false);
    save(&mut outputs, &out, "agent", false).unwrap();
    let own = fs::metadata(&out).unwrap();
    std::thread::sleep(Duration::from_millis(50));
    fs::write(&other, "human").unwrap();
    let file = fs::File::options().write(true).open(&other).unwrap();
    file.set_modified(own.modified().unwrap()).unwrap();
    drop(file);
    fs::rename(&other, &out).unwrap();
    let now = fs::metadata(&out).unwrap();
    assert_eq!(now.modified().unwrap(), own.modified().unwrap());
    // Only the creation time tells, and not every filesystem has one.
    if now.created().ok() == own.created().ok() {
        return;
    }
    let error = save(&mut outputs, &out, "again", true).unwrap_err();
    assert_eq!(error, exists(&[&out], true));
    assert_eq!(dir.files(), files(&[("scene.pmm", "human")]));
}

#[cfg(unix)]
#[test]
fn a_private_file_and_its_backup_stay_private() {
    use std::os::unix::fs::PermissionsExt;
    let dir = Scratch::new("private");
    let out = dir.path("scene.pmm");
    fs::write(&out, "human").unwrap();
    fs::set_permissions(&out, fs::Permissions::from_mode(0o600)).unwrap();
    let written = save(&mut Outputs::new(true), &out, "agent", true).unwrap();
    for path in [out, written.backup.unwrap()] {
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "{}", path.display());
    }
}

#[test]
fn the_name_is_never_missing_during_a_replacement() {
    let dir = Scratch::new("never-missing");
    let out = dir.path("scene.pmm");
    fs::write(&out, "human").unwrap();
    let done = AtomicBool::new(false);
    std::thread::scope(|s| {
        let watch = s.spawn(|| {
            let mut missing = 0;
            while !done.load(Ordering::Relaxed) {
                let found = fs::symlink_metadata(&out);
                missing += u32::from(found.is_err_and(|e| e.kind() == ErrorKind::NotFound));
            }
            missing
        });
        // Not unwrapped here: the watcher has to end first.
        let results: Vec<_> = (0..100)
            .map(|_| save(&mut Outputs::new(true), &out, "agent", true))
            .collect();
        done.store(true, Ordering::Relaxed);
        assert_eq!(watch.join().unwrap(), 0);
        assert!(results.iter().all(|r| r.is_ok()));
    });
}

#[test]
fn a_granted_replacement_keeps_every_original() {
    let dir = Scratch::new("backup");
    let out = dir.path("scene.pmm");
    let mut backups = Vec::new();
    // Three sessions within a second or so: the backups' names must not collide.
    for (old, new) in [("human 1", "a"), ("human 2", "b"), ("human 3", "c")] {
        fs::write(&out, old).unwrap();
        let written = save(&mut Outputs::new(true), &out, new, true).unwrap();
        let backup = written.backup.unwrap();
        assert_eq!(fs::read_to_string(&out).unwrap(), new);
        assert_eq!(fs::read_to_string(&backup).unwrap(), old);
        let name = backup.file_name().unwrap().to_str().unwrap();
        assert!(name.starts_with("scene.pmm.bak-20"), "{name}");
        backups.push((backup, old));
    }
    assert_eq!(dir.files().len(), 4);
    for (backup, old) in backups {
        assert_eq!(fs::read_to_string(backup).unwrap(), old);
    }
}

#[test]
fn one_collision_stops_the_scene_and_its_emm() {
    let dir = Scratch::new("emm");
    let [pmm, emm] = ["scene.pmm", "scene.emm"].map(|n| dir.path(n));
    fs::write(&emm, "human").unwrap();
    let outputs = Outputs::new(false);
    let error = outputs.prepare(vec![pmm, emm.clone()], false).err();
    assert_eq!(error, Some(exists(&[&emm], true)));
    assert_eq!(dir.files(), files(&[("scene.emm", "human")]));
}

#[test]
fn every_number_of_a_sequence_is_checked_first() {
    let dir = Scratch::new("sequence");
    let settings = AviSettings {
        start_frame: 10,
        end_frame: 14,
        fps: 60.0,
        width: 4,
        height: 4,
        include_wave: false,
        format: AviFormat::PngSequence,
    };
    let outs = output_paths(&settings, &dir.path("dance.png"));
    assert_eq!(outs.len(), 10);
    fs::write(&outs[3], "human 3").unwrap();
    fs::write(&outs[9], "human 9").unwrap();
    let error = Outputs::new(false).prepare(outs.clone(), true).err();
    assert_eq!(error, Some(exists(&[&outs[3], &outs[9]], true)));
    let left = [
        ("dance_00003.png", "human 3"),
        ("dance_00009.png", "human 9"),
    ];
    assert_eq!(dir.files(), files(&left));
    // Neighbours of another length do not count.
    let shorter = AviSettings {
        end_frame: 11,
        ..settings
    };
    fs::remove_file(&outs[3]).unwrap();
    let outs = output_paths(&shorter, &dir.path("dance.png"));
    assert!(Outputs::new(false).prepare(outs, false).is_ok());
}

/// Someone takes the last number while the first ones appear.
#[test]
fn a_number_taken_while_publishing_stays_with_its_owner() {
    let dir = Scratch::new("sequence-race");
    let outs: Vec<_> = (0..200).map(|n| dir.path(&format!("{n:03}.png"))).collect();
    let (first, last) = (&outs[0], &outs[199]);
    // The whole sequence may win; then nobody was in the way.
    for _ in 0..100 {
        let mut outputs = Outputs::new(false);
        let mut pending = outputs.prepare(outs.clone(), true).unwrap();
        for i in 0..outs.len() {
            fill(&mut pending, i, "agent");
        }
        let (result, taken) = std::thread::scope(|s| {
            let human = s.spawn(|| {
                while !first.exists() {
                    std::hint::spin_loop();
                }
                let mut file = fs::File::create_new(last)?;
                file.write_all(b"human")
            });
            let result = outputs.commit_output(pending);
            (result, human.join().unwrap().is_ok())
        });
        if taken {
            assert_eq!(result.unwrap_err(), exists(&[last], true));
            assert_eq!(dir.files(), files(&[("199.png", "human")]));
            return;
        }
        for out in &outs {
            fs::remove_file(out).unwrap();
        }
    }
    panic!("the name was never taken in time");
}

/// Someone changes the first number, new or replaced, before the last one fails.
#[test]
fn a_number_changed_while_publishing_is_not_put_back() {
    let dir = Scratch::new("sequence-changed");
    let outs: Vec<_> = (0..200).map(|n| dir.path(&format!("{n:03}.png"))).collect();
    let (first, second, last) = (&outs[0], &outs[1], &outs[199]);
    for replaced in [false, true] {
        // The whole sequence may win; then it is tried again.
        let error = (0..100).find_map(|_| {
            for (name, _) in dir.files() {
                let path = dir.path(&name);
                fs::remove_file(&path)
                    .or_else(|_| fs::remove_dir(&path))
                    .unwrap();
            }
            if replaced {
                fs::write(first, "the original").unwrap();
            }
            let mut outputs = Outputs::new(true);
            let mut pending = outputs.prepare(outs.clone(), true).unwrap();
            for i in 0..outs.len() {
                fill(&mut pending, i, "agent");
            }
            std::thread::scope(|s| {
                s.spawn(|| {
                    while !second.exists() {
                        std::hint::spin_loop();
                    }
                    fs::write(first, "a human's").unwrap();
                    // A folder, which not even the grant replaces.
                    let _ = fs::create_dir(last);
                });
                outputs.commit_output(pending).err()
            })
        });
        let error = error.expect("the name was never taken in time").to_string();
        let put_back = format!("{}: could not be put back", first.display());
        assert!(error.contains(&put_back), "{error}");
        let mut left = dir.files();
        assert_eq!(left.remove(0), ("000.png".into(), "a human's".into()));
        if replaced {
            let (backup, text) = left.remove(0);
            assert_eq!(text, "the original");
            assert!(error.ends_with(&dir.path(&backup).display().to_string()));
        }
        assert_eq!(left, files(&[("199.png", "")]));
    }
}

/// The second file cannot be published: the first goes back to what it was.
#[test]
fn a_failure_half_way_puts_the_first_file_back() {
    let dir = Scratch::new("undo");
    let [pmm, emm] = ["scene.pmm", "scene.emm"].map(|n| dir.path(n));
    let mut own = Outputs::new(false);
    save(&mut own, &pmm, "own", false).unwrap();
    for overwritten in [true, false] {
        if !overwritten {
            fs::remove_file(&pmm).unwrap();
        }
        let before = dir.files();
        let outs = vec![pmm.clone(), emm.clone()];
        let mut pending = own.prepare(outs, true).unwrap();
        fill(&mut pending, 0, "new pmm");
        fill(&mut pending, 1, "new emm");
        let temporary = dir.files().into_iter().find(|(_, text)| text == "new emm");
        fs::remove_file(dir.path(&temporary.unwrap().0)).unwrap();
        let error = own.commit_output(pending).unwrap_err();
        assert!(matches!(error, OutputError::File(_)), "{error}");
        assert_eq!(dir.files(), before);
        if overwritten {
            // It is still the session's own file.
            save(&mut own, &pmm, "own again", true).unwrap();
        }
    }
}

#[test]
fn a_failed_or_dropped_write_leaves_nothing() {
    let dir = Scratch::new("drop");
    let out = dir.path("scene.pmm");
    fs::write(&out, "human").unwrap();
    let outputs = Outputs::new(true);
    let mut pending = outputs.prepare(vec![out], true).unwrap();
    fill(&mut pending, 0, "agent");
    let error = pending.write(0, |_| Err("disk full".into())).unwrap_err();
    assert!(error.to_string().ends_with("disk full"), "{error}");
    drop(pending);
    assert_eq!(dir.files(), files(&[("scene.pmm", "human")]));
}

#[test]
fn another_name_of_the_file_keeps_the_original() {
    let dir = Scratch::new("hard-link");
    let [out, alias] = ["scene.pmm", "alias.pmm"].map(|n| dir.path(n));
    fs::write(&alias, "human").unwrap();
    fs::hard_link(&alias, &out).unwrap();
    save(&mut Outputs::new(true), &out, "agent", true).unwrap();
    assert_eq!(fs::read_to_string(&alias).unwrap(), "human");
    assert_eq!(fs::read_to_string(&out).unwrap(), "agent");
}

fn symlink(to: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(to, link).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_file(to, link).unwrap();
}

#[test]
fn links_and_folders_are_refused_even_with_the_grant() {
    let dir = Scratch::new("symlink");
    let other = Scratch::new("symlink-target");
    let target = other.path("target.pmm");
    fs::write(&target, "human").unwrap();
    let [link, dangling, folder] = ["link.pmm", "dangling.pmm", "folder.pmm"].map(|n| dir.path(n));
    symlink(&target, &link);
    symlink(&other.path("missing.pmm"), &dangling);
    fs::create_dir(&folder).unwrap();
    for out in [&link, &dangling, &folder] {
        for overwrite in [false, true] {
            let error = save(&mut Outputs::new(true), out, "agent", overwrite).unwrap_err();
            assert!(matches!(error, OutputError::File(_)), "{error}");
            let link = error.to_string().contains("is a link");
            assert_eq!(link, out != &folder, "{error}");
        }
    }
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert!(fs::symlink_metadata(&dangling).unwrap().is_symlink());
    assert_eq!(other.files(), files(&[("target.pmm", "human")]));
    assert_eq!(dir.files().len(), 3);
}

#[test]
fn a_write_protected_file_is_not_replaced() {
    let dir = Scratch::new("read-only");
    let out = dir.path("scene.pmm");
    fs::write(&out, "human").unwrap();
    let writable = fs::metadata(&out).unwrap().permissions();
    let mut protected = writable.clone();
    protected.set_readonly(true);
    fs::set_permissions(&out, protected).unwrap();
    let error = save(&mut Outputs::new(true), &out, "agent", true).unwrap_err();
    assert!(matches!(error, OutputError::File(_)), "{error}");
    assert_eq!(dir.files(), files(&[("scene.pmm", "human")]));
    fs::set_permissions(&out, writable).unwrap();
}

const SIZE: usize = 10 << 20;
const KILLED: &str = "MDS_TEST_KILLED_SAVE";

fn sha(path: &Path) -> String {
    format!("{:x?}", Sha256::digest(fs::read(path).unwrap()))
}

/// The process the next two tests kill; as a test of its own it does nothing.
#[test]
fn killed_save() {
    let Some(out) = std::env::var_os(KILLED).map(PathBuf::from) else {
        return;
    };
    // Never outlive a test that failed or was killed itself.
    std::thread::spawn(|| {
        let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
        std::process::exit(1);
    });
    let forever = out.file_name().unwrap() == "often.pmm";
    let mut outputs = Outputs::new(true);
    for n in 0u8.. {
        let mut pending = outputs.prepare(vec![out.clone()], true).unwrap();
        let bytes = vec![n % 2; SIZE];
        pending
            .write(0, |w| {
                w.write_all(&bytes[..SIZE / 2]).unwrap();
                w.flush().unwrap();
                eprintln!("half");
                if !forever {
                    std::thread::sleep(Duration::from_secs(600));
                }
                w.write_all(&bytes[SIZE / 2..]).map_err(|e| e.to_string())
            })
            .unwrap();
        outputs.commit_output(pending).unwrap();
    }
}

fn start_save(out: &Path) -> Child {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "killed_save", "--nocapture"])
        .env(KILLED, out)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
    assert!(lines.any(|l| l.unwrap() == "half"));
    // Keep reading, so that the child never waits for the pipe.
    std::thread::spawn(move || lines.for_each(drop));
    child
}

#[test]
fn a_save_killed_half_way_leaves_the_original() {
    let dir = Scratch::new("kill");
    let out = dir.path("scene.pmm");
    fs::write(&out, vec![7; SIZE]).unwrap();
    let before = sha(&out);
    let mut child = start_save(&out);
    let half = fs::read_dir(&dir.0)
        .unwrap()
        .map(|f| f.unwrap().path())
        .find(|p| *p != out)
        .expect("the temporary");
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(fs::metadata(half).unwrap().len(), SIZE as u64 / 2);
    assert_eq!(sha(&out), before);
}

/// Killed at any moment of a run of saves, the name holds one whole file.
#[test]
fn a_save_killed_anywhere_leaves_a_whole_file() {
    let dir = Scratch::new("kill-often");
    let out = dir.path("often.pmm");
    for n in 0..12 {
        fs::write(&out, vec![7; SIZE]).unwrap();
        let mut child = start_save(&out);
        std::thread::sleep(Duration::from_millis(n * 7));
        child.kill().unwrap();
        child.wait().unwrap();
        let bytes = fs::read(&out).unwrap();
        assert_eq!(bytes.len(), SIZE);
        assert!(bytes.iter().all(|&b| b == bytes[0]));
        for f in fs::read_dir(&dir.0).unwrap() {
            fs::remove_file(f.unwrap().path()).unwrap();
        }
    }
}
