use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    pub obs_host: String,
    pub obs_port: u16,
    pub drive_obs: bool,
    pub vertical: bool,
    pub language: String,
    pub webcast_host: String,
    pub last_title: String,
    pub privacy_mode: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            obs_host: "127.0.0.1".into(),
            obs_port: 4455,
            drive_obs: true,
            vertical: true,
            language: "en".into(),
            webcast_host: String::new(),
            last_title: String::new(),
            privacy_mode: false,
        }
    }
}

impl Settings {
    fn path() -> Option<PathBuf> {
        dirs::config_dir().map(|p| p.join("tiktok-studio-rust-linux").join("settings.json"))
    }

    pub fn load() -> Self {
        Self::path()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let Some(path) = Self::path() else { anyhow::bail!("Cannot locate XDG config directory"); };
        let parent = path.parent().ok_or_else(|| anyhow::anyhow!("Invalid settings path"))?;
        fs::create_dir_all(parent)?;
        fs::write(&path, serde_json::to_vec_pretty(self)?)?;
        #[cfg(unix)] {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
        }
        Ok(())
    }
}
