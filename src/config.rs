use std::{
    collections::HashMap,
    fs,
    io,
    path::{Component, Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct SkinConfig {
    pub root: PathBuf,
    pub variables_file: PathBuf,
    /// Main Rainmeter config file (Orrune.ini or the legacy Stretched Clock.ini).
    pub main_ini_file: String,
    /// Rainmeter config path relative to the Skins directory.
    pub rainmeter_config: String,
}

#[derive(Debug, Clone)]
pub struct InitialSettings {
    pub clock_size: f32,
    pub glass_rgb: (u8, u8, u8),
    pub date_rgb: (u8, u8, u8),
    pub glass_enabled: bool,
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
    pub layout_x: i32,
    pub layout_y: i32,
    pub layout_alignment: String,
    pub date_gap: i32,
    pub shadow_enabled: bool,
    pub shadow_opacity: u8,
    pub shadow_blur: u8,
    pub shadow_distance: u8,
    pub shadow_angle: u16,
    pub sweep_enabled: bool,
    pub sweep_duration: f32,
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

    /// Validate an Orrune root, while continuing to accept existing StretchedClock installs.
    pub fn from_root(root: impl AsRef<Path>) -> Result<Self, String> {
        let root = root.as_ref().canonicalize()
            .map_err(|error| format!("Could not access the selected folder: {error}"))?;

        let main_ini_file = if root.join("Clock.ini").is_file() {
            "Clock.ini"
        } else if root.join("Orrune.ini").is_file() {
            "Orrune.ini"
        } else if root.join("Stretched Clock.ini").is_file() {
            "Stretched Clock.ini"
        } else {
            return Err("The selected folder must contain Clock.ini (or a transitional Orrune.ini / legacy Stretched Clock.ini) and @Resources/Variables.inc.".to_string());
        };

        let variables_file = root.join("@Resources").join("Variables.inc");
        if !variables_file.is_file() {
            return Err("The selected folder does not contain @Resources/Variables.inc.".to_string());
        }

        let rainmeter_config = rainmeter_config_name(&root)?;
        Ok(Self {
            root,
            variables_file,
            main_ini_file: main_ini_file.to_string(),
            rainmeter_config,
        })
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
            glass_enabled: parse_enabled(values.get("GlassEnabled"), true),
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
            clock_character_spacing: parse_clock_spacing(values.get("ClockCharacterSpacing"), 2.0),
            date_character_spacing: parse_float(values.get("DateCharacterSpacing"), 2.4).clamp(0.0, 8.0),
            time_format: values.get("TimeFormat").cloned().unwrap_or_else(|| "%#I:%M".to_string()),
            date_format: values.get("DateFormat").cloned().unwrap_or_else(|| "%A, %B %#d".to_string()),
            date_case: values.get("DateCase").cloned().unwrap_or_else(|| "Upper".to_string()),
            show_date: values.get("ShowDate").and_then(|value| value.parse::<u8>().ok()).unwrap_or(1) != 0,
            layout_x: parse_integer(values.get("LayoutX"), 550).clamp(72, 1028),
            layout_y: parse_integer(values.get("LayoutY"), 68).clamp(64, 280),
            layout_alignment: match values.get("LayoutAlignment").map(String::as_str) {
                Some("Left") => "Left".to_string(),
                Some("Right") => "Right".to_string(),
                _ => "Center".to_string(),
            },
            date_gap: parse_integer(values.get("DateGap"), 26).clamp(18, 56),
            shadow_enabled: values.get("ShadowEnabled").and_then(|value| value.parse::<u8>().ok()).unwrap_or(1) != 0,
            shadow_opacity: parse_percent(values.get("ShadowOpacity"), 100),
            shadow_blur: parse_integer(values.get("ShadowBlur"), 20).clamp(0, 40) as u8,
            shadow_distance: parse_integer(values.get("ShadowDistance"), 10).clamp(0, 40) as u8,
            shadow_angle: parse_integer(values.get("ShadowAngle"), 79).clamp(0, 360) as u16,
            sweep_enabled: values.get("SweepEnabled").and_then(|value| value.parse::<u8>().ok()).unwrap_or(1) != 0,
            sweep_duration: parse_float(values.get("SweepDuration"), 1.5).clamp(0.5, 4.0),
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
        Some(root) if SkinConfig::from_root(&root).is_ok() => "Custom Rainmeter skin folder selected.".to_string(),
        Some(_) => "Saved folder unavailable; automatic discovery is being used.".to_string(),
        None => "Using automatic Rainmeter skin discovery.".to_string(),
    }
}

fn candidate_paths() -> Vec<PathBuf> {
    let mut skins_roots = Vec::new();
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let home = PathBuf::from(profile);
        skins_roots.push(home.join("Documents/Rainmeter/Skins"));
        skins_roots.push(home.join("OneDrive/Documents/Rainmeter/Skins"));
    }
    for variable in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
        if let Ok(directory) = std::env::var(variable) {
            skins_roots.push(PathBuf::from(directory).join("Documents/Rainmeter/Skins"));
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        skins_roots.push(PathBuf::from(appdata).join("Rainmeter/Skins"));
    }

    // Search every common location for Orrune before falling back to any legacy folder.
    let mut candidates = skins_roots.iter().map(|root| root.join("Orrune")).collect::<Vec<_>>();
    candidates.extend(skins_roots.into_iter().map(|root| root.join("StretchedClock")));
    candidates
}

fn rainmeter_config_name(root: &Path) -> Result<String, String> {
    let skins_root = root.ancestors().find(|ancestor| {
        ancestor.file_name()
            .map(|name| name.to_string_lossy().eq_ignore_ascii_case("Skins"))
            .unwrap_or(false)
    });

    let config_path = if let Some(skins_root) = skins_root {
        root.strip_prefix(skins_root)
            .map(Path::to_path_buf)
            .map_err(|_| "Could not resolve the Rainmeter config path.".to_string())?
    } else {
        root.file_name()
            .map(PathBuf::from)
            .ok_or_else(|| "The selected skin folder must have a valid folder name.".to_string())?
    };

    let config_name = config_path.components()
        .filter_map(|component| match component {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\\");

    if config_name.is_empty()
        || config_name.chars().any(|ch| matches!(ch as u32, 34 | 91 | 93) || ch.is_control())
    {
        return Err("The selected folder name contains characters Rainmeter cannot safely use.".to_string());
    }
    Ok(config_name)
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

fn parse_enabled(value: Option<&String>, fallback: bool) -> bool {
    value
        .and_then(|value| value.parse::<u8>().ok())
        .map(|value| value != 0)
        .unwrap_or(fallback)
}

fn parse_clock_spacing(value: Option<&String>, fallback: f32) -> f32 {
    parse_float(value, fallback).clamp(-8.0, 20.0)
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
    fn glass_enabled_defaults_on_and_can_be_disabled() {
        let defaults = parse_variables("[Variables]\nGlassR=185\n");
        let disabled = parse_variables("[Variables]\nGlassEnabled=0\n");
        let enabled = parse_variables("[Variables]\nGlassEnabled=1\n");
        assert!(parse_enabled(defaults.get("GlassEnabled"), true));
        assert!(!parse_enabled(disabled.get("GlassEnabled"), true));
        assert!(parse_enabled(enabled.get("GlassEnabled"), true));
    }

    #[test]
    fn clock_character_spacing_accepts_tight_and_wide_values() {
        let tight = "-6.5".to_string();
        let wide = "14.5".to_string();
        let too_tight = "-12".to_string();
        let too_wide = "28".to_string();
        assert_eq!(parse_clock_spacing(Some(&tight), 2.0), -6.5);
        assert_eq!(parse_clock_spacing(Some(&wide), 2.0), 14.5);
        assert_eq!(parse_clock_spacing(Some(&too_tight), 2.0), -8.0);
        assert_eq!(parse_clock_spacing(Some(&too_wide), 2.0), 20.0);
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
    fn persists_rgba_date_color_without_changing_glass_tint() {
        let input = "[Variables]\nGlassR=185\nGlassG=232\nGlassB=255\nDateColor=255,249,239,220\n";
        let output = update_ini_key(input, "Variables", "DateColor", "12,34,56,220");
        assert!(output.contains("DateColor=12,34,56,220"));
        assert!(output.contains("GlassR=185"));
        assert!(output.contains("GlassG=232"));
        assert!(output.contains("GlassB=255"));
    }

    #[test]
    fn validates_selected_orrune_root_with_clock_ini() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("orrune-skin-test-{}-{unique}", std::process::id()));
        fs::create_dir_all(root.join("@Resources")).unwrap();
        fs::write(root.join("Clock.ini"), "[Rainmeter]\n").unwrap();
        fs::write(root.join("@Resources").join("Variables.inc"), "[Variables]\n").unwrap();

        let skin = SkinConfig::from_root(&root).unwrap();
        assert!(skin.root.is_dir());
        assert_eq!(skin.main_ini_file, "Clock.ini");
        assert_eq!(skin.rainmeter_config, root.file_name().unwrap().to_string_lossy().into_owned());
        assert_eq!(skin.variables_file.file_name().and_then(|name| name.to_str()), Some("Variables.inc"));
        assert_eq!(skin.variables_file.parent().and_then(Path::file_name).and_then(|name| name.to_str()), Some("@Resources"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn prefers_clock_ini_when_previous_filename_is_also_present() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("orrune-clock-priority-test-{}-{unique}", std::process::id()));
        fs::create_dir_all(root.join("@Resources")).unwrap();
        fs::write(root.join("Orrune.ini"), "[Rainmeter]\n").unwrap();
        fs::write(root.join("Clock.ini"), "[Rainmeter]\n").unwrap();
        fs::write(root.join("@Resources").join("Variables.inc"), "[Variables]\n").unwrap();
        let skin = SkinConfig::from_root(&root).unwrap();
        assert_eq!(skin.main_ini_file, "Clock.ini");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn accepts_previous_orrune_ini_during_filename_migration() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("orrune-old-name-test-{}-{unique}", std::process::id()));
        fs::create_dir_all(root.join("@Resources")).unwrap();
        fs::write(root.join("Orrune.ini"), "[Rainmeter]\n").unwrap();
        fs::write(root.join("@Resources").join("Variables.inc"), "[Variables]\n").unwrap();
        let skin = SkinConfig::from_root(&root).unwrap();
        assert_eq!(skin.main_ini_file, "Orrune.ini");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn resolves_nested_rainmeter_config_path() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let skins_root = std::env::temp_dir().join(format!("orrune-rainmeter-test-{}-{unique}", std::process::id())).join("Skins");
        let root = skins_root.join("My Collection").join("Orrune");
        fs::create_dir_all(root.join("@Resources")).unwrap();
        fs::write(root.join("Orrune.ini"), "[Rainmeter]\n").unwrap();
        fs::write(root.join("@Resources").join("Variables.inc"), "[Variables]\n").unwrap();

        let skin = SkinConfig::from_root(&root).unwrap();
        assert_eq!(skin.rainmeter_config, "My Collection\\Orrune");
        fs::remove_dir_all(skins_root.parent().unwrap()).unwrap();
    }

    #[test]
    fn accepts_legacy_stretched_clock_root() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("orrune-legacy-skin-test-{}-{unique}", std::process::id()));
        fs::create_dir_all(root.join("@Resources")).unwrap();
        fs::write(root.join("Stretched Clock.ini"), "[Rainmeter]\n").unwrap();
        fs::write(root.join("@Resources").join("Variables.inc"), "[Variables]\n").unwrap();

        let skin = SkinConfig::from_root(&root).unwrap();
        assert_eq!(skin.main_ini_file, "Stretched Clock.ini");
        assert_eq!(skin.rainmeter_config, root.file_name().unwrap().to_string_lossy().into_owned());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn layout_settings_default_and_clamp_safely() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("orrune-layout-settings-test-{}-{unique}", std::process::id()));
        fs::create_dir_all(root.join("@Resources")).unwrap();
        fs::write(root.join("Orrune.ini"), "[Rainmeter]\n").unwrap();
        let variables = root.join("@Resources").join("Variables.inc");
        fs::write(&variables, "[Variables]\n").unwrap();

        let skin = SkinConfig::from_root(&root).unwrap();
        let defaults = skin.read_settings();
        assert_eq!(defaults.layout_x, 550);
        assert_eq!(defaults.layout_y, 68);
        assert_eq!(defaults.layout_alignment, "Center");
        assert_eq!(defaults.date_gap, 26);
        assert_eq!(defaults.date_rgb, (255, 249, 239));
        assert!(defaults.shadow_enabled);
        assert_eq!(defaults.shadow_opacity, 100);
        assert_eq!(defaults.shadow_blur, 20);
        assert_eq!(defaults.shadow_distance, 10);
        assert_eq!(defaults.shadow_angle, 79);
        assert!(defaults.sweep_enabled);
        assert_eq!(defaults.sweep_duration, 1.5);

        fs::write(
            &variables,
            "[Variables]\nLayoutX=5000\nLayoutY=12\nLayoutAlignment=Right\nDateGap=99\nShadowEnabled=0\nShadowOpacity=140\nShadowBlur=60\nShadowDistance=-2\nShadowAngle=999\nSweepEnabled=0\nSweepDuration=9\n",
        ).unwrap();
        let clamped = skin.read_settings();
        assert_eq!(clamped.layout_x, 1028);
        assert_eq!(clamped.layout_y, 64);
        assert_eq!(clamped.layout_alignment, "Right");
        assert_eq!(clamped.date_gap, 56);
        assert!(!clamped.shadow_enabled);
        assert_eq!(clamped.shadow_opacity, 100);
        assert_eq!(clamped.shadow_blur, 40);
        assert_eq!(clamped.shadow_distance, 0);
        assert_eq!(clamped.shadow_angle, 360);
        assert!(!clamped.sweep_enabled);
        assert_eq!(clamped.sweep_duration, 4.0);

        fs::write(
            &variables,
            "[Variables]\nGlassR=12\nGlassG=34\nGlassB=56\nDateColorR=210\nDateColorG=180\nDateColorB=140\nLayoutAlignment=Diagonal\nShadowAngle=-1\nSweepDuration=0.1\n",
        ).unwrap();
        let recovered = skin.read_settings();
        assert_eq!(recovered.glass_rgb, (12, 34, 56));
        assert_eq!(recovered.date_rgb, (210, 180, 140));
        assert_eq!(recovered.layout_alignment, "Center");
        assert_eq!(recovered.shadow_angle, 0);
        assert_eq!(recovered.sweep_duration, 0.5);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_folder_without_orrune_or_legacy_skin_files() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("orrune-invalid-skin-test-{}-{unique}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let result = SkinConfig::from_root(&root);
        assert!(result.is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
