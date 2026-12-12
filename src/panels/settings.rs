use egui::{Color32, Ui};
use crate::app::PrismSplitApp;
use crate::widgets::fieldset;

pub fn show(app: &mut PrismSplitApp, ui: &mut Ui) {
    ui.columns(2, |columns| {
        let col_0 = &mut columns[0];
        fieldset(col_0, "SYSTEM_PATHS", |ui| {
            ui.label("MODELS DIRECTORY");
            ui.horizontal(|ui| {
                let mut models_dir = app.state.config.models_dir.clone().unwrap_or_default();
                if ui.text_edit_singleline(&mut models_dir).changed() {
                    let trimmed = models_dir.trim();
                    app.state.config.models_dir = if trimmed.is_empty() {
                        None
                    } else {
                        Some(trimmed.to_string())
                    };
                }
                if ui.button("BROWSE").clicked() {
                    app.browse_models_dir();
                }
            });

            ui.label("CACHE DIRECTORY");
            ui.horizontal(|ui| {
                let mut cache_dir = app.state.config.cache_dir.clone().unwrap_or_default();
                if ui.text_edit_singleline(&mut cache_dir).changed() {
                    let trimmed = cache_dir.trim();
                    app.state.config.cache_dir = if trimmed.is_empty() {
                        None
                    } else {
                        Some(trimmed.to_string())
                    };
                }
                if ui.button("BROWSE").clicked() {
                    app.browse_cache_dir();
                }
            });
        });

        col_0.add_space(8.0);

        fieldset(col_0, "INFERENCE_CONFIGURATION", |ui| {
            ui.label("INFERENCE DEVICE");
            let mut device = app.state.config.inference_device.clone().unwrap_or_else(|| "Auto".to_string());
            egui::ComboBox::from_id_source("inference_device_selector")
                .selected_text(&device)
                .show_ui(ui, |ui| {
                    for option in &["Auto", "CPU", "CUDA", "MPS"] {
                        ui.selectable_value(&mut device, option.to_string(), *option);
                    }
                });
            app.state.config.inference_device = Some(device);

            ui.add_space(6.0);
            ui.label("MDX OVERLAP (Voz/Música)");
            let mut overlap = app.state.config.mdx_overlap.unwrap_or(0.25);
            ui.add(egui::Slider::new(&mut overlap, 0.0..=0.95).text("Overlap"));
            app.state.config.mdx_overlap = Some(overlap);

            ui.add_space(6.0);
            ui.label("CPU THREADS");
            let mut threads = app.state.config.cpu_threads.unwrap_or(0);
            ui.add(egui::Slider::new(&mut threads, 0..=16).text("Threads (0 = Auto)"));
            app.state.config.cpu_threads = Some(threads);
        });

        let col_1 = &mut columns[1];
        fieldset(col_1, "UI_APPEARANCE", |ui| {
            ui.label("SELECT USER INTERFACE THEME");
            let mut dark_mode = app.state.config.theme_dark.unwrap_or(true);
            let mut changed = false;
            
            ui.horizontal(|ui| {
                if ui.radio_value(&mut dark_mode, true, "DARK MODE (MONOLITH)").changed() {
                    changed = true;
                }
                if ui.radio_value(&mut dark_mode, false, "LIGHT MODE (BRUTALIST)").changed() {
                    changed = true;
                }
            });
            
            if changed {
                app.state.config.theme_dark = Some(dark_mode);
                crate::theme::apply_prismsplit_theme(ui.ctx(), dark_mode);
            }
        });

        col_1.add_space(8.0);

        fieldset(col_1, "ENGINE_MAINTENANCE", |ui| {
            ui.label("HARDWARE ACCELERATION");
            if let Some(health) = &app.state.health {
                if health.gpu_devices.is_empty() {
                    ui.label("No GPU devices detected.");
                } else {
                    for gpu in &health.gpu_devices {
                        ui.label(gpu);
                    }
                }
            } else {
                ui.label("Health data unavailable.");
            }

            ui.add_space(6.0);
            if crate::widgets::custom_button(ui, "APPLY SYSTEM CONFIGURATION", true, Color32::from_rgb(16, 185, 129)) {
                app.apply_settings();
            }

            ui.add_space(10.0);
            ui.separator();
            ui.label("SMART DIAGNOSTICS & SYSTEM SAFETY");
            ui.add_space(6.0);
            ui.columns(2, |columns| {
                if crate::widgets::custom_button(&mut columns[0], "SMART REPAIR", true, Color32::from_rgb(245, 158, 11)) {
                    app.repair_engine();
                }
                if crate::widgets::custom_button(&mut columns[1], "FORCE RE-PREPARE", true, Color32::from_rgb(239, 68, 68)) {
                    app.prepare_engine();
                }
            });
        });
    });
}
