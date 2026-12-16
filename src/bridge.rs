use crate::config::SkinConfig;

#[derive(Debug, Clone)]
pub struct RainmeterBridge {
    skin: Option<SkinConfig>,
}

impl RainmeterBridge {
    pub fn new(skin: Option<SkinConfig>) -> Self {
        Self { skin }
    }

    pub fn skin(&self) -> Option<&SkinConfig> {
        self.skin.as_ref()
    }

    pub fn detected(&self) -> bool {
        platform::rainmeter_window().is_some()
    }

    pub fn connect_or_load(&self) -> Result<(), String> {
        let skin = self.skin.as_ref().ok_or_else(|| {
            "StretchedClock skin folder was not found. Install the skin in your Rainmeter\nSkins folder, then choose Reconnect.".to_string()
        })?;
        let _ = skin;
        if !self.detected() {
            return Err("Rainmeter is not running. Start Rainmeter, then choose Reconnect.".to_string());
        }
        platform::send_bang("[!ActivateConfig \"StretchedClock\" \"Stretched Clock.ini\"]")?;
        Ok(())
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
        let result = unsafe {
            SendMessageW(hwnd, WM_COPYDATA, 0, (&data as *const CopyDataStruct) as isize)
        };
        if result == 0 {
            // Rainmeter's documentation example sends the same message and does not rely on a
            // return value. A non-zero return is useful when available, but zero is not treated
            // as proof that the OS-level message itself failed.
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
