use std::fs;
use std::path::PathBuf;

#[tauri::command]
pub fn read_script(path: String) -> Result<String, String> {
    fs::read_to_string(&path).map_err(|e| format!("Could not open {path}: {e}"))
}

/// Writes to a temp file first, then renames over the target, so a crash
/// mid-save can never leave you with a half-written screenplay.
#[tauri::command]
pub fn write_script(path: String, contents: String) -> Result<(), String> {
    let target = PathBuf::from(&path);
    let tmp = target.with_extension("fountain.tmp");

    fs::write(&tmp, contents).map_err(|e| format!("Could not save {path}: {e}"))?;
    fs::rename(&tmp, &target).map_err(|e| format!("Could not save {path}: {e}"))
}
