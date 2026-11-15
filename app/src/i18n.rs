//! English message keys with editable UTF-8 JSON catalogs beside the executable.
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::{OnceLock, RwLock},
};

#[derive(Clone, Deserialize)]
struct LanguageFile {
    name: String,
    strings: BTreeMap<String, String>,
}

pub(crate) struct Languages {
    directory: PathBuf,
    system: String,
    active: String,
    files: BTreeMap<String, LanguageFile>,
    english: BTreeMap<String, String>,
    warnings: Vec<String>,
}

impl Languages {
    fn load(directory: PathBuf, system: &str, requested: &str) -> Self {
        let base: LanguageFile = serde_json::from_str(include_str!("../languages/en.json"))
            .expect("Invalid built-in English catalog");
        let mut result = Self {
            directory,
            system: normalize(system).unwrap_or_else(|| "en".into()),
            active: "en".into(),
            files: BTreeMap::new(),
            english: base.strings.clone(),
            warnings: vec![],
        };
        result.files.insert("en".into(), base);
        if let Ok(entries) = std::fs::read_dir(&result.directory) {
            let mut paths: Vec<_> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
                })
                .collect();
            paths.sort();
            for path in paths {
                let Some(code) = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .and_then(normalize)
                else {
                    continue;
                };
                let parsed = std::fs::read_to_string(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|s| {
                        serde_json::from_str::<LanguageFile>(s.trim_start_matches('\u{feff}'))
                            .map_err(|e| e.to_string())
                    });
                match parsed {
                    Ok(mut file) if !file.name.trim().is_empty() => {
                        file.strings.retain(|key, value| {
                            let valid = !value.trim().is_empty()
                                && placeholders(key) == placeholders(value);
                            if !valid {
                                result.warnings.push(format!("{}: {}", path.display(), key));
                            }
                            valid
                        });
                        result.files.insert(code, file);
                    }
                    _ => result.warnings.push(path.display().to_string()),
                }
            }
        }
        result.english.extend(result.files["en"].strings.clone());
        result.select(requested);
        result
    }

    fn select(&mut self, requested: &str) {
        let locale = if requested == "system" {
            self.system.as_str()
        } else {
            requested
        };
        let mut code = normalize(locale).unwrap_or_else(|| "en".into());
        self.active = loop {
            if self.files.contains_key(&code) {
                break code;
            }
            if let Some((parent, _)) = code.rsplit_once('-') {
                code = parent.into();
            } else {
                break "en".into();
            }
        };
    }

    fn text(&self, key: &str) -> String {
        self.files
            .get(&self.active)
            .and_then(|f| f.strings.get(key))
            .or_else(|| self.english.get(key))
            .map(String::as_str)
            .unwrap_or(key)
            .to_owned()
    }
}

fn normalize(locale: &str) -> Option<String> {
    let code = locale
        .split(['.', '@'])
        .next()?
        .replace('_', "-")
        .to_ascii_lowercase();
    let parts: Vec<_> = code.split('-').collect();
    if !(2..=8).contains(&parts[0].len())
        || !parts[0].bytes().all(|b| b.is_ascii_alphabetic())
        || parts[1..]
            .iter()
            .any(|s| s.is_empty() || s.len() > 8 || !s.bytes().all(|b| b.is_ascii_alphanumeric()))
    {
        return None;
    }
    Some(code)
}

fn placeholders(text: &str) -> BTreeSet<&str> {
    text.split('{')
        .skip(1)
        .filter_map(|s| s.split_once('}').map(|(key, _)| key))
        .collect()
}

fn global() -> &'static RwLock<Languages> {
    static LANGUAGES: OnceLock<RwLock<Languages>> = OnceLock::new();
    LANGUAGES.get_or_init(|| RwLock::new(Languages::load(PathBuf::new(), "en", "en")))
}

pub(crate) fn initialize(directory: PathBuf, requested: &str) {
    *global().write().unwrap_or_else(|e| e.into_inner()) =
        Languages::load(directory, &system_locale(), requested);
}

pub(crate) fn select(requested: &str) {
    global()
        .write()
        .unwrap_or_else(|e| e.into_inner())
        .select(requested);
}

pub(crate) fn reload(requested: &str) {
    let directory = global()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .directory
        .clone();
    initialize(directory, requested);
}

pub(crate) fn tr(key: &str) -> String {
    global().read().unwrap_or_else(|e| e.into_inner()).text(key)
}

/// Substitute only the template, never scan values supplied by the caller again.
pub(crate) fn format_message(key: &str, args: &[String]) -> String {
    let template = tr(key);
    interpolate(&template, args)
}

fn interpolate(template: &str, args: &[String]) -> String {
    let mut result = String::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        result.push_str(&rest[..start]);
        if let Some(end) = rest[start..].find('}') {
            let end = start + end;
            if let Ok(index) = rest[start + 1..end].parse::<usize>() {
                if let Some(value) = args.get(index) {
                    result.push_str(value);
                    rest = &rest[end + 1..];
                    continue;
                }
            }
        }
        result.push('{');
        rest = &rest[start + 1..];
    }
    result.push_str(rest);
    result
}

macro_rules! trf {
    ($key:expr $(, $arg:expr)* $(,)?) => {
        $crate::i18n::format_message($key, &[$($arg.to_string()),*])
    };
}
pub(crate) use trf;

pub(crate) fn options() -> Vec<(String, String)> {
    global()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .files
        .iter()
        .map(|(code, file)| (code.clone(), file.name.clone()))
        .collect()
}

pub(crate) fn active_name() -> String {
    let manager = global().read().unwrap_or_else(|e| e.into_inner());
    manager.files[&manager.active].name.clone()
}

pub(crate) fn warnings() -> Vec<String> {
    global()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .warnings
        .clone()
}

pub(crate) fn directory() -> PathBuf {
    global()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .directory
        .clone()
}

pub(crate) fn directory_for_executable(executable: &Path) -> PathBuf {
    // Deterministic and portable: never depend on the working directory.
    executable
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("languages")
}

#[cfg(windows)]
pub(crate) fn system_locale() -> String {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserPreferredUILanguages(
            flags: u32,
            count: *mut u32,
            buffer: *mut u16,
            size: *mut u32,
        ) -> i32;
        fn GetUserDefaultLocaleName(buffer: *mut u16, size: i32) -> i32;
    }
    let (mut count, mut size) = (0, 0);
    // MUI_LANGUAGE_NAME returns the user's Windows display languages as BCP-47 names.
    unsafe {
        if GetUserPreferredUILanguages(8, &mut count, std::ptr::null_mut(), &mut size) != 0
            && size > 0
        {
            let mut buffer = vec![0u16; size as usize];
            if GetUserPreferredUILanguages(8, &mut count, buffer.as_mut_ptr(), &mut size) != 0 {
                let end = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
                if end > 0 {
                    return String::from_utf16_lossy(&buffer[..end]);
                }
            }
        }
        let mut buffer = [0u16; 85];
        let size = GetUserDefaultLocaleName(buffer.as_mut_ptr(), buffer.len() as i32);
        if size > 1 {
            return String::from_utf16_lossy(&buffer[..size as usize - 1]);
        }
    }
    "en".into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct CatalogDir(PathBuf);
    impl CatalogDir {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "calculator-i18n-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn write(&self, code: &str, content: &str) {
            std::fs::write(self.0.join(format!("{code}.json")), content).unwrap();
        }
        fn load(&self, system: &str, requested: &str) -> Languages {
            Languages::load(self.0.clone(), system, requested)
        }
    }
    impl Drop for CatalogDir {
        fn drop(&mut self) {
            // Only the files created in this unique test directory; no recursive deletion.
            for entry in std::fs::read_dir(&self.0).unwrap().flatten() {
                let path = entry.path();
                if path.parent() == Some(self.0.as_path()) && path.is_file() {
                    let _ = std::fs::remove_file(path);
                }
            }
            let _ = std::fs::remove_dir(&self.0);
        }
    }

    #[test]
    fn system_language_matches_parent_and_unknown_falls_back_to_english() {
        let dir = CatalogDir::new();
        dir.write(
            "it",
            r#"{"name":"Italiano","strings":{"Settings":"Impostazioni"}}"#,
        );
        assert_eq!(dir.load("it-IT", "system").text("Settings"), "Impostazioni");
        assert_eq!(dir.load("it_CH.UTF-8", "system").active, "it");
        assert_eq!(dir.load("fr-FR", "system").active, "en");
        assert_eq!(dir.load("it-IT", "en").active, "en");
        assert_eq!(dir.load("en-US", "it").active, "it");
    }

    #[test]
    fn regional_file_takes_priority_over_parent_language() {
        let dir = CatalogDir::new();
        dir.write(
            "it",
            r#"{"name":"Italiano","strings":{"Settings":"Impostazioni"}}"#,
        );
        dir.write(
            "it-CH",
            r#"{"name":"Italiano (Svizzera)","strings":{"Settings":"Preferenze"}}"#,
        );
        assert_eq!(dir.load("it-CH", "system").text("Settings"), "Preferenze");
    }

    #[test]
    fn missing_files_keep_embedded_english_available() {
        let dir = CatalogDir::new();
        let manager = dir.load("it-IT", "system");
        assert_eq!(manager.active, "en");
        assert_eq!(manager.text("Settings"), "Settings");
        assert_eq!(manager.text("Unregistered message"), "Unregistered message");
    }

    #[test]
    fn english_overrides_are_customizable_and_are_the_fallback() {
        let dir = CatalogDir::new();
        dir.write(
            "en",
            r#"{"name":"English","strings":{"Settings":"Preferences"}}"#,
        );
        dir.write(
            "it",
            r#"{"name":"Italiano","strings":{"Memory":"Memoria"}}"#,
        );
        assert_eq!(dir.load("en-US", "system").text("Settings"), "Preferences");
        let manager = dir.load("it-IT", "system");
        assert_eq!(manager.text("Settings"), "Preferences");
        assert_eq!(manager.text("Memory"), "Memoria");
        assert_eq!(manager.text("History"), "History");
    }

    #[test]
    fn invalid_files_and_invalid_placeholders_fall_back_without_panicking() {
        let dir = CatalogDir::new();
        dir.write("fr", "{ invalid JSON");
        dir.write("it", r#"{"name":"Italiano","strings":{"Settings":"","Memory {0}":"Memoria {1}","History":"Cronologia"}}"#);
        let manager = dir.load("it-IT", "system");
        assert_eq!(manager.text("Settings"), "Settings");
        assert_eq!(manager.text("Memory {0}"), "Memory {0}");
        assert_eq!(manager.text("History"), "Cronologia");
        assert_eq!(manager.warnings.len(), 3);
        assert_eq!(dir.load("fr-FR", "system").active, "en");
    }

    #[test]
    fn reload_observes_changes_and_utf8_bom_is_supported() {
        let dir = CatalogDir::new();
        dir.write(
            "en",
            "\u{feff}{\"name\":\"English\",\"strings\":{\"Settings\":\"Preferences\"}}",
        );
        assert_eq!(dir.load("en", "en").text("Settings"), "Preferences");
        dir.write(
            "en",
            r#"{"name":"English","strings":{"Settings":"Options"}}"#,
        );
        assert_eq!(dir.load("en", "en").text("Settings"), "Options");
    }

    #[test]
    fn placeholders_can_be_reordered_without_interpreting_argument_text() {
        assert_eq!(
            interpolate("{1} / {0}", &["{1}".into(), "second".into()]),
            "second / {1}"
        );
        assert_eq!(interpolate("Memory {0}", &["12".into()]), "Memory 12");
    }

    #[test]
    fn locale_names_are_normalized_and_paths_are_not_accepted() {
        assert_eq!(normalize("it_IT.UTF-8").as_deref(), Some("it-it"));
        for invalid in ["../it", "en/../../", "", "C", "en-"] {
            assert!(normalize(invalid).is_none());
        }
        assert_eq!(
            directory_for_executable(Path::new("portable/Calculator.exe")),
            PathBuf::from("portable/languages")
        );
    }

    #[test]
    fn catalogs_cover_ui_units_and_constants_with_matching_placeholders() {
        let english: LanguageFile =
            serde_json::from_str(include_str!("../languages/en.json")).unwrap();
        let italian: LanguageFile =
            serde_json::from_str(include_str!("../languages/it.json")).unwrap();
        assert_eq!(
            english.strings.keys().collect::<Vec<_>>(),
            italian.strings.keys().collect::<Vec<_>>()
        );
        for (key, value) in &italian.strings {
            assert_eq!(placeholders(key), placeholders(value), "{key}");
            assert!(!value.is_empty(), "{key}");
        }
        for source in [
            include_str!("../units.json"),
            include_str!("../constants.json"),
        ] {
            let rows: Vec<serde_json::Value> = serde_json::from_str(source).unwrap();
            for row in rows {
                assert!(english.strings.contains_key(row["name"].as_str().unwrap()));
            }
        }
    }

    #[test]
    fn old_preferences_default_to_system_and_explicit_choice_round_trips() {
        let mut state: crate::State = serde_json::from_str(r#"{"theme":1}"#).unwrap();
        assert_eq!(state.language, "system");
        state.language = "it".into();
        let decoded: crate::State =
            serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        assert_eq!(decoded.language, "it");
        assert_eq!(decoded.theme, 1);
    }
}

#[cfg(not(windows))]
pub(crate) fn system_locale() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|s| !s.is_empty()))
        .unwrap_or_else(|| "en".into())
}
