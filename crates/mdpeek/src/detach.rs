//! No terminal data or commands cross processes. A second launch only asks
//! the existing window to reappear. OS locks are released even after a crash.
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};
pub struct Detached {
    _lock: File,
    wake: PathBuf,
}
fn lock(dir: &Path) -> io::Result<File> {
    fs::create_dir_all(dir)?;
    File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join("detached.lock"))
}
impl Detached {
    pub fn start(dir: &Path) -> io::Result<Self> {
        let owner = lock(dir)?;
        owner.try_lock()?;
        let wake = dir.join("show-window");
        let _ = fs::remove_file(&wake);
        Ok(Self { _lock: owner, wake })
    }
    pub fn requested(&self) -> bool {
        fs::remove_file(&self.wake).is_ok()
    }
}
pub fn resume(dir: &Path) -> bool {
    let Ok(owner) = lock(dir) else { return false };
    if !matches!(owner.try_lock(), Err(fs::TryLockError::WouldBlock)) {
        return false;
    }
    let path = dir.join("show-window");
    File::create_new(&path).is_ok() || path.is_file()
}

#[test]
fn relaunch_wakes_only_a_detached_owner() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    assert!(!resume(dir));
    let detached = Detached::start(dir).unwrap();
    assert!(Detached::start(dir).is_err());
    assert!(resume(dir));
    assert!(detached.requested());
    assert!(!detached.requested());
    drop(detached);
    assert!(!resume(dir));
}
