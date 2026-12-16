#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bridge;
mod config;

use std::{cell::RefCell, rc::Rc, time::Duration};

use chrono::Local;
use slint::{ComponentHandle, Timer, TimerMode};

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = MainWindow::new()?;
    let skin = config::SkinConfig::discover();
    let initial = skin.as_ref().map(config::SkinConfig::read_settings);
    let bridge = Rc::new(RefCell::new(bridge::RainmeterBridge::new(skin.clone())));

    let (clock_size, color) = initial
        .map(|settings| (settings.clock_size, settings.glass_rgb))
        .unwrap_or((195.0, (185, 232, 255)));
    let color_hex = format!("#{:02X}{:02X}{:02X}", color.0, color.1, color.2);
    ui.set_clock_size(clock_size);
    ui.set_color_hex(color_hex.into());
    ui.set_preview_color(slint::Color::from_rgb_u8(color.0, color.1, color.2));
    ui.set_preview_time(Local::now().format("%H:%M").to_string().into());

    let rainmeter_running = bridge.borrow().detected();
    let skin_found = skin.is_some();
    ui.set_is_connected(rainmeter_running && skin_found);
    if rainmeter_running && skin_found {
        ui.set_connection_status("Rainmeter detected".into());
        ui.set_connection_detail("StretchedClock was found. Reconnect loads the clock and enables live controls.".into());
        ui.set_footer_status("Ready · Existing Rainmeter settings loaded".into());
    } else if !rainmeter_running {
        ui.set_connection_status("Rainmeter not running".into());
        ui.set_connection_detail("Start Rainmeter first. This app stays independent and does not run in the background.".into());
        ui.set_footer_status("Waiting for Rainmeter".into());
    } else {
        ui.set_connection_status("Clock skin not found".into());
        ui.set_connection_detail("Install the StretchedClock folder into Documents\\Rainmeter\\Skins, then choose Reconnect.".into());
        ui.set_footer_status("Rainmeter found · StretchedClock folder missing".into());
    }

    {
        let bridge = bridge.clone();
        let ui_weak = ui.as_weak();
        ui.on_size_preview(move |value| {
            let value = value.round().clamp(110.0, 320.0) as u16;
            let result = bridge.borrow().preview_clock_size(value);
            if let Some(ui) = ui_weak.upgrade() {
                match result {
                    Ok(()) => ui.set_footer_status(format!("Previewing clock size · {value} px").into()),
                    Err(error) => ui.set_footer_status(error.into()),
                }
            }
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_size_commit(move |value| {
            let value = value.round().clamp(110.0, 320.0) as u16;
            let Some(skin) = skin.as_ref() else { return };
            match skin.persist_value("ClockSize", &value.to_string()) {
                Ok(()) => {
                    let _ = bridge.borrow().preview_clock_size(value);
                    if let Some(ui) = ui_weak.upgrade() {
                        ui.set_footer_status(format!("Clock size saved · {value} px").into());
                    }
                }
                Err(error) => {
                    if let Some(ui) = ui_weak.upgrade() {
                        ui.set_footer_status(format!("Could not save clock size: {error}").into());
                    }
                }
            }
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_apply_color(move |raw| {
            let Some(rgb) = parse_hex_color(&raw) else {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_footer_status("Enter a valid HEX colour, for example #B9E8FF.".into());
                }
                return;
            };
            let hex = format!("#{:02X}{:02X}{:02X}", rgb.0, rgb.1, rgb.2);
            if let Some(skin) = skin.as_ref() {
                let values = vec![
                    ("GlassHex".to_string(), hex.clone()),
                    ("GlassR".to_string(), rgb.0.to_string()),
                    ("GlassG".to_string(), rgb.1.to_string()),
                    ("GlassB".to_string(), rgb.2.to_string()),
                ];
                let save_error = skin.persist_values(&values).err().map(|error| error.to_string());
                let result = bridge.borrow().preview_color(&hex, rgb);
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_color_hex(hex.into());
                    ui.set_preview_color(slint::Color::from_rgb_u8(rgb.0, rgb.1, rgb.2));
                    match (save_error, result) {
                        (None, Ok(())) => ui.set_footer_status("Clock colour applied and saved.".into()),
                        (Some(error), _) => ui.set_footer_status(format!("Colour applied; saving failed: {error}").into()),
                        (None, Err(error)) => ui.set_footer_status(format!("Colour saved; Rainmeter update pending: {error}").into()),
                    }
                }
            } else if let Some(ui) = ui_weak.upgrade() {
                ui.set_footer_status("StretchedClock skin folder not found. Colour was not saved.".into());
            }
        });
    }

    {
        let bridge = bridge.clone();
        let ui_weak = ui.as_weak();
        ui.on_reconnect(move || {
            let result = bridge.borrow().connect_or_load();
            if let Some(ui) = ui_weak.upgrade() {
                match result {
                    Ok(()) => {
                        ui.set_is_connected(true);
                        ui.set_connection_status("Clock load command sent".into());
                        ui.set_connection_detail("Rainmeter received the command to activate StretchedClock. Try the size and colour controls.".into());
                        ui.set_footer_status("Connected · Rainmeter activation requested".into());
                    }
                    Err(error) => {
                        ui.set_is_connected(false);
                        ui.set_connection_status("Connection needs attention".into());
                        ui.set_connection_detail(error.clone().into());
                        ui.set_footer_status(error.into());
                    }
                }
            }
        });
    }

    // Keep the About window alive for the full lifetime of the main window.
    // The callback stores only a weak handle so it does not create a reference cycle.
    let _about_dialog = AboutDialog::new()?;
    let about_weak = _about_dialog.as_weak();
    ui.on_about_slint(move || {
        if let Some(about) = about_weak.upgrade() {
            let _ = about.show();
        }
    });

    let timer = Timer::default();
    let ui_weak = ui.as_weak();
    timer.start(TimerMode::Repeated, Duration::from_secs(1), move || {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_preview_time(Local::now().format("%H:%M").to_string().into());
        }
    });

    ui.run()?;
    Ok(())
}

fn parse_hex_color(raw: &str) -> Option<(u8, u8, u8)> {
    let value = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    if value.len() != 6 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let red = u8::from_str_radix(&value[0..2], 16).ok()?;
    let green = u8::from_str_radix(&value[2..4], 16).ok()?;
    let blue = u8::from_str_radix(&value[4..6], 16).ok()?;
    Some((red, green, blue))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_with_or_without_hash() {
        assert_eq!(parse_hex_color("#B9E8FF"), Some((185, 232, 255)));
        assert_eq!(parse_hex_color("B9E8FF"), Some((185, 232, 255)));
    }

    #[test]
    fn rejects_invalid_hex() {
        assert_eq!(parse_hex_color("#GG0000"), None);
        assert_eq!(parse_hex_color("#12345"), None);
    }
}
