use egui::Color32;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::state::ViewMode;
use crate::theme::ThemeMode;

/// Legacy enum kept only for seamless migration of existing config.json files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MacTag {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
}

impl MacTag {
    fn legacy_id(self) -> &'static str {
        match self {
            MacTag::Red => "red",
            MacTag::Orange => "orange",
            MacTag::Yellow => "yellow",
            MacTag::Green => "green",
            MacTag::Blue => "blue",
            MacTag::Purple => "purple",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagDef {
    pub id: String,
    pub label: String,
    pub rgb: [u8; 3],
}

impl TagDef {
    pub fn color(&self) -> Color32 {
        Color32::from_rgb(self.rgb[0], self.rgb[1], self.rgb[2])
    }
}

pub const TAG_COLOR_SWATCHES: [([u8; 3], &str); 10] = [
    ([255, 69, 58], "Vermelho"),
    ([255, 159, 10], "Laranja"),
    ([255, 214, 10], "Amarelo"),
    ([48, 209, 88], "Verde"),
    ([50, 215, 195], "Menta"),
    ([100, 210, 255], "Ciano"),
    ([10, 132, 255], "Azul"),
    ([104, 90, 238], "Violeta"),
    ([191, 90, 242], "Roxo"),
    ([255, 55, 145], "Rosa"),
];

pub fn default_tag_defs() -> Vec<TagDef> {
    vec![
        TagDef {
            id: "red".into(),
            label: "Importante".into(),
            rgb: [255, 69, 58],
        },
        TagDef {
            id: "orange".into(),
            label: "Trabalho".into(),
            rgb: [255, 159, 10],
        },
        TagDef {
            id: "yellow".into(),
            label: "Revisar".into(),
            rgb: [255, 214, 10],
        },
        TagDef {
            id: "green".into(),
            label: "Pessoal".into(),
            rgb: [48, 209, 88],
        },
        TagDef {
            id: "blue".into(),
            label: "Projeto".into(),
            rgb: [10, 132, 255],
        },
        TagDef {
            id: "purple".into(),
            label: "Ideia".into(),
            rgb: [191, 90, 242],
        },
    ]
}

fn default_true() -> bool {
    true
}

pub const ACCENT_SWATCHES: [([u8; 3], &str); 8] = [
    ([124, 110, 250], "Violeta"),
    ([10, 132, 255], "Azul"),
    ([50, 185, 235], "Ciano"),
    ([48, 195, 92], "Verde"),
    ([248, 142, 24], "Laranja"),
    ([238, 72, 152], "Rosa"),
    ([245, 72, 66], "Vermelho"),
    ([126, 132, 148], "Grafite"),
];

fn default_accent_rgb() -> [u8; 3] {
    [124, 110, 250]
}

fn default_auto() -> String {
    "auto".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub dark_mode: bool,
    #[serde(default = "default_accent_rgb")]
    pub accent_rgb: [u8; 3],
    #[serde(default = "default_auto")]
    pub language: String,
    pub show_hidden: bool,
    #[serde(default = "default_true")]
    pub show_extensions: bool,
    #[serde(default = "default_true")]
    pub folders_first: bool,
    pub default_view: String,
    pub pinned: Vec<PathBuf>,
    #[serde(default, skip_serializing)]
    pub tags: HashMap<PathBuf, MacTag>,
    #[serde(default = "default_tag_defs")]
    pub tag_defs: Vec<TagDef>,
    #[serde(default)]
    pub file_tags: HashMap<PathBuf, String>,
    pub window_width: f32,
    pub window_height: f32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            dark_mode: true,
            accent_rgb: default_accent_rgb(),
            language: default_auto(),
            show_hidden: false,
            show_extensions: true,
            folders_first: true,
            default_view: "grid".to_string(),
            pinned: Vec::new(),
            tags: HashMap::new(),
            tag_defs: default_tag_defs(),
            file_tags: HashMap::new(),
            window_width: 1200.0,
            window_height: 760.0,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("aether-finder").join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(data) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&data) {
                if cfg.tag_defs.is_empty() {
                    cfg.tag_defs = default_tag_defs();
                }
                if cfg.file_tags.is_empty() && !cfg.tags.is_empty() {
                    for (p, old_tag) in cfg.tags.drain() {
                        cfg.file_tags.insert(p, old_tag.legacy_id().to_string());
                    }
                    cfg.save();
                }
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn lang_pref(&self) -> crate::i18n::LangPref {
        crate::i18n::LangPref::from_str(&self.language)
    }

    pub fn lang(&self) -> crate::i18n::Lang {
        self.lang_pref().resolve()
    }

    pub fn theme_mode(&self) -> ThemeMode {
        if self.dark_mode {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        }
    }

    pub fn view_mode(&self) -> ViewMode {
        match self.default_view.as_str() {
            "list" => ViewMode::List,
            "grid" => ViewMode::Grid,
            _ => ViewMode::Columns,
        }
    }

    pub fn set_view_mode(&mut self, mode: ViewMode) {
        self.default_view = match mode {
            ViewMode::Columns => "columns".into(),
            ViewMode::List => "list".into(),
            ViewMode::Grid => "grid".into(),
        };
    }

    pub fn tag_by_id(&self, id: &str) -> Option<&TagDef> {
        self.tag_defs.iter().find(|t| t.id == id)
    }

    pub fn tag_for_path(&self, path: &Path) -> Option<&TagDef> {
        let id = self.file_tags.get(path)?;
        self.tag_by_id(id)
    }

    pub fn set_tag(&mut self, path: &Path, tag_id: Option<String>) {
        match tag_id {
            Some(id) => {
                self.file_tags.insert(path.to_path_buf(), id);
            }
            None => {
                self.file_tags.remove(path);
            }
        }
        self.save();
    }

    pub fn add_custom_tag(&mut self, label: String, rgb: [u8; 3]) -> String {
        let mut n = self.tag_defs.len() + 1;
        let mut id = format!("tag_{}", n);
        while self.tag_defs.iter().any(|t| t.id == id) {
            n += 1;
            id = format!("tag_{}", n);
        }
        self.tag_defs.push(TagDef {
            id: id.clone(),
            label,
            rgb,
        });
        self.save();
        id
    }

    pub fn delete_tag_def(&mut self, id: &str) {
        self.tag_defs.retain(|t| t.id != id);
        self.file_tags.retain(|_, v| v != id);
        self.save();
    }

    pub fn reset_tag_defs(&mut self) {
        self.tag_defs = default_tag_defs();
        let valid_ids: Vec<String> = self.tag_defs.iter().map(|t| t.id.clone()).collect();
        self.file_tags.retain(|_, v| valid_ids.contains(v));
        self.save();
    }
}
