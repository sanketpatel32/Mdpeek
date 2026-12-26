use std::{
    collections::{BTreeMap, HashSet},
    path::{Path, PathBuf},
};

const RECENT_LIMIT: usize = 20;

use serde::{Deserialize, Serialize};

use crate::document::ViewMode;
use crate::terminal_panel::TerminalLayout;
use crate::workspace::write_file_atomically;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionState {
    #[serde(flatten)]
    pub space: SpaceState,
    pub other_spaces: Vec<SpaceState>,
    pub active_space: usize,
    pub pinned_paths: Vec<PathBuf>,
    pub recent_paths: Vec<PathBuf>,
    pub recent_folders: Vec<PathBuf>,
    pub dark_mode: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DocumentPosition {
    pub mode: ViewMode,
    pub cursor: usize,
    pub editor_scroll_y: f64,
    pub preview_item: usize,
    pub preview_offset_in_item: f32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SpaceState {
    pub name: String,
    pub open_paths: Vec<PathBuf>,
    pub active: usize,
    pub root_dir: Option<PathBuf>,
    pub sidebar_visible: bool,
    pub terminal: TerminalLayout,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub document_positions: BTreeMap<String, DocumentPosition>,
}

impl Default for SpaceState {
    fn default() -> Self {
        Self {
            name: "Default".into(),
            open_paths: Vec::new(),
            active: 0,
            root_dir: None,
            sidebar_visible: false,
            terminal: TerminalLayout::default(),
            document_positions: BTreeMap::new(),
        }
    }
}

pub fn file_identity(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

pub fn document_position_key(path: &Path) -> String {
    file_identity(path).to_string_lossy().into_owned()
}

pub fn unique_existing_files(
    paths: impl IntoIterator<Item = PathBuf>,
) -> impl Iterator<Item = PathBuf> {
    let mut seen = HashSet::new();
    paths.into_iter().filter_map(move |path| {
        let absolute = std::path::absolute(path).ok()?;
        (absolute.is_file() && seen.insert(file_identity(&absolute))).then_some(absolute)
    })
}

pub fn recent_files(paths: impl IntoIterator<Item = PathBuf>) -> Vec<PathBuf> {
    unique_existing_files(paths).take(RECENT_LIMIT).collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PageWidth {
    Standard,
    Wide,
    #[default]
    Full,
}

impl PageWidth {
    pub const ALL: [Self; 3] = [Self::Standard, Self::Wide, Self::Full];

    /// Max width of the Markdown content column; `None` fills the window.
    pub fn max_width(self) -> Option<f32> {
        match self {
            Self::Standard => Some(820.),
            Self::Wide => Some(1020.),
            Self::Full => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Wide => "Wide",
            Self::Full => "Full",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default)]
    pub editor_line_numbers: bool,
    #[serde(default = "default_true")]
    pub editor_word_wrap: bool,
    #[serde(default)]
    pub autosave: bool,
    #[serde(default = "default_true")]
    pub auto_update: bool,
    #[serde(default)]
    pub typewriter_mode: bool,
    #[serde(default = "default_true")]
    pub version_history: bool,
    #[serde(default)]
    pub page_width: PageWidth,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            editor_line_numbers: false,
            editor_word_wrap: true,
            autosave: false,
            auto_update: true,
            typewriter_mode: false,
            version_history: true,
            page_width: PageWidth::Standard,
        }
    }
}

fn default_true() -> bool {
    true
}

pub fn settings_path() -> PathBuf {
    config_dir().join("settings.json")
}

pub fn load_settings() -> AppSettings {
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) -> std::io::Result<()> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir)?;
    let json = serde_json::to_string_pretty(settings).expect("settings serialize");
    std::fs::write(settings_path(), json)
}

pub fn config_dir() -> PathBuf {
    if let Some(path) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(path).join("mdpeek");
    }
    if let Some(path) = std::env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(path).join("mdpeek");
    }
    if let Some(path) = std::env::var_os("HOME") {
        return PathBuf::from(path).join(".config").join("mdpeek");
    }
    std::env::temp_dir().join("mdpeek")
}

pub fn session_path() -> PathBuf {
    config_dir().join("session.json")
}

pub fn load_session() -> SessionState {
    std::fs::read_to_string(session_path())
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

pub fn save_session(state: &SessionState) -> std::io::Result<()> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir)?;
    let json = serde_json::to_string_pretty(state)?;
    write_file_atomically(&session_path(), &json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_survive_restart_and_older_sessions_start_without_pins() {
        let mut session: SessionState = serde_json::from_str("{}").unwrap();
        assert!(session.pinned_paths.is_empty());
        session.pinned_paths.push(PathBuf::from("Atlas.md"));
        let restored: SessionState =
            serde_json::from_str(&serde_json::to_string(&session).unwrap()).unwrap();
        assert_eq!(restored.pinned_paths, session.pinned_paths);
    }

    #[test]
    fn settings_default_to_readable_editing() {
        let settings = AppSettings::default();
        assert!(!settings.editor_line_numbers);
        assert!(settings.editor_word_wrap);
        assert!(!settings.autosave);
        assert!(settings.auto_update);
        assert!(!settings.typewriter_mode);
        assert!(settings.version_history);
        assert_eq!(settings.page_width, PageWidth::Standard);
    }

    #[test]
    fn page_width_labels_and_widths_cover_every_option() {
        assert_eq!(PageWidth::Standard.max_width(), Some(820.));
        assert_eq!(PageWidth::Wide.max_width(), Some(1020.));
        assert_eq!(PageWidth::Full.max_width(), None);
        assert_eq!(
            PageWidth::ALL.map(PageWidth::label),
            ["Standard", "Wide", "Full"]
        );
    }

    #[test]
    fn page_width_round_trips_through_settings_json() {
        let settings = AppSettings {
            page_width: PageWidth::Wide,
            ..AppSettings::default()
        };
        let json = serde_json::to_string(&settings).unwrap();
        let restored: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.page_width, PageWidth::Wide);
        let legacy: AppSettings = serde_json::from_str(r#"{"autosave":true}"#).unwrap();
        assert_eq!(legacy.page_width, PageWidth::Full);
    }

    #[test]
    fn older_settings_keep_history_enabled() {
        let settings: AppSettings = serde_json::from_str(r#"{"autosave":true}"#).unwrap();
        assert!(settings.autosave);
        assert!(settings.auto_update);
        assert!(settings.version_history);
        assert!(!settings.typewriter_mode);
    }

    #[test]
    fn explicit_auto_update_choice_is_preserved() {
        let settings: AppSettings = serde_json::from_str(r#"{"auto_update":false}"#).unwrap();
        assert!(!settings.auto_update);
    }

    #[test]
    fn session_defaults_to_full_window() {
        let state = SessionState::default();
        assert!(state.space.open_paths.is_empty());
        assert!(!state.space.sidebar_visible);
    }
    #[test]
    fn older_sessions_without_recents_still_load() {
        let state: SessionState =
            serde_json::from_str(r#"{"open_paths":["notes.md"],"active":0,"dark_mode":true}"#)
                .unwrap();
        assert_eq!(state.space.open_paths, [PathBuf::from("notes.md")]);
        assert!(state.recent_paths.is_empty());
        assert!(state.dark_mode);
    }

    #[test]
    fn spaces_round_trip_with_legacy_active_workspace_fields() {
        let state: SessionState = serde_json::from_str(
            r#"{"name":"Docs","root_dir":"docs","open_paths":["readme.md"],"active_space":1,
            "other_spaces":[{"name":"Code","terminal":{"visible":true,"active":0,"tabs":[
              {"cwd":"src","split":{"direction":"down","cwd":"tests"},"second_active":true}]}}]}"#,
        )
        .unwrap();
        let json = serde_json::to_value(&state).unwrap();
        assert_eq!(json["name"], "Docs");
        assert_eq!(json["open_paths"][0], "readme.md");
        assert_eq!(json["active_space"], 1);
        assert_eq!(
            json["other_spaces"][0]["terminal"]["tabs"][0]["split"]["cwd"],
            "tests"
        );
        assert_eq!(
            json["other_spaces"][0]["terminal"]["tabs"][0]["second_active"],
            true
        );
    }

    #[test]
    fn document_positions_round_trip_and_default_for_legacy_sessions() {
        let legacy: SpaceState = serde_json::from_str(r#"{"open_paths":["notes.md"]}"#).unwrap();
        assert!(legacy.document_positions.is_empty());

        let mut space = SpaceState::default();
        space.document_positions.insert(
            "notes.md".into(),
            DocumentPosition {
                mode: crate::document::ViewMode::Split,
                cursor: 42,
                editor_scroll_y: -240.5,
                preview_item: 7,
                preview_offset_in_item: 12.5,
            },
        );
        let json = serde_json::to_value(&space).unwrap();
        assert_eq!(json["document_positions"]["notes.md"]["mode"], "Split");
        let decoded: SpaceState = serde_json::from_value(json).unwrap();
        assert_eq!(
            decoded.document_positions["notes.md"],
            space.document_positions["notes.md"]
        );
    }

    #[test]
    fn recents_skip_missing_paths_and_keep_the_first_occurrence() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let manifest = root.join("Cargo.toml");
        let main = root.join("src/main.rs");
        let paths = [
            root.join("missing-recent-file.md"),
            main.clone(),
            root.join("src/../Cargo.toml"),
            main.clone(),
            manifest,
            root.to_path_buf(),
        ];
        let recent = recent_files(paths);
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0], main);
        assert_eq!(
            file_identity(&recent[1]),
            file_identity(&root.join("Cargo.toml"))
        );
    }
}
