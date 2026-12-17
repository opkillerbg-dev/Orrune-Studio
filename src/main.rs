#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bridge;
mod config;
mod fonts;
mod studio_settings;

use std::{cell::{Cell, RefCell}, rc::Rc, time::Duration};

use chrono::Local;
use slint::{ComponentHandle, Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, Timer, TimerMode, VecModel};

slint::include_modules!();

#[derive(Debug, Clone, Copy)]
struct HsvColor {
    hue: f32,
    saturation: f32,
    value: f32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let skin = config::SkinConfig::discover();
    let font_registration = fonts::register_fonts_for_slint(
        skin.as_ref().map(|skin| skin.root.as_path()),
    );
    let ui = MainWindow::new()?;
    let selected_studio_theme = studio_settings::load_theme();
    apply_studio_theme(&ui, selected_studio_theme);
    let initial = skin.as_ref().map(config::SkinConfig::read_settings);
    let bridge = Rc::new(RefCell::new(bridge::RainmeterBridge::new(skin.clone())));

    let settings = initial.unwrap_or(config::InitialSettings {
        clock_size: 195.0,
        glass_rgb: (185, 232, 255),
        glass_enabled: true,
        date_rgb: (255, 249, 239),
        glass_clarity: 38,
        glass_gloss: 82,
        glass_warmth: 65,
        light_angle: 65,
        sheen_power: 55,
        clock_font: "Turb0lence Expanded".to_string(),
        date_font: "Segoe UI".to_string(),
        date_size: 12.0,
        clock_font_weight: 400,
        date_font_weight: 600,
        clock_character_spacing: 2.0,
        date_character_spacing: 2.4,
        time_format: "%#I:%M".to_string(),
        date_format: "%A, %B %#d".to_string(),
        date_case: "Upper".to_string(),
        show_date: true,
        layout_x: 550,
        layout_y: 68,
        layout_alignment: "Center".to_string(),
        date_gap: 26,
        shadow_enabled: true,
        shadow_opacity: 100,
        shadow_blur: 20,
        shadow_distance: 10,
        shadow_angle: 79,
        sweep_enabled: true,
        sweep_duration: 1.5,
    });

    let hsv_state = Rc::new(RefCell::new(rgb_to_hsv(settings.glass_rgb)));
    let skin_root = skin.as_ref().map(|skin| skin.root.clone());
    let required_fonts = vec![settings.clock_font.clone(), settings.date_font.clone()];
    let font_catalog = Rc::new(fonts::available_fonts(
        skin_root.as_deref(),
        &required_fonts,
    ));
    ui.set_font_options(ModelRc::new(VecModel::from(
        font_catalog.iter().map(|name| SharedString::from(name.as_str())).collect::<Vec<_>>()
    )));
    ui.set_font_count(font_catalog.len() as i32);
    ui.set_visible_font_count(font_catalog.len() as i32);
    ui.set_font_target("Clock".into());
    ui.set_clock_font(settings.clock_font.clone().into());
    ui.set_date_font(settings.date_font.clone().into());
    ui.set_current_font(settings.clock_font.clone().into());
    let clock_weight = update_font_weight_ui(
        &ui, skin_root.as_deref(), &settings.clock_font, settings.clock_font_weight,
    );
    let date_weight = font_weight_for_family(
        skin_root.as_deref(), &settings.date_font, settings.date_font_weight,
    );
    ui.set_clock_font_weight(clock_weight);
    ui.set_date_font_weight(date_weight);
    ui.set_font_weight(clock_weight);
    ui.set_date_size(settings.date_size);
    ui.set_clock_tracking(settings.clock_character_spacing);
    ui.set_date_tracking(settings.date_character_spacing);
    ui.set_font_tracking(settings.clock_character_spacing);
    ui.set_time_format(time_format_label(&settings.time_format).into());
    ui.set_date_format(date_format_label(&settings.date_format).into());
    ui.set_date_case(settings.date_case.clone().into());
    ui.set_show_date(settings.show_date);
    ui.set_layout_x(settings.layout_x as f32);
    ui.set_layout_y(settings.layout_y as f32);
    ui.set_layout_alignment(settings.layout_alignment.clone().into());
    ui.set_layout_vertical(layout_vertical_label(settings.layout_y).into());
    ui.set_date_gap(settings.date_gap as f32);
    ui.set_shadow_enabled(settings.shadow_enabled);
    ui.set_shadow_opacity(settings.shadow_opacity as f32);
    ui.set_shadow_blur(settings.shadow_blur as f32);
    ui.set_shadow_distance(settings.shadow_distance as f32);
    ui.set_shadow_angle(settings.shadow_angle as f32);
    ui.set_sweep_enabled(settings.sweep_enabled);
    ui.set_sweep_duration(settings.sweep_duration);
    ui.set_glass_enabled(settings.glass_enabled);
    ui.set_clock_size(settings.clock_size);
    ui.set_preview_color(slint::Color::from_rgb_u8(settings.glass_rgb.0, settings.glass_rgb.1, settings.glass_rgb.2));
    ui.set_preview_clock_color(slint::Color::from_rgb_u8(255, 255, 255));
    update_date_color_ui(&ui, settings.date_rgb);
    refresh_clock_preview(&ui);
    ui.set_glass_clarity(f32::from(settings.glass_clarity));
    ui.set_glass_gloss(f32::from(settings.glass_gloss));
    ui.set_glass_warmth(f32::from(settings.glass_warmth));
    ui.set_light_angle(f32::from(settings.light_angle));
    ui.set_sheen_power(f32::from(settings.sheen_power));
    ui.set_active_glass_preset(detect_glass_preset(&settings).into());
    ui.set_wheel_image(generate_color_wheel());
    update_color_ui(&ui, *hsv_state.borrow());

    let rainmeter_running = bridge.borrow().detected();
    let skin_found = skin.is_some();
    let skin_active = rainmeter_running && skin_found && bridge.borrow().skin_active();
    let connection_state = Rc::new(Cell::new((rainmeter_running, skin_active)));
    ui.set_skin_location_detail(config::skin_location_status().into());
    ui.set_is_connected(rainmeter_running && skin_found && skin_active);
    if rainmeter_running && skin_found && skin_active {
        ui.set_connection_status("Orrune clock active".into());
        ui.set_connection_detail("Rainmeter has loaded Orrune. Changes can preview live and be retained.".into());
        ui.set_footer_status("Connected · Orrune skin is loaded".into());
    } else if !rainmeter_running {
        ui.set_connection_status("Rainmeter not running".into());
        ui.set_connection_detail("Start Rainmeter first. Orrune Studio runs only while this window is open.".into());
        ui.set_footer_status("Waiting for Rainmeter".into());
    } else if !skin_found {
        ui.set_connection_status("Clock skin not found".into());
        ui.set_connection_detail("Install the Orrune skin in your Rainmeter Skins folder, then choose Reconnect.".into());
        ui.set_footer_status("Rainmeter found · Orrune skin folder missing".into());
    } else {
        ui.set_connection_status("Orrune clock not loaded".into());
        ui.set_connection_detail("Studio found your skin folder, but Rainmeter has not loaded it. Choose Reconnect to activate Orrune.".into());
        ui.set_footer_status("Rainmeter ready · Orrune needs activation".into());
    }

    if let Err(error) = font_registration {
        eprintln!("Orrune font preview warning: {error}");
        ui.set_footer_status(format!("Bundled font preview unavailable: {error}").into());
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
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_layout_alignment_selected(move |alignment| {
            let alignment = alignment.to_string();
            let x = match alignment.as_str() {
                "Left" => 72,
                "Center" => 550,
                "Right" => 1028,
                _ => return,
            };
            commit_setting_group(
                &bridge,
                &skin,
                vec![
                    ("LayoutAlignment".to_string(), alignment.clone()),
                    ("LayoutX".to_string(), x.to_string()),
                ],
                &["MeterDate", "MeterClock"],
                &ui_weak,
                "Clock alignment retained by Rainmeter.",
            );
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_layout_alignment(alignment.into());
                ui.set_layout_x(x as f32);
            }
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_layout_vertical_selected(move |position| {
            let position = position.to_string();
            let y = match position.as_str() {
                "Top" => 68,
                "Middle" => 170,
                "Bottom" => 270,
                _ => return,
            };
            commit_setting_group(
                &bridge,
                &skin,
                vec![("LayoutY".to_string(), y.to_string())],
                &["MeterDate", "MeterClock"],
                &ui_weak,
                "Clock vertical placement retained by Rainmeter.",
            );
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_layout_vertical(position.into());
                ui.set_layout_y(y as f32);
            }
        });
    }

    {
        let bridge = bridge.clone();
        let ui_weak = ui.as_weak();
        ui.on_layout_x_preview(move |value| {
            let value = value.round().clamp(72.0, 1028.0) as i32;
            preview_setting_group(
                &bridge,
                vec![("LayoutX".to_string(), value.to_string())],
                &["MeterDate", "MeterClock"],
                &ui_weak,
                "Previewing horizontal clock position.",
            );
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_layout_x_commit(move |value| {
            let value = value.round().clamp(72.0, 1028.0) as i32;
            commit_setting_group(
                &bridge,
                &skin,
                vec![("LayoutX".to_string(), value.to_string())],
                &["MeterDate", "MeterClock"],
                &ui_weak,
                "Horizontal clock position retained by Rainmeter.",
            );
        });
    }

    {
        let bridge = bridge.clone();
        let ui_weak = ui.as_weak();
        ui.on_layout_y_preview(move |value| {
            let value = value.round().clamp(64.0, 280.0) as i32;
            preview_setting_group(
                &bridge,
                vec![("LayoutY".to_string(), value.to_string())],
                &["MeterDate", "MeterClock"],
                &ui_weak,
                "Previewing vertical clock position.",
            );
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_layout_vertical(layout_vertical_label(value).into());
            }
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_layout_y_commit(move |value| {
            let value = value.round().clamp(64.0, 280.0) as i32;
            commit_setting_group(
                &bridge,
                &skin,
                vec![("LayoutY".to_string(), value.to_string())],
                &["MeterDate", "MeterClock"],
                &ui_weak,
                "Vertical clock position retained by Rainmeter.",
            );
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_layout_vertical(layout_vertical_label(value).into());
            }
        });
    }

    {
        let bridge = bridge.clone();
        let ui_weak = ui.as_weak();
        ui.on_date_gap_preview(move |value| {
            let value = value.round().clamp(18.0, 56.0) as i32;
            preview_setting_group(
                &bridge,
                vec![("DateGap".to_string(), value.to_string())],
                &["MeterDate"],
                &ui_weak,
                "Previewing date spacing.",
            );
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_date_gap_commit(move |value| {
            let value = value.round().clamp(18.0, 56.0) as i32;
            commit_setting_group(
                &bridge,
                &skin,
                vec![("DateGap".to_string(), value.to_string())],
                &["MeterDate"],
                &ui_weak,
                "Date spacing retained by Rainmeter.",
            );
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_layout_reset(move || {
            let updates = vec![
                ("LayoutX".to_string(), "550".to_string()),
                ("LayoutY".to_string(), "68".to_string()),
                ("LayoutAlignment".to_string(), "Center".to_string()),
                ("DateGap".to_string(), "26".to_string()),
            ];
            commit_setting_group(
                &bridge,
                &skin,
                updates,
                &["MeterDate", "MeterClock"],
                &ui_weak,
                "Layout restored to its default position.",
            );
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_layout_x(550.0);
                ui.set_layout_y(68.0);
                ui.set_layout_alignment("Center".into());
                ui.set_layout_vertical("Top".into());
                ui.set_date_gap(26.0);
            }
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_glass_enabled_toggled(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let enabled = !ui.get_glass_enabled();
            ui.set_glass_enabled(enabled);
            let update = ("GlassEnabled".to_string(), u8::from(enabled).to_string());
            let message = if enabled {
                "Glass finish enabled."
            } else {
                "Solid high-contrast clock enabled."
            };
            commit_setting_group(
                &bridge,
                &skin,
                vec![update],
                &["MeterClock", "MeterDate"],
                &ui_weak,
                message,
            );
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_shadow_enabled_toggled(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let enabled = !ui.get_shadow_enabled();
            ui.set_shadow_enabled(enabled);
            let updates = shadow_setting_updates(
                enabled,
                ui.get_shadow_opacity(),
                ui.get_shadow_blur(),
                ui.get_shadow_distance(),
                ui.get_shadow_angle(),
            );
            commit_setting_group(
                &bridge,
                &skin,
                updates,
                &["MeterClock", "MeterDate"],
                &ui_weak,
                if enabled { "Clock shadows enabled." } else { "Clock shadows disabled." },
            );
        });
    }

    {
        let bridge = bridge.clone();
        let ui_weak = ui.as_weak();
        ui.on_shadow_preview(move |opacity, blur, distance, angle| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let updates = shadow_setting_updates(ui.get_shadow_enabled(), opacity, blur, distance, angle);
            preview_setting_group(
                &bridge,
                updates,
                &["MeterClock", "MeterDate"],
                &ui_weak,
                "Previewing shadow depth and direction.",
            );
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_shadow_commit(move |opacity, blur, distance, angle| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let updates = shadow_setting_updates(ui.get_shadow_enabled(), opacity, blur, distance, angle);
            commit_setting_group(
                &bridge,
                &skin,
                updates,
                &["MeterClock", "MeterDate"],
                &ui_weak,
                "Shadow settings retained by Rainmeter.",
            );
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_sweep_enabled_toggled(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let enabled = !ui.get_sweep_enabled();
            ui.set_sweep_enabled(enabled);
            let updates = vec![
                ("SweepEnabled".to_string(), if enabled { "1" } else { "0" }.to_string()),
                ("SweepDuration".to_string(), format!("{:.2}", ui.get_sweep_duration())),
            ];
            commit_setting_group(
                &bridge,
                &skin,
                updates,
                &[],
                &ui_weak,
                if enabled { "Minute light sweep enabled." } else { "Minute light sweep disabled." },
            );
        });
    }

    {
        let bridge = bridge.clone();
        let ui_weak = ui.as_weak();
        ui.on_sweep_duration_preview(move |value| {
            let value = value.clamp(0.5, 4.0);
            preview_setting_group(
                &bridge,
                vec![("SweepDuration".to_string(), format!("{value:.2}"))],
                &[],
                &ui_weak,
                "Previewing light sweep duration.",
            );
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_sweep_duration_commit(move |value| {
            let value = value.clamp(0.5, 4.0);
            commit_setting_group(
                &bridge,
                &skin,
                vec![("SweepDuration".to_string(), format!("{value:.2}"))],
                &[],
                &ui_weak,
                "Light sweep duration retained by Rainmeter.",
            );
        });
    }

    {
        let font_catalog = font_catalog.clone();
        let ui_weak = ui.as_weak();
        ui.on_font_search_changed(move |query| {
            if let Some(ui) = ui_weak.upgrade() {
                set_font_options_model(&ui, &font_catalog, &query);
            }
        });
    }

    {
        let skin_root = skin_root.clone();
        let ui_weak = ui.as_weak();
        ui.on_font_target_changed(move |target| {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_font_target(target.clone().into());
                if target == "Date" {
                    let family = ui.get_date_font().to_string();
                    let weight = ui.get_date_font_weight();
                    let selected = update_font_weight_ui(
                        &ui, skin_root.as_deref(), &family, weight,
                    );
                    ui.set_date_font_weight(selected);
                    ui.set_current_font(family.into());
                    ui.set_font_tracking(ui.get_date_tracking());
                } else {
                    let family = ui.get_clock_font().to_string();
                    let weight = ui.get_clock_font_weight();
                    let selected = update_font_weight_ui(
                        &ui, skin_root.as_deref(), &family, weight,
                    );
                    ui.set_clock_font_weight(selected);
                    ui.set_current_font(family.into());
                    ui.set_font_tracking(ui.get_clock_tracking());
                }
            }
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let skin_root = skin_root.clone();
        let ui_weak = ui.as_weak();
        ui.on_font_selected(move |font| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let target = ui.get_font_target().to_string();
            let selected = font.to_string();
            let (key, weight_key, meter, current_weight) = if target == "Date" {
                ("DateFont", "DateFontWeight", "MeterDate", ui.get_date_font_weight())
            } else {
                ("ClockFont", "ClockFontWeight", "MeterClock", ui.get_clock_font_weight())
            };
            let selected_weight = update_font_weight_ui(
                &ui, skin_root.as_deref(), &selected, current_weight,
            );
            commit_setting_group(
                &bridge,
                &skin,
                vec![
                    (key.to_string(), selected.clone()),
                    (weight_key.to_string(), selected_weight.to_string()),
                ],
                &[meter],
                &ui_weak,
                "Font family and supported weight retained by Rainmeter.",
            );
            ui.set_current_font(selected.clone().into());
            if target == "Date" {
                ui.set_date_font(selected.into());
                ui.set_date_font_weight(selected_weight);
            } else {
                ui.set_clock_font(selected.into());
                ui.set_clock_font_weight(selected_weight);
            }
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_weight_selected(move |weight_label| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let Ok(weight) = weight_label.to_string().parse::<i32>() else { return };
            let target = ui.get_font_target().to_string();
            let (key, meter) = if target == "Date" {
                ("DateFontWeight", "MeterDate")
            } else {
                ("ClockFontWeight", "MeterClock")
            };
            let weight = weight.clamp(100, 900);
            commit_setting_group(
                &bridge,
                &skin,
                vec![(key.to_string(), weight.to_string())],
                &[meter],
                &ui_weak,
                "Font weight retained by Rainmeter.",
            );
            ui.set_font_weight(weight);
            ui.set_font_weight_label(weight.to_string().into());
            if target == "Date" {
                ui.set_date_font_weight(weight);
            } else {
                ui.set_clock_font_weight(weight);
            }
        });
    }

    {
        let bridge = bridge.clone();
        let ui_weak = ui.as_weak();
        ui.on_date_size_preview(move |value| {
            let value = value.round().clamp(8.0, 42.0) as u8;
            preview_setting_group(
                &bridge,
                vec![("DateSize".to_string(), value.to_string())],
                &["MeterDate"],
                &ui_weak,
                "Previewing date size.",
            );
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_date_size_commit(move |value| {
            let value = value.round().clamp(8.0, 42.0) as u8;
            commit_setting_group(
                &bridge,
                &skin,
                vec![("DateSize".to_string(), value.to_string())],
                &["MeterDate"],
                &ui_weak,
                "Date size retained by Rainmeter.",
            );
        });
    }

    {
        let bridge = bridge.clone();
        let ui_weak = ui.as_weak();
        ui.on_clock_tracking_preview(move |value| {
            let value = value.clamp(-8.0, 20.0);
            preview_setting_group(
                &bridge,
                vec![("ClockCharacterSpacing".to_string(), format!("{value:.1}"))],
                &["MeterClock"],
                &ui_weak,
                "Previewing clock letter spacing.",
            );
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_clock_tracking_commit(move |value| {
            let value = value.clamp(-8.0, 20.0);
            commit_setting_group(
                &bridge,
                &skin,
                vec![("ClockCharacterSpacing".to_string(), format!("{value:.1}"))],
                &["MeterClock"],
                &ui_weak,
                "Clock letter spacing retained by Rainmeter.",
            );
        });
    }

    {
        let bridge = bridge.clone();
        let ui_weak = ui.as_weak();
        ui.on_date_tracking_preview(move |value| {
            let value = value.clamp(0.0, 8.0);
            preview_setting_group(
                &bridge,
                vec![("DateCharacterSpacing".to_string(), format!("{value:.1}"))],
                &["MeterDate"],
                &ui_weak,
                "Previewing date letter spacing.",
            );
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_date_tracking_commit(move |value| {
            let value = value.clamp(0.0, 8.0);
            commit_setting_group(
                &bridge,
                &skin,
                vec![("DateCharacterSpacing".to_string(), format!("{value:.1}"))],
                &["MeterDate"],
                &ui_weak,
                "Date letter spacing retained by Rainmeter.",
            );
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_time_format_selected(move |format_label| {
            let Some(format) = time_format_value(&format_label) else { return };
            commit_setting_group(
                &bridge,
                &skin,
                vec![("TimeFormat".to_string(), format.to_string())],
                &["MeterClock"],
                &ui_weak,
                "Time format retained by Rainmeter.",
            );
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_time_format(format_label.into());
                refresh_clock_preview(&ui);
            }
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_date_format_selected(move |format_label| {
            let Some(format) = date_format_value(&format_label) else { return };
            commit_setting_group(
                &bridge,
                &skin,
                vec![("DateFormat".to_string(), format.to_string())],
                &["MeterDate"],
                &ui_weak,
                "Date format retained by Rainmeter.",
            );
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_date_format(format_label.into());
                refresh_clock_preview(&ui);
            }
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_date_case_selected(move |date_case| {
            if !matches!(date_case.as_str(), "Upper" | "None" | "Proper" | "Lower") {
                return;
            }
            commit_setting_group(
                &bridge,
                &skin,
                vec![("DateCase".to_string(), date_case.to_string())],
                &["MeterDate"],
                &ui_weak,
                "Date letter case retained by Rainmeter.",
            );
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_date_case(date_case.into());
                refresh_clock_preview(&ui);
            }
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_date_color_hex_apply(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let raw = ui.get_date_color_hex();
            let Some(rgb) = parse_hex_color(raw.as_str()) else {
                ui.set_footer_status("Enter a valid date HEX colour, for example #FFF9EF.".into());
                return;
            };
            apply_date_color(&bridge, &skin, rgb, &ui_weak);
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_date_color_rgb_apply(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let parsed = (
                ui.get_date_color_r_text().trim().parse::<u8>(),
                ui.get_date_color_g_text().trim().parse::<u8>(),
                ui.get_date_color_b_text().trim().parse::<u8>(),
            );
            let (Ok(red), Ok(green), Ok(blue)) = parsed else {
                ui.set_footer_status("Date RGB channels must be whole numbers from 0 to 255.".into());
                return;
            };
            apply_date_color(&bridge, &skin, (red, green, blue), &ui_weak);
        });
    }

    {
        let bridge = bridge.clone();
        let skin = skin.clone();
        let ui_weak = ui.as_weak();
        ui.on_toggle_show_date(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let show_date = !ui.get_show_date();
            commit_setting_group(
                &bridge,
                &skin,
                vec![("ShowDate".to_string(), if show_date { "1" } else { "0" }.to_string())],
                &["MeterDate"],
                &ui_weak,
                "Date visibility retained by Rainmeter.",
            );
            ui.set_show_date(show_date);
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
                    let preview_result = bridge.borrow().preview_clock_size(value);
                    if let Some(ui) = ui_weak.upgrade() {
                        match preview_result {
                            Ok(()) => ui.set_footer_status(format!("Clock size retained by Rainmeter · {value} px").into()),
                            Err(error) => ui.set_footer_status(format!("Clock size saved, but live update failed: {error}").into()),
                        }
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
                ui.set_active_glass_preset("Custom".into());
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
                ui.set_active_glass_preset("Custom".into());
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
                ui.set_active_glass_preset("Custom".into());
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
            let persist_result = skin.as_ref().ok_or_else(|| "Orrune skin folder was not found.".to_string())
                .and_then(|skin| skin.persist_values(&updates).map_err(|error| error.to_string()));
            let preview_result = bridge.borrow().preview_glass_settings(values.0, values.1, values.2, values.3, values.4);
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_active_glass_preset("Custom".into());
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
        let skin = skin.clone();
        let hsv_state = hsv_state.clone();
        let ui_weak = ui.as_weak();
        ui.on_glass_preset_selected(move |preset_id| {
            let Some(preset) = glass_preset(preset_id.as_str()) else {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_footer_status("That material preset is not available.".into());
                }
                return;
            };
            let updates = glass_preset_updates(preset);
            commit_setting_group(
                &bridge,
                &skin,
                updates,
                &["MeterClock", "MeterDate"],
                &ui_weak,
                &format!("{} material applied and retained by Rainmeter.", preset.label),
            );
            *hsv_state.borrow_mut() = rgb_to_hsv(preset.rgb);
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_active_glass_preset(preset.label.into());
                ui.set_glass_clarity(preset.clarity as f32);
                ui.set_glass_gloss(preset.gloss as f32);
                ui.set_glass_warmth(preset.warmth as f32);
                update_color_ui(&ui, *hsv_state.borrow());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        ui.on_choose_skin_folder(move || {
            #[cfg(windows)]
            {
                let Some(path) = rfd::FileDialog::new()
                    .set_title("Select the Orrune skin folder")
                    .pick_folder()
                else { return };

                match config::SkinConfig::save_custom_root(&path) {
                    Ok(skin) => {
                        if let Some(ui) = ui_weak.upgrade() {
                            ui.set_skin_location_detail("Custom folder saved · restart Orrune Studio to apply.".into());
                            ui.set_footer_status(format!("Selected {} · restart the app to load this skin.", skin.root.display()).into());
                        }
                    }
                    Err(error) => {
                        if let Some(ui) = ui_weak.upgrade() {
                            ui.set_footer_status(error.into());
                        }
                    }
                }
            }
            #[cfg(not(windows))]
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_footer_status("Custom Rainmeter folder selection is available on Windows.".into());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        ui.on_reset_skin_folder(move || {
            match config::SkinConfig::clear_custom_root() {
                Ok(()) => {
                    if let Some(ui) = ui_weak.upgrade() {
                        ui.set_skin_location_detail("Automatic discovery restored · restart to apply.".into());
                        ui.set_footer_status("Custom folder cleared. Restart Orrune Studio to use automatic discovery.".into());
                    }
                }
                Err(error) => {
                    if let Some(ui) = ui_weak.upgrade() {
                        ui.set_footer_status(format!("Could not reset the custom folder: {error}").into());
                    }
                }
            }
        });
    }

    {
        let bridge = bridge.clone();
        let connection_state = connection_state.clone();
        let ui_weak = ui.as_weak();
        ui.on_reconnect(move || {
            let result = bridge.borrow().connect_or_load();
            if let Some(ui) = ui_weak.upgrade() {
                match result {
                    Ok(()) => {
                        // Force the status timer to re-confirm even when Orrune was already active.
                        connection_state.set((bridge.borrow().detected(), false));
                        ui.set_is_connected(false);
                        ui.set_connection_status("Orrune activation requested".into());
                        ui.set_connection_detail("Rainmeter received the activation request. Studio will confirm when the clock is loaded.".into());
                        ui.set_footer_status("Activation requested · waiting for Rainmeter".into());
                    }
                    Err(error) => {
                        connection_state.set((bridge.borrow().detected(), false));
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
    apply_studio_theme_to_about(&_about_dialog, selected_studio_theme);

    {
        let ui_weak = ui.as_weak();
        let about_weak = about_weak.clone();
        ui.on_studio_theme_selected(move |theme_id| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let theme = studio_settings::StudioTheme::from_id(theme_id.as_str());
            apply_studio_theme(&ui, theme);
            if let Some(about) = about_weak.upgrade() {
                apply_studio_theme_to_about(&about, theme);
            }
            match studio_settings::save_theme(theme) {
                Ok(()) => ui.set_footer_status(format!("Studio theme saved: {}", theme.label()).into()),
                Err(error) => ui.set_footer_status(format!("Theme changed for this session; {error}").into()),
            }
        });
    }
    ui.on_about_slint(move || {
        if let Some(about) = about_weak.upgrade() {
            let _ = about.show();
        }
    });

    let timer = Timer::default();
    let ui_weak = ui.as_weak();
    let bridge_for_status = bridge.clone();
    let connection_state_for_timer = connection_state.clone();
    timer.start(TimerMode::Repeated, Duration::from_secs(1), move || {
        if let Some(ui) = ui_weak.upgrade() {
            refresh_clock_preview(&ui);
            let rainmeter_running = bridge_for_status.borrow().detected();
            let skin_active = rainmeter_running && bridge_for_status.borrow().skin_active();
            let current_state = (rainmeter_running, skin_active);
            if connection_state_for_timer.replace(current_state) != current_state {
                ui.set_is_connected(skin_active);
                if skin_active {
                    ui.set_connection_status("Orrune clock active".into());
                    ui.set_connection_detail("Rainmeter has loaded Orrune. Changes can preview live and be retained.".into());
                    ui.set_footer_status("Connected · Orrune skin is loaded".into());
                } else if !rainmeter_running {
                    ui.set_connection_status("Rainmeter not running".into());
                    ui.set_connection_detail("Start Rainmeter first. Orrune Studio runs only while this window is open.".into());
                    ui.set_footer_status("Waiting for Rainmeter".into());
                } else {
                    ui.set_connection_status("Orrune clock not loaded".into());
                    ui.set_connection_detail("Rainmeter is running, but Orrune is not loaded. Choose Reconnect to activate it.".into());
                    ui.set_footer_status("Rainmeter ready · Orrune needs activation".into());
                }
            }
        }
    });

    ui.run()?;
    Ok(())
}

fn apply_studio_theme_to_about(ui: &AboutDialog, theme: studio_settings::StudioTheme) {
    let palette = ui.global::<StudioPalette>();
    let (background, border, primary, secondary, muted, logo_bg, logo_fg) = match theme {
        studio_settings::StudioTheme::Midnight => (
            (1, 7, 54), (34, 57, 111), (252, 241, 208), (198, 205, 224),
            (185, 196, 222), (252, 241, 208), (1, 7, 54),
        ),
        studio_settings::StudioTheme::Burgundy => (
            (121, 13, 22), (174, 196, 212), (245, 239, 225), (229, 211, 175),
            (174, 196, 212), (245, 239, 225), (121, 13, 22),
        ),
    };
    let color = |rgb: (u8, u8, u8)| slint::Color::from_rgb_u8(rgb.0, rgb.1, rgb.2);
    palette.set_app_background(color(background));
    palette.set_sidebar_background(color(background));
    palette.set_surface(color(background));
    palette.set_border(color(border));
    palette.set_accent(color(border));
    palette.set_text_primary(color(primary));
    palette.set_text_secondary(color(secondary));
    palette.set_text_muted(color(muted));
    palette.set_logo_background(color(logo_bg));
    palette.set_logo_foreground(color(logo_fg));
}

fn apply_studio_theme(ui: &MainWindow, theme: studio_settings::StudioTheme) {
    let palette = ui.global::<StudioPalette>();
    let (background, sidebar, surface, border, accent, primary, secondary, muted, logo_bg, logo_fg) =
        match theme {
            studio_settings::StudioTheme::Midnight => (
                (1, 7, 54), (13, 28, 66), (13, 28, 66), (34, 57, 111), (34, 57, 111),
                (252, 241, 208), (198, 205, 224), (185, 196, 222), (252, 241, 208), (1, 7, 54),
            ),
            studio_settings::StudioTheme::Burgundy => (
                (121, 13, 22), (92, 8, 16), (137, 22, 32), (174, 196, 212), (143, 27, 36),
                (245, 239, 225), (229, 211, 175), (174, 196, 212), (245, 239, 225), (121, 13, 22),
            ),
        };
    let color = |rgb: (u8, u8, u8)| slint::Color::from_rgb_u8(rgb.0, rgb.1, rgb.2);
    palette.set_app_background(color(background));
    palette.set_sidebar_background(color(sidebar));
    palette.set_surface(color(surface));
    palette.set_border(color(border));
    palette.set_accent(color(accent));
    palette.set_text_primary(color(primary));
    palette.set_text_secondary(color(secondary));
    palette.set_text_muted(color(muted));
    palette.set_logo_background(color(logo_bg));
    palette.set_logo_foreground(color(logo_fg));
    ui.set_studio_theme(theme.id().into());
}

fn font_weight_for_family(
    skin_root: Option<&std::path::Path>,
    family: &str,
    requested: i32,
) -> i32 {
    let (options, _) = fonts::weight_profile(skin_root, family);
    options
        .into_iter()
        .min_by_key(|candidate| {
            let distance = (*candidate - requested).abs();
            let tie_break = if *candidate >= requested { 0 } else { 1 };
            (distance, tie_break)
        })
        .unwrap_or(400)
}

fn update_font_weight_ui(
    ui: &MainWindow,
    skin_root: Option<&std::path::Path>,
    family: &str,
    requested: i32,
) -> i32 {
    let (options, description) = fonts::weight_profile(skin_root, family);
    let selected = options
        .iter()
        .copied()
        .min_by_key(|candidate| {
            let distance = (*candidate - requested).abs();
            let tie_break = if *candidate >= requested { 0 } else { 1 };
            (distance, tie_break)
        })
        .unwrap_or(400);
    let model = options
        .iter()
        .take(8)
        .map(|weight| SharedString::from(weight.to_string()))
        .collect::<Vec<_>>();
    ui.set_font_weight_options(ModelRc::new(VecModel::from(model)));
    ui.set_font_weight_info(description.into());
    ui.set_font_weight(selected);
    ui.set_font_weight_label(selected.to_string().into());
    selected
}

fn refresh_clock_preview(ui: &MainWindow) {
    let now = Local::now();
    let time_format = ui.get_time_format();
    let time = match time_format.as_str() {
        "12H PAD" => now.format("%I:%M").to_string(),
        "24H" => now.format("%H:%M").to_string(),
        _ => {
            let hour = now.format("%I").to_string();
            format!("{}:{}", hour.trim_start_matches('0'), now.format("%M"))
        }
    };

    let date_format = ui.get_date_format();
    let date = match date_format.as_str() {
        "SHORT" => now.format("%a, %b %-d").to_string(),
        "NUMERIC" => now.format("%d.%m.%Y").to_string(),
        "DAY" => now.format("%A").to_string(),
        _ => now.format("%A, %B %-d").to_string(),
    };

    let date_case = ui.get_date_case();
    let date = match date_case.as_str() {
        "Upper" => date.to_uppercase(),
        "Lower" => date.to_lowercase(),
        "Proper" => proper_case(&date),
        _ => date,
    };

    ui.set_preview_time(time.into());
    ui.set_preview_date(date.into());
}

fn proper_case(value: &str) -> String {
    value
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn set_font_options_model(ui: &MainWindow, catalog: &[String], query: &str) {
    let query = query.trim().to_lowercase();
    let options = catalog
        .iter()
        .filter(|name| query.is_empty() || name.to_lowercase().contains(&query))
        .take(400)
        .map(|name| SharedString::from(name.as_str()))
        .collect::<Vec<_>>();
    let count = options.len() as i32;
    ui.set_font_options(ModelRc::new(VecModel::from(options)));
    ui.set_visible_font_count(count);
}

fn preview_setting_group(
    bridge: &Rc<RefCell<bridge::RainmeterBridge>>,
    updates: Vec<(String, String)>,
    meters: &[&str],
    ui_weak: &slint::Weak<MainWindow>,
    success_message: &str,
) {
    let result = bridge.borrow().preview_variables(&updates, meters);
    if let Some(ui) = ui_weak.upgrade() {
        match result {
            Ok(()) => ui.set_footer_status(success_message.into()),
            Err(error) => ui.set_footer_status(error.into()),
        }
    }
}

fn commit_setting_group(
    bridge: &Rc<RefCell<bridge::RainmeterBridge>>,
    skin: &Option<config::SkinConfig>,
    updates: Vec<(String, String)>,
    meters: &[&str],
    ui_weak: &slint::Weak<MainWindow>,
    success_message: &str,
) {
    let persist_result = skin
        .as_ref()
        .ok_or_else(|| "Orrune skin folder was not found.".to_string())
        .and_then(|skin| skin.persist_values(&updates).map_err(|error| error.to_string()));
    let preview_result = bridge.borrow().preview_variables(&updates, meters);
    if let Some(ui) = ui_weak.upgrade() {
        match (persist_result, preview_result) {
            (Ok(()), Ok(())) => ui.set_footer_status(success_message.into()),
            (Err(error), Ok(())) => ui.set_footer_status(format!("Live preview updated; Variables.inc write failed: {error}").into()),
            (Ok(()), Err(error)) => ui.set_footer_status(format!("Settings retained; Rainmeter update failed: {error}").into()),
            (Err(save_error), Err(preview_error)) => ui.set_footer_status(format!("Save failed: {save_error} · Rainmeter update failed: {preview_error}").into()),
        }
    }
}

#[derive(Clone, Copy)]
struct GlassPreset {
    id: &'static str,
    label: &'static str,
    hex: &'static str,
    rgb: (u8, u8, u8),
    clarity: u8,
    gloss: u8,
    warmth: u8,
}

const GLASS_PRESETS: [GlassPreset; 4] = [
    GlassPreset { id: "crystal", label: "Crystal", hex: "#B9E8FF", rgb: (185, 232, 255), clarity: 34, gloss: 85, warmth: 62 },
    GlassPreset { id: "frosted", label: "Frosted", hex: "#E6F4FF", rgb: (230, 244, 255), clarity: 78, gloss: 60, warmth: 20 },
    GlassPreset { id: "solar", label: "Solar", hex: "#FFE6B8", rgb: (255, 230, 184), clarity: 42, gloss: 88, warmth: 92 },
    GlassPreset { id: "pure", label: "Pure", hex: "#FFFFFF", rgb: (255, 255, 255), clarity: 52, gloss: 95, warmth: 0 },
];

fn glass_preset(id: &str) -> Option<GlassPreset> {
    GLASS_PRESETS.iter().copied().find(|preset| preset.id == id)
}

fn glass_preset_updates(preset: GlassPreset) -> Vec<(String, String)> {
    vec![
        ("GlassHex".to_string(), preset.hex.to_string()),
        ("GlassR".to_string(), preset.rgb.0.to_string()),
        ("GlassG".to_string(), preset.rgb.1.to_string()),
        ("GlassB".to_string(), preset.rgb.2.to_string()),
        ("GlassClarity".to_string(), preset.clarity.to_string()),
        ("GlassGloss".to_string(), preset.gloss.to_string()),
        ("GlassWarmth".to_string(), preset.warmth.to_string()),
    ]
}

fn detect_glass_preset(settings: &config::InitialSettings) -> &'static str {
    GLASS_PRESETS.iter().find(|preset| {
        settings.glass_rgb == preset.rgb
            && settings.glass_clarity == preset.clarity
            && settings.glass_gloss == preset.gloss
            && settings.glass_warmth == preset.warmth
    }).map(|preset| preset.label).unwrap_or("Custom")
}

fn shadow_setting_updates(
    enabled: bool,
    opacity: f32,
    blur: f32,
    distance: f32,
    angle: f32,
) -> Vec<(String, String)> {
    vec![
        ("ShadowEnabled".to_string(), if enabled { "1" } else { "0" }.to_string()),
        ("ShadowOpacity".to_string(), (opacity.round().clamp(0.0, 100.0) as u8).to_string()),
        ("ShadowBlur".to_string(), (blur.round().clamp(0.0, 40.0) as u8).to_string()),
        ("ShadowDistance".to_string(), (distance.round().clamp(0.0, 40.0) as u8).to_string()),
        ("ShadowAngle".to_string(), (angle.round().clamp(0.0, 360.0) as u16).to_string()),
    ]
}

fn layout_vertical_label(y: i32) -> &'static str {
    if y < 115 {
        "Top"
    } else if y < 220 {
        "Middle"
    } else {
        "Bottom"
    }
}

fn time_format_label(format: &str) -> &'static str {
    match format {
        "%I:%M" => "12H PAD",
        "%H:%M" => "24H",
        _ => "12H",
    }
}

fn time_format_value(label: &str) -> Option<&'static str> {
    match label {
        "12H" => Some("%#I:%M"),
        "12H PAD" => Some("%I:%M"),
        "24H" => Some("%H:%M"),
        _ => None,
    }
}

fn date_format_label(format: &str) -> &'static str {
    match format {
        "%a, %b %#d" => "SHORT",
        "%d.%m.%Y" => "NUMERIC",
        "%A" => "DAY",
        _ => "LONG",
    }
}

fn date_format_value(label: &str) -> Option<&'static str> {
    match label {
        "LONG" => Some("%A, %B %#d"),
        "SHORT" => Some("%a, %b %#d"),
        "NUMERIC" => Some("%d.%m.%Y"),
        "DAY" => Some("%A"),
        _ => None,
    }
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

fn update_date_color_ui(ui: &MainWindow, rgb: (u8, u8, u8)) {
    ui.set_date_color_hex(format_hex(rgb).into());
    ui.set_date_color_r_text(rgb.0.to_string().into());
    ui.set_date_color_g_text(rgb.1.to_string().into());
    ui.set_date_color_b_text(rgb.2.to_string().into());
    ui.set_preview_date_color(slint::Color::from_rgb_u8(rgb.0, rgb.1, rgb.2));
}

fn date_color_setting_updates(rgb: (u8, u8, u8)) -> Vec<(String, String)> {
    // Rainmeter FontColor uses R,G,B,A; preserve the established date alpha at 220.
    vec![
        ("DateColor".to_string(), format!("{},{},{},220", rgb.0, rgb.1, rgb.2)),
        ("DateColorR".to_string(), rgb.0.to_string()),
        ("DateColorG".to_string(), rgb.1.to_string()),
        ("DateColorB".to_string(), rgb.2.to_string()),
    ]
}

fn apply_date_color(
    bridge: &Rc<RefCell<bridge::RainmeterBridge>>,
    skin: &Option<config::SkinConfig>,
    rgb: (u8, u8, u8),
    ui_weak: &slint::Weak<MainWindow>,
) {
    let updates = date_color_setting_updates(rgb);
    let persist_result = skin
        .as_ref()
        .ok_or_else(|| "Orrune skin folder was not found.".to_string())
        .and_then(|skin| skin.persist_values(&updates).map_err(|error| error.to_string()));
    // Only MeterDate is refreshed. GlassHex/R/G/B and MeterClock remain untouched.
    let preview_result = bridge.borrow().preview_variables(&updates, &["MeterDate"]);
    if let Some(ui) = ui_weak.upgrade() {
        update_date_color_ui(&ui, rgb);
        match (persist_result, preview_result) {
            (Ok(()), Ok(())) => ui.set_footer_status(format!("Date colour applied · {} · saved independently", format_hex(rgb)).into()),
            (Err(error), Ok(())) => ui.set_footer_status(format!("Date colour previewed; save failed: {error}").into()),
            (Ok(()), Err(error)) => ui.set_footer_status(format!("Date colour saved; Rainmeter update failed: {error}").into()),
            (Err(save_error), Err(preview_error)) => ui.set_footer_status(format!("Date colour save failed: {save_error} · Rainmeter update failed: {preview_error}").into()),
        }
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
            .ok_or_else(|| "Orrune skin folder was not found.".to_string())
            .and_then(|skin| skin.persist_values(&updates).map_err(|error| error.to_string()))
    } else {
        Ok(())
    };
    let preview_result = bridge.borrow().preview_color(&hex, rgb);
    if let Some(ui) = ui_weak.upgrade() {
        ui.set_active_glass_preset("Custom".into());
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


#[cfg(test)]
mod glass_preset_tests {
    use super::*;

    #[test]
    fn all_legacy_glass_presets_map_to_the_expected_variables() {
        assert_eq!(GLASS_PRESETS.len(), 4);
        for preset in GLASS_PRESETS {
            let values = glass_preset_updates(preset);
            assert_eq!(values.len(), 7);
            assert_eq!(values[0], ("GlassHex".to_string(), preset.hex.to_string()));
            assert_eq!(values[1].1, preset.rgb.0.to_string());
            assert_eq!(values[2].1, preset.rgb.1.to_string());
            assert_eq!(values[3].1, preset.rgb.2.to_string());
            assert_eq!(values[4].1, preset.clarity.to_string());
            assert_eq!(values[5].1, preset.gloss.to_string());
            assert_eq!(values[6].1, preset.warmth.to_string());
        }
    }

    #[test]
    fn unknown_glass_preset_is_rejected() {
        assert!(glass_preset("unknown").is_none());
    }
}


#[cfg(test)]
mod date_colour_tests {
    use super::*;

    #[test]
    fn date_colour_updates_only_the_independent_date_variables() {
        let updates = date_color_setting_updates((12, 34, 56));
        assert_eq!(updates.len(), 4);
        assert_eq!(updates[0], ("DateColor".to_string(), "12,34,56,220".to_string()));
        assert_eq!(updates[1], ("DateColorR".to_string(), "12".to_string()));
        assert_eq!(updates[2], ("DateColorG".to_string(), "34".to_string()));
        assert_eq!(updates[3], ("DateColorB".to_string(), "56".to_string()));
        assert!(updates.iter().all(|(key, _)| key.starts_with("DateColor")));
        assert!(!updates.iter().any(|(key, _)| key.starts_with("Glass")));
    }
}
