use crate::Config;
use crate::LogLevel;
use crate::Settings;
use eframe::egui::Rect;
use egui_material3::menu::{Corner, FocusState, Positioning};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Top-level navigation tabs for the main window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MainTab {
    #[default]
    DureOne,
    Mycart,
    Favorites,
    Orders,
    Settings,
}

impl MainTab {
    pub const ALL: &'static [MainTab] = &[
        MainTab::DureOne,
        MainTab::Mycart,
        MainTab::Favorites,
        MainTab::Orders,
        MainTab::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MainTab::DureOne => "Dure.one",
            MainTab::Mycart => "Mycart",
            MainTab::Favorites => "즐겨찾기",
            MainTab::Orders => "주문",
            MainTab::Settings => "설정",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|t| *t == self).unwrap_or(0)
    }

    pub fn from_index(i: usize) -> Self {
        Self::ALL.get(i).copied().unwrap_or_default()
    }
}

#[derive(Debug, Clone, Default)]
pub struct LogSettings {
    pub show_logs: bool,
    pub log_level: LogLevel,
}

#[derive(Debug, Clone)]
pub struct UadNgLists {
    pub apps: HashMap<String, AppEntry>,
}

// UAD-NG's uad_lists.json is a top-level JSON object keyed by package id
// (https://github.com/0x192/universal-android-debloater resources/assets/uad_lists.json),
// not an array of entries with an embedded id field.
impl<'de> Deserialize<'de> for UadNgLists {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let apps = HashMap::<String, AppEntry>::deserialize(deserializer)?;
        Ok(UadNgLists { apps })
    }
}

impl Serialize for UadNgLists {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.apps.serialize(serializer)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppEntry {
    pub list: String,
    pub description: String,
    #[serde(default, deserialize_with = "null_to_empty_vec")]
    pub dependencies: Vec<String>,
    #[serde(rename = "neededBy", default, deserialize_with = "null_to_empty_vec")]
    pub needed_by: Vec<String>,
    #[serde(default, deserialize_with = "null_to_empty_vec")]
    pub labels: Vec<String>,
    pub removal: String,
}

fn null_to_empty_vec<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<Vec<String>>::deserialize(deserializer).map(|opt| opt.unwrap_or_default())
}

#[cfg(test)]
mod uad_ng_lists_tests {
    use super::UadNgLists;

    // UAD-NG's uad_lists.json is a top-level JSON object keyed by package id,
    // e.g. https://github.com/0x192/universal-android-debloater resources/assets/uad_lists.json
    const SAMPLE_MAP_JSON: &str = r#"{
        "org.lineageos.jelly": {
            "list": "Oem",
            "description": "LineageOS Browser App.",
            "dependencies": [],
            "neededBy": [],
            "labels": [],
            "removal": "Recommended"
        }
    }"#;

    #[test]
    fn deserializes_upstream_map_format() {
        let lists: UadNgLists = serde_json::from_str(SAMPLE_MAP_JSON).unwrap();
        assert_eq!(lists.apps.len(), 1);
        let entry = lists.apps.get("org.lineageos.jelly").unwrap();
        assert_eq!(entry.list, "Oem");
        assert_eq!(entry.removal, "Recommended");
    }
}

#[doc(hidden)]
pub struct DureSijangApp {
    pub config: Option<Config>,
    // top app bar state
    pub title_text: String,
    pub show_navigation: bool,
    pub show_actions: bool,
    pub is_scrolled: bool,
    pub custom_height: f32,
    pub use_custom_height: bool,
    //
    pub custom_selected: usize,
    // menu control
    pub items_button_rect: Option<Rect>,
    pub standard_menu_open: bool,
    // Knob options
    pub anchor_corner: Corner,
    pub menu_corner: Corner,
    pub default_focus: FocusState,
    pub positioning: Positioning,
    pub quick: bool,
    pub has_overflow: bool,
    pub stay_open_on_outside_click: bool,
    pub stay_open_on_focusout: bool,
    pub skip_restore_focus: bool,
    pub x_offset: f32,
    pub y_offset: f32,
    pub no_horizontal_flip: bool,
    pub no_vertical_flip: bool,
    pub typeahead_delay: f32,
    pub list_tab_index: i32,

    pub disabled: bool,

    // Settings
    pub settings: Settings,

    // Dialog states
    pub side_settings: crate::side_settings_stt::SideSettings,

    // Update status (both desktop and Android)
    pub update_status: String,
    pub update_available: bool,
    pub update_checking: bool,

    // Background worker queues for fetching app data
    // LEGACY: Deleted for mycart browser project
    // pub google_play_queue: Option<std::sync::Arc<crate::calc_googleplay::GooglePlayQueue>>,
    // pub fdroid_queue: Option<std::sync::Arc<crate::calc_fdroid::FDroidQueue>>,
    // pub apkmirror_queue: Option<std::sync::Arc<crate::calc_apkmirror::ApkMirrorQueue>>,

    // First-run initialization flag
    pub first_update_done: bool,

    // Pinch-to-zoom state (Android)
    pub zoom_factor: f32,

    // WebView widgets (stored separately from BrowserState metadata)
    // Desktop-only: egui_webview crate
    #[cfg(not(target_os = "android"))]
    pub webview_widgets: std::collections::HashMap<egui::Id, egui_webview::EguiWebView>,

    // WebView LRU cache tracking (desktop-only)
    #[cfg(not(target_os = "android"))]
    pub webview_last_access: std::collections::HashMap<egui::Id, std::time::SystemTime>,

    // Android WebView manager using wry
    #[cfg(target_os = "android")]
    pub android_webview_manager: crate::android_webview::AndroidWebViewManager,

    // Browser state (MVVM)
    pub browser_state: crate::browser_stt::BrowserState,

    // Profile system
    pub current_profile: Option<crate::profile::ProfileContext>,
    pub dlg_profile_create: crate::dlg_profile_create::DlgProfileCreate,
    pub dlg_profile_delete: crate::dlg_profile_delete::DlgProfileDelete,
    pub dlg_profile_password_check: crate::dlg_profile_password_check::DlgProfilePasswordCheck,

    // Main tab navigation
    pub active_main_tab: MainTab,
    pub tab_dure_one: crate::tab_dure_one::DureOneTab,

    // Tab switch debouncing and synchronization
    pub last_tab_switch_time: Option<std::time::Instant>,
    pub tab_switch_debounce_ms: u64,
    pub tab_switch_in_progress: bool,

    // Frame timing for --bench-frames mode (None = normal mode)
    pub bench_frames_remaining: Option<u32>,
    pub bench_gtk_us: Vec<u64>,
    pub bench_ui_us: Vec<u64>,
    pub bench_total_us: Vec<u64>,
}
