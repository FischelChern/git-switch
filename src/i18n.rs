use crate::profile::config_dir;
use std::{collections::HashMap, fs, sync::OnceLock};

pub const LANGUAGES: [(&str, &str, &str); 10] = [
    ("en", "English", include_str!("../locales/en.json")),
    ("zh-CN", "简体中文", include_str!("../locales/zh-CN.json")),
    ("zh-TW", "繁體中文", include_str!("../locales/zh-TW.json")),
    ("fr", "Français", include_str!("../locales/fr.json")),
    ("es", "Español", include_str!("../locales/es.json")),
    ("hi", "हिन्दी", include_str!("../locales/hi.json")),
    ("ar", "العربية", include_str!("../locales/ar.json")),
    ("bn", "বাংলা", include_str!("../locales/bn.json")),
    ("pt", "Português", include_str!("../locales/pt.json")),
    ("id", "Bahasa Indonesia", include_str!("../locales/id.json")),
];

type Messages = HashMap<String, String>;

pub fn current() -> usize {
    static CURRENT: OnceLock<usize> = OnceLock::new();
    *CURRENT.get_or_init(|| {
        let data: Option<serde_json::Value> = fs::read(config_dir().join("settings.json"))
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok());
        data.and_then(|d| LANGUAGES.iter().position(|l| d["language"] == l.0))
            .unwrap_or(1)
    })
}

pub fn messages(index: usize) -> &'static Messages {
    static TABLES: [OnceLock<Messages>; 10] = [const { OnceLock::new() }; 10];
    TABLES[index].get_or_init(|| serde_json::from_str(LANGUAGES[index].2).expect("locale JSON"))
}

pub fn t(key: &str) -> &'static str {
    &messages(current())[key]
}

// 只替换模板中的占位符，保留用户输入的花括号。
pub fn format_message(template: &str, args: &[String]) -> String {
    let mut text = String::new();
    let mut tail = template;
    while let Some((prefix, rest)) = tail.split_once('{') {
        text.push_str(prefix);
        if let Some((key, suffix)) = rest.split_once('}') {
            if let Some(arg) = key.parse::<usize>().ok().and_then(|i| args.get(i)) {
                text.push_str(arg);
                tail = suffix;
                continue;
            }
        }
        text.push('{');
        tail = rest;
    }
    text.push_str(tail);
    text
}

#[test]
fn translations_have_all_placeholders() {
    for index in 0..LANGUAGES.len() {
        let table = messages(index);
        assert_eq!(table.len(), messages(0).len());
        for (key, value) in messages(0) {
            assert!(!table[key].is_empty());
            for token in ["{0}", "{1}", "{2}", "{3}"] {
                assert_eq!(
                    value.matches(token).count(),
                    table[key].matches(token).count(),
                    "{key}"
                );
            }
        }
    }
}
