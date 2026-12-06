use crate::model::SaveData;

const SAVE_KEY: &str = "waking-the-kingdom.save.v1";

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function loadGameSave(key) {
  try { return window.localStorage.getItem(key); } catch (_) { return null; }
}
export function writeGameSave(key, value) {
  try { window.localStorage.setItem(key, value); return true; } catch (_) { return false; }
}
"#)]
extern "C" {
    #[wasm_bindgen(js_name = loadGameSave)]
    fn load_game_save(key: &str) -> Option<String>;
    #[wasm_bindgen(js_name = writeGameSave)]
    fn write_game_save(key: &str, value: &str) -> bool;
}

#[cfg(not(target_arch = "wasm32"))]
fn native_save_path() -> std::path::PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| ".".into())
        });
    base.join("WakingTheKingdom").join("save.json")
}

pub fn load() -> SaveData {
    let raw = load_raw();
    raw.and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save(data: &SaveData) {
    if let Ok(json) = serde_json::to_string_pretty(data) {
        save_raw(&json);
    }
}

#[cfg(target_arch = "wasm32")]
fn load_raw() -> Option<String> {
    load_game_save(SAVE_KEY)
}

#[cfg(target_arch = "wasm32")]
fn save_raw(text: &str) {
    let _ = write_game_save(SAVE_KEY, text);
}

#[cfg(not(target_arch = "wasm32"))]
fn load_raw() -> Option<String> {
    std::fs::read_to_string(native_save_path()).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn save_raw(text: &str) {
    let path = native_save_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, text);
}
