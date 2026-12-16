#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bridge;
mod config;

use std::{cell::RefCell, rc::Rc, time::Duration};

use chrono::Local;
use slint::{ComponentHandle, Image, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode};

slint::include_modules!();

#[derive(Debug, Clone, Copy)]
struct HsvColor {
    hue: f32,
    saturation: f32,
    value: f32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = MainWindow::new()?;
    let skin = config::SkinConfig::discover();
    let initial = skin.as_ref().map(config::SkinConfig::read_settings);
    let bridge = Rc::new(RefCell::new(bridge::RainmeterBridge::new(skin.clone())));

    let settings = initial.unwrap_or(config::InitialSettings {
        clock_size: 195.0,
        glass_rgb: (185, 232, 255),
        glass_clarity: 38,
        glass_gloss: 82,
        glass_warmth: 65,
        light_angle: 65,
        sheen_power: 55,
    });

    let hsv_state = Rc::new(RefCell::new(rgb_to_hsv(settings.glass_rgb)));
    ui.set_clock_size(settings.clock_size);
    ui.set_preview_time(Local::now().format("%H:%M").to_string().into());
    ui.set_glass_clarity(f32::from(settings.glass_clarity));
    ui.set_glass_gloss(f32::from(settings.glass_gloss));
    ui.set_glass_warmth(f32::from(settings.glass_warmth));
    ui.set_light_angle(f32::from(settings.light_angle));
    ui.set_sheen_power(f32::from(settings.sheen_power));
    ui.set_wheel_image(generate_color_wheel());
    update_color_ui(&ui, *hsv_state.borrow());

    let rainmeter_running = bridge.borrow().detected();
    let skin_found = skin.is_some();
    ui.set_is_connected(rainmeter_running && skin_found);
    if rainmeter_running && skin_found {
        ui.set_connection_status("Rainmeter detected".into());
        ui.set_connection_detail("StretchedClock is connected. Changes preview live and are retained by Rainmeter.".into());
        ui.set_footer_status("Connected · Existing clock settings loaded".into());
    } else if !rainmeter_running {
        ui.set_connection_status("Rainmeter not running".into());
        ui.set_connection_detail("Start Rainmeter first. Orrune Studio runs only while this window is open.".into());
        ui.set_footer_status("Waiting for Rainmeter".into());
    } else {
        ui.set_connection_status("Clock skin not found".into());
        ui.set_connection_detail("Install the StretchedClock folder into your Rainmeter Skins folder, then choose Reconnect.".into());
        ui.set_footer_status("Rainmeter found · StretchedClock folder missing".into());
    }

    {
        let ui_weak = ui.as_weak();
        ui.on_page_selected(move |page| {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_active_page(page);
            }
        });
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
                        ui.set_footer_status(format!("Clock size retained by Rainmeter · {value} px").into());
                    }
                }
                Err(error) => {
                    if let Some(ui) = ui_weak.upgrade() {
                        ui.set_footer_status(format!("Could not write clock size: {error}").into());
                    }
                }
            }
        });
    }

    // HEX apply is shared by the overview shortcut and the full Appearance editor.
    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let hsv_state = hsv_state.clone();
        let ui_weak = ui.as_weak();
        ui.on_apply_color(move |raw| {
            let Some(rgb) = parse_hex_color(&raw) else {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_footer_status("Enter a valid HEX colour, for example #B9E8FF.".into());
                }
                return;
            };
            let hsv = rgb_to_hsv(rgb);
            *hsv_state.borrow_mut() = hsv;
            apply_tint(&bridge, &skin, rgb, true, &ui_weak);
            if let Some(ui) = ui_weak.upgrade() {
                update_color_ui(&ui, hsv);
            }
        });
    }

    // Numeric RGB inputs
    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let hsv_state = hsv_state.clone();
        let ui_weak = ui.as_weak();
        ui.on_apply_rgb(move |red, green, blue| {
            let parsed = (red.trim().parse::<u8>(), green.trim().parse::<u8>(), blue.trim().parse::<u8>());
            let (Ok(red), Ok(green), Ok(blue)) = parsed else {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_footer_status("RGB channels must be whole numbers from 0 to 255.".into());
                }
                return;
            };
            let rgb = (red, green, blue);
            let hsv = rgb_to_hsv(rgb);
            *hsv_state.borrow_mut() = hsv;
            apply_tint(&bridge, &skin, rgb, true, &ui_weak);
            if let Some(ui) = ui_weak.upgrade() {
                update_color_ui(&ui, hsv);
            }
        });
    }

    // Dragging the HSV wheel previews immediately; clicking/releasing persists the selected tint.
    {
        let bridge = bridge.clone();
        let hsv_state = hsv_state.clone();
        let ui_weak = ui.as_weak();
        ui.on_wheel_changed(move |x, y| {
            let mut state = hsv_state.borrow_mut();
            let (hue, saturation) = wheel_point_to_hs(x, y);
            state.hue = hue;
            state.saturation = saturation;
            let hsv = *state;
            drop(state);
            let rgb = hsv_to_rgb(hsv);
            let result = bridge.borrow().preview_color(&format_hex(rgb), rgb);
            if let Some(ui) = ui_weak.upgrade() {
                update_color_ui(&ui, hsv);
                match result {
                    Ok(()) => ui.set_footer_status(format!("Previewing tint · {}", format_hex(rgb)).into()),
                    Err(error) => ui.set_footer_status(error.into()),
                }
            }
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let hsv_state = hsv_state.clone();
        let ui_weak = ui.as_weak();
        ui.on_wheel_committed(move || {
            let rgb = hsv_to_rgb(*hsv_state.borrow());
            apply_tint(&bridge, &skin, rgb, true, &ui_weak);
        });
    }

    // Brightness is the value channel of HSV, not a second colour tint variable.
    {
        let bridge = bridge.clone();
        let hsv_state = hsv_state.clone();
        let ui_weak = ui.as_weak();
        ui.on_brightness_preview(move |value| {
            let mut state = hsv_state.borrow_mut();
            state.value = (value / 100.0).clamp(0.0, 1.0);
            let hsv = *state;
            drop(state);
            let rgb = hsv_to_rgb(hsv);
            let result = bridge.borrow().preview_color(&format_hex(rgb), rgb);
            if let Some(ui) = ui_weak.upgrade() {
                update_color_ui(&ui, hsv);
                if let Err(error) = result {
                    ui.set_footer_status(error.into());
                }
            }
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let hsv_state = hsv_state.clone();
        let ui_weak = ui.as_weak();
        ui.on_brightness_commit(move |value| {
            hsv_state.borrow_mut().value = (value / 100.0).clamp(0.0, 1.0);
            let rgb = hsv_to_rgb(*hsv_state.borrow());
            apply_tint(&bridge, &skin, rgb, true, &ui_weak);
        });
    }

    // The Appearance sliders drive the five existing parameters already consumed by LiquidGlass.lua.
    {
        let bridge = bridge.clone();
        let ui_weak = ui.as_weak();
        ui.on_glass_preview(move |clarity, gloss, warmth, angle, sheen| {
            let values = clamp_glass_values(clarity, gloss, warmth, angle, sheen);
            let result = bridge.borrow().preview_glass_settings(values.0, values.1, values.2, values.3, values.4);
            if let Some(ui) = ui_weak.upgrade() {
                match result {
                    Ok(()) => ui.set_footer_status("Previewing glass material and lighting".into()),
                    Err(error) => ui.set_footer_status(error.into()),
                }
            }
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_glass_commit(move |clarity, gloss, warmth, angle, sheen| {
            let values = clamp_glass_values(clarity, gloss, warmth, angle, sheen);
            let updates = vec![
                ("GlassClarity".to_string(), values.0.to_string()),
                ("GlassGloss".to_string(), values.1.to_string()),
                ("GlassWarmth".to_string(), values.2.to_string()),
                ("LightAngle".to_string(), values.3.to_string()),
                ("SheenPower".to_string(), values.4.to_string()),
            ];
            let persist_result = skin.as_ref().ok_or_else(|| "StretchedClock skin folder was not found.".to_string())
                .and_then(|skin| skin.persist_values(&updates).map_err(|error| error.to_string()));
            let preview_result = bridge.borrow().preview_glass_settings(values.0, values.1, values.2, values.3, values.4);
            if let Some(ui) = ui_weak.upgrade() {
                match (persist_result, preview_result) {
                    (Ok(()), Ok(())) => ui.set_footer_status("Glass settings retained by Rainmeter".into()),
                    (Err(error), _) => ui.set_footer_status(format!("Preview updated; settings file write failed: {error}").into()),
                    (Ok(()), Err(error)) => ui.set_footer_status(format!("Settings retained; Rainmeter update failed: {error}").into()),
                }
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
                        ui.set_connection_status("Rainmeter detected".into());
                        ui.set_connection_detail("Rainmeter received the command to activate StretchedClock.".into());
                        ui.set_footer_status("Connected · StretchedClock activation requested".into());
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

fn generate_color_wheel() -> Image {
    const SIZE: u32 = 256;
    let center = (SIZE as f32 - 1.0) / 2.0;
    let radius = center - 2.0;
    let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(SIZE, SIZE);
    let pixels = buffer.make_mut_slice();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = (x as f32 - center) / radius;
            let dy = (y as f32 - center) / radius;
            let distance = (dx * dx + dy * dy).sqrt();
            let index = (y * SIZE + x) as usize;
            if distance > 1.0 {
                pixels[index] = Rgba8Pixel { r: 0, g: 0, b: 0, a: 0 };
                continue;
            }
            let hue = dy.atan2(dx).to_degrees().rem_euclid(360.0);
            let rgb = hsv_to_rgb(HsvColor { hue, saturation: distance, value: 1.0 });
            pixels[index] = Rgba8Pixel { r: rgb.0, g: rgb.1, b: rgb.2, a: 255 };
        }
    }
    Image::from_rgba8(buffer)
}

fn wheel_point_to_hs(x: f32, y: f32) -> (f32, f32) {
    let dx = (x.clamp(0.0, 1.0) - 0.5) * 2.0;
    let dy = (y.clamp(0.0, 1.0) - 0.5) * 2.0;
    let distance = (dx * dx + dy * dy).sqrt().min(1.0);
    (dy.atan2(dx).to_degrees().rem_euclid(360.0), distance)
}

fn hsv_to_rgb(hsv: HsvColor) -> (u8, u8, u8) {
    let hue = hsv.hue.rem_euclid(360.0);
    let saturation = hsv.saturation.clamp(0.0, 1.0);
    let value = hsv.value.clamp(0.0, 1.0);
    let chroma = value * saturation;
    let section = hue / 60.0;
    let x = chroma * (1.0 - (section.rem_euclid(2.0) - 1.0).abs());
    let (r1, g1, b1) = match section as u8 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    let match_value = value - chroma;
    (
        ((r1 + match_value) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + match_value) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + match_value) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

fn rgb_to_hsv(rgb: (u8, u8, u8)) -> HsvColor {
    let (r, g, b) = (rgb.0 as f32 / 255.0, rgb.1 as f32 / 255.0, rgb.2 as f32 / 255.0);
    let maximum = r.max(g).max(b);
    let minimum = r.min(g).min(b);
    let delta = maximum - minimum;
    let hue = if delta == 0.0 {
        0.0
    } else if maximum == r {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if maximum == g {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    HsvColor {
        hue: hue.rem_euclid(360.0),
        saturation: if maximum == 0.0 { 0.0 } else { delta / maximum },
        value: maximum,
    }
}

fn update_color_ui(ui: &MainWindow, hsv: HsvColor) {
    let rgb = hsv_to_rgb(hsv);
    ui.set_color_hex(format_hex(rgb).into());
    ui.set_color_r_text(rgb.0.to_string().into());
    ui.set_color_g_text(rgb.1.to_string().into());
    ui.set_color_b_text(rgb.2.to_string().into());
    ui.set_preview_color(slint::Color::from_rgb_u8(rgb.0, rgb.1, rgb.2));
    ui.set_color_brightness(hsv.value * 100.0);
    let radians = hsv.hue.to_radians();
    ui.set_color_marker_x(0.5 + hsv.saturation * radians.cos() * 0.5);
    ui.set_color_marker_y(0.5 + hsv.saturation * radians.sin() * 0.5);
}

fn apply_tint(
    bridge: &Rc<RefCell<bridge::RainmeterBridge>>,
    skin: &Option<config::SkinConfig>,
    rgb: (u8, u8, u8),
    persist: bool,
    ui_weak: &slint::Weak<MainWindow>,
) {
    let hex = format_hex(rgb);
    let updates = vec![
        ("GlassHex".to_string(), hex.clone()),
        ("GlassR".to_string(), rgb.0.to_string()),
        ("GlassG".to_string(), rgb.1.to_string()),
        ("GlassB".to_string(), rgb.2.to_string()),
    ];
    let save_result = if persist {
        skin.as_ref()
            .ok_or_else(|| "StretchedClock skin folder was not found.".to_string())
            .and_then(|skin| skin.persist_values(&updates).map_err(|error| error.to_string()))
    } else {
        Ok(())
    };
    let preview_result = bridge.borrow().preview_color(&hex, rgb);
    if let Some(ui) = ui_weak.upgrade() {
        match (save_result, preview_result) {
            (Ok(()), Ok(())) if persist => ui.set_footer_status(format!("Tint applied · {hex} · retained by Rainmeter").into()),
            (Ok(()), Ok(())) => ui.set_footer_status(format!("Previewing tint · {hex}").into()),
            (Err(error), _) => ui.set_footer_status(format!("Tint previewed; settings file write failed: {error}").into()),
            (Ok(()), Err(error)) => ui.set_footer_status(format!("Tint retained; Rainmeter update failed: {error}").into()),
        }
    }
}

fn clamp_glass_values(clarity: f32, gloss: f32, warmth: f32, angle: f32, sheen: f32) -> (u8, u8, u8, u8, u8) {
    (
        clarity.round().clamp(0.0, 100.0) as u8,
        gloss.round().clamp(0.0, 100.0) as u8,
        warmth.round().clamp(0.0, 100.0) as u8,
        angle.round().clamp(0.0, 180.0) as u8,
        sheen.round().clamp(0.0, 100.0) as u8,
    )
}

fn format_hex(rgb: (u8, u8, u8)) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb.0, rgb.1, rgb.2)
}

fn parse_hex_color(raw: &str) -> Option<(u8, u8, u8)> {
    let value = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    if value.len() != 6 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    Some((
        u8::from_str_radix(&value[0..2], 16).ok()?,
        u8::from_str_radix(&value[2..4], 16).ok()?,
        u8::from_str_radix(&value[4..6], 16).ok()?,
    ))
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

    #[test]
    fn hsv_round_trip_preserves_rgb() {
        for rgb in [(185, 232, 255), (255, 0, 0), (0, 255, 0), (12, 45, 210), (255, 255, 255)] {
            let hsv = rgb_to_hsv(rgb);
            let result = hsv_to_rgb(hsv);
            assert!((i16::from(rgb.0) - i16::from(result.0)).abs() <= 1);
            assert!((i16::from(rgb.1) - i16::from(result.1)).abs() <= 1);
            assert!((i16::from(rgb.2) - i16::from(result.2)).abs() <= 1);
        }
    }

    #[test]
    fn wheel_selection_clamps_to_the_circle() {
        let (hue, saturation) = wheel_point_to_hs(1.2, 0.5);
        assert!((hue - 0.0).abs() < 0.01);
        assert!((saturation - 1.0).abs() < 0.01);
    }

    #[test]
    fn glass_controls_are_clamped_to_supported_ranges() {
        assert_eq!(clamp_glass_values(-5.0, 120.0, 60.0, 250.0, 25.0), (0, 100, 60, 180, 25));
    }
}
