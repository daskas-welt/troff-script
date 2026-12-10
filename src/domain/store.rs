use crate::domain::model::Script;
use anyhow::{Context, Result};
use directories::ProjectDirs;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn default_script_path() -> PathBuf {
    PathBuf::from("untitled.script.json")
}

pub fn load_script(path: &Path) -> Result<Script> {
    let data = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut script: Script =
        serde_json::from_str(&data).with_context(|| format!("parse {}", path.display()))?;
    script.normalize_case();
    Ok(script)
}

pub fn save_script(path: &Path, script: &Script) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).ok();
        }
    }
    let data = serde_json::to_string_pretty(script)? + "\n";
    fs::write(path, data).with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

fn app_dir() -> Option<PathBuf> {
    ProjectDirs::from("dev", "troff-script", "troff-script").map(|d| d.data_dir().to_path_buf())
}

pub fn autosave_path_for(path: &Path) -> PathBuf {
    let base = app_dir().unwrap_or_else(|| PathBuf::from("."));
    let _ = fs::create_dir_all(&base);
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("untitled.script.json");
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let safe = name.replace(|c: char| !c.is_alphanumeric() && c != '.' && c != '-', "_");
    base.join(format!(".autosave.{safe}.{stamp}.json"))
}

pub fn autosave(path: &Path, script: &Script) -> Result<PathBuf> {
    let p = autosave_path_for(path);
    save_script(&p, script)?;
    Ok(p)
}

pub fn recent_files_path() -> Option<PathBuf> {
    app_dir().map(|d| d.join("recent.json"))
}

pub fn load_recent() -> Vec<PathBuf> {
    let Some(path) = recent_files_path() else {
        return vec![];
    };
    let Ok(data) = fs::read_to_string(path) else {
        return vec![];
    };
    serde_json::from_str::<Vec<String>>(&data)
        .unwrap_or_default()
        .into_iter()
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .take(10)
        .collect()
}

pub fn push_recent(path: &Path) {
    let Some(rec_path) = recent_files_path() else {
        return;
    };
    if let Some(parent) = rec_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut items = load_recent();
    let canon = path.to_path_buf();
    items.retain(|p| p != &canon);
    items.insert(0, canon);
    items.truncate(10);
    let data: Vec<String> = items.iter().map(|p| p.display().to_string()).collect();
    if let Ok(json) = serde_json::to_string_pretty(&data) {
        let _ = fs::write(rec_path, json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::{Element, ElementKind};

    #[test]
    fn load_script_uppercases_uppercase_kinds() {
        let dir = std::env::temp_dir().join("groffscript-store-tests");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("lowercase.script.json");
        let script = Script {
            elements: vec![Element {
                kind: ElementKind::Character,
                text: "helen (v.o.)".into(),
            }],
            ..Default::default()
        };
        fs::write(&path, serde_json::to_string(&script).unwrap()).unwrap();

        let loaded = load_script(&path).unwrap();

        assert_eq!(loaded.elements[0].text, "HELEN (V.O.)");
    }
}
