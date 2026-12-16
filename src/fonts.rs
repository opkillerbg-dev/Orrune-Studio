
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub fn available_fonts(skin_root: Option<&Path>, required: &[String]) -> Vec<String> {
    let mut by_folded_name = BTreeMap::<String, String>::new();

    #[cfg(windows)]
    for name in gdi::installed_fonts() {
        insert_name(&mut by_folded_name, name);
    }

    if let Some(root) = skin_root {
        let directory = root.join("@Resources").join("Fonts");
        if let Ok(entries) = fs::read_dir(directory) {
            for entry in entries.flatten() {
                let path = entry.path();
                let is_supported = path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf"));
                if !is_supported {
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

/// Reads a family name directly from a TrueType/OpenType name table.
fn read_sfnt_family(data: &[u8]) -> Option<String> {
    if data.len() < 12 {
        return None;
    }
    let table_count = usize::from(read_u16(data, 4)?);
    if table_count == 0 || table_count > 256 {
        return None;
    }

    let mut name_range = None;
    for index in 0..table_count {
        let record = 12usize.checked_add(index.checked_mul(16)?)?;
        if data.get(record..record + 4)? == b"name" {
            let offset = usize::try_from(read_u32(data, record + 8)?).ok()?;
            let length = usize::try_from(read_u32(data, record + 12)?).ok()?;
            let end = offset.checked_add(length)?;
            if end <= data.len() {
                name_range = Some(offset..end);
            }
            break;
        }
    }
    let table = data.get(name_range?)?;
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
        // ENUMLOGFONTEXW begins with LOGFONTW, so its first field is layout-compatible.
        let logfont = unsafe { &*(font.cast::<LogFontW>()) };
        let end = logfont.lf_face_name.iter()
            .position(|character| *character == 0)
            .unwrap_or(logfont.lf_face_name.len());
        let name = String::from_utf16_lossy(&logfont.lf_face_name[..end]);
        if !name.trim().is_empty() {
            let output = unsafe { &mut *(lparam as *mut Vec<String>) };
            output.push(name);
        }
        1
    }

    pub fn installed_fonts() -> Vec<String> {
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
                (&mut output as *mut Vec<String>) as isize,
                0,
            );
            ReleaseDC(std::ptr::null_mut(), hdc);
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_family_name_from_a_synthetic_name_table() {
        let family = "Test Font";
        let mut table = vec![0u8; 6 + 12 + family.encode_utf16().count() * 2];
        table[0..2].copy_from_slice(&0u16.to_be_bytes());
        table[2..4].copy_from_slice(&1u16.to_be_bytes());
        table[4..6].copy_from_slice(&18u16.to_be_bytes());
        table[6..8].copy_from_slice(&3u16.to_be_bytes());
        table[8..10].copy_from_slice(&1u16.to_be_bytes());
        table[10..12].copy_from_slice(&0x0409u16.to_be_bytes());
        table[12..14].copy_from_slice(&1u16.to_be_bytes());
        let encoded = family.encode_utf16().flat_map(|unit| unit.to_be_bytes()).collect::<Vec<_>>();
        table[14..16].copy_from_slice(&(encoded.len() as u16).to_be_bytes());
        table[16..18].copy_from_slice(&0u16.to_be_bytes());
        table[18..].copy_from_slice(&encoded);

        let mut sfnt = vec![0u8; 12 + 16 + table.len()];
        sfnt[0..4].copy_from_slice(&0x00010000u32.to_be_bytes());
        sfnt[4..6].copy_from_slice(&1u16.to_be_bytes());
        sfnt[12..16].copy_from_slice(b"name");
        sfnt[20..24].copy_from_slice(&28u32.to_be_bytes());
        sfnt[24..28].copy_from_slice(&(table.len() as u32).to_be_bytes());
        sfnt[28..].copy_from_slice(&table);
        assert_eq!(read_sfnt_family(&sfnt).as_deref(), Some("Test Font"));
    }
}
