//! Persistent key/value storage: browser localStorage on the web (see
//! `web/storage.js`), a file next to the executable natively.

#[cfg(target_arch = "wasm32")]
mod imp {
    unsafe extern "C" {
        fn md_storage_set(kp: *const u8, kl: usize, vp: *const u8, vl: usize);
        fn md_storage_len(kp: *const u8, kl: usize) -> i32;
        fn md_storage_get(kp: *const u8, kl: usize, dst: *mut u8);
        fn md_browser_lang_ru() -> i32;
    }

    pub fn browser_prefers_russian() -> bool {
        unsafe { md_browser_lang_ru() != 0 }
    }

    pub fn set(key: &str, value: &str) {
        unsafe { md_storage_set(key.as_ptr(), key.len(), value.as_ptr(), value.len()) }
    }

    pub fn get(key: &str) -> Option<String> {
        let len = unsafe { md_storage_len(key.as_ptr(), key.len()) };
        if len < 0 {
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        unsafe { md_storage_get(key.as_ptr(), key.len(), buf.as_mut_ptr()) };
        String::from_utf8(buf).ok()
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use std::collections::BTreeMap;

    const FILE: &str = "millennium-digger-save.txt";

    fn load() -> BTreeMap<String, String> {
        std::fs::read_to_string(FILE)
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.split_once('\t').map(|(k, v)| (k.to_string(), v.replace("\\n", "\n"))))
            .collect()
    }

    pub fn set(key: &str, value: &str) {
        let mut all = load();
        all.insert(key.to_string(), value.to_string());
        let text: String = all.iter().map(|(k, v)| format!("{k}\t{}\n", v.replace('\n', "\\n"))).collect();
        let _ = std::fs::write(FILE, text);
    }

    pub fn get(key: &str) -> Option<String> {
        load().remove(key)
    }

    pub fn browser_prefers_russian() -> bool {
        std::env::var("LANG").is_ok_and(|l| l.starts_with("ru"))
    }
}

pub use imp::{browser_prefers_russian, get, set};
