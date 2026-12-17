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

    /// Returns true only when Rainmeter has loaded this exact skin config.
    pub fn skin_active(&self) -> bool {
        self.skin
            .as_ref()
            .is_some_and(|skin| platform::skin_active(&skin.rainmeter_config))
    }

    pub fn connect_or_load(&self) -> Result<(), String> {
        let skin = self.skin.as_ref().ok_or_else(|| {
            "Orrune skin folder was not found. Install Orrune in your Rainmeter Skins folder, then choose Reconnect.".to_string()
        })?;
        if !self.detected() {
            return Err("Rainmeter is not running. Start Rainmeter, then choose Reconnect.".to_string());
        }
        platform::send_bang(&format!(
            "[!ActivateConfig \"{}\" \"{}\"]",
            skin.rainmeter_config, skin.main_ini_file
        ))
    }

    pub fn preview_clock_size(&self, size: u16) -> Result<(), String> {
        let skin = ensure_skin(&self.skin)?;
        platform::send_bang(&format!(
            "[!SetVariable \"ClockSize\" \"{size}\" \"{}\"][!UpdateMeter \"MeterClock\" \"{}\"][!Redraw \"{}\"]",
            skin.rainmeter_config, skin.rainmeter_config, skin.rainmeter_config
        ))
    }

    pub fn preview_color(&self, hex: &str, rgb: (u8, u8, u8)) -> Result<(), String> {
        let skin = ensure_skin(&self.skin)?;
        platform::send_bang(&format!(
            "[!SetVariable \"GlassHex\" \"{hex}\" \"{config}\"][!SetVariable \"GlassR\" \"{r}\" \"{config}\"][!SetVariable \"GlassG\" \"{g}\" \"{config}\"][!SetVariable \"GlassB\" \"{b}\" \"{config}\"][!CommandMeasure \"MeasureGlassEngine\" \"ReloadVars()\" \"{config}\"][!Redraw \"{config}\"]",
            config = skin.rainmeter_config,
            r = rgb.0,
            g = rgb.1,
            b = rgb.2
        ))
    }

    /// Apply a validated group of existing Rainmeter variables and refresh only the affected measures/meters.
    pub fn preview_variables(
        &self,
        values: &[(String, String)],
        meters: &[&str],
    ) -> Result<(), String> {
        let skin = ensure_skin(&self.skin)?;
        let config = &skin.rainmeter_config;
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
                "[!SetVariable \"{key}\" \"{value}\" \"{config}\"]"
            ));
        }
        for (key, _) in values {
            match key.as_str() {
                "TimeFormat" => command.push_str(&format!(
                    "[!UpdateMeasure \"MeasureTime\" \"{config}\"]"
                )),
                "DateFormat" => command.push_str(&format!(
                    "[!UpdateMeasure \"MeasureDate\" \"{config}\"]"
                )),
                _ => {}
            }
        }
        let reload_glass_engine = values.iter().any(|(key, _)| {
            key.starts_with("Glass")
                || key.starts_with("Shadow")
                || key.starts_with("Sweep")
                || key == "LightAngle"
                || key == "SheenPower"
        });
        if reload_glass_engine {
            command.push_str(&format!(
                "[!CommandMeasure \"MeasureGlassEngine\" \"ReloadVars()\" \"{config}\"]"
            ));
        }
        if values.iter().any(|(key, _)| key == "GlassHex") {
            command.push_str(&format!(
                "[!CommandMeasure \"MeasureGlassEngine\" \"TriggerSweep()\" \"{config}\"]"
            ));
        }
        for meter in meters {
            if meter.is_empty() || !meter.chars().all(|ch| ch.is_ascii_alphanumeric()) {
                return Err("A meter name contained unsupported characters.".to_string());
            }
            command.push_str(&format!(
                "[!UpdateMeter \"{meter}\" \"{config}\"]"
            ));
        }
        command.push_str(&format!("[!Redraw \"{config}\"]"));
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
        let skin = ensure_skin(&self.skin)?;
        let config = &skin.rainmeter_config;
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
                "[!SetVariable \"{key}\" \"{value}\" \"{config}\"]"
            ));
        }
        commands.push_str(&format!(
            "[!CommandMeasure \"MeasureGlassEngine\" \"ReloadVars()\" \"{config}\"][!Redraw \"{config}\"]"
        ));
        platform::send_bang(&commands)
    }
}

fn ensure_skin(skin: &Option<SkinConfig>) -> Result<&SkinConfig, String> {
    skin.as_ref().ok_or_else(|| {
        "Orrune skin folder was not found. Install the skin in your Rainmeter Skins folder.".to_string()
    })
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

    /// Rainmeter query 5101 returns the active skin's HWND, or null when the config is not loaded.
    pub fn skin_active(config_name: &str) -> bool {
        let class_name: Vec<u16> = "RainmeterTrayClass".encode_utf16().chain(Some(0)).collect();
        let hwnd = unsafe { FindWindowW(class_name.as_ptr(), std::ptr::null()) };
        if hwnd.is_null() {
            return false;
        }
        let mut config: Vec<u16> = config_name.encode_utf16().chain(Some(0)).collect();
        let data = CopyDataStruct {
            dw_data: 5101,
            cb_data: (config.len() * size_of::<u16>()) as u32,
            lp_data: config.as_mut_ptr().cast::<c_void>(),
        };
        let active_window = unsafe {
            SendMessageW(hwnd, WM_COPYDATA, 0, (&data as *const CopyDataStruct) as isize)
        };
        active_window != 0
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
    pub fn skin_active(_config_name: &str) -> bool { false }
    pub fn send_bang(_command: &str) -> Result<(), String> {
        Err("The Rainmeter bridge is available on Windows only.".to_string())
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_skin_inactive_when_no_skin_is_configured() {
        let bridge = RainmeterBridge::new(None);
        assert!(!bridge.skin_active());
    }
}
