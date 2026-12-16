use crate::config::SkinConfig;

#[derive(Debug, Clone)]
pub struct RainmeterBridge {
    skin: Option<SkinConfig>,
}

impl RainmeterBridge {
    pub fn new(skin: Option<SkinConfig>) -> Self {
        Self { skin }
    }

    pub fn detected(&self) -> bool {
        platform::rainmeter_window().is_some()
    }

    pub fn connect_or_load(&self) -> Result<(), String> {
        self.skin.as_ref().ok_or_else(|| {
            "StretchedClock skin folder was not found. Install the skin in your Rainmeter Skins folder, then choose Reconnect.".to_string()
        })?;
        if !self.detected() {
            return Err("Rainmeter is not running. Start Rainmeter, then choose Reconnect.".to_string());
        }
        platform::send_bang("[!ActivateConfig \"StretchedClock\" \"Stretched Clock.ini\"]")
    }

    pub fn preview_clock_size(&self, size: u16) -> Result<(), String> {
        ensure_skin(&self.skin)?;
        platform::send_bang(&format!(
            "[!SetVariable \"ClockSize\" \"{size}\" \"StretchedClock\"][!UpdateMeter \"MeterClock\" \"StretchedClock\"][!Redraw \"StretchedClock\"]"
        ))
    }

    pub fn preview_color(&self, hex: &str, rgb: (u8, u8, u8)) -> Result<(), String> {
        ensure_skin(&self.skin)?;
        platform::send_bang(&format!(
            "[!SetVariable \"GlassHex\" \"{hex}\" \"StretchedClock\"][!SetVariable \"GlassR\" \"{}\" \"StretchedClock\"][!SetVariable \"GlassG\" \"{}\" \"StretchedClock\"][!SetVariable \"GlassB\" \"{}\" \"StretchedClock\"][!CommandMeasure \"MeasureGlassEngine\" \"ReloadVars()\" \"StretchedClock\"][!Redraw \"StretchedClock\"]",
            rgb.0, rgb.1, rgb.2
        ))
    }

    /// Apply a validated group of existing Rainmeter variables and refresh only the affected measures/meters.
    pub fn preview_variables(
        &self,
        values: &[(String, String)],
        meters: &[&str],
    ) -> Result<(), String> {
        ensure_skin(&self.skin)?;
        let mut command = String::new();
        for (key, value) in values {
            if key.is_empty() || !key.chars().all(|ch| ch.is_ascii_alphanumeric()) {
                return Err("A setting key contained unsupported characters.".to_string());
            }
            if value.contains('"') || value.contains('[') || value.contains(']')
                || value.contains('\r') || value.contains('\n')
            {
                return Err("A setting value contained unsupported Rainmeter command characters.".to_string());
            }
            command.push_str(&format!(
                "[!SetVariable \"{key}\" \"{value}\" \"StretchedClock\"]"
            ));
        }
        for (key, _) in values {
            match key.as_str() {
                "TimeFormat" => command.push_str(
                    "[!UpdateMeasure \"MeasureTime\" \"StretchedClock\"]"
                ),
                "DateFormat" => command.push_str(
                    "[!UpdateMeasure \"MeasureDate\" \"StretchedClock\"]"
                ),
                _ => {}
            }
        }
        for meter in meters {
            if meter.is_empty() || !meter.chars().all(|ch| ch.is_ascii_alphanumeric()) {
                return Err("A meter name contained unsupported characters.".to_string());
            }
            command.push_str(&format!(
                "[!UpdateMeter \"{meter}\" \"StretchedClock\"]"
            ));
        }
        command.push_str("[!Redraw \"StretchedClock\"]");
        platform::send_bang(&command)
    }

    /// Send the five existing LiquidGlass.lua controls to Rainmeter without writing to disk.
    pub fn preview_glass_settings(
        &self,
        clarity: u8,
        gloss: u8,
        warmth: u8,
        light_angle: u8,
        sheen_power: u8,
    ) -> Result<(), String> {
        ensure_skin(&self.skin)?;
        let values = [
            ("GlassClarity", clarity.min(100).to_string()),
            ("GlassGloss", gloss.min(100).to_string()),
            ("GlassWarmth", warmth.min(100).to_string()),
            ("LightAngle", light_angle.min(180).to_string()),
            ("SheenPower", sheen_power.min(100).to_string()),
        ];
        let mut commands = String::new();
        for (key, value) in values {
            commands.push_str(&format!(
                "[!SetVariable \"{key}\" \"{value}\" \"StretchedClock\"]"
            ));
        }
        commands.push_str(
            "[!CommandMeasure \"MeasureGlassEngine\" \"ReloadVars()\" \"StretchedClock\"][!Redraw \"StretchedClock\"]",
        );
        platform::send_bang(&commands)
    }
}

fn ensure_skin(skin: &Option<SkinConfig>) -> Result<(), String> {
    if skin.is_none() {
        Err("StretchedClock skin folder was not found. Install the skin in your Rainmeter Skins folder.".to_string())
    } else {
        Ok(())
    }
}

#[cfg(windows)]
mod platform {
    use std::{ffi::c_void, mem::size_of};
    use windows_sys::Win32::{
        Foundation::HWND,
        UI::WindowsAndMessaging::{FindWindowW, SendMessageW, WM_COPYDATA},
    };

    pub fn rainmeter_window() -> Option<HWND> {
        let class_name: Vec<u16> = "DummyRainWClass".encode_utf16().chain(Some(0)).collect();
        let hwnd = unsafe { FindWindowW(class_name.as_ptr(), std::ptr::null()) };
        if hwnd.is_null() { None } else { Some(hwnd) }
    }

    #[repr(C)]
    struct CopyDataStruct {
        dw_data: usize,
        cb_data: u32,
        lp_data: *mut c_void,
    }

    pub fn send_bang(command: &str) -> Result<(), String> {
        let hwnd = rainmeter_window().ok_or_else(|| "Rainmeter is not running.".to_string())?;
        let mut wide: Vec<u16> = command.encode_utf16().collect();
        wide.push(0);
        let data = CopyDataStruct {
            dw_data: 1,
            cb_data: (wide.len() * size_of::<u16>()) as u32,
            lp_data: wide.as_mut_ptr().cast::<c_void>(),
        };
        // Rainmeter handles WM_COPYDATA synchronously. Keep the payload alive for the full call.
        unsafe {
            SendMessageW(hwnd, WM_COPYDATA, 0, (&data as *const CopyDataStruct) as isize);
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod platform {
    pub fn rainmeter_window() -> Option<*mut std::ffi::c_void> { None }
    pub fn send_bang(_command: &str) -> Result<(), String> {
        Err("The Rainmeter bridge is available on Windows only.".to_string())
    }
}
