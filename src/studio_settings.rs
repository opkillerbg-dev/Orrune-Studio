use std::{env, fs, path::PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudioTheme {
    Midnight,
    Burgundy,
}

impl StudioTheme {
    pub fn id(self) -> &'static str {
        match self {
            Self::Midnight => "midnight",
            Self::Burgundy => "burgundy",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Midnight => "Midnight Navy",
            Self::Burgundy => "Burgundy & Sand",
        }
    }

    pub fn from_id(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "burgundy" => Self::Burgundy,
            _ => Self::Midnight,
        }
    }
}

impl Default for StudioTheme {
    fn default() -> Self {
        Self::Midnight
    }
}

fn settings_path() -> Option<PathBuf> {
    let root = env::var_os("APPDATA").map(PathBuf::from)?;
    Some(root.join("OrruneStudio").join("studio-settings.ini"))
}

pub fn parse_theme_setting(contents: &str) -> StudioTheme {
    contents
        .lines()
        .filter_map(|line| line.trim().strip_prefix("Theme="))
        .map(StudioTheme::from_id)
        .next()
        .unwrap_or_default()
}

pub fn load_theme() -> StudioTheme {
    let Some(path) = settings_path() else {
        return StudioTheme::default();
    };
    fs::read_to_string(path)
        .map(|contents| parse_theme_setting(&contents))
        .unwrap_or_default()
}

pub fn save_theme(theme: StudioTheme) -> Result<(), String> {
    let path = settings_path()
        .ok_or_else(|| "Windows roaming profile path is unavailable; theme is active for this session only.".to_string())?;
    let parent = path
        .parent()
        .ok_or_else(|| "Studio settings folder could not be resolved.".to_string())?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("Could not create Studio settings folder: {error}"))?;
    fs::write(&path, format!("Theme={}\n", theme.id()))
        .map_err(|error| format!("Could not save Studio theme: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_midnight_theme() {
        assert_eq!(StudioTheme::default(), StudioTheme::Midnight);
        assert_eq!(parse_theme_setting(""), StudioTheme::Midnight);
    }

    #[test]
    fn reads_burgundy_theme_from_settings() {
        assert_eq!(parse_theme_setting("[Studio]\nTheme=burgundy\n"), StudioTheme::Burgundy);
    }

    #[test]
    fn unknown_theme_safely_falls_back_to_midnight() {
        assert_eq!(StudioTheme::from_id("future-theme"), StudioTheme::Midnight);
        assert_eq!(parse_theme_setting("Theme=unknown"), StudioTheme::Midnight);
    }

    #[test]
    fn theme_ids_round_trip() {
        assert_eq!(StudioTheme::from_id(StudioTheme::Midnight.id()), StudioTheme::Midnight);
        assert_eq!(StudioTheme::from_id(StudioTheme::Burgundy.id()), StudioTheme::Burgundy);
    }
}
