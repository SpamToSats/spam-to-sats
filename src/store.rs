//! Where the campaign and the preferences are kept.
//!
//! On a phone or a desktop they are files in the game's own directory. In a
//! browser there is no file system: the page hands in what it has stored
//! before the game starts, and is told every time something is written.

use std::path::Path;

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use std::fs;
    use std::io::Write;
    use std::path::Path;

    pub fn init(dir: &Path) -> Result<(), String> {
        fs::create_dir_all(dir).map_err(|e| e.to_string())
    }
    pub fn read(dir: &Path, name: &str) -> Option<Vec<u8>> {
        fs::read(dir.join(name)).ok()
    }
    /// Written to one side and renamed, so a crash never leaves half a file.
    pub fn write(dir: &Path, name: &str, data: &[u8]) -> bool {
        let p = dir.join(name);
        let tmp = p.with_extension("part");
        let done = (|| -> std::io::Result<()> {
            let mut f = fs::File::create(&tmp)?;
            f.write_all(data)?;
            f.sync_all()?;
            fs::rename(&tmp, &p)
        })();
        done.is_ok()
    }
    pub fn set_aside(dir: &Path, name: &str, to: &str) -> bool {
        let p = dir.join(name);
        !p.exists() || fs::rename(&p, dir.join(to)).is_ok()
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use std::collections::HashMap;
    use std::path::Path;
    use std::sync::Mutex;

    static FILES: Mutex<Option<HashMap<String, Vec<u8>>>> = Mutex::new(None);

    #[link(wasm_import_module = "env")]
    extern "C" {
        /// The page keeps `name` → `data` (localStorage, when it has one).
        /// Returns 1 only after the browser has persisted the change.
        fn ha_store(name: *const u8, name_len: usize, data: *const u8, data_len: usize) -> i32;
    }
    fn with<R>(f: impl FnOnce(&mut HashMap<String, Vec<u8>>) -> R) -> R {
        let mut l = FILES.lock().unwrap_or_else(|e| e.into_inner());
        f(l.get_or_insert_with(HashMap::new))
    }
    /// What the page had stored, handed in before the game boots.
    pub fn preload(name: &str, data: Vec<u8>) {
        with(|m| m.insert(name.to_string(), data));
    }
    pub fn init(_: &Path) -> Result<(), String> {
        Ok(())
    }
    pub fn read(_: &Path, name: &str) -> Option<Vec<u8>> {
        with(|m| m.get(name).cloned())
    }
    pub fn write(_: &Path, name: &str, data: &[u8]) -> bool {
        if unsafe { ha_store(name.as_ptr(), name.len(), data.as_ptr(), data.len()) } != 1 {
            return false;
        }
        with(|m| m.insert(name.to_string(), data.to_vec()));
        true
    }
    pub fn set_aside(dir: &Path, name: &str, to: &str) -> bool {
        if let Some(v) = read(dir, name) {
            if !write(dir, to, &v) || unsafe { ha_store(name.as_ptr(), name.len(), std::ptr::null(), 0) } != 1 {
                return false;
            }
            with(|m| m.remove(name));
        }
        true
    }
}

#[cfg(target_arch = "wasm32")]
pub use imp::preload;

pub fn init(dir: &Path) -> Result<(), String> {
    imp::init(dir)
}
pub fn read(dir: &Path, name: &str) -> Option<Vec<u8>> {
    imp::read(dir, name)
}
pub fn write(dir: &Path, name: &str, data: &[u8]) -> bool {
    imp::write(dir, name, data)
}
/// Keep a file the game cannot read under another name instead of losing it.
pub fn set_aside(dir: &Path, name: &str, to: &str) -> bool {
    imp::set_aside(dir, name, to)
}
