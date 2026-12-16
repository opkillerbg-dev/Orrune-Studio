use std::{
    fs,
    io,
    path::PathBuf,
};

#[derive(Debug, Clone)]
pub struct SkinConfig {
    pub root: PathBuf,
    pub variables_file: PathBuf,
}

#[derive(Debug, Clone, Copy)]
pub struct InitialSettings {
    pub clock_size: f32,
    pub glass_rgb: (u8, u8, u8),
}

impl SkinConfig {
    pub fn discover() -> Option<Self> {
        for root in candidate_paths() {
            let main_ini = root.join("Stretched Clock.ini");
            let variables_file = root.join("@Resources").join("Variables.inc");
            if main_ini.is_file() && variables_file.is_file() {
                return Some(Self { root, variables_file });
            }
        }
        None
    }

    pub fn read_settings(&self) -> InitialSettings {
        let text = fs::read_to_string(&self.variables_file).unwrap_or_default();
        let values = parse_variables(&text);
        let clock_size = values
            .get("ClockSize")
            .and_then(|value| value.parse::<f32>().ok())
            .unwrap_or(195.0)
            .clamp(110.0, 320.0);
        let r = parse_channel(values.get("GlassR"), 185);
        let g = parse_channel(values.get("GlassG"), 232);
        let b = parse_channel(values.get("GlassB"), 255);
        InitialSettings { clock_size, glass_rgb: (r, g, b) }
    }

    pub fn persist_value(&self, key: &str, value: &str) -> io::Result<()> {
        self.persist_values(&[(key.to_string(), value.to_string())])
    }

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

fn parse_variables(text: &str) -> std::collections::HashMap<String, String> {
    let mut in_variables = false;
    let mut values = std::collections::HashMap::new();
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

fn update_ini_key(text: &str, section: &str, key: &str, value: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(ToOwned::to_owned).collect();
    let wanted_section = format!("[{section}]");
    let mut in_section = false;
    let mut section_found = false;
    let mut key_updated = false;

    for line in &mut lines {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_section && !key_updated {
                // Insert before the next section when the key was missing.
                // This branch is handled after the scan to avoid invalidating iteration.
            }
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
}
