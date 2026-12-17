use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSection {
    pub name: String,
    pub version: String,
    pub default_surface: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecuritySection {
    pub offline_lock_default: bool,
    pub authorized_workspaces: Vec<String>,
    pub t1_single_auto_allow: bool,
    pub require_ui_for_t2: bool,
    pub require_strong_confirm_for_t3: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelsSection {
    pub runtime: String,
    pub ollama_host: String,
    pub exclude_cloud_tags: bool,
    pub default_interactive_model: String,
    pub default_coding_model: String,
    pub default_vision_model: String,
    pub default_ocr_model: String,
    pub heavy_solo_model: String,
    pub default_think: bool,
    pub max_concurrent_models: usize,
    pub idle_ttl_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetrySection {
    pub poll_interval_seconds: u64,
    pub log_max_bytes: u64,
    pub log_keep_files: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LunaConfig {
    pub app: AppSection,
    pub security: SecuritySection,
    pub models: ModelsSection,
    pub telemetry: TelemetrySection,
}

impl Default for LunaConfig {
    fn default() -> Self {
        Self {
            app: AppSection {
                name: "LUNA".into(),
                version: "0.1.0".into(),
                default_surface: "dashboard".into(),
            },
            security: SecuritySection {
                offline_lock_default: true,
                authorized_workspaces: vec!["~/Documents".into(), "~/Downloads".into()],
                t1_single_auto_allow: true,
                require_ui_for_t2: true,
                require_strong_confirm_for_t3: true,
            },
            models: ModelsSection {
                runtime: "ollama".into(),
                ollama_host: "127.0.0.1:11434".into(),
                exclude_cloud_tags: true,
                default_interactive_model: "qwen3:8b".into(),
                default_coding_model: "qwen2.5-coder:7b".into(),
                default_vision_model: "qwen3-vl:4b".into(),
                default_ocr_model: "glm-ocr:latest".into(),
                heavy_solo_model: "qwen3.5:9b".into(),
                default_think: false,
                max_concurrent_models: 2,
                idle_ttl_seconds: 300,
            },
            telemetry: TelemetrySection {
                poll_interval_seconds: 3,
                log_max_bytes: 20_971_520,
                log_keep_files: 5,
            },
        }
    }
}

pub fn load_config(repo_default_toml: Option<&Path>, user_override_toml: Option<&Path>) -> LunaConfig {
    let mut cfg = LunaConfig::default();
    if let Some(path) = repo_default_toml {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok(parsed) = toml::from_str::<LunaConfig>(&raw) {
                cfg = parsed;
            }
        }
    }
    if let Some(path) = user_override_toml {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok(parsed) = toml::from_str::<LunaConfig>(&raw) {
                cfg = parsed;
            }
        }
    }
    cfg
}

pub fn expand_tilde(raw: &str) -> PathBuf {
    if let Some(rest) = raw.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(raw)
}
