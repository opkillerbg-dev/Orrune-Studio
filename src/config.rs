use std::{
    collections::HashMap,
    fs,
    io,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct SkinConfig {
    pub root: PathBuf,
    pub variables_file: PathBuf,
}

#[derive(Debug, Clone)]
pub struct InitialSettings {
    pub clock_size: f32,
    pub glass_rgb: (u8, u8, u8),
    pub date_rgb: (u8, u8, u8),
    pub glass_clarity: u8,
    pub glass_gloss: u8,
    pub glass_warmth: u8,
    pub light_angle: u8,
    pub sheen_power: u8,
    pub clock_font: String,
    pub date_font: String,
    pub date_size: f32,
    pub clock_font_weight: i32,
    pub date_font_weight: i32,
    pub clock_character_spacing: f32,
    pub date_character_spacing: f32,
    pub time_format: String,
    pub date_format: String,
    pub date_case: String,
    pub show_date: bool,
}

impl SkinConfig {
    /// Discover the selected skin first, then fall back to common Rainmeter locations.
    pub fn discover() -> Option<Self> {
        if let Some(root) = load_custom_skin_root() {
            if let Ok(skin) = Self::from_root(root) {
                return Some(skin);
            }
        }

        candidate_paths()
            .into_iter()
            .find_map(|root| Self::from_root(root).ok())
    }

    /// Validate a StretchedClock root without modifying any files.
    pub fn from_root(root: impl AsRef<Path>) -> Result<Self, String> {
        let root = root.as_ref().canonicalize()
            .map_err(|error| format!("Could not access the selected folder: {error}"))?;
        if !root.join("Stretched Clock.ini").is_file() {
            return Err("The selected folder does not contain Stretched Clock.ini. Choose the StretchedClock skin root folder.".to_string());
        }
        let variables_file = root.join("@Resources").join("Variables.inc");
        if !variables_file.is_file() {
            return Err("The selected folder does not contain @Resources/Variables.inc.".to_string());
        }
        Ok(Self { root, variables_file })
    }

    /// Store a validated custom skin root in the user's roaming application data.
    pub fn save_custom_root(root: impl AsRef<Path>) -> Result<Self, String> {
        let skin = Self::from_root(root)?;
        let settings_file = custom_skin_path_file()
            .ok_or_else(|| "Windows did not provide an APPDATA folder for Orrune Studio settings.".to_string())?;
        let parent = settings_file.parent()
            .ok_or_else(|| "Could not resolve the Orrune Studio settings folder.".to_string())?;
        fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create the Orrune Studio settings folder: {error}"))?;
        fs::write(&settings_file, skin.root.to_string_lossy().as_bytes())
            .map_err(|error| format!("Could not save the selected skin folder: {error}"))?;
        Ok(skin)
    }

    /// Remove the custom root so the next launch uses automatic discovery again.
    pub fn clear_custom_root() -> io::Result<()> {
        if let Some(settings_file) = custom_skin_path_file() {
            match fs::remove_file(settings_file) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error),
            }
        } else {
            Ok(())
        }
    }

    pub fn read_settings(&self) -> InitialSettings {
        let text = fs::read_to_string(&self.variables_file).unwrap_or_default();
        let values = parse_variables(&text);
        let clock_size = values
            .get("ClockSize")
            .and_then(|value| value.parse::<f32>().ok())
            .unwrap_or(195.0)
            .clamp(110.0, 320.0);
        InitialSettings {
            clock_size,
            glass_rgb: (
                parse_channel(values.get("GlassR"), 185),
                parse_channel(values.get("GlassG"), 232),
                parse_channel(values.get("GlassB"), 255),
            ),
            date_rgb: (
                parse_channel(values.get("DateColorR"), 255),
                parse_channel(values.get("DateColorG"), 249),
                parse_channel(values.get("DateColorB"), 239),
            ),
            glass_clarity: parse_percent(values.get("GlassClarity"), 38),
            glass_gloss: parse_percent(values.get("GlassGloss"), 82),
            glass_warmth: parse_percent(values.get("GlassWarmth"), 65),
            light_angle: values
                .get("LightAngle")
                .and_then(|value| value.parse::<u8>().ok())
                .unwrap_or(65)
                .min(180),
            sheen_power: parse_percent(values.get("SheenPower"), 55),
            clock_font: values.get("ClockFont").cloned().unwrap_or_else(|| "Turb0lence Expanded".to_string()),
            date_font: values.get("DateFont").cloned().unwrap_or_else(|| "Segoe UI".to_string()),
            date_size: parse_float(values.get("DateSize"), 12.0).clamp(8.0, 42.0),
            clock_font_weight: parse_integer(values.get("ClockFontWeight"), 400).clamp(100, 900),
            date_font_weight: parse_integer(values.get("DateFontWeight"), 600).clamp(100, 900),
            clock_character_spacing: parse_float(values.get("ClockCharacterSpacing"), 2.0).clamp(0.0, 8.0),
            date_character_spacing: parse_float(values.get("DateCharacterSpacing"), 2.4).clamp(0.0, 8.0),
            time_format: values.get("TimeFormat").cloned().unwrap_or_else(|| "%#I:%M".to_string()),
            date_format: values.get("DateFormat").cloned().unwrap_or_else(|| "%A, %B %#d".to_string()),
            date_case: values.get("DateCase").cloned().unwrap_or_else(|| "Upper".to_string()),
            show_date: values.get("ShowDate").and_then(|value| value.parse::<u8>().ok()).unwrap_or(1) != 0,
        }
    }

    pub fn persist_value(&self, key: &str, value: &str) -> io::Result<()> {
        self.persist_values(&[(key.to_string(), value.to_string())])
    }

    /// Persist several settings in one write and keep a recovery copy beside Variables.inc.
    pub fn persist_values(&self, updates: &[(String, String)]) -> io::Result<()> {
        let text = fs::read_to_string(&self.variables_file)?;
        let mut updated = text;
        for (key, value) in updates {
            updated = update_ini_key(&updated, "Variables", key, value);
        }
        let backup = self.variables_file.with_extension("inc.orrune-backup");
        fs::copy(&self.variables_file, &backup)?;
        fs::write(&self.variables_file, updated)
    }
}


fn custom_skin_path_file() -> Option<PathBuf> {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .map(|appdata| appdata.join("OrruneStudio").join("skin-path.txt"))
}

fn load_custom_skin_root() -> Option<PathBuf> {
    let path = custom_skin_path_file()?;
    let value = fs::read_to_string(path).ok()?;
    let trimmed = value.trim();
    if trimmed.is_empty() { None } else { Some(PathBuf::from(trimmed)) }
}

/// Short status text for the Overview connection card.
pub fn skin_location_status() -> String {
    match load_custom_skin_root() {
        Some(root) if SkinConfig::from_root(&root).is_ok() => "Custom StretchedClock folder selected.".to_string(),
        Some(_) => "Saved folder unavailable; automatic discovery is being used.".to_string(),
        None => "Using automatic Rainmeter skin discovery.".to_string(),
    }
}

fn candidate_paths() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let home = PathBuf::from(profile);
        candidates.push(home.join("Documents/Rainmeter/Skins/StretchedClock"));
        candidates.push(home.join("OneDrive/Documents/Rainmeter/Skins/StretchedClock"));
    }
    for variable in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
        if let Ok(directory) = std::env::var(variable) {
            candidates.push(PathBuf::from(directory).join("Documents/Rainmeter/Skins/StretchedClock"));
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        candidates.push(PathBuf::from(appdata).join("Rainmeter/Skins/StretchedClock"));
    }
    candidates
}

fn parse_variables(text: &str) -> HashMap<String, String> {
    let mut in_variables = false;
    let mut values = HashMap::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_variables = trimmed.eq_ignore_ascii_case("[Variables]");
            continue;
        }
        if !in_variables || trimmed.is_empty() || trimmed.starts_with(';') {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once('=') {
            values.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    values
}

fn parse_channel(value: Option<&String>, fallback: u8) -> u8 {
    value.and_then(|v| v.parse::<u8>().ok()).unwrap_or(fallback)
}

fn parse_float(value: Option<&String>, fallback: f32) -> f32 {
    value.and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(fallback)
}

fn parse_integer(value: Option<&String>, fallback: i32) -> i32 {
    value.and_then(|v| v.parse::<i32>().ok()).unwrap_or(fallback)
}

fn parse_percent(value: Option<&String>, fallback: u8) -> u8 {
    value.and_then(|v| v.parse::<u8>().ok()).unwrap_or(fallback).min(100)
}

fn update_ini_key(text: &str, section: &str, key: &str, value: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(ToOwned::to_owned).collect();
    let wanted_section = format!("[{section}]");
    let mut in_section = false;
    let mut section_found = false;
    let mut key_updated = false;

    for line in &mut lines {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_section = trimmed.eq_ignore_ascii_case(&wanted_section);
            section_found |= in_section;
            continue;
        }
        if in_section {
            if let Some((existing_key, _)) = trimmed.split_once('=') {
                if existing_key.trim().eq_ignore_ascii_case(key) {
                    *line = format!("{key}={value}");
                    key_updated = true;
                    break;
                }
            }
        }
    }

    if !key_updated {
        if section_found {
            let section_index = lines
                .iter()
                .position(|line| line.trim().eq_ignore_ascii_case(&wanted_section))
                .unwrap_or(0);
            let insert_at = lines
                .iter()
                .enumerate()
                .skip(section_index + 1)
                .find(|(_, line)| {
                    let trimmed = line.trim();
                    trimmed.starts_with('[') && trimmed.ends_with(']')
                })
                .map(|(index, _)| index)
                .unwrap_or(lines.len());
            lines.insert(insert_at, format!("{key}={value}"));
        } else {
            if !lines.is_empty() && !lines.last().is_some_and(String::is_empty) {
                lines.push(String::new());
            }
            lines.push(wanted_section);
            lines.push(format!("{key}={value}"));
        }
    }

    let mut output = lines.join("\r\n");
    output.push_str("\r\n");
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_variables_only_from_variables_section() {
        let input = "[Other]\nClockSize=999\n[Variables]\nClockSize=205\nGlassR=10\n";
        let values = parse_variables(input);
        assert_eq!(values.get("ClockSize").map(String::as_str), Some("205"));
    }

    #[test]
    fn parses_existing_glass_controls_and_clamps_percentages() {
        let input = "[Variables]\nGlassClarity=38\nGlassGloss=82\nGlassWarmth=65\nLightAngle=65\nSheenPower=120\n";
        let values = parse_variables(input);
        assert_eq!(parse_percent(values.get("GlassClarity"), 0), 38);
        assert_eq!(parse_percent(values.get("GlassGloss"), 0), 82);
        assert_eq!(parse_percent(values.get("GlassWarmth"), 0), 65);
        assert_eq!(parse_percent(values.get("SheenPower"), 0), 100);
    }

    #[test]
    fn updates_existing_variable_without_touching_other_sections() {
        let input = "[Variables]\nClockSize=195\nGlassR=185\n\n[Next]\nKeep=1\n";
        let output = update_ini_key(input, "Variables", "ClockSize", "220");
        assert!(output.contains("ClockSize=220"));
        assert!(output.contains("GlassR=185"));
        assert!(output.contains("[Next]\r\nKeep=1"));
    }

    #[test]
    fn adds_missing_variable_inside_section() {
        let input = "[Variables]\nClockSize=195\n[Next]\nKeep=1\n";
        let output = update_ini_key(input, "Variables", "GlassB", "42");
        assert!(output.contains("ClockSize=195\r\nGlassB=42\r\n[Next]"));
    }

    #[test]
    fn validates_selected_stretched_clock_root() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("orrune-skin-test-{}-{unique}", std::process::id()));
        fs::create_dir_all(root.join("@Resources")).unwrap();
        fs::write(root.join("Stretched Clock.ini"), "[Rainmeter]\n").unwrap();
        fs::write(root.join("@Resources").join("Variables.inc"), "[Variables]\n").unwrap();

        let skin = SkinConfig::from_root(&root).unwrap();
        assert!(skin.root.is_dir());
        assert_eq!(skin.variables_file.file_name().and_then(|name| name.to_str()), Some("Variables.inc"));
        assert_eq!(skin.variables_file.parent().and_then(Path::file_name).and_then(|name| name.to_str()), Some("@Resources"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_folder_without_stretched_clock_files() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("orrune-invalid-skin-test-{}-{unique}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let result = SkinConfig::from_root(&root);
        assert!(result.is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
