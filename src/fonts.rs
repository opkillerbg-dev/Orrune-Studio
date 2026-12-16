use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::Arc;

/// Register the fonts bundled inside the Rainmeter skin with Slint before the UI starts.
/// Rainmeter loads @Resources/Fonts automatically; a separate Windows process does not.
/// This gives Orrune's live preview access to the same font files without installing them system-wide.
pub fn register_fonts_for_slint(skin_root: Option<&Path>) -> Result<usize, String> {
    use slint::fontique_012::fontique;

    let mut collection = fontique::Collection::new(fontique::CollectionOptions {
        system_fonts: true,
        ..Default::default()
    });
    let mut registered_families = 0usize;

    if let Some(root) = skin_root {
        let directory = root.join("@Resources").join("Fonts");
        if let Ok(entries) = fs::read_dir(directory) {
            for entry in entries.flatten() {
                let path = entry.path();
                let supported = path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| {
                        ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf")
                    });
                if !supported {
                    continue;
                }
                let bytes = fs::read(&path)
                    .map_err(|error| format!("Could not read bundled font {}: {error}", path.display()))?;
                let fonts = collection.register_fonts(fontique::Blob::new(Arc::new(bytes)), None);
                registered_families += fonts.len();
            }
        }
    }

    slint::fontique_012::set_shared_collection(collection)
        .map_err(|error| format!("Could not register the clock fonts for preview: {error}"))?;
    Ok(registered_families)
}

pub fn available_fonts(skin_root: Option<&Path>, required: &[String]) -> Vec<String> {
    let mut by_folded_name = BTreeMap::<String, String>::new();

    #[cfg(windows)]
    for (name, _) in gdi::installed_font_faces() {
        insert_name(&mut by_folded_name, name);
    }

    if let Some(root) = skin_root {
        let directory = root.join("@Resources").join("Fonts");
        if let Ok(entries) = fs::read_dir(directory) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !is_font_file(&path) {
                    continue;
                }
                if let Ok(bytes) = fs::read(&path) {
                    let family = read_sfnt_family(&bytes).or_else(|| {
                        path.file_stem().and_then(|stem| stem.to_str()).map(str::to_owned)
                    });
                    if let Some(name) = family {
                        insert_name(&mut by_folded_name, name);
                    }
                }
            }
        }
    }

    for name in required {
        insert_name(&mut by_folded_name, name.clone());
    }

    if by_folded_name.is_empty() {
        for fallback in ["Arial", "Segoe UI", "Tahoma", "Times New Roman"] {
            insert_name(&mut by_folded_name, fallback.to_string());
        }
    }

    by_folded_name.into_values().collect()
}

/// Returns the weight choices that can visibly differ for a family.
/// For a single Regular face, the choices are Regular and Rainmeter's simulated Bold.
pub fn weight_profile(skin_root: Option<&Path>, family: &str) -> (Vec<i32>, String) {
    let mut real_weights = BTreeSet::<i32>::new();

    #[cfg(windows)]
    for (name, weight) in gdi::installed_font_faces() {
        if name.eq_ignore_ascii_case(family) {
            real_weights.insert(normalize_weight(weight));
        }
    }

    if let Some(root) = skin_root {
        let directory = root.join("@Resources").join("Fonts");
        if let Ok(entries) = fs::read_dir(directory) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !is_font_file(&path) {
                    continue;
                }
                if let Ok(bytes) = fs::read(&path) {
                    if read_sfnt_family(&bytes).is_some_and(|name| name.eq_ignore_ascii_case(family)) {
                        if let Some(weight) = read_sfnt_weight(&bytes) {
                            real_weights.insert(normalize_weight(i32::from(weight)));
                        }
                    }
                }
            }
        }
    }

    profile_from_weights(real_weights)
}

fn normalize_weight(weight: i32) -> i32 {
    const STANDARD: [i32; 11] = [100, 200, 300, 350, 400, 500, 600, 700, 800, 900, 950];
    *STANDARD
        .iter()
        .min_by_key(|candidate| (candidate - weight).abs())
        .unwrap_or(&400)
}

fn is_font_file(path: &Path) -> bool {
    path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| {
        ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf")
    })
}

fn insert_name(names: &mut BTreeMap<String, String>, name: String) {
    let cleaned = name.trim().trim_matches('\0').to_string();
    if cleaned.is_empty() || cleaned.chars().any(|ch| ch.is_control()) {
        return;
    }
    names.entry(cleaned.to_lowercase()).or_insert(cleaned);
}

fn read_u16(data: &[u8], offset: usize) -> Option<u16> {
    let bytes = data.get(offset..offset + 2)?;
    Some(u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn read_u32(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset + 4)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn sfnt_table_range(data: &[u8], wanted_tag: &[u8; 4]) -> Option<std::ops::Range<usize>> {
    if data.len() < 12 {
        return None;
    }
    let table_count = usize::from(read_u16(data, 4)?);
    if table_count == 0 || table_count > 256 {
        return None;
    }
    for index in 0..table_count {
        let record = 12usize.checked_add(index.checked_mul(16)?)?;
        if data.get(record..record + 4)? == wanted_tag {
            let offset = usize::try_from(read_u32(data, record + 8)?).ok()?;
            let length = usize::try_from(read_u32(data, record + 12)?).ok()?;
            let end = offset.checked_add(length)?;
            if end <= data.len() {
                return Some(offset..end);
            }
            return None;
        }
    }
    None
}

/// Reads the OS/2 usWeightClass (100–900) from a TrueType/OpenType font.
fn read_sfnt_weight(data: &[u8]) -> Option<u16> {
    let table = data.get(sfnt_table_range(data, b"OS/2")?)?;
    let weight = read_u16(table, 4)?;
    (100..=1000).contains(&weight).then_some(weight)
}

/// Reads a family name directly from a TrueType/OpenType name table.
fn read_sfnt_family(data: &[u8]) -> Option<String> {
    let table = data.get(sfnt_table_range(data, b"name")?)?;
    if table.len() < 6 {
        return None;
    }

    let record_count = usize::from(read_u16(table, 2)?);
    let strings_offset = usize::from(read_u16(table, 4)?);
    if record_count == 0 || record_count > 512 || strings_offset > table.len() {
        return None;
    }

    let mut best: Option<(u8, String)> = None;
    for index in 0..record_count {
        let record = 6usize.checked_add(index.checked_mul(12)?)?;
        if record + 12 > table.len() {
            break;
        }
        let platform = read_u16(table, record)?;
        let language = read_u16(table, record + 4)?;
        let name_id = read_u16(table, record + 6)?;
        let length = usize::from(read_u16(table, record + 8)?);
        let relative_offset = usize::from(read_u16(table, record + 10)?);
        if !matches!(name_id, 1 | 16) || length == 0 {
            continue;
        }
        let start = strings_offset.checked_add(relative_offset)?;
        let end = start.checked_add(length)?;
        let bytes = table.get(start..end)?;

        let platform_rank = match platform {
            3 => 4,
            0 => 3,
            1 => 2,
            _ => continue,
        };
        let family_rank = if name_id == 1 { 2 } else { 1 };
        let language_rank = if language == 0x0409 { 1 } else { 0 };
        let rank = platform_rank * 10 + family_rank * 2 + language_rank;

        let value = if platform == 1 {
            bytes.iter().map(|byte| char::from(*byte)).collect::<String>()
        } else {
            let words = bytes.chunks_exact(2)
                .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
                .collect::<Vec<_>>();
            String::from_utf16_lossy(&words)
        };
        let value = value.trim_matches('\0').trim().to_string();
        if value.is_empty() {
            continue;
        }
        if best.as_ref().is_none_or(|(best_rank, _)| rank > *best_rank) {
            best = Some((rank, value));
        }
    }
    best.map(|(_, name)| name)
}

#[cfg(windows)]
mod gdi {
    use std::ffi::c_void;

    #[repr(C)]
    struct LogFontW {
        lf_height: i32,
        lf_width: i32,
        lf_escapement: i32,
        lf_orientation: i32,
        lf_weight: i32,
        lf_italic: u8,
        lf_underline: u8,
        lf_strike_out: u8,
        lf_char_set: u8,
        lf_out_precision: u8,
        lf_clip_precision: u8,
        lf_quality: u8,
        lf_pitch_and_family: u8,
        lf_face_name: [u16; 32],
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetDC(hwnd: *mut c_void) -> *mut c_void;
        fn ReleaseDC(hwnd: *mut c_void, hdc: *mut c_void) -> i32;
    }

    type FontEnumProc = Option<
        unsafe extern "system" fn(*const c_void, *const c_void, u32, isize) -> i32,
    >;

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn EnumFontFamiliesExW(
            hdc: *mut c_void,
            logfont: *const LogFontW,
            callback: FontEnumProc,
            lparam: isize,
            flags: u32,
        ) -> i32;
    }

    unsafe extern "system" fn collect_font(
        font: *const c_void,
        _text_metric: *const c_void,
        _font_type: u32,
        lparam: isize,
    ) -> i32 {
        if font.is_null() || lparam == 0 {
            return 1;
        }
        // ENUMLOGFONTEXW begins with LOGFONTW, including the face name and lfWeight.
        let logfont = unsafe { &*(font.cast::<LogFontW>()) };
        let end = logfont.lf_face_name.iter()
            .position(|character| *character == 0)
            .unwrap_or(logfont.lf_face_name.len());
        let name = String::from_utf16_lossy(&logfont.lf_face_name[..end]);
        if !name.trim().is_empty() {
            let weight = if (1..=1000).contains(&logfont.lf_weight) {
                logfont.lf_weight
            } else {
                400
            };
            let output = unsafe { &mut *(lparam as *mut Vec<(String, i32)>) };
            output.push((name, weight));
        }
        1
    }

    pub fn installed_font_faces() -> Vec<(String, i32)> {
        let hdc = unsafe { GetDC(std::ptr::null_mut()) };
        if hdc.is_null() {
            return Vec::new();
        }

        let mut logfont: LogFontW = unsafe { std::mem::zeroed() };
        logfont.lf_char_set = 1; // DEFAULT_CHARSET
        let mut output = Vec::new();
        unsafe {
            EnumFontFamiliesExW(
                hdc,
                &logfont,
                Some(collect_font),
                (&mut output as *mut Vec<(String, i32)>) as isize,
                0,
            );
            ReleaseDC(std::ptr::null_mut(), hdc);
        }
        output
    }
}

#[cfg(not(windows))]
mod gdi {
    pub fn installed_font_faces() -> Vec<(String, i32)> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_regular_face_exposes_regular_and_simulated_bold() {
        let weights = BTreeSet::from([400]);
        assert_eq!(profile_from_weights(weights).0, vec![400, 700]);
    }

    #[test]
    fn multiple_real_faces_keep_their_available_weights() {
        let weights = BTreeSet::from([300, 400, 700]);
        assert_eq!(profile_from_weights(weights).0, vec![300, 400, 700]);
    }

    #[test]
    fn normalizes_font_weight_classes_to_supported_steps() {
        assert_eq!(normalize_weight(410), 400);
        assert_eq!(normalize_weight(690), 700);
    }
}

fn profile_from_weights(real_weights: BTreeSet<i32>) -> (Vec<i32>, String) {
    if real_weights.is_empty() || (real_weights.len() == 1 && real_weights.contains(&400)) {
        return (
            vec![400, 700],
            "Regular only · 700 uses simulated bold for this font.".to_string(),
        );
    }
    let options = real_weights.iter().copied().collect::<Vec<_>>();
    let description = format!(
        "Font faces detected: {}.",
        options.iter().map(i32::to_string).collect::<Vec<_>>().join(" · ")
    );
    (options, description)
}
