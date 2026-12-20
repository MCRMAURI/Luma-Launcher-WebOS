use crate::model::App;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::OnceLock;

static PATH: OnceLock<PathBuf> = OnceLock::new();

pub fn set_path(path: PathBuf) {
    let _ = PATH.set(path);
}

pub fn write(raw: &Value) {
    let Some(path) = PATH.get() else { return };
    let Ok(bytes) = serde_json::to_vec(raw) else {
        return;
    };
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, bytes).is_ok() && std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

pub fn read() -> Option<Vec<App>> {
    let bytes = std::fs::read(PATH.get()?).ok()?;
    let raw: Value = serde_json::from_slice(&bytes).ok()?;
    crate::platform::normalize_apps(&raw)
        .ok()
        .filter(|apps| !apps.is_empty())
}
