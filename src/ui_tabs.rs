use crate::app_state::{
    ActiveTab, ConfirmAction, ConfirmDialog, ShipFilterStatus, TrainerApp,
};
use crate::catalog::{
    is_achievement_unlocked, is_renegade_achievement, ShipDef, VICTORY_TYPES,
};
use crate::theme::*;
use eframe::egui::{
    self, Align, Color32, ComboBox, CornerRadius, DragValue, Frame, Grid, Layout, Margin, Pos2,
    Rect, RichText, ScrollArea, Sense, Stroke, TextEdit, Ui, Vec2,
};

pub fn render_main_ui(app: &mut TrainerApp, ctx: &egui::Context) {
    if !app.catalog_loaded {
        render_first_run_setup(app, ctx);
        return;
    }

    // 1. Top Telemetry & Save Bar + Sub-Bar Navigation
    egui::TopBottomPanel::top("top_telemetry_panel")
        .frame(
            Frame::NONE
                .fill(BG_DARK)
                .inner_margin(Margin::symmetric(14, 10)),
        )
        .show(ctx, |ui| {
            render_top_bar(app, ui);
            ui.add_space(6.0);
            render_sub_bar(app, ui);
        });

    // 2. Central Workspace with Hangar Backdrop
    egui::CentralPanel::default()
        .frame(
            Frame::NONE
                .fill(BG_DARK)
                .inner_margin(Margin::symmetric(14, 6)),
        )
        .show(ctx, |ui| {
            // Paint dimmed Multiverse Hangar background behind panels
            let bg_rect = ui.max_rect();
            if let Some(bg_tex) = app
                .textures
                .get(ctx, "ui/custom_background_people.png")
            {
                ui.painter().image(
                    bg_tex.handle.id(),
                    bg_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::from_rgba_unmultiplied(95, 105, 115, 95),
                );
            }

            match app.active_tab {
                ActiveTab::Ships => render_ships_tab(app, ui),
                ActiveTab::Quests => render_quests_tab(app, ui),
                ActiveTab::Boons => render_boons_tab(app, ui),
                ActiveTab::Stats => render_stats_tab(app, ui),
                ActiveTab::Continue => render_continue_tab(app, ui),
            }
        });
}

fn render_first_run_setup(app: &mut TrainerApp, ctx: &egui::Context) {
    let mut do_browse = false;
    let mut do_extract = false;

    let archive_check = app
        .mods_dir
        .as_deref()
        .map(crate::extractor::find_multiverse_archives);

    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(BG_DARK).inner_margin(Margin::same(24)))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(36.0);
                Frame::NONE
                    .fill(PANEL_BG_SOLID)
                    .stroke(Stroke::new(2.0_f32, ACCENT_CYAN))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::same(24))
                    .show(ui, |ui| {
                        ui.set_max_width(680.0);
                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            ui.horizontal(|ui| {
                                draw_badge_pill(
                                    ui,
                                    "FIRST-RUN ASSET SETUP",
                                    Color32::from_rgba_premultiplied(16, 48, 56, 220),
                                    ACCENT_CYAN,
                                    ACCENT_CYAN,
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new("FTL: MULTIVERSE SAVE EDITOR & TRAINER")
                                        .size(17.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                );
                            });

                            ui.add_space(10.0);
                            ui.label(
                                RichText::new("To respect Subset Games and the FTL: Multiverse / TRC mod authors, this open-source app does not bundle game sprites or mod XML data. Point it at your own FTL: Multiverse 'mods' folder once to extract ship sprites, badges, and quest metadata locally.")
                                    .size(13.0)
                                    .color(TEXT_MAIN),
                            );

                            ui.add_space(14.0);
                            info_card_frame().show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new("DETECTED FTL: MULTIVERSE MODS FOLDER")
                                        .size(11.5)
                                        .strong()
                                        .color(ACCENT_AMBER),
                                );
                                ui.add_space(4.0);
                                let path_str = app
                                    .mods_dir
                                    .as_ref()
                                    .map(|p| p.display().to_string())
                                    .unwrap_or_else(|| {
                                        "No FTL: Multiverse mods folder auto-detected yet."
                                            .to_string()
                                    });
                                ui.label(
                                    RichText::new(path_str)
                                        .size(12.0)
                                        .monospace()
                                        .color(if app.mods_dir.is_some() {
                                            ACCENT_CYAN
                                        } else {
                                            TEXT_MUTED
                                        }),
                                );

                                ui.add_space(8.0);
                                match &archive_check {
                                    Some(Ok(found)) => {
                                        let data_name = found
                                            .mv_data
                                            .file_name()
                                            .and_then(|s| s.to_str())
                                            .unwrap_or("Multiverse Data");
                                        let asset_name = found
                                            .mv_assets
                                            .file_name()
                                            .and_then(|s| s.to_str())
                                            .unwrap_or("Multiverse Assets");
                                        let trc_name = found
                                            .trc
                                            .as_ref()
                                            .and_then(|p| p.file_name())
                                            .and_then(|s| s.to_str())
                                            .unwrap_or("Not detected (optional)");
                                        ui.label(
                                            RichText::new(format!("[OK] Data Archive:   {}", data_name))
                                                .size(12.0)
                                                .color(ACCENT_GREEN),
                                        );
                                        ui.label(
                                            RichText::new(format!("[OK] Assets Archive: {}", asset_name))
                                                .size(12.0)
                                                .color(ACCENT_GREEN),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "[{}] TRC Add-on:     {}",
                                                if found.trc.is_some() { "OK" } else { "--" },
                                                trc_name
                                            ))
                                            .size(12.0)
                                            .color(if found.trc.is_some() {
                                                ACCENT_GREEN
                                            } else {
                                                TEXT_MUTED
                                            }),
                                        );
                                    }
                                    Some(Err(err)) => {
                                        ui.label(
                                            RichText::new(format!("[!] {}", err))
                                                .size(12.0)
                                                .color(ACCENT_AMBER),
                                        );
                                    }
                                    None => {
                                        ui.label(
                                            RichText::new("Select your 'FTL Faster Than Light' folder or its 'mods' subfolder containing Multiverse Data & Assets (.zip/.ftl).")
                                                .size(12.0)
                                                .color(TEXT_MUTED),
                                        );
                                    }
                                }
                            });

                            if let Some(err) = &app.last_extract_error {
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new(format!("Last extraction error: {}", err))
                                        .size(12.0)
                                        .color(ACCENT_RED),
                                );
                            }

                            ui.add_space(14.0);
                            let ready = matches!(archive_check, Some(Ok(_)));
                            toolbar_row(ui, |ui| {
                                if btn_accent(ui, "BROWSE FOR FTL / MODS FOLDER...").clicked() {
                                    do_browse = true;
                                }
                                if btn_primary(ui, "EXTRACT ASSETS & LAUNCH TRAINER", ready)
                                    .clicked()
                                {
                                    do_extract = true;
                                }
                            });

                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(format!(
                                    "Extracted files will be saved locally to: {}",
                                    app.paths.app_root.display()
                                ))
                                .size(11.0)
                                .color(TEXT_MUTED),
                            );
                        });
                    });
            });
        });

    if do_browse {
        app.browse_mods_dir();
    }
    if do_extract {
        app.reextract_assets();
    }
}

fn render_top_bar(app: &mut TrainerApp, ui: &mut Ui) {
    ftl_panel_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        // Row 1: Brand Title + Ships Progress + UI Scale + Undo Last + Presets + Backups + Save
        // Uses `toolbar_row` (`Align::Center` + uniform 28px control height) so ComboBoxes and Buttons align identically!
        toolbar_row(ui, |ui| {
            // Brand Block
            draw_badge_pill(
                ui,
                "MV 5.5 + TRC 2.6",
                Color32::from_rgba_premultiplied(16, 48, 56, 200),
                ACCENT_CYAN,
                ACCENT_CYAN,
            );
            ui.label(
                RichText::new("FTL: MULTIVERSE")
                    .size(17.5)
                    .strong()
                    .color(Color32::WHITE),
            );
            ui.label(
                RichText::new("SAVE EDITOR")
                    .size(13.5)
                    .strong()
                    .color(ACCENT_AMBER),
            );

            ui.separator();

            // Compact 28px-tall Ships Unlocked Progress Box (matches button & ComboBox height)
            let unlocked_cnt = app.unlocked_variants_count();
            let total_cnt = app.catalog.total_variants_count.max(1);
            let frac = (unlocked_cnt as f32 / total_cnt as f32).clamp(0.0, 1.0);
            Frame::NONE
                .fill(INPUT_BG)
                .stroke(Stroke::new(1.0_f32, PANEL_BORDER))
                .corner_radius(CornerRadius::same(3))
                .inner_margin(Margin::symmetric(8, 3))
                .show(ui, |ui| {
                    ui.set_min_height(20.0);
                    ui.set_max_height(20.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                        ui.label(
                            RichText::new(format!(
                                "SHIPS: {}/{}",
                                unlocked_cnt, app.catalog.total_variants_count
                            ))
                            .size(11.0)
                            .strong()
                            .color(ACCENT_GREEN),
                        );
                        let (bar_rect, _) =
                            ui.allocate_exact_size(Vec2::new(64.0, 7.0), Sense::hover());
                        ui.painter().rect_filled(
                            bar_rect,
                            CornerRadius::same(2),
                            Color32::from_rgb(20, 32, 43),
                        );
                        let mut fill_rect = bar_rect;
                        fill_rect.set_width(bar_rect.width() * frac);
                        ui.painter().rect_filled(
                            fill_rect,
                            CornerRadius::same(2),
                            ACCENT_CYAN,
                        );
                    });
                });

            // UI Scale Selector (persisted; 100% corresponds to the crisp 1.15x physical baseline)
            let scale_pct = (app.ui_scale * 100.0).round() as i32;
            let mut chosen_scale = app.ui_scale;
            ComboBox::from_id_salt("ui_scale_selector")
                .selected_text(
                    RichText::new(format!("UI: {}%", scale_pct))
                        .size(11.5)
                        .strong()
                        .color(ACCENT_CYAN),
                )
                .width(88.0)
                .show_ui(ui, |ui| {
                    for pct in [80, 90, 100, 110, 120, 130] {
                        let v = pct as f32 / 100.0;
                        let sel = (app.ui_scale - v).abs() < 0.01;
                        if ui.selectable_label(sel, format!("{}%", pct)).clicked() {
                            chosen_scale = v;
                        }
                    }
                });
            if (chosen_scale - app.ui_scale).abs() > 0.001 {
                app.set_ui_scale(chosen_scale);
            }

            // UNDO LAST Button
            let can_undo = !app.profile_undo_stack.is_empty();
            let undo_tip = app
                .last_profile_undo_label()
                .map(|l| format!("Undo: {} (Ctrl+Z)", l))
                .unwrap_or_else(|| "No profile edits to undo (Ctrl+Z)".to_string());
            let undo_btn = egui::Button::new(
                RichText::new("UNDO LAST")
                    .strong()
                    .size(11.5)
                    .color(if can_undo { ACCENT_AMBER } else { TEXT_MUTED }),
            )
            .fill(if can_undo {
                Color32::from_rgb(48, 38, 16)
            } else {
                Color32::from_rgb(18, 26, 34)
            })
            .stroke(Stroke::new(
                1.5_f32,
                if can_undo { ACCENT_AMBER } else { BORDER_MUTED },
            ));
            if ui.add_enabled(can_undo, undo_btn).on_hover_text(undo_tip).clicked() {
                app.undo_last_profile();
            }

            if btn_accent(ui, "PRESETS / JSON").clicked() {
                app.show_presets_modal = true;
            }

            if ui
                .button(
                    RichText::new(format!("BACKUPS ({})", app.backups.len()))
                        .strong()
                        .size(11.5),
                )
                .clicked()
            {
                app.backups = crate::backup::list_profile_backups(&app.active_save_path);
                app.show_backups_modal = true;
            }

            if btn_primary(ui, "BACKUP & SAVE PROFILE", true)
                .on_hover_text("Backup hs_mv_prof.sav and write changes to disk (Ctrl+S)")
                .clicked()
            {
                app.save_profile(false);
            }
        });

        ui.add_space(4.0);
        ui.separator();
        ui.add_space(2.0);

        // Row 2: Target Profile Save Path, Status & Folder Controls
        toolbar_row(ui, |ui| {
            ui.label(
                RichText::new("PROFILE SAVE:")
                    .size(11.5)
                    .strong()
                    .color(TEXT_MUTED),
            );
            draw_status_pill(
                ui,
                if app.is_dirty {
                    "UNSAVED CHANGES"
                } else {
                    "SYNCED"
                },
                app.is_dirty,
                false,
            );

            let mut path_display = app.active_save_path.display().to_string();
            ui.add_sized(
                [340.0, 28.0],
                TextEdit::singleline(&mut path_display)
                    .interactive(false)
                    .vertical_align(Align::Center)
                    .text_color(ACCENT_CYAN),
            );

            let active_low = app
                .active_save_path
                .to_string_lossy()
                .to_ascii_lowercase()
                .replace('/', "\\");
            let doc_low = app
                .paths
                .documents_save_dir
                .to_string_lossy()
                .to_ascii_lowercase()
                .replace('/', "\\");

            let is_doc = !doc_low.is_empty() && active_low.starts_with(&doc_low);

            if btn_source(ui, "DOCUMENTS", is_doc)
                .on_hover_text("Switch to Documents\\My Games\\FasterThanLight\\hs_mv_prof.sav")
                .clicked()
            {
                app.paths.ensure_documents_initialized();
                let target = app.paths.documents_save_dir.join("hs_mv_prof.sav");
                request_switch_path(app, target);
            }

            if ui
                .button(RichText::new("BROWSE...").size(11.5).strong())
                .clicked()
            {
                if app.is_dirty {
                    app.confirm_dialog = Some(ConfirmDialog {
                        title: "Discard Unsaved Changes?".to_string(),
                        message: "You have unsaved profile changes that will be discarded. Browse for another save anyway?".to_string(),
                        confirm_label: "BROWSE ANYWAY".to_string(),
                        danger: true,
                        action: ConfirmAction::BrowseProfile,
                    });
                } else {
                    app.browse_for_profile();
                }
            }

            if ui
                .button(RichText::new("RELOAD").size(11.5).strong())
                .on_hover_text("Reload active save file from disk (discards unsaved edits)")
                .clicked()
            {
                if app.is_dirty {
                    app.confirm_dialog = Some(ConfirmDialog {
                        title: "Reload Profile From Disk?".to_string(),
                        message: "Discard unsaved edits and reload hs_mv_prof.sav from disk?".to_string(),
                        confirm_label: "RELOAD".to_string(),
                        danger: true,
                        action: ConfirmAction::ReloadProfile,
                    });
                } else {
                    let p = app.active_save_path.clone();
                    app.load_profile_from(&p);
                    app.show_toast("Reloaded profile from disk.", false);
                }
            }

            if ui
                .button(RichText::new("OPEN FOLDER").size(11.5).strong())
                .on_hover_text("Open active save directory in Windows Explorer")
                .clicked()
            {
                app.open_active_save_folder();
            }

            if !app.last_modified_str.is_empty() {
                ui.label(
                    RichText::new(format!(
                        "({} bytes • Modified {})",
                        app.file_size, app.last_modified_str
                    ))
                    .size(11.0)
                    .color(TEXT_MUTED),
                );
            }
        });
    });
}

fn request_switch_path(app: &mut TrainerApp, target: std::path::PathBuf) {
    if app.is_dirty {
        app.confirm_dialog = Some(ConfirmDialog {
            title: "Switch Save File?".to_string(),
            message: "You have unsaved profile changes that will be discarded. Switch save file anyway?"
                .to_string(),
            confirm_label: "SWITCH SAVE".to_string(),
            danger: true,
            action: ConfirmAction::SwitchProfilePath(target),
        });
    } else {
        app.load_profile_from(&target);
        app.load_continue_state();
        app.show_toast(format!("Switched active save to: {}", target.display()), false);
    }
}

fn render_sub_bar(app: &mut TrainerApp, ui: &mut Ui) {
    ftl_panel_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        // Row 1: Primary Mode Tabs (uniform centered wrapping row)
        toolbar_row(ui, |ui| {
            let tabs = [
                (ActiveTab::Ships, "SHIP LIST & HANGAR (18 PAGES)"),
                (ActiveTab::Quests, "QUESTLINES & EVENT UNLOCKER"),
                (ActiveTab::Boons, "RENEGADES & BOONS"),
                (ActiveTab::Stats, "STATS & HIGH SCORES"),
                (ActiveTab::Continue, "ACTIVE RUN (CONTINUE.SAV)"),
            ];
            for (tab_enum, label) in tabs {
                if btn_mode_tab(ui, label, app.active_tab == tab_enum).clicked() {
                    app.active_tab = tab_enum;
                    if tab_enum == ActiveTab::Continue && !app.continue_dirty {
                        app.load_continue_state();
                    }
                }
            }
        });

        // Row 2: Dedicated Ship Search, Filter & Bulk Actions Toolbar (strictly centered 28px controls)
        if app.active_tab == ActiveTab::Ships {
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(2.0);
            toolbar_row(ui, |ui| {
                ui.add_sized(
                    [250.0, 28.0],
                    TextEdit::singleline(&mut app.ship_search)
                        .vertical_align(Align::Center)
                        .hint_text("Search ships, classes, unlocks..."),
                );
                if !app.ship_search.is_empty()
                    && ui
                        .add_sized([28.0, 28.0], egui::Button::new("X"))
                        .on_hover_text("Clear search")
                        .clicked()
                {
                    app.ship_search.clear();
                }

                ComboBox::from_id_salt("ship_status_filter")
                    .selected_text(match app.ship_filter {
                        ShipFilterStatus::All => "ALL SHIPS",
                        ShipFilterStatus::Unlocked => "UNLOCKED ONLY",
                        ShipFilterStatus::Locked => "LOCKED ONLY",
                    })
                    .width(135.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut app.ship_filter,
                            ShipFilterStatus::All,
                            "ALL SHIPS",
                        );
                        ui.selectable_value(
                            &mut app.ship_filter,
                            ShipFilterStatus::Unlocked,
                            "UNLOCKED ONLY",
                        );
                        ui.selectable_value(
                            &mut app.ship_filter,
                            ShipFilterStatus::Locked,
                            "LOCKED ONLY",
                        );
                    });

                ui.separator();

                if ui.button("UNLOCK PAGE").clicked() {
                    if let Some(page) = app.catalog.data.pages.get(app.current_page) {
                        let var_count: usize = page
                            .slots
                            .iter()
                            .flatten()
                            .map(|s| s.variants.len())
                            .sum();
                        app.confirm_dialog = Some(ConfirmDialog {
                            title: format!("Unlock {}?", page.title),
                            message: format!(
                                "Unlock all {} ship layouts on {}? (Nothing is written to disk until you save, and you can use UNDO LAST.)",
                                var_count, page.title
                            ),
                            confirm_label: "UNLOCK PAGE".to_string(),
                            danger: false,
                            action: ConfirmAction::UnlockPage(app.current_page),
                        });
                    }
                }

                if ui.button("UNLOCK ALL TYPE A").clicked() {
                    let count = app.catalog.all_ships.len();
                    app.confirm_dialog = Some(ConfirmDialog {
                        title: "Unlock All Type A Cruisers?".to_string(),
                        message: format!(
                            "Unlock the Type A layout for all {} cruisers across all 18 pages? (You can use UNDO LAST before saving.)",
                            count
                        ),
                        confirm_label: "UNLOCK ALL TYPE A".to_string(),
                        danger: false,
                        action: ConfirmAction::UnlockAllTypeA,
                    });
                }

                if btn_accent(ui, "UNLOCK ALL 342 SHIPS").clicked() {
                    let total = app.catalog.total_variants_count;
                    app.confirm_dialog = Some(ConfirmDialog {
                        title: format!("Unlock All {} Ships?", total),
                        message: format!(
                            "Unlock ALL {} ship layouts (Type A, B, and C) across every Hangar page? (You can use UNDO LAST before saving.)",
                            total
                        ),
                        confirm_label: "UNLOCK ALL SHIPS".to_string(),
                        danger: false,
                        action: ConfirmAction::UnlockAllShips,
                    });
                }

                if btn_danger(ui, "LOCK ALL").clicked() {
                    app.confirm_dialog = Some(ConfirmDialog {
                        title: "Lock All Ships?".to_string(),
                        message: "Lock ALL ships except the starter MV Kestrel? (Nothing is written to disk until you save, and you can use UNDO LAST.)".to_string(),
                        confirm_label: "LOCK ALL".to_string(),
                        danger: true,
                        action: ConfirmAction::LockAllShips,
                    });
                }
            });
        }
    });
}

// ============================================================================
// TAB 1: SHIP LIST & HANGAR (18 PAGES) + INSPECTOR
// ============================================================================

fn render_ships_tab(app: &mut TrainerApp, ui: &mut Ui) {
    // Dock Right Inspector Panel:
    // Choose a clean default width (~28% of viewport, clamped to 390..=440px)
    // and enforce a safe minimum width of 350px.
    // IMPORTANT: Reserve scrollbar width (14px) inside `ScrollArea` from Frame 0 so
    // `ScrollArea`'s scrollbar never pushes `SidePanel` wider after the first frame!
    let ideal_inspector_w = (ui.available_width() * 0.28).clamp(390.0, 440.0);
    egui::SidePanel::right("hangar_inspector_panel")
        .resizable(true)
        .show_separator_line(false)
        .default_width(ideal_inspector_w)
        .width_range(350.0..=560.0)
        .frame(ftl_panel_frame())
        .show_inside(ui, |ui| {
            let panel_inner_w = ui.available_width();
            let content_w = (panel_inner_w - 14.0).max(280.0);
            ScrollArea::vertical()
                .id_salt("inspector_scroll")
                .max_width(panel_inner_w)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_max_width(content_w);
                    render_ship_inspector(app, ui);
                });
        });

    // Left Hangar Browser (6px outer right margin matches the 6px vertical panel gaps)
    egui::CentralPanel::default()
        .frame(ftl_panel_frame().outer_margin(Margin {
            left: 0,
            right: 6,
            top: 0,
            bottom: 0,
        }))
        .show_inside(ui, |ui| {
            render_page_nav_bar(app, ui);
            ui.add_space(6.0);

            let footer_h = 40.0;
            let scroll_h = (ui.available_height() - footer_h).max(160.0);
            let scroll_w = ui.available_width();
            ScrollArea::vertical()
                .id_salt("ship_grid_scroll")
                .max_width(scroll_w)
                .max_height(scroll_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    render_ship_grid(app, ui, scroll_w, scroll_h);
                });

            ui.separator();
            ui.add_space(2.0);
            render_hangar_legend(app, ui);
        });
}

fn draw_page_arrow_button(
    app: &mut TrainerApp,
    ui: &mut Ui,
    flip_x: bool,
    fallback_lbl: &str,
    tooltip: &str,
) -> bool {
    let Some(tex) = app.textures.get(ui.ctx(), "ui/button_ship_arrow_on.png") else {
        return ui.button(fallback_lbl).on_hover_text(tooltip).clicked();
    };

    let (btn_rect, resp) = ui.allocate_exact_size(Vec2::new(46.0, 36.0), Sense::click());
    let resp = resp.on_hover_text(tooltip);
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();

    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    if ui.is_rect_visible(btn_rect) {
        // Depress slightly (+2px down) when held; draw subtle glowing backing when hovered/pressed
        let y_offset = if pressed { 2.0 } else { 0.0 };
        let visual_rect = btn_rect.translate(Vec2::new(0.0, y_offset));

        if pressed {
            ui.painter().rect(
                visual_rect,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(24, 60, 78, 175),
                Stroke::new(1.5_f32, ACCENT_CYAN),
                egui::StrokeKind::Inside,
            );
        } else if hovered {
            ui.painter().rect(
                visual_rect,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(44, 66, 86, 130),
                Stroke::new(1.2_f32, ACCENT_AMBER),
                egui::StrokeKind::Inside,
            );
        }

        let img_size = if hovered && !pressed {
            Vec2::new(42.0, 33.5)
        } else {
            Vec2::new(40.0, 32.0)
        };
        let img_rect = egui::Align2::CENTER_CENTER.align_size_within_rect(img_size, visual_rect);
        let uv = if flip_x {
            Rect::from_min_max(Pos2::new(1.0, 0.0), Pos2::new(0.0, 1.0))
        } else {
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))
        };
        let tint = if pressed {
            Color32::from_rgb(220, 250, 255)
        } else if hovered {
            Color32::WHITE
        } else {
            Color32::from_rgb(190, 214, 228)
        };
        ui.painter().image(tex.handle.id(), img_rect, uv, tint);
    }

    resp.clicked()
}

fn render_page_nav_bar(app: &mut TrainerApp, ui: &mut Ui) {
    Frame::NONE
        .fill(Color32::from_rgb(9, 17, 25))
        .stroke(Stroke::new(1.0_f32, BORDER_MUTED))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                // Left Arrow (<) with hover lighten/glow and press-down feedback
                if draw_page_arrow_button(
                    app,
                    ui,
                    false,
                    "< PREV",
                    "Previous Page (Left Arrow)",
                ) {
                    app.set_page(app.current_page as isize - 1);
                }

                // Center Page Dropdown + 18 Page Progress Dots
                let avail_mid = (ui.available_width() - 56.0).max(200.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(avail_mid, 56.0),
                    Layout::top_down(Align::Center),
                    |ui| {
                        let page_labels: Vec<(usize, usize, usize, String)> = app
                            .catalog
                            .data
                            .pages
                            .iter()
                            .map(|p| {
                                let mut tot = 0usize;
                                let mut unl = 0usize;
                                for s in p.slots.iter().flatten() {
                                    for v in &s.variants {
                                        tot += 1;
                                        if app.is_variant_unlocked(&v.id) {
                                            unl += 1;
                                        }
                                    }
                                }
                                (
                                    p.page_index,
                                    unl,
                                    tot,
                                    format!("{} [{}/{}]", p.title, unl, tot),
                                )
                            })
                            .collect();

                        let cur_text = page_labels
                            .get(app.current_page)
                            .map(|x| x.3.clone())
                            .unwrap_or_default();

                        ComboBox::from_id_salt("hangar_page_select")
                            .selected_text(RichText::new(cur_text).strong().color(ACCENT_CYAN))
                            .width(380.0)
                            .show_ui(ui, |ui| {
                                for (idx, _, _, lbl) in &page_labels {
                                    if ui
                                        .selectable_label(app.current_page == *idx, lbl)
                                        .clicked()
                                    {
                                        app.current_page = *idx;
                                    }
                                }
                            });

                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                            for (idx, unl, tot, lbl) in &page_labels {
                                let is_cur = app.current_page == *idx;
                                let is_complete = *tot > 0 && *unl == *tot;
                                let is_partial = *unl > 0 && *unl < *tot;

                                let (bg, fg, border) = if is_cur {
                                    (
                                        Color32::from_rgb(56, 44, 14),
                                        ACCENT_AMBER,
                                        ACCENT_AMBER,
                                    )
                                } else if is_complete {
                                    (
                                        Color32::from_rgb(16, 48, 28),
                                        ACCENT_GREEN,
                                        ACCENT_GREEN,
                                    )
                                } else if is_partial {
                                    (
                                        Color32::from_rgb(16, 40, 52),
                                        ACCENT_CYAN,
                                        ACCENT_CYAN,
                                    )
                                } else {
                                    (
                                        Color32::from_rgb(14, 22, 30),
                                        TEXT_MUTED,
                                        BORDER_MUTED,
                                    )
                                };

                                let dot_btn = egui::Button::new(
                                    RichText::new(format!("{}", idx + 1))
                                        .size(10.5)
                                        .strong()
                                        .color(fg),
                                )
                                .fill(bg)
                                .stroke(Stroke::new(1.0_f32, border))
                                .min_size(Vec2::new(24.0, 20.0));

                                if ui.add(dot_btn).on_hover_text(lbl).clicked() {
                                    app.current_page = *idx;
                                }
                            }
                        });
                    },
                );

                // Right Arrow (>) with hover lighten/glow and press-down feedback
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if draw_page_arrow_button(
                        app,
                        ui,
                        true,
                        "NEXT >",
                        "Next Page (Right Arrow)",
                    ) {
                        app.set_page(app.current_page as isize + 1);
                    }
                });
            });
        });
}

fn render_ship_grid(app: &mut TrainerApp, ui: &mut Ui, scroll_w: f32, scroll_h: f32) {
    let q = app.ship_search.trim().to_ascii_lowercase();
    let is_filtering = !q.is_empty() || app.ship_filter != ShipFilterStatus::All;

    let slots_to_render: Vec<Option<ShipDef>> = if is_filtering {
        app.catalog
            .all_ships
            .iter()
            .filter(|ship| {
                let any_unl = ship.variants.iter().any(|v| app.is_variant_unlocked(&v.id));
                match app.ship_filter {
                    ShipFilterStatus::Unlocked if !any_unl => return false,
                    ShipFilterStatus::Locked if any_unl => return false,
                    _ => {}
                }
                if !q.is_empty() {
                    let match_id = ship.id.to_ascii_lowercase().contains(&q);
                    let match_var = ship.variants.iter().any(|v| {
                        v.name.to_ascii_lowercase().contains(&q)
                            || v.ship_class.to_ascii_lowercase().contains(&q)
                            || v.id.to_ascii_lowercase().contains(&q)
                            || v.unlock.to_ascii_lowercase().contains(&q)
                    });
                    return match_id || match_var;
                }
                true
            })
            .cloned()
            .map(Some)
            .collect()
    } else {
        app.catalog
            .data
            .pages
            .get(app.current_page)
            .map(|p| p.slots.clone())
            .unwrap_or_default()
    };

    if is_filtering && slots_to_render.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(50.0);
            ui.label(
                RichText::new("No ships match your current search or filter criteria.")
                    .size(14.5)
                    .color(TEXT_MUTED),
            );
        });
        return;
    }

    // Reserve scrollbar width only when rows actually exceed the viewport height,
    // keeping left/right padding symmetrical on standard 2-row (10-ship) Hangar pages!
    let cols = 5usize;
    let col_gap = 8.0_f32;
    let row_spacing = 10.0_f32;
    let card_h = 244.0_f32;
    let num_rows = (slots_to_render.len() + cols - 1) / cols;
    let total_content_h =
        num_rows as f32 * card_h + num_rows.saturating_sub(1) as f32 * row_spacing;
    let scrollbar_reserve = if total_content_h > scroll_h { 14.0 } else { 0.0 };
    let grid_w = (scroll_w - scrollbar_reserve).floor().max(520.0);
    ui.set_min_width(grid_w);
    ui.set_max_width(grid_w);

    // Compute ONE exact integer card width across all rows so every card & right margin aligns pixel-for-pixel
    let card_outer_w = ((grid_w - col_gap * (cols - 1) as f32) / cols as f32)
        .floor()
        .max(120.0);

    for (row_idx, row_chunk) in slots_to_render.chunks(cols).enumerate() {
        if row_idx > 0 {
            ui.add_space(row_spacing);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(col_gap, 0.0);
            for slot_opt in row_chunk {
                ui.allocate_ui_with_layout(
                    Vec2::new(card_outer_w, card_h),
                    Layout::top_down(Align::Min),
                    |col_ui| {
                        col_ui.set_min_size(Vec2::new(card_outer_w, card_h));
                        col_ui.set_max_size(Vec2::new(card_outer_w, card_h));
                        if let Some(ship) = slot_opt {
                            render_single_ship_card(app, col_ui, ship, card_outer_w, card_h);
                        } else {
                            render_empty_hangar_slot(col_ui, card_outer_w, card_h);
                        }
                    },
                );
            }
        });
    }
}

fn render_empty_hangar_slot(ui: &mut Ui, card_w: f32, card_h: f32) {
    let inner_w = (card_w - 4.0).max(80.0);
    let inner_h = (card_h - 4.0).max(80.0);
    let resp = Frame::NONE
        .fill(Color32::from_rgba_premultiplied(8, 14, 20, 140))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::same(2))
        .show(ui, |ui| {
            ui.set_min_size(Vec2::new(inner_w, inner_h));
            ui.set_max_size(Vec2::new(inner_w, inner_h));
            ui.centered_and_justified(|ui| {
                ui.label(
                    RichText::new("EMPTY HANGAR BAY")
                        .size(11.0)
                        .color(Color32::from_rgb(76, 98, 114)),
                );
            });
        })
        .response;
    ui.painter().rect_stroke(
        resp.rect,
        CornerRadius::same(4),
        Stroke::new(1.0_f32, Color32::from_rgb(32, 48, 60)),
        egui::StrokeKind::Inside,
    );
}

fn render_single_ship_card(
    app: &mut TrainerApp,
    ui: &mut Ui,
    ship: &ShipDef,
    card_w: f32,
    card_h: f32,
) {
    let ship_idx = app.catalog.ship_by_id.get(&ship.id).copied().unwrap_or(0);
    let active_var_code = app
        .card_variant_view
        .get(&ship.id)
        .cloned()
        .unwrap_or_else(|| "A".to_string());
    let active_var = ship
        .variants
        .iter()
        .find(|v| v.variant == active_var_code)
        .or_else(|| ship.variants.first())
        .cloned();
    let Some(v_obj) = active_var else {
        return;
    };

    let is_this_unlocked = app.is_variant_unlocked(&v_obj.id);
    let is_selected = app.selected_ship_idx == ship_idx;

    let border_stroke = if is_selected {
        Stroke::new(2.0_f32, ACCENT_AMBER)
    } else if is_this_unlocked {
        Stroke::new(1.5_f32, PANEL_BORDER)
    } else {
        Stroke::new(1.0_f32, Color32::from_rgb(38, 54, 66))
    };

    // NOTE: In egui 0.31, `Frame::stroke` adds `2 * stroke.width` to layout size!
    // To keep every card 100% identical in width & height regardless of selected/unlocked/locked
    // border thickness, we reserve a constant 2px inner_margin on a zero-stroke Frame and paint
    // `border_stroke` strictly INSIDE `card_resp.rect` with `StrokeKind::Inside`.
    let content_w = (card_w - 4.0).max(116.0);
    let content_h = (card_h - 4.0).max(200.0);
    let outer_w = content_w;
    let inner_pad_w = (content_w - 16.0).floor().max(96.0);
    let lower_inner_w = (content_w - 12.0).floor().max(100.0);

    let card_resp = Frame::NONE
        .fill(CARD_BG)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::same(2))
        .show(ui, |ui| {
            ui.set_min_size(Vec2::new(content_w, content_h));
            ui.set_max_size(Vec2::new(content_w, content_h));
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);

            // 1. Top Header Bar (strictly bounded to inner_pad_w so SECRET + LOCKED never widens the card)
            let hdr_resp = Frame::NONE
                .fill(CARD_HEADER_BG)
                .inner_margin(Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(inner_pad_w, 20.0),
                        Layout::right_to_left(Align::Center),
                        |ui| {
                            ui.set_min_size(Vec2::new(inner_pad_w, 20.0));
                            ui.set_max_size(Vec2::new(inner_pad_w, 20.0));
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                            let (l_bg, l_fg, l_bd, l_txt) = if is_this_unlocked {
                                (
                                    Color32::from_rgb(16, 52, 28),
                                    ACCENT_GREEN,
                                    ACCENT_GREEN,
                                    if outer_w >= 215.0 { "UNLOCKED" } else { "ON" },
                                )
                            } else {
                                (
                                    Color32::from_rgb(28, 36, 44),
                                    TEXT_MUTED,
                                    BORDER_MUTED,
                                    if outer_w >= 215.0 { "LOCKED" } else { "OFF" },
                                )
                            };
                            draw_badge_pill(ui, l_txt, l_bg, l_fg, l_bd);
                            if ship.secret {
                                draw_badge_pill(
                                    ui,
                                    if outer_w >= 240.0 { "SECRET" } else { "SEC" },
                                    Color32::from_rgb(64, 44, 12),
                                    ACCENT_AMBER,
                                    ACCENT_AMBER,
                                );
                            }

                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                let title_txt = if v_obj.ship_class.is_empty() {
                                    &v_obj.name
                                } else {
                                    &v_obj.ship_class
                                };
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(title_txt)
                                            .size(11.5)
                                            .strong()
                                            .color(if is_selected {
                                                ACCENT_AMBER
                                            } else {
                                                Color32::WHITE
                                            }),
                                    )
                                    .truncate(),
                                );
                            });
                        },
                    );
                })
                .response
                .interact(Sense::click());

            if hdr_resp
                .on_hover_text(format!("{} — {}", v_obj.ship_class, v_obj.name))
                .clicked()
            {
                app.select_ship(ship_idx, &v_obj.variant);
            }

            // 2. Fixed 154px Hull Stage:
            //    - Hull sprite: +15% larger again (up to 104px tall, content_w-8 wide), centered ~8px lower (y = top + 86)
            //    - Top-left perk/system icons (_sys.png): +10% larger (22px tall)
            //    - Bottom-left perk/crew icon (_crew.png): +10% larger (29x27)
            //    Painted inside an exact (content_w x 154.0) stage rect so card height never shifts!
            let (stage_rect, stage_resp) =
                ui.allocate_exact_size(Vec2::new(content_w, 154.0), Sense::click());
            if ui.is_rect_visible(stage_rect) {
                ui.painter().rect_filled(
                    stage_rect,
                    CornerRadius::ZERO,
                    Color32::from_rgb(8, 15, 23),
                );

                // Ship hull sprite (centered horizontally, shifted lower to y = top + 86.0)
                if !v_obj.img.is_empty() {
                    let rel = format!("ships/{}_base.png", v_obj.img);
                    let tint = if is_this_unlocked {
                        Color32::WHITE
                    } else {
                        Color32::from_rgba_unmultiplied(105, 115, 125, 220)
                    };
                    let max_hull = Vec2::new((content_w - 8.0).max(60.0), 104.0);
                    let hull_center = Pos2::new(stage_rect.center().x, stage_rect.top() + 86.0);
                    if let Some(tex) = app.textures.get(ui.ctx(), &rel) {
                        let fitted = crate::textures::fit_size(tex.size, max_hull);
                        let img_rect = Rect::from_center_size(hull_center, fitted);
                        ui.painter().image(
                            tex.handle.id(),
                            img_rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            tint,
                        );
                    } else {
                        let ph = Rect::from_center_size(
                            hull_center,
                            Vec2::new(max_hull.x * 0.6, max_hull.y * 0.6),
                        );
                        ui.painter().rect_filled(
                            ph,
                            CornerRadius::same(3),
                            Color32::from_rgba_unmultiplied(18, 30, 42, 90),
                        );
                    }
                }

                // Top-left system/perk icons (+10% bigger: 22px tall)
                if !v_obj.sys_badge.is_empty() {
                    let rel = format!("traits/{}", v_obj.sys_badge);
                    if let Some(tex) = app.textures.get(ui.ctx(), &rel) {
                        let fitted = crate::textures::fit_size(
                            tex.size,
                            Vec2::new((content_w - 16.0).max(40.0), 22.0),
                        );
                        let pos = Pos2::new(stage_rect.left() + 8.0, stage_rect.top() + 5.0);
                        ui.painter().image(
                            tex.handle.id(),
                            Rect::from_min_size(pos, fitted),
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                }

                // Bottom-left crew/perk icon (+10% bigger: 29x27)
                if !v_obj.crew_badge.is_empty() {
                    let rel = format!("traits/{}", v_obj.crew_badge);
                    if let Some(tex) = app.textures.get(ui.ctx(), &rel) {
                        let fitted = crate::textures::fit_size(tex.size, Vec2::new(29.0, 27.0));
                        let pos = Pos2::new(
                            stage_rect.left() + 8.0,
                            stage_rect.bottom() - 5.0 - fitted.y,
                        );
                        ui.painter().image(
                            tex.handle.id(),
                            Rect::from_min_size(pos, fitted),
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                }
            }

            if stage_resp.clicked() {
                app.select_ship(ship_idx, &v_obj.variant);
            }

            // 3. Lower Control Tray: 7 Ribbons + TYPE A / B / C Toggle Pills
            Frame::NONE
                .fill(CARD_LOWER_BG)
                .inner_margin(Margin::symmetric(6, 6))
                .show(ui, |ui| {
                    ui.set_width(lower_inner_w);
                    ui.set_max_width(lower_inner_w);
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 5.0);

                    // 7 Ribbons Bar
                    let quest_key = if ship.split_quest {
                        &v_obj.id
                    } else {
                        &ship.id
                    };
                    let vic_key = if ship.split_victory {
                        &v_obj.id
                    } else {
                        &ship.id
                    };

                    let ribbon_sz = if lower_inner_w >= 175.0 { 18.0 } else { 15.0 };
                    let ribbon_gap = if lower_inner_w >= 175.0 { 4.0 } else { 2.0 };
                    let total_ribbons_w = 7.0 * ribbon_sz + 6.0 * ribbon_gap;
                    let left_pad = ((lower_inner_w - total_ribbons_w) * 0.5).max(0.0);

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(ribbon_gap, 0.0);
                        if left_pad > 0.0 {
                            ui.add_space(left_pad);
                        }
                        let q_done = app.prof.ship_quests.contains_key(quest_key);
                        let q_rel = if q_done {
                            "badges/S_Q_on.png"
                        } else {
                            "badges/S_Q_off.png"
                        };
                        if let Some(r) = app.textures.draw_fitted(
                            ui,
                            q_rel,
                            Vec2::new(ribbon_sz, ribbon_sz),
                            Color32::WHITE,
                        ) {
                            r.on_hover_text("Unlock Quest");
                        }

                        for vt in VICTORY_TYPES {
                            let v_done = app
                                .prof
                                .type_victories
                                .get(vt.key)
                                .map(|m| m.contains_key(vic_key))
                                .unwrap_or(false);
                            let v_rel = format!(
                                "badges/{}",
                                if v_done { vt.icon_on } else { vt.icon_off }
                            );
                            if let Some(r) = app.textures.draw_fitted(
                                ui,
                                &v_rel,
                                Vec2::new(ribbon_sz, ribbon_sz),
                                Color32::WHITE,
                            ) {
                                r.on_hover_text(vt.label);
                            }
                        }
                    });

                    // A / B / C Layout Pills (floored integer width so 3 pills never overflow lower_inner_w!)
                    let n_vars = ship.variants.len().max(1) as f32;
                    let pill_gap = 4.0;
                    let pill_w = ((lower_inner_w - pill_gap * (n_vars - 1.0)) / n_vars)
                        .floor()
                        .max(28.0);
                    let pills_row_w = pill_w * n_vars + pill_gap * (n_vars - 1.0);
                    let pills_left_pad = ((lower_inner_w - pills_row_w) * 0.5).floor().max(0.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(pill_gap, 0.0);
                        ui.spacing_mut().button_padding = Vec2::new(3.0, 3.0);
                        if pills_left_pad > 0.0 {
                            ui.add_space(pills_left_pad);
                        }
                        for sv in &ship.variants {
                            let sv_unl = app.is_variant_unlocked(&sv.id);
                            let is_active_view = sv.variant == v_obj.variant;
                            let (bg, fg, bd) = if sv_unl {
                                (
                                    Color32::from_rgb(18, 54, 32),
                                    ACCENT_GREEN,
                                    if is_active_view {
                                        ACCENT_AMBER
                                    } else {
                                        ACCENT_GREEN
                                    },
                                )
                            } else {
                                (
                                    Color32::from_rgb(20, 30, 40),
                                    TEXT_MUTED,
                                    if is_active_view {
                                        ACCENT_CYAN
                                    } else {
                                        BORDER_MUTED
                                    },
                                )
                            };

                            let lbl = if pill_w >= 64.0 {
                                format!("TYPE {}", sv.variant)
                            } else {
                                sv.variant.clone()
                            };
                            let (pill_rect, pill_resp) = ui.allocate_exact_size(
                                Vec2::new(pill_w, 24.0),
                                Sense::click(),
                            );
                            let fill_c = if pill_resp.hovered() {
                                if sv_unl {
                                    Color32::from_rgb(26, 74, 44)
                                } else {
                                    Color32::from_rgb(32, 48, 64)
                                }
                            } else {
                                bg
                            };
                            let stroke_c = if pill_resp.hovered() { ACCENT_AMBER } else { bd };
                            ui.painter().rect(
                                pill_rect,
                                CornerRadius::same(3),
                                fill_c,
                                Stroke::new(if is_active_view { 1.8_f32 } else { 1.0_f32 }, stroke_c),
                                egui::StrokeKind::Inside,
                            );
                            // Crisp painted vector LED indicator (glowing green dot = unlocked, hollow ring = locked)
                            let led_center = Pos2::new(pill_rect.left() + 10.0, pill_rect.center().y);
                            if sv_unl {
                                ui.painter().circle_filled(led_center, 3.6, ACCENT_GREEN);
                            } else {
                                ui.painter().circle_stroke(
                                    led_center,
                                    3.4,
                                    Stroke::new(1.3_f32, TEXT_MUTED),
                                );
                            }
                            let text_center =
                                Pos2::new(pill_rect.center().x + 5.0, pill_rect.center().y);
                            ui.painter().text(
                                text_center,
                                egui::Align2::CENTER_CENTER,
                                lbl,
                                egui::FontId::new(10.5, egui::FontFamily::Monospace),
                                fg,
                            );

                            if pill_resp
                                .on_hover_text(format!(
                                    "Click to toggle Type {} ({}) — Currently {}",
                                    sv.variant,
                                    sv.name,
                                    if sv_unl { "UNLOCKED" } else { "LOCKED" }
                                ))
                                .clicked()
                            {
                                app.card_variant_view
                                    .insert(ship.id.clone(), sv.variant.clone());
                                if sv.id == "PLAYER_SHIP_MVKESTREL" {
                                    app.show_toast(
                                        "MV Kestrel Type A is the default starter cruiser and is always unlocked.",
                                        false,
                                    );
                                } else if !sv_unl {
                                    app.push_profile_undo(format!(
                                        "Unlock {} Type {}",
                                        sv.ship_class, sv.variant
                                    ));
                                    let cascades = app.catalog.find_cascades(
                                        &app.unlocked_set,
                                        &app.prof.ship_victories,
                                        &app.prof.type_victories,
                                        std::slice::from_ref(&sv.id),
                                        &[],
                                        "flagship",
                                    );
                                    app.set_variant_unlocked(&sv.id, true);
                                    if !cascades.is_empty() {
                                        let ids: Vec<String> =
                                            cascades.into_iter().map(|c| c.variant_id).collect();
                                        app.open_cascade_modal_for_ships(
                                            format!(
                                                "Collection Milestone Met via {} Type {}!",
                                                sv.ship_class, sv.variant
                                            ),
                                            "COLLECTION CASCADE UNLOCK".to_string(),
                                            format!(
                                                "Unlocking {} Type {} completes the prerequisite ship set for {} additional cruiser(s)!",
                                                sv.ship_class,
                                                sv.variant,
                                                ids.len()
                                            ),
                                            ids,
                                        );
                                    }
                                } else {
                                    app.push_profile_undo(format!(
                                        "Lock {} Type {}",
                                        sv.ship_class, sv.variant
                                    ));
                                    app.set_variant_unlocked(&sv.id, false);
                                }
                                app.select_ship(ship_idx, &sv.variant);
                            }
                        }
                    });
                });
        })
        .response;

    ui.painter().rect_stroke(
        card_resp.rect,
        CornerRadius::same(4),
        border_stroke,
        egui::StrokeKind::Inside,
    );
}

fn render_hangar_legend(app: &mut TrainerApp, ui: &mut Ui) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(12.0, 6.0);

        // Group each ribbon icon tightly with its own label, with 12px between groups
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            if let Some(r) = app.textures.draw_fitted(
                ui,
                "badges/S_Q_on.png",
                Vec2::new(15.0, 15.0),
                Color32::WHITE,
            ) {
                r.on_hover_text("Unlock Quest");
            }
            ui.label(RichText::new("Quest").size(11.0).color(TEXT_MUTED));
        });

        for vt in VICTORY_TYPES {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let rel = format!("badges/{}", vt.icon_on);
                app.textures
                    .draw_fitted(ui, &rel, Vec2::new(15.0, 15.0), Color32::WHITE);
                ui.label(RichText::new(vt.short_label).size(11.0).color(TEXT_MUTED));
            });
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            // Right-side breathing room so the tip text doesn't crowd the Inspector sidebar
            ui.add_space(16.0);
            ui.label(
                RichText::new(
                    "TIP:  Click A/B/C to toggle   •   Left/Right Page   •   Ctrl+Z Undo   •   Ctrl+S Save   •   Ctrl+/-/0 Scale",
                )
                .size(11.0)
                .color(TEXT_MUTED),
            );
        });
    });
}

fn render_ship_inspector(app: &mut TrainerApp, ui: &mut Ui) {
    let Some(ship) = app.catalog.all_ships.get(app.selected_ship_idx).cloned() else {
        return;
    };
    let ship_idx = app.selected_ship_idx;
    let Some(v_obj) = ship
        .variants
        .iter()
        .find(|v| v.variant == app.selected_variant)
        .or_else(|| ship.variants.first())
        .cloned()
    else {
        return;
    };

    let avail_w = ui.available_width();
    let compact = avail_w < 410.0;

    // Header & Type A/B/C Selector
    // Keeping the Type A/B/C buttons on a dedicated row below the title prevents long ship names
    // (like "The Multiverse Kestrel (Type A)") from colliding with buttons or forcing the sidebar wider.
    ui.vertical(|ui| {
        ui.label(
            RichText::new(&v_obj.ship_class)
                .size(12.0)
                .strong()
                .color(ACCENT_CYAN),
        );
        ui.label(
            RichText::new(format!("{} (Type {})", v_obj.name, v_obj.variant))
                .size(if compact { 16.0 } else { 17.5 })
                .strong()
                .color(Color32::WHITE),
        );
        ui.add(
            egui::Label::new(
                RichText::new(&v_obj.id)
                    .size(10.5)
                    .monospace()
                    .color(TEXT_MUTED),
            )
            .truncate(),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for code in ["A", "B", "C"] {
                let exists = ship.variants.iter().any(|v| v.variant == code);
                let active = v_obj.variant == code;
                let btn = egui::Button::new(
                    RichText::new(format!("TYPE {}", code))
                        .size(11.5)
                        .strong()
                        .color(if active {
                            ACCENT_AMBER
                        } else if exists {
                            Color32::WHITE
                        } else {
                            TEXT_MUTED
                        }),
                )
                .fill(if active {
                    Color32::from_rgb(44, 38, 16)
                } else {
                    Color32::from_rgb(18, 30, 42)
                })
                .stroke(Stroke::new(
                    1.5_f32,
                    if active { ACCENT_AMBER } else { BORDER_MUTED },
                ));
                if ui.add_enabled(exists, btn).clicked() {
                    app.select_ship(ship_idx, code);
                }
            }
        });
    });

    ui.add_space(6.0);

    // Hull Preview Stage
    let unlocked = app.is_variant_unlocked(&v_obj.id);
    info_card_frame().show(ui, |ui| {
        let card_w = ui.available_width();
        ui.set_width(card_w);
        let stage_h = if compact { 126.0 } else { 142.0 };
        let img_max_w = (card_w - 8.0).clamp(160.0, 340.0);
        ui.allocate_ui_with_layout(
            Vec2::new(card_w, stage_h),
            Layout::centered_and_justified(egui::Direction::TopDown),
            |ui| {
                let rel = format!("ships/{}_base.png", v_obj.img);
                let tint = if unlocked {
                    Color32::WHITE
                } else {
                    Color32::from_rgba_unmultiplied(105, 115, 125, 220)
                };
                app.textures
                    .draw_fitted(ui, &rel, Vec2::new(img_max_w, stage_h - 8.0), tint);
            },
        );
        ui.separator();
        toolbar_row(ui, |ui| {
            draw_status_pill(
                ui,
                if unlocked { "UNLOCKED" } else { "LOCKED" },
                !unlocked,
                false,
            );

            if v_obj.id == "PLAYER_SHIP_MVKESTREL" {
                ui.add_enabled(false, egui::Button::new("STARTER SHIP"));
            } else {
                let toggle_lbl = if unlocked {
                    format!("LOCK TYPE {}", v_obj.variant)
                } else {
                    format!("UNLOCK TYPE {}", v_obj.variant)
                };
                if btn_accent(ui, &toggle_lbl).clicked() {
                    app.push_profile_undo(format!(
                        "{} {} Type {}",
                        if unlocked { "Lock" } else { "Unlock" },
                        v_obj.ship_class,
                        v_obj.variant
                    ));
                    if !unlocked {
                        let cascades = app.catalog.find_cascades(
                            &app.unlocked_set,
                            &app.prof.ship_victories,
                            &app.prof.type_victories,
                            std::slice::from_ref(&v_obj.id),
                            &[],
                            "flagship",
                        );
                        app.set_variant_unlocked(&v_obj.id, true);
                        if !cascades.is_empty() {
                            let ids: Vec<String> =
                                cascades.into_iter().map(|c| c.variant_id).collect();
                            app.open_cascade_modal_for_ships(
                                format!(
                                    "Collection Milestone Met via {} Type {}!",
                                    v_obj.ship_class, v_obj.variant
                                ),
                                "COLLECTION CASCADE UNLOCK".to_string(),
                                format!(
                                    "Unlocking {} Type {} completes the prerequisite ship set for {} additional cruiser(s)!",
                                    v_obj.ship_class,
                                    v_obj.variant,
                                    ids.len()
                                ),
                                ids,
                            );
                        }
                    } else {
                        app.set_variant_unlocked(&v_obj.id, false);
                    }
                }
            }

            if ui.button("ALL A/B/C").clicked() {
                app.push_profile_undo(format!("Unlock All Layouts ({})", v_obj.ship_class));
                let var_ids: Vec<String> = ship.variants.iter().map(|v| v.id.clone()).collect();
                let cascades = app.catalog.find_cascades(
                    &app.unlocked_set,
                    &app.prof.ship_victories,
                    &app.prof.type_victories,
                    &var_ids,
                    &[],
                    "flagship",
                );
                for id in &var_ids {
                    app.set_variant_unlocked(id, true);
                }
                if !cascades.is_empty() {
                    let ids: Vec<String> = cascades.into_iter().map(|c| c.variant_id).collect();
                    app.open_cascade_modal_for_ships(
                        format!("Collection Milestone Met via {}!", v_obj.ship_class),
                        "COLLECTION CASCADE UNLOCK".to_string(),
                        format!(
                            "Unlocking all layouts of {} satisfies the unlock requirement for {} additional cruiser(s)!",
                            v_obj.ship_class,
                            ids.len()
                        ),
                        ids,
                    );
                }
            }
        });
    });

    ui.add_space(6.0);

    // Responsive Telemetry Row: 5 compact boxes when wide, or clean 3 + 2 grid when narrow
    let stat_items = [
        ("HULL HP", v_obj.hull.clone()),
        ("REACTOR", v_obj.power.clone()),
        (
            "WEAPONS",
            format!("{} ({}m)", v_obj.weapon_slots, v_obj.missiles),
        ),
        (
            "DRONES",
            format!("{} ({}d)", v_obj.drone_slots, v_obj.drone_parts),
        ),
        ("CREW CAP", v_obj.crew_limit.clone()),
    ];
    let draw_stat_box = |ui: &mut Ui, k: &str, val: &str| {
        let box_w = (ui.available_width() - 2.0).max(48.0);
        Frame::NONE
            .fill(CARD_BG)
            .stroke(Stroke::new(1.0_f32, BORDER_MUTED))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Margin::symmetric(4, 6))
            .show(ui, |ui| {
                ui.set_max_width((box_w - 8.0).max(40.0));
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(k).size(9.5).color(TEXT_MUTED));
                    ui.label(RichText::new(val).size(12.5).strong().color(ACCENT_CYAN));
                });
            });
    };
    if compact {
        ui.columns(3, |cols| {
            for i in 0..3 {
                draw_stat_box(&mut cols[i], stat_items[i].0, &stat_items[i].1);
            }
        });
        ui.add_space(4.0);
        ui.columns(2, |cols| {
            draw_stat_box(&mut cols[0], stat_items[3].0, &stat_items[3].1);
            draw_stat_box(&mut cols[1], stat_items[4].0, &stat_items[4].1);
        });
    } else {
        ui.columns(5, |cols| {
            for (i, (k, val)) in stat_items.iter().enumerate() {
                draw_stat_box(&mut cols[i], k, val);
            }
        });
    }

    ui.add_space(6.0);

    // Unlock Requirement & Questline Card
    // Wrap header + action cleanly so this row NEVER forces the sidebar wider than default_width!
    info_card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        toolbar_row(ui, |ui| {
            ui.label(
                RichText::new("UNLOCK REQUIREMENT & QUESTLINE")
                    .size(11.5)
                    .strong()
                    .color(ACCENT_CYAN),
            );
            if btn_accent(ui, "I BEAT THIS QUEST / EVENT").clicked() {
                app.trigger_inspector_quest_prompt(ship_idx, &v_obj.variant);
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(if v_obj.unlock.is_empty() {
                "No special unlock requirement listed."
            } else {
                &v_obj.unlock
            })
            .size(13.0)
            .color(TEXT_MAIN),
        );

        // Prerequisite Ship Chips
        let chips = collect_prereq_chips(app, &v_obj);
        if !chips.is_empty() {
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for (cid, clabel, met) in chips {
                    let (bg, fg, bd) = if met {
                        (
                            Color32::from_rgb(16, 48, 28),
                            ACCENT_GREEN,
                            ACCENT_GREEN,
                        )
                    } else {
                        (Color32::from_rgb(18, 28, 38), TEXT_MUTED, BORDER_MUTED)
                    };
                    let btn = egui::Button::new(
                        RichText::new(format!("{} {}", if met { "[OK]" } else { "[--]" }, clabel))
                            .size(11.0)
                            .color(fg),
                    )
                    .fill(bg)
                    .stroke(Stroke::new(1.0_f32, bd));
                    if ui
                        .add(btn)
                        .on_hover_text(format!("Jump to {} in Hangar", clabel))
                        .clicked()
                    {
                        app.jump_to_ship_in_hangar(&cid);
                    }
                }
            });
        }

        if let Some(qe) = &v_obj.quest_event {
            if !qe.narrative.is_empty() {
                ui.add_space(6.0);
                Frame::NONE
                    .fill(Color32::from_rgb(7, 13, 20))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(44, 80, 102)))
                    .corner_radius(CornerRadius::same(3))
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "IN-GAME EVENT: {}",
                                crate::catalog::format_human_event_header(
                                    &qe.event_name,
                                    &qe.source_file
                                )
                            ))
                            .size(10.5)
                            .strong()
                            .color(ACCENT_AMBER),
                        );
                        ui.label(
                            RichText::new(format!("\"{}\"", qe.narrative))
                                .size(12.0)
                                .italics()
                                .color(TEXT_MUTED),
                        );
                    });
            }
        }
    });

    ui.add_space(6.0);

    // Ship Manifest & Description
    info_card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new("SHIP MANIFEST & DESCRIPTION")
                .size(11.5)
                .strong()
                .color(ACCENT_CYAN),
        );
        ui.add_space(4.0);
        ui.label(RichText::new(&v_obj.desc).size(12.5).color(TEXT_MAIN));
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "SYSTEMS: {}",
                if v_obj.systems.is_empty() {
                    "None".to_string()
                } else {
                    v_obj.systems.join(", ")
                }
            ))
            .size(11.5)
            .color(TEXT_MUTED),
        );
        ui.label(
            RichText::new(format!(
                "STARTING CREW: {}",
                if v_obj.crew.is_empty() {
                    "Automated (No Crew)".to_string()
                } else {
                    v_obj.crew.join(", ")
                }
            ))
            .size(11.5)
            .color(TEXT_MUTED),
        );
    });

    ui.add_space(6.0);

    // Victory Ribbons & Quest Badge Editor
    info_card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let quest_key = if ship.split_quest {
            v_obj.id.clone()
        } else {
            ship.id.clone()
        };
        let vic_key = if ship.split_victory {
            v_obj.id.clone()
        } else {
            ship.id.clone()
        };

        toolbar_row(ui, |ui| {
            ui.label(
                RichText::new("VICTORY RIBBONS & QUEST BADGE")
                    .size(11.5)
                    .strong()
                    .color(ACCENT_CYAN),
            );
            if ui.button(RichText::new("MAX RIBBONS").size(11.0)).clicked() {
                app.push_profile_undo(format!("Max Ribbons ({})", v_obj.ship_class));
                let win_cands = vec![vic_key.clone(), v_obj.id.clone(), ship.id.clone()];
                let cascades = app.catalog.find_cascades(
                    &app.unlocked_set,
                    &app.prof.ship_victories,
                    &app.prof.type_victories,
                    &[],
                    &win_cands,
                    "true",
                );
                app.prof.ship_quests.insert(quest_key.clone(), 2);
                app.prof.ship_victories.insert(vic_key.clone(), 2);
                app.prof.ensure_canonical_type_victories();
                for vt in VICTORY_TYPES {
                    app.prof
                        .type_victories
                        .entry(vt.key.to_string())
                        .or_default()
                        .insert(vic_key.clone(), 2);
                }
                app.is_dirty = true;
                if !cascades.is_empty() {
                    let ids: Vec<String> = cascades.into_iter().map(|c| c.variant_id).collect();
                    app.open_cascade_modal_for_ships(
                        format!("Victory & Quest Ribbons Maxed for {}!", v_obj.ship_class),
                        "VICTORY MILESTONE UNLOCK".to_string(),
                        format!(
                            "Completing victories with {} satisfies the unlock requirement for {} additional ship(s)!",
                            v_obj.ship_class,
                            ids.len()
                        ),
                        ids,
                    );
                }
            }
        });

        ui.add_space(6.0);
        // Bounded 2-column grid of all 7 ribbon toggles so they wrap cleanly below and never extend off-screen
        let q_active = app.prof.ship_quests.contains_key(&quest_key);
        let mut ribbon_rows: Vec<(Option<&'static str>, String, &'static str, bool)> = Vec::with_capacity(7);
        ribbon_rows.push((
            None,
            if q_active {
                "badges/S_Q_on.png".to_string()
            } else {
                "badges/S_Q_off.png".to_string()
            },
            "Unlock Quest",
            q_active,
        ));
        for vt in VICTORY_TYPES {
            let earned = app
                .prof
                .type_victories
                .get(vt.key)
                .map(|m| m.contains_key(&vic_key))
                .unwrap_or(false);
            ribbon_rows.push((
                Some(vt.key),
                format!("badges/{}", if earned { vt.icon_on } else { vt.icon_off }),
                vt.label,
                earned,
            ));
        }

        let mut clicked_quest = false;
        let mut clicked_vt: Option<(&'static str, &'static str)> = None;

        for (r_idx, pair) in ribbon_rows.chunks(2).enumerate() {
            if r_idx > 0 {
                ui.add_space(5.0);
            }
            ui.columns(2, |columns| {
                for (c_idx, (vt_opt, rel_icon, label, active)) in pair.iter().enumerate() {
                    let col_ui = &mut columns[c_idx];
                    let tile_w = (col_ui.available_width() - 4.0).max(80.0);
                    if draw_ribbon_tile(app, col_ui, rel_icon, label, *active, tile_w).clicked() {
                        if let Some(vt_key) = vt_opt {
                            clicked_vt = Some((*vt_key, *label));
                        } else {
                            clicked_quest = true;
                        }
                    }
                }
            });
        }

        if clicked_quest {
            app.push_profile_undo(format!("Toggle Quest Ribbon ({})", v_obj.ship_class));
            if q_active {
                app.prof.ship_quests.shift_remove(&quest_key);
                app.is_dirty = true;
            } else {
                app.prof.ship_quests.insert(quest_key.clone(), 2);
                app.is_dirty = true;
                if !app.is_variant_unlocked(&v_obj.id) {
                    app.trigger_inspector_quest_prompt(ship_idx, &v_obj.variant);
                }
            }
        }
        if let Some((vt_key, vt_label)) = clicked_vt {
            app.toggle_victory_ribbon(ship_idx, &v_obj.variant, vt_key, vt_label);
        }
    });
}

fn draw_ribbon_tile(
    app: &mut TrainerApp,
    ui: &mut Ui,
    rel_icon: &str,
    label: &str,
    active: bool,
    tile_w: f32,
) -> egui::Response {
    let (bg, bd, fg) = if active {
        (
            Color32::from_rgb(20, 48, 34),
            ACCENT_GREEN,
            Color32::WHITE,
        )
    } else {
        (Color32::from_rgb(14, 22, 31), BORDER_MUTED, TEXT_MUTED)
    };
    Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.2_f32, bd))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.set_min_width((tile_w - 16.0).max(80.0));
            ui.set_max_width((tile_w - 16.0).max(80.0));
            ui.horizontal(|ui| {
                app.textures
                    .draw_fitted(ui, rel_icon, Vec2::new(18.0, 18.0), Color32::WHITE);
                ui.add(egui::Label::new(RichText::new(label).size(11.5).strong().color(fg)).truncate());
            });
        })
        .response
        .interact(Sense::click())
}

fn collect_prereq_chips(
    app: &TrainerApp,
    v_obj: &crate::catalog::ShipVariant,
) -> Vec<(String, String, bool)> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for rule in &v_obj.unlock_rules {
        if (rule.rule_type == 1 || rule.rule_type == 2) && !rule.ship_req.is_empty() {
            if let Some((req_ship, req_var)) = app.catalog.get_variant(&rule.ship_req) {
                if seen.insert(rule.ship_req.clone()) {
                    let suffix = if rule.rule_type == 1 {
                        format!(" (Sector {})", rule.value)
                    } else {
                        " (Victory)".to_string()
                    };
                    let met = if rule.rule_type == 2 {
                        app.prof.ship_victories.contains_key(&rule.ship_req)
                            || app.prof.ship_victories.contains_key(&req_ship.id)
                    } else {
                        app.is_variant_unlocked(&rule.ship_req)
                    };
                    out.push((
                        rule.ship_req.clone(),
                        format!("{} {}{}", req_var.ship_class, req_var.variant, suffix),
                        met,
                    ));
                }
            }
        } else if rule.rule_type == 3 && rule.other_unlocks.len() <= 16 {
            for req_id in &rule.other_unlocks {
                if let Some((_, req_var)) = app.catalog.get_variant(req_id) {
                    if seen.insert(req_id.clone()) {
                        out.push((
                            req_id.clone(),
                            format!("{} {}", req_var.ship_class, req_var.variant),
                            app.is_variant_unlocked(req_id),
                        ));
                    }
                }
            }
        } else if rule.rule_type == 5 && rule.victories.len() <= 12 {
            for vc in &rule.victories {
                if let Some((req_ship, req_var)) = app.catalog.get_variant(&vc.ship) {
                    if seen.insert(vc.ship.clone()) {
                        let met = if vc.victory_type == "any" {
                            app.prof.ship_victories.contains_key(&vc.ship)
                                || app.prof.ship_victories.contains_key(&req_ship.id)
                        } else {
                            app.prof
                                .type_victories
                                .get(&vc.victory_type)
                                .map(|m| m.contains_key(&vc.ship) || m.contains_key(&req_ship.id))
                                .unwrap_or(false)
                        };
                        let v_lbl = if vc.victory_type == "any" {
                            "Win"
                        } else {
                            &vc.victory_type
                        };
                        out.push((
                            vc.ship.clone(),
                            format!("{} {} ({})", req_var.ship_class, req_var.variant, v_lbl),
                            met,
                        ));
                    }
                }
            }
        }
    }
    out
}

// ============================================================================
// TAB 2: QUESTLINES, STORY EVENTS & BOSS UNLOCKER
// ============================================================================

fn render_quests_tab(app: &mut TrainerApp, ui: &mut Ui) {
    ftl_panel_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new("QUESTLINES, STORY EVENTS & PROGRESSION UNLOCKER")
                .size(16.0)
                .strong()
                .color(Color32::WHITE),
        );
        ui.label(
            RichText::new("Select any Multiverse questline, boss encounter, Unique Crew showdown, or milestone you've beaten to view its event description and unlock its rewards & cascades.")
                .size(12.0)
                .color(TEXT_MUTED),
        );
        ui.add_space(6.0);
        toolbar_row(ui, |ui| {
            ui.add_sized(
                [250.0, 28.0],
                TextEdit::singleline(&mut app.quest_search)
                    .vertical_align(Align::Center)
                    .hint_text("Search quests, bosses, crew, sectors..."),
            );
            if !app.quest_search.is_empty()
                && ui.add_sized([28.0, 28.0], egui::Button::new("X")).clicked()
            {
                app.quest_search.clear();
            }

            let cat_options = [
                ("all", "ALL QUEST CATEGORIES"),
                ("endings", "MAIN ENDINGS & BOSS ENCOUNTERS"),
                ("faction", "FACTION CRUISER QUESTLINES (P2–13)"),
                ("secret", "SECRET & SPECIAL CRUISER QUESTS"),
                ("crewsers", "UNIQUE CREW SHOWDOWN ('CREWSERS')"),
                ("renegades", "RENEGADE CRUISER BOSS FIGHTS"),
                ("milestones", "SECTOR 5, VICTORY & COLLECTION"),
            ];
            let cur_cat_lbl = cat_options
                .iter()
                .find(|(k, _)| *k == app.quest_category)
                .map(|(_, l)| *l)
                .unwrap_or("ALL QUEST CATEGORIES");
            ComboBox::from_id_salt("quest_cat_combo")
                .selected_text(cur_cat_lbl)
                .width(250.0)
                .show_ui(ui, |ui| {
                    for (k, lbl) in cat_options {
                        ui.selectable_value(&mut app.quest_category, k.to_string(), lbl);
                    }
                });

            ComboBox::from_id_salt("quest_status_combo")
                .selected_text(match app.quest_status.as_str() {
                    "incomplete" => "INCOMPLETE / LOCKED",
                    "completed" => "COMPLETED / UNLOCKED",
                    _ => "ALL STATUSES",
                })
                .width(175.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.quest_status, "all".into(), "ALL STATUSES");
                    ui.selectable_value(
                        &mut app.quest_status,
                        "incomplete".into(),
                        "INCOMPLETE / LOCKED",
                    );
                    ui.selectable_value(
                        &mut app.quest_status,
                        "completed".into(),
                        "COMPLETED / UNLOCKED",
                    );
                });
        });
    });

    ui.add_space(6.0);

    let q = app.quest_search.trim().to_ascii_lowercase();
    let filtered_indices: Vec<usize> = app
        .catalog
        .quest_catalog
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            if !item.category.matches_filter(&app.quest_category) {
                return false;
            }
            let done = app.is_quest_completed(item);
            if app.quest_status == "completed" && !done {
                return false;
            }
            if app.quest_status == "incomplete" && done {
                return false;
            }
            if !q.is_empty() {
                return item.search_haystack.contains(&q);
            }
            true
        })
        .map(|(idx, _)| idx)
        .collect();

    let done_count = filtered_indices
        .iter()
        .filter(|&&i| app.is_quest_completed(&app.catalog.quest_catalog[i]))
        .count();

    ui.label(
        RichText::new(format!(
            "SHOWING {} OF {} • {} COMPLETED",
            filtered_indices.len(),
            app.catalog.quest_catalog.len(),
            done_count
        ))
        .size(11.5)
        .strong()
        .color(ACCENT_CYAN),
    );
    ui.add_space(4.0);

    let avail_w = ui.available_width();
    let cols = if avail_w >= 860.0 {
        3usize
    } else if avail_w >= 560.0 {
        2usize
    } else {
        1usize
    };
    let total_rows = (filtered_indices.len() + cols - 1) / cols;
    let row_height = 296.0;
    // Lock ONE exact grid & card width before ScrollArea::show_rows so every row is identical
    // and the vertical scrollbar never bounces horizontally while scrolling!
    let grid_w = (avail_w - 14.0).floor().max(320.0);
    let col_gap = 10.0_f32;
    let card_outer_w = ((grid_w - col_gap * (cols - 1) as f32) / cols as f32)
        .floor()
        .max(200.0);
    let card_inner_w = (card_outer_w - 18.0).max(180.0); // Frame inner_margin = 9 left + 9 right
    let card_inner_h = row_height - 26.0;
    let card_outer_h = card_inner_h + 18.0;
    let mut pending_jump: Option<String> = None;
    let mut pending_open_quest: Option<usize> = None;

    ScrollArea::vertical()
        .id_salt("quests_scroll")
        .max_width(avail_w)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
        .auto_shrink([false, false])
        .show_rows(ui, row_height, total_rows, |ui, row_range| {
            ui.set_min_width(grid_w);
            ui.set_max_width(grid_w);
            for row_idx in row_range {
                let start = row_idx * cols;
                let end = (start + cols).min(filtered_indices.len());
                let row_chunk = &filtered_indices[start..end];
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(col_gap, 0.0);
                    for &q_idx in row_chunk {
                        let item = app.catalog.quest_catalog[q_idx].clone();
                        let completed = app.is_quest_completed(&item);

                        let v_info = item
                            .primary_variant_id
                            .as_deref()
                            .and_then(|id| app.catalog.get_variant(id));
                        let (thumb_rel, sys_badge_rel, crew_badge_rel, is_square_icon, reward_lbl) =
                            if item.ships_optional {
                                let icon = item
                                    .achievements
                                    .first()
                                    .and_then(|a| app.catalog.ach_by_id.get(a))
                                    .filter(|a| !a.icon.is_empty())
                                    .map(|a| format!("achievements/{}.png", a.icon))
                                    .unwrap_or_else(|| "badges/S_Q_on.png".to_string());
                                (
                                    icon,
                                    String::new(),
                                    String::new(),
                                    true,
                                    "Renegade Achievement".to_string(),
                                )
                            } else if let Some((_, vo)) = v_info {
                                // Use clean hull sprite + separate 20%-smaller corner-tucked perk icons
                                let t = if !vo.img.is_empty() {
                                    format!("ships/{}_base.png", vo.img)
                                } else if !vo.miniship.is_empty() {
                                    format!("miniships/{}", vo.miniship)
                                } else {
                                    "badges/S_Q_on.png".to_string()
                                };
                                let sys_b = if !vo.sys_badge.is_empty() {
                                    format!("traits/{}", vo.sys_badge)
                                } else {
                                    String::new()
                                };
                                let crew_b = if !vo.crew_badge.is_empty() {
                                    format!("traits/{}", vo.crew_badge)
                                } else {
                                    String::new()
                                };
                                (
                                    t,
                                    sys_b,
                                    crew_b,
                                    false,
                                    format!("{} (Type {})", vo.ship_class, vo.variant),
                                )
                            } else {
                                (
                                    "badges/S_Q_on.png".to_string(),
                                    String::new(),
                                    String::new(),
                                    true,
                                    item.ship_ids.join(", "),
                                )
                            };

                        ui.allocate_ui_with_layout(
                            Vec2::new(card_outer_w, card_outer_h),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_min_size(Vec2::new(card_outer_w, card_outer_h));
                                ui.set_max_size(Vec2::new(card_outer_w, card_outer_h));

                                Frame::NONE
                                    .fill(PANEL_BG)
                                    .stroke(Stroke::new(
                                        1.5_f32,
                                        if completed { ACCENT_GREEN } else { PANEL_BORDER },
                                    ))
                                    .corner_radius(CornerRadius::same(4))
                                    .inner_margin(Margin::same(9))
                                    .show(ui, |ui| {
                                        let inner_w = card_inner_w;
                                        let inner_h = card_inner_h;
                                        ui.set_min_size(Vec2::new(inner_w, inner_h));
                                        ui.set_max_size(Vec2::new(inner_w, inner_h));

                                        // 1. Top Header: Category & Completion Pill
                                        ui.allocate_ui_with_layout(
                                            Vec2::new(inner_w, 22.0),
                                            Layout::left_to_right(Align::Center),
                                            |ui| {
                                                draw_badge_pill(
                                                    ui,
                                                    &item.cat_label,
                                                    Color32::from_rgb(16, 42, 56),
                                                    ACCENT_CYAN,
                                                    ACCENT_CYAN,
                                                );
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        draw_status_pill(
                                                            ui,
                                                            if completed {
                                                                "COMPLETED"
                                                            } else {
                                                                "LOCKED"
                                                            },
                                                            !completed,
                                                            false,
                                                        );
                                                    },
                                                );
                                            },
                                        );

                                ui.add_space(4.0);

                                // 2. Quest Title
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&item.title)
                                            .size(14.5)
                                            .strong()
                                            .color(Color32::WHITE),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(&item.title);

                                ui.add_space(5.0);

                                // 3. Hero Row: ~20% larger Framed Ship/Achievement Preview (140x90) + larger Reward & Condition text
                                ui.allocate_ui_with_layout(
                                    Vec2::new(inner_w, 104.0),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        ui.spacing_mut().item_spacing.x = 11.0;
                                        let preview_box = Vec2::new(140.0, 90.0);
                                        let (box_rect, frame_resp) =
                                            ui.allocate_exact_size(preview_box, Sense::click());
                                        if ui.is_rect_visible(box_rect) {
                                            ui.painter().rect(
                                                box_rect,
                                                CornerRadius::same(3),
                                                INPUT_BG,
                                                Stroke::new(
                                                    1.0_f32,
                                                    if completed {
                                                        Color32::from_rgb(44, 118, 66)
                                                    } else {
                                                        BORDER_MUTED
                                                    },
                                                ),
                                                egui::StrokeKind::Inside,
                                            );

                                            let tint = if completed {
                                                Color32::WHITE
                                            } else {
                                                Color32::from_rgba_unmultiplied(210, 222, 232, 240)
                                            };
                                            let max_img = if is_square_icon {
                                                Vec2::new(72.0, 72.0)
                                            } else {
                                                Vec2::new(124.0, 72.0)
                                            };
                                            let img_center = if is_square_icon {
                                                box_rect.center()
                                            } else {
                                                Pos2::new(
                                                    box_rect.center().x,
                                                    box_rect.center().y + 3.0,
                                                )
                                            };
                                            if let Some(tex) =
                                                app.textures.get(ui.ctx(), &thumb_rel)
                                            {
                                                let fitted =
                                                    crate::textures::fit_size(tex.size, max_img);
                                                ui.painter().image(
                                                    tex.handle.id(),
                                                    Rect::from_center_size(img_center, fitted),
                                                    Rect::from_min_max(
                                                        Pos2::ZERO,
                                                        Pos2::new(1.0, 1.0),
                                                    ),
                                                    tint,
                                                );
                                            }

                                            // 20%-smaller perk icons tucked tightly into corners (3px inset)
                                            if !sys_badge_rel.is_empty() {
                                                if let Some(tex) =
                                                    app.textures.get(ui.ctx(), &sys_badge_rel)
                                                {
                                                    let fitted = crate::textures::fit_size(
                                                        tex.size,
                                                        Vec2::new(134.0, 13.0),
                                                    );
                                                    let pos = Pos2::new(
                                                        box_rect.left() + 3.0,
                                                        box_rect.top() + 3.0,
                                                    );
                                                    ui.painter().image(
                                                        tex.handle.id(),
                                                        Rect::from_min_size(pos, fitted),
                                                        Rect::from_min_max(
                                                            Pos2::ZERO,
                                                            Pos2::new(1.0, 1.0),
                                                        ),
                                                        Color32::WHITE,
                                                    );
                                                }
                                            }
                                            if !crew_badge_rel.is_empty() {
                                                if let Some(tex) =
                                                    app.textures.get(ui.ctx(), &crew_badge_rel)
                                                {
                                                    let fitted = crate::textures::fit_size(
                                                        tex.size,
                                                        Vec2::new(18.0, 18.0),
                                                    );
                                                    let pos = Pos2::new(
                                                        box_rect.left() + 3.0,
                                                        box_rect.bottom() - 3.0 - fitted.y,
                                                    );
                                                    ui.painter().image(
                                                        tex.handle.id(),
                                                        Rect::from_min_size(pos, fitted),
                                                        Rect::from_min_max(
                                                            Pos2::ZERO,
                                                            Pos2::new(1.0, 1.0),
                                                        ),
                                                        Color32::WHITE,
                                                    );
                                                }
                                            }
                                        }

                                        if let Some(pid) = &item.primary_variant_id {
                                            let click_resp = frame_resp.on_hover_text(format!(
                                                "Jump to {} in Hangar",
                                                reward_lbl
                                            ));
                                            if click_resp.hovered() {
                                                ui.ctx()
                                                    .set_cursor_icon(egui::CursorIcon::PointingHand);
                                            }
                                            if click_resp.clicked() {
                                                pending_jump = Some(pid.clone());
                                            }
                                        }

                                        let text_col_w = (inner_w - 154.0).max(100.0);
                                        ui.allocate_ui_with_layout(
                                            Vec2::new(text_col_w, 104.0),
                                            Layout::top_down(Align::Min),
                                            |ui| {
                                                ui.spacing_mut().item_spacing.y = 4.0;
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(format!(
                                                            "REWARD: {}",
                                                            reward_lbl
                                                        ))
                                                        .size(12.5)
                                                        .strong()
                                                        .color(ACCENT_GREEN),
                                                    )
                                                    .truncate(),
                                                )
                                                .on_hover_text(format!("REWARD: {}", reward_lbl));

                                                let cond_display: String =
                                                    if item.condition.chars().count() > 155 {
                                                        format!(
                                                            "{}...",
                                                            item.condition
                                                                .chars()
                                                                .take(152)
                                                                .collect::<String>()
                                                        )
                                                    } else {
                                                        item.condition.clone()
                                                    };
                                                ui.label(
                                                    RichText::new(cond_display)
                                                        .size(12.5)
                                                        .color(TEXT_MAIN),
                                                )
                                                .on_hover_text(&item.condition);
                                            },
                                        );
                                    },
                                );

                                // 4 & 5. Bottom-Aligned Action Row, Divider, and Metadata / Narrative Strip
                                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                                    ui.add_space(2.0);
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(inner_w, 28.0),
                                        Layout::left_to_right(Align::Center),
                                        |ui| {
                                            ui.spacing_mut().interact_size.y = 28.0;
                                            ui.spacing_mut().button_padding = Vec2::new(10.0, 5.0);
                                            if let Some(pid) = &item.primary_variant_id {
                                                if ui
                                                    .button(
                                                        RichText::new("HANGAR")
                                                            .size(11.0)
                                                            .strong(),
                                                    )
                                                    .clicked()
                                                {
                                                    pending_jump = Some(pid.clone());
                                                }
                                            }
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    let btn_lbl = if completed {
                                                        "REVIEW REWARDS"
                                                    } else {
                                                        "I BEAT THIS QUEST"
                                                    };
                                                    let clicked = if completed {
                                                        ui.button(
                                                            RichText::new(btn_lbl)
                                                                .size(11.0)
                                                                .strong(),
                                                        )
                                                        .clicked()
                                                    } else {
                                                        btn_accent(ui, btn_lbl).clicked()
                                                    };
                                                    if clicked {
                                                        pending_open_quest = Some(q_idx);
                                                    }
                                                },
                                            );
                                        },
                                    );
                                    ui.separator();
                                    ui.add_space(4.0);

                                    // Compact Narrative Quote or Reward Metadata Strip (bottom-aligned above divider)
                                    if !item.narrative.is_empty() {
                                        let short_nar: String =
                                            if item.narrative.chars().count() > 115 {
                                                format!(
                                                    "{}...",
                                                    item.narrative
                                                        .chars()
                                                        .take(112)
                                                        .collect::<String>()
                                                )
                                            } else {
                                                item.narrative.clone()
                                            };
                                        Frame::NONE
                                            .fill(Color32::from_rgb(7, 13, 20))
                                            .stroke(Stroke::new(1.0_f32, BORDER_MUTED))
                                            .corner_radius(CornerRadius::same(3))
                                            .inner_margin(Margin::symmetric(7, 5))
                                            .show(ui, |ui| {
                                                ui.set_width((inner_w - 16.0).max(160.0));
                                                ui.with_layout(
                                                    Layout::top_down(Align::Min),
                                                    |ui| {
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new(&item.event_code)
                                                                    .size(11.0)
                                                                    .strong()
                                                                    .color(ACCENT_AMBER),
                                                            )
                                                            .truncate(),
                                                        );
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "\"{}\"",
                                                                short_nar
                                                            ))
                                                            .size(12.0)
                                                            .italics()
                                                            .color(TEXT_MUTED),
                                                        )
                                                        .on_hover_text(&item.narrative);
                                                    },
                                                );
                                            });
                                    } else {
                                        let mut meta_parts: Vec<String> = Vec::new();
                                        if !item.ship_ids.is_empty() {
                                            meta_parts.push(format!(
                                                "{} ship reward{}",
                                                item.ship_ids.len(),
                                                if item.ship_ids.len() == 1 { "" } else { "s" }
                                            ));
                                        }
                                        if !item.achievements.is_empty() {
                                            meta_parts.push(format!(
                                                "{} achievement{}",
                                                item.achievements.len(),
                                                if item.achievements.len() == 1 {
                                                    ""
                                                } else {
                                                    "s"
                                                }
                                            ));
                                        }
                                        if !item.meta_variables.is_empty() {
                                            meta_parts.push(format!(
                                                "{} profile flag{}",
                                                item.meta_variables.len(),
                                                if item.meta_variables.len() == 1 {
                                                    ""
                                                } else {
                                                    "s"
                                                }
                                            ));
                                        }
                                        if !meta_parts.is_empty() {
                                            Frame::NONE
                                                .fill(Color32::from_rgb(7, 13, 20))
                                                .stroke(Stroke::new(1.0_f32, BORDER_MUTED))
                                                .corner_radius(CornerRadius::same(3))
                                                .inner_margin(Margin::symmetric(7, 5))
                                                .show(ui, |ui| {
                                                    ui.set_width((inner_w - 16.0).max(160.0));
                                                    ui.with_layout(
                                                        Layout::top_down(Align::Min),
                                                        |ui| {
                                                            ui.add(
                                                                egui::Label::new(
                                                                    RichText::new(format!(
                                                                        "APPLIES: {}",
                                                                        meta_parts.join(" • ")
                                                                    ))
                                                                    .size(12.0)
                                                                    .color(TEXT_MUTED),
                                                                )
                                                                .truncate(),
                                                            );
                                                        },
                                                    );
                                                });
                                        }
                                    }
                                });
                            });
                            },
                        );
                    }
                });
            }
        });

    if let Some(pid) = pending_jump {
        app.jump_to_ship_in_hangar(&pid);
    }
    if let Some(qi) = pending_open_quest {
        let q_item = app.catalog.quest_catalog[qi].clone();
        app.open_quest_unlock_modal(q_item);
    }
}

// ============================================================================
// TAB 3: RENEGADES, CUSTOM ACHIEVEMENTS & THE JUDGES' BOONS
// ============================================================================

fn render_boons_tab(app: &mut TrainerApp, ui: &mut Ui) {
    ftl_panel_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(
                "CUSTOM ACHIEVEMENTS, RENEGADES, LOOT TRANSPORTS & THE JUDGES' BOONS",
            )
            .size(16.0)
            .strong()
            .color(Color32::WHITE),
        );
        ui.label(
            RichText::new("Toggle meta-progression achievements and starting Boons from Thest, Corby, and Wakeson (auto-syncing prof_*_boon_* & Judge intro flags).")
                .size(12.0)
                .color(TEXT_MUTED),
        );
        ui.add_space(6.0);
        toolbar_row(ui, |ui| {
            ui.add_sized(
                [230.0, 28.0],
                TextEdit::singleline(&mut app.boon_search)
                    .vertical_align(Align::Center)
                    .hint_text("Search boons, crew, renegades..."),
            );
            if !app.boon_search.is_empty()
                && ui.add_sized([28.0, 28.0], egui::Button::new("X")).clicked()
            {
                app.boon_search.clear();
            }

            let cur_sec_lbl = if app.boon_section == "all" {
                "ALL 16 SECTIONS".to_string()
            } else {
                app.boon_section.to_ascii_uppercase()
            };
            ComboBox::from_id_salt("boon_sec_combo")
                .selected_text(cur_sec_lbl)
                .width(220.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.boon_section, "all".into(), "ALL 16 SECTIONS");
                    for sec in &app.catalog.data.achievement_sections {
                        ui.selectable_value(
                            &mut app.boon_section,
                            sec.title.clone(),
                            format!("{} ({})", sec.title.to_ascii_uppercase(), sec.items.len()),
                        );
                    }
                });

            ComboBox::from_id_salt("boon_status_combo")
                .selected_text(match app.boon_status.as_str() {
                    "unlocked" => "UNLOCKED ONLY",
                    "locked" => "LOCKED ONLY",
                    _ => "ALL STATUSES",
                })
                .width(145.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.boon_status, "all".into(), "ALL STATUSES");
                    ui.selectable_value(
                        &mut app.boon_status,
                        "unlocked".into(),
                        "UNLOCKED ONLY",
                    );
                    ui.selectable_value(&mut app.boon_status, "locked".into(), "LOCKED ONLY");
                });

            ui.separator();

            if btn_accent(ui, "UNLOCK ALL").clicked() {
                app.confirm_dialog = Some(ConfirmDialog {
                    title: "Unlock All Achievements & Boons?".to_string(),
                    message: "Unlock ALL Custom Achievements, Renegades, Transports & Judge Boons (and Judge intro flags)? You can use UNDO LAST before saving.".to_string(),
                    confirm_label: "UNLOCK ALL BOONS".to_string(),
                    danger: false,
                    action: ConfirmAction::UnlockAllBoons,
                });
            }
            if btn_danger(ui, "RESET ALL").clicked() {
                app.confirm_dialog = Some(ConfirmDialog {
                    title: "Reset All Achievements & Boons?".to_string(),
                    message: "Reset ALL custom achievements and Judge boons? (Nothing is written to disk until you save, and you can use UNDO LAST.)".to_string(),
                    confirm_label: "RESET ALL".to_string(),
                    danger: true,
                    action: ConfirmAction::ResetAllBoons,
                });
            }
        });
    });

    ui.add_space(6.0);

    let q = app.boon_search.trim().to_ascii_lowercase();
    let mut total_all = 0usize;
    let mut unlocked_all = 0usize;
    for sec in &app.catalog.data.achievement_sections {
        for it in &sec.items {
            total_all += 1;
            if is_achievement_unlocked(it, &app.prof.custom_achievements, &app.prof.meta_variables)
            {
                unlocked_all += 1;
            }
        }
    }

    ui.label(
        RichText::new(format!(
            "TOTAL PROGRESS: {} / {} UNLOCKED",
            unlocked_all, total_all
        ))
        .size(11.5)
        .strong()
        .color(ACCENT_CYAN),
    );
    ui.add_space(4.0);

    ScrollArea::vertical()
        .id_salt("boons_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut pending_toggle: Option<(String, String)> = None;
            let mut pending_sec_toggle: Option<(usize, bool)> = None;
            let mut pending_jump: Option<String> = None;

            for (sec_idx, sec) in app.catalog.data.achievement_sections.iter().enumerate() {
                if app.boon_section != "all" && sec.title != app.boon_section {
                    continue;
                }

                let matching: Vec<&crate::catalog::AchievementItem> = sec
                    .items
                    .iter()
                    .filter(|item| {
                        let unl = is_achievement_unlocked(
                            item,
                            &app.prof.custom_achievements,
                            &app.prof.meta_variables,
                        );
                        if app.boon_status == "unlocked" && !unl {
                            return false;
                        }
                        if app.boon_status == "locked" && unl {
                            return false;
                        }
                        if !q.is_empty() {
                            return item.search_haystack.contains(&q);
                        }
                        true
                    })
                    .collect();

                if matching.is_empty() {
                    continue;
                }

                let sec_unl = sec
                    .items
                    .iter()
                    .filter(|it| {
                        is_achievement_unlocked(
                            it,
                            &app.prof.custom_achievements,
                            &app.prof.meta_variables,
                        )
                    })
                    .count();
                let all_sec_unl = sec_unl == sec.items.len();

                ftl_panel_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} ({} / {})",
                                sec.title,
                                sec_unl,
                                sec.items.len()
                            ))
                            .size(14.5)
                            .strong()
                            .color(ACCENT_AMBER),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let clicked = if all_sec_unl {
                                btn_danger(ui, "RESET SECTION").clicked()
                            } else {
                                ui.button("UNLOCK SECTION").clicked()
                            };
                            if clicked {
                                pending_sec_toggle = Some((sec_idx, !all_sec_unl));
                            }
                        });
                    });

                    ui.add_space(6.0);
                    let cols = 3usize;

                    for (row_idx, row_chunk) in matching.chunks(cols).enumerate() {
                        if row_idx > 0 {
                            ui.add_space(8.0);
                        }
                        ui.columns(cols, |columns| {
                            for (c_idx, item) in row_chunk.iter().enumerate() {
                                let ui = &mut columns[c_idx];
                                let card_w = ui.available_width();
                                let unl = is_achievement_unlocked(
                                    item,
                                    &app.prof.custom_achievements,
                                    &app.prof.meta_variables,
                                );
                                let linked_ships = app
                                    .catalog
                                    .ach_to_ships
                                    .get(&item.id)
                                    .cloned()
                                    .unwrap_or_default();

                                let mut jump_clicked = false;
                                let card_resp = Frame::NONE
                                    .fill(if unl {
                                        Color32::from_rgb(13, 30, 26)
                                    } else {
                                        CARD_BG
                                    })
                                    .stroke(Stroke::new(
                                        1.2_f32,
                                        if unl { ACCENT_GREEN } else { BORDER_MUTED },
                                    ))
                                    .corner_radius(CornerRadius::same(4))
                                    .inner_margin(Margin::same(8))
                                    .show(ui, |ui| {
                                        ui.set_width((card_w - 16.0).max(160.0));
                                        ui.horizontal(|ui| {
                                            let icon_rel = if !item.icon.is_empty() {
                                                format!("achievements/{}.png", item.icon)
                                            } else {
                                                "badges/ach_locked.png".to_string()
                                            };
                                            if app
                                                .textures
                                                .draw_fitted(
                                                    ui,
                                                    &icon_rel,
                                                    Vec2::new(42.0, 42.0),
                                                    if unl {
                                                        Color32::WHITE
                                                    } else {
                                                        Color32::from_gray(120)
                                                    },
                                                )
                                                .is_none()
                                            {
                                                app.textures.draw_fitted(
                                                    ui,
                                                    "badges/ach_locked.png",
                                                    Vec2::new(42.0, 42.0),
                                                    Color32::WHITE,
                                                );
                                            }

                                            ui.vertical(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.with_layout(
                                                        Layout::right_to_left(Align::Center),
                                                        |ui| {
                                                            ui.label(
                                                                RichText::new(if unl {
                                                                    "UNLOCKED"
                                                                } else {
                                                                    "LOCKED"
                                                                })
                                                                .size(10.5)
                                                                .strong()
                                                                .color(if unl {
                                                                    ACCENT_GREEN
                                                                } else {
                                                                    TEXT_MUTED
                                                                }),
                                                            );
                                                            ui.with_layout(
                                                                Layout::left_to_right(Align::Center),
                                                                |ui| {
                                                                    ui.add(
                                                                        egui::Label::new(
                                                                            RichText::new(
                                                                                if item.name.is_empty() {
                                                                                    &item.id
                                                                                } else {
                                                                                    &item.name
                                                                                },
                                                                            )
                                                                            .size(12.5)
                                                                            .strong()
                                                                            .color(Color32::WHITE),
                                                                        )
                                                                        .truncate(),
                                                                    );
                                                                },
                                                            );
                                                        },
                                                    );
                                                });
                                                ui.label(
                                                    RichText::new(&item.desc)
                                                        .size(11.5)
                                                        .color(TEXT_MUTED),
                                                );
                                                if let Some(first_ship) = linked_ships.first() {
                                                    let is_ren = is_renegade_achievement(&item.id);
                                                    let names: Vec<String> = linked_ships
                                                        .iter()
                                                        .map(|sid| {
                                                            app.catalog
                                                                .get_variant(sid)
                                                                .map(|(_, v)| {
                                                                    format!(
                                                                        "{} ({})",
                                                                        v.ship_class, v.variant
                                                                    )
                                                                })
                                                                .unwrap_or_else(|| sid.clone())
                                                        })
                                                        .collect();
                                                    let link_txt = format!(
                                                        "-> {} Ship: {}",
                                                        if is_ren { "Related" } else { "Associated" },
                                                        names.join(", ")
                                                    );
                                                    if ui
                                                        .small_button(
                                                            RichText::new(link_txt)
                                                                .color(ACCENT_CYAN),
                                                        )
                                                        .clicked()
                                                    {
                                                        jump_clicked = true;
                                                        pending_jump = Some(first_ship.clone());
                                                    }
                                                }
                                            });
                                        });
                                    })
                                    .response
                                    .interact(Sense::click());

                                if card_resp.clicked() && !jump_clicked {
                                    pending_toggle = Some((sec.title.clone(), item.id.clone()));
                                }
                            }
                        });
                    }
                });
                ui.add_space(8.0);
            }

            if let Some((si, target_state)) = pending_sec_toggle {
                if let Some(sec) = app.catalog.data.achievement_sections.get(si) {
                    app.confirm_dialog = Some(ConfirmDialog {
                        title: format!(
                            "{} Section: {}?",
                            if target_state { "Unlock" } else { "Reset" },
                            sec.title
                        ),
                        message: format!(
                            "{} all {} items in '{}'? (You can use UNDO LAST before saving.)",
                            if target_state { "Unlock" } else { "Reset" },
                            sec.items.len(),
                            sec.title
                        ),
                        confirm_label: if target_state {
                            "UNLOCK SECTION".to_string()
                        } else {
                            "RESET SECTION".to_string()
                        },
                        danger: !target_state,
                        action: ConfirmAction::ToggleBoonSection {
                            section_idx: si,
                            unlock: target_state,
                        },
                    });
                }
            }
            if let Some((sec_title, item_id)) = pending_toggle {
                app.toggle_achievement_card(&sec_title, &item_id);
            }
            if let Some(sid) = pending_jump {
                app.jump_to_ship_in_hangar(&sid);
            }
        });
}

// ============================================================================
// TAB 4: CAREER STATS, CREW HALL OF FAME & HIGH SCORES
// ============================================================================

fn render_stats_tab(app: &mut TrainerApp, ui: &mut Ui) {
    ScrollArea::vertical()
        .id_salt("stats_tab_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ftl_panel_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("CAREER STATS, CREW HALL OF FAME & HIGH SCORES")
                        .size(16.0)
                        .strong()
                        .color(Color32::WHITE),
                );
                ui.label(
                    RichText::new("Inspect and edit lifetime Multiverse statistics, 5 Crew Hall of Fame records, Global Top Scores, and Per-Ship High Scores in hs_mv_prof.sav.")
                        .size(12.0)
                        .color(TEXT_MUTED),
                );
            });

            ui.add_space(8.0);

            ui.columns(2, |cols| {
                // Left: 10 Career & Session Stats
                ftl_panel_frame().show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("CAREER & SESSION RECORDS")
                            .size(14.0)
                            .strong()
                            .color(ACCENT_AMBER),
                    );
                    ui.separator();

                    let pre_stats = app.prof.clone();
                    let pre_dirty = app.is_dirty;
                    let mut changed = false;
                    Grid::new("career_stats_grid")
                        .num_columns(2)
                        .spacing([14.0, 8.0])
                        .striped(true)
                        .show(ui, |ui| {
                            let mut row = |label: &str, val: &mut i32| {
                                ui.label(RichText::new(label).size(12.5).color(TEXT_MAIN));
                                if ui
                                    .add_sized(
                                        [110.0, 26.0],
                                        DragValue::new(val).range(0..=9_999_999),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                                ui.end_row();
                            };
                            row("Total Victories", &mut app.prof.stats.total_victories);
                            row("Total Games Played", &mut app.prof.stats.total_games_played);
                            row(
                                "Total Ships Defeated",
                                &mut app.prof.stats.total_ships_defeated,
                            );
                            row(
                                "Most Ships Defeated (Run)",
                                &mut app.prof.stats.most_ships_defeated,
                            );
                            row(
                                "Total Beacons Explored",
                                &mut app.prof.stats.total_beacons_explored,
                            );
                            row(
                                "Most Beacons Explored (Run)",
                                &mut app.prof.stats.most_beacons_explored,
                            );
                            row(
                                "Total Scrap Collected",
                                &mut app.prof.stats.total_scrap_collected,
                            );
                            row(
                                "Most Scrap Collected (Run)",
                                &mut app.prof.stats.most_scrap_collected,
                            );
                            row("Total Crew Hired", &mut app.prof.stats.total_crew_hired);
                            row("Most Crew Hired (Run)", &mut app.prof.stats.most_crew_hired);
                        });
                    if changed {
                        if app.last_profile_undo_label() != Some("Edit Career Stats") {
                            app.profile_undo_stack.push(crate::app_state::ProfileUndoSnapshot {
                                label: "Edit Career Stats".to_string(),
                                prof: pre_stats,
                                unlocked_set: app.unlocked_set.clone(),
                                was_dirty: pre_dirty,
                            });
                            if app.profile_undo_stack.len() > 30 {
                                app.profile_undo_stack.remove(0);
                            }
                        }
                        app.is_dirty = true;
                    }
                });

                // Right: 5 Crew Hall of Fame Records
                ftl_panel_frame().show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("CREW HALL OF FAME (5 RECORDS)")
                            .size(14.0)
                            .strong()
                            .color(ACCENT_AMBER),
                    );
                    ui.separator();

                    let record_labels = [
                        "Most Repairs",
                        "Most Combat Kills",
                        "Most Piloted Evasions",
                        "Most Jumps Survived",
                        "Most Skill Masteries",
                    ];
                    let pre_crew = app.prof.clone();
                    let pre_dirty = app.is_dirty;
                    let mut changed = false;
                    Grid::new("crew_records_grid")
                        .num_columns(5)
                        .spacing([8.0, 10.0])
                        .show(ui, |ui| {
                            for (idx, lbl) in record_labels.iter().enumerate() {
                                if let Some(rec) = app.prof.crew_records.get_mut(idx) {
                                    ui.label(
                                        RichText::new(*lbl)
                                            .size(12.0)
                                            .strong()
                                            .color(ACCENT_CYAN),
                                    );
                                    if ui
                                        .add_sized(
                                            [115.0, 26.0],
                                            TextEdit::singleline(&mut rec.name)
                                                .vertical_align(Align::Center)
                                                .hint_text("Crew Name"),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    if ui
                                        .add_sized(
                                            [95.0, 26.0],
                                            TextEdit::singleline(&mut rec.race)
                                                .vertical_align(Align::Center)
                                                .hint_text("Race"),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    ComboBox::from_id_salt(format!("cr_gender_{}", idx))
                                        .selected_text(if rec.male != 0 {
                                            "Male"
                                        } else {
                                            "Female"
                                        })
                                        .width(74.0)
                                        .show_ui(ui, |ui| {
                                            if ui
                                                .selectable_value(&mut rec.male, 1, "Male")
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                            if ui
                                                .selectable_value(&mut rec.male, 0, "Female")
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                        });
                                    if ui
                                        .add_sized(
                                            [75.0, 26.0],
                                            DragValue::new(&mut rec.value).range(0..=999_999),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    ui.end_row();
                                }
                            }
                        });
                    if changed {
                        if app.last_profile_undo_label() != Some("Edit Crew Hall of Fame") {
                            app.profile_undo_stack.push(crate::app_state::ProfileUndoSnapshot {
                                label: "Edit Crew Hall of Fame".to_string(),
                                prof: pre_crew,
                                unlocked_set: app.unlocked_set.clone(),
                                was_dirty: pre_dirty,
                            });
                            if app.profile_undo_stack.len() > 30 {
                                app.profile_undo_stack.remove(0);
                            }
                        }
                        app.is_dirty = true;
                    }
                });
            });

            ui.add_space(8.0);

            // Global Top Scores & Per-Ship High Scores
            ftl_panel_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                toolbar_row(ui, |ui| {
                    ui.label(
                        RichText::new("GLOBAL TOP SCORES & PER-SHIP HIGH SCORES")
                            .size(14.0)
                            .strong()
                            .color(ACCENT_AMBER),
                    );
                    ui.separator();

                    let cur_bp_lbl = app
                        .all_variant_ids
                        .get(app.new_score_bp_idx)
                        .map(|(_, l)| l.clone())
                        .unwrap_or_default();
                    ComboBox::from_id_salt("new_score_bp_combo")
                        .selected_text(cur_bp_lbl)
                        .width(260.0)
                        .show_ui(ui, |ui| {
                            for (i, (_, lbl)) in app.all_variant_ids.iter().enumerate() {
                                ui.selectable_value(&mut app.new_score_bp_idx, i, lbl);
                            }
                        });

                    ui.add_sized(
                        [140.0, 28.0],
                        TextEdit::singleline(&mut app.new_score_ship_name)
                            .vertical_align(Align::Center)
                            .hint_text("Ship Name"),
                    );
                    ui.label("Score:");
                    ui.add(DragValue::new(&mut app.new_score_value).range(0..=999_999));
                    ui.label("Sector:");
                    ui.add(DragValue::new(&mut app.new_score_sector).range(1..=20));
                    ComboBox::from_id_salt("new_score_diff_combo")
                        .selected_text(match app.new_score_diff {
                            0 => "Easy",
                            2 => "Hard",
                            _ => "Normal",
                        })
                        .width(80.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut app.new_score_diff, 0, "Easy");
                            ui.selectable_value(&mut app.new_score_diff, 1, "Normal");
                            ui.selectable_value(&mut app.new_score_diff, 2, "Hard");
                        });
                    ui.checkbox(&mut app.new_score_victory, "Victory");
                    if btn_accent(ui, "+ ADD SCORE").clicked() {
                        app.add_high_score_entry();
                    }
                });

                ui.separator();
                let diff_names = ["Easy", "Normal", "Hard"];

                ui.columns(2, |cols| {
                    // Global Top Scores
                    cols[0].label(
                        RichText::new("GLOBAL TOP SCORES")
                            .size(12.0)
                            .strong()
                            .color(ACCENT_CYAN),
                    );
                    if app.prof.top_scores.is_empty() {
                        cols[0].label(
                            RichText::new("No global top scores recorded yet.")
                                .color(TEXT_MUTED),
                        );
                    } else {
                        let mut del_idx: Option<usize> = None;
                        let list_clone = app.prof.top_scores.clone();
                        for (idx, sc) in list_clone.iter().enumerate() {
                            info_card_frame().show(&mut cols[0], |ui| {
                                ui.horizontal(|ui| {
                                    let thumb = app
                                        .catalog
                                        .get_variant(&sc.ship_blueprint)
                                        .map(|(_, v)| format!("ships/{}_base.png", v.img))
                                        .unwrap_or_else(|| "badges/S_F_on.png".to_string());
                                    app.textures.draw_fitted(
                                        ui,
                                        &thumb,
                                        Vec2::new(50.0, 32.0),
                                        Color32::WHITE,
                                    );
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "#{} {}",
                                                idx + 1,
                                                if sc.ship_name.is_empty() {
                                                    &sc.ship_blueprint
                                                } else {
                                                    &sc.ship_name
                                                }
                                            ))
                                            .strong()
                                            .color(Color32::WHITE),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Sector {} • {}{}",
                                                sc.sector,
                                                diff_names
                                                    .get(sc.difficulty as usize)
                                                    .unwrap_or(&"Normal"),
                                                if sc.victory != 0 { " • VICTORY" } else { "" }
                                            ))
                                            .size(11.5)
                                            .color(TEXT_MUTED),
                                        );
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if btn_danger(ui, "DEL").clicked() {
                                            del_idx = Some(idx);
                                        }
                                        ui.label(
                                            RichText::new(format!("{}", sc.score))
                                                .size(15.0)
                                                .strong()
                                                .color(ACCENT_AMBER),
                                        );
                                    });
                                });
                            });
                        }
                        if let Some(di) = del_idx {
                            app.push_profile_undo("Delete Global High Score");
                            app.prof.top_scores.remove(di);
                            app.is_dirty = true;
                        }
                    }

                    // Per-Ship High Scores
                    cols[1].label(
                        RichText::new("PER-SHIP HIGH SCORES (CUSTOM SCORE KEEPER)")
                            .size(12.0)
                            .strong()
                            .color(ACCENT_CYAN),
                    );
                    let mut flat_custom = Vec::new();
                    for (ei, entry) in app.prof.ship_scores.iter().enumerate() {
                        for (si, sc) in entry.scores.iter().enumerate() {
                            flat_custom.push((ei, si, entry.ship_id.clone(), sc.clone()));
                        }
                    }
                    if flat_custom.is_empty() {
                        cols[1].label(
                            RichText::new("No per-ship Multiverse high scores recorded yet.")
                                .color(TEXT_MUTED),
                        );
                    } else {
                        let mut del_pair: Option<(usize, usize)> = None;
                        for (ei, si, ship_id, sc) in flat_custom {
                            info_card_frame().show(&mut cols[1], |ui| {
                                ui.horizontal(|ui| {
                                    let v_info = app
                                        .catalog
                                        .get_variant(&ship_id)
                                        .or_else(|| app.catalog.get_variant(&sc.ship_blueprint));
                                    let thumb = v_info
                                        .map(|(_, v)| format!("ships/{}_base.png", v.img))
                                        .unwrap_or_else(|| "badges/S_F_on.png".to_string());
                                    app.textures.draw_fitted(
                                        ui,
                                        &thumb,
                                        Vec2::new(50.0, 32.0),
                                        Color32::WHITE,
                                    );
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(if sc.ship_name.is_empty() {
                                                &ship_id
                                            } else {
                                                &sc.ship_name
                                            })
                                            .strong()
                                            .color(Color32::WHITE),
                                        );
                                        let cls_txt = v_info
                                            .map(|(_, v)| format!("{} ({})", v.ship_class, v.variant))
                                            .unwrap_or_else(|| ship_id.clone());
                                        ui.label(
                                            RichText::new(format!(
                                                "{} • Sector {} • {}{}",
                                                cls_txt,
                                                sc.sector,
                                                diff_names
                                                    .get(sc.difficulty as usize)
                                                    .unwrap_or(&"Normal"),
                                                if sc.victory != 0 { " • VICTORY" } else { "" }
                                            ))
                                            .size(11.5)
                                            .color(TEXT_MUTED),
                                        );
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if btn_danger(ui, "DEL").clicked() {
                                            del_pair = Some((ei, si));
                                        }
                                        ui.label(
                                            RichText::new(format!("{}", sc.score))
                                                .size(15.0)
                                                .strong()
                                                .color(ACCENT_AMBER),
                                        );
                                    });
                                });
                            });
                        }
                        if let Some((ei, si)) = del_pair {
                            app.push_profile_undo("Delete Per-Ship High Score");
                            if let Some(entry) = app.prof.ship_scores.get_mut(ei) {
                                entry.scores.remove(si);
                                if entry.scores.is_empty() {
                                    app.prof.ship_scores.remove(ei);
                                }
                            }
                            app.is_dirty = true;
                        }
                    }
                });
            });
        });
}

// ============================================================================
// TAB 5: ACTIVE RUN (hs_mv_continue.sav) INSPECTOR & TRAINER
// ============================================================================

fn render_continue_tab(app: &mut TrainerApp, ui: &mut Ui) {
    let has_run = app.continue_run.is_some();

    ftl_panel_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("ACTIVE CAMPAIGN SAVE:")
                    .size(11.5)
                    .strong()
                    .color(TEXT_MUTED),
            );
            if !has_run {
                draw_status_pill(ui, "NO ACTIVE RUN", false, true);
            } else if app.continue_dirty {
                draw_status_pill(ui, "UNSAVED RUN EDITS", true, false);
            } else {
                draw_status_pill(ui, "RUN SYNCED", false, false);
            }
            if has_run && !app.continue_modified_str.is_empty() {
                ui.label(
                    RichText::new(format!(
                        "({} bytes • Modified {})",
                        app.continue_size, app.continue_modified_str
                    ))
                    .size(11.5)
                    .color(TEXT_MUTED),
                );
            }
        });
        ui.label(
            RichText::new("ACTIVE RUN TRAINER (hs_mv_continue.sav)")
                .size(16.0)
                .strong()
                .color(Color32::WHITE),
        );
        ui.label(
            RichText::new("Modify mid-run Hull HP, Scrap, Fuel, Missiles, Drone Parts, Reactor Power, Difficulty, and Crew Roster health & skills while preserving systems, weapons, augments, and map state.")
                .size(12.0)
                .color(TEXT_MUTED),
        );
        ui.add_space(6.0);
        toolbar_row(ui, |ui| {
            if btn_primary(ui, "BACKUP & SAVE ACTIVE RUN", has_run).clicked() {
                app.save_continue(false);
            }
            let can_undo = !app.continue_undo_stack.is_empty();
            let undo_tip = app
                .last_continue_undo_label()
                .map(|l| format!("Undo: {} (Ctrl+Z)", l))
                .unwrap_or_else(|| "No active-run edits to undo (Ctrl+Z)".to_string());
            let undo_btn = egui::Button::new(
                RichText::new("UNDO LAST")
                    .strong()
                    .size(11.5)
                    .color(if can_undo { ACCENT_AMBER } else { TEXT_MUTED }),
            )
            .fill(if can_undo {
                Color32::from_rgb(48, 38, 16)
            } else {
                Color32::from_rgb(18, 26, 34)
            })
            .stroke(Stroke::new(
                1.5_f32,
                if can_undo { ACCENT_AMBER } else { BORDER_MUTED },
            ));
            if ui.add_enabled(can_undo, undo_btn).on_hover_text(undo_tip).clicked() {
                app.undo_last_continue();
            }
            if ui
                .button(format!("RUN BACKUPS ({})", app.continue_backups.len()))
                .clicked()
            {
                app.continue_backups =
                    crate::backup::list_continue_backups(&app.continue_path);
                app.show_continue_backups_modal = true;
            }
            if ui.button("RELOAD RUN").clicked() {
                if app.continue_dirty {
                    app.confirm_dialog = Some(ConfirmDialog {
                        title: "Reload Active Run?".to_string(),
                        message: "Discard unsaved edits to hs_mv_continue.sav and reload from disk?"
                            .to_string(),
                        confirm_label: "RELOAD RUN".to_string(),
                        danger: true,
                        action: ConfirmAction::ReloadContinue,
                    });
                } else {
                    app.load_continue_state();
                    app.show_toast("Reloaded active run from disk.", false);
                }
            }
        });
    });

    ui.add_space(8.0);

    if app.continue_run.is_none() {
        ftl_panel_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.add_space(36.0);
                ui.label(
                    RichText::new("No Active Campaign Save Found")
                        .size(18.0)
                        .strong()
                        .color(ACCENT_AMBER),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "There is currently no hs_mv_continue.sav in {}. Start or continue a run in FTL: Multiverse, save & quit to main menu, then click RELOAD RUN.",
                        app.continue_path.display()
                    ))
                    .size(13.0)
                    .color(TEXT_MUTED),
                );
                ui.add_space(36.0);
            });
        });
        return;
    }

    ScrollArea::vertical()
        .id_salt("continue_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut dirty = false;
            let mut undo_label_to_push: Option<String> = None;
            let mut toast_to_show: Option<String> = None;
            let pre_edit_snapshot = app.continue_run.clone();

            if let Some(mut run) = app.continue_run.take() {
                ui.columns(2, |cols| {
                    // Left: Active Ship Overview
                    ftl_panel_frame().show(&mut cols[0], |ui| {
                        ui.set_width(ui.available_width());
                        let v_info = app.catalog.get_variant(&run.player_ship_blueprint_id);
                        let img_base = if !run.ship_gfx_base_name.is_empty() {
                            run.ship_gfx_base_name.clone()
                        } else if let Some((_, v)) = v_info {
                            v.img.clone()
                        } else {
                            "mup_mvkestrel_a".to_string()
                        };

                        ui.horizontal(|ui| {
                            app.textures.draw_fitted(
                                ui,
                                &format!("ships/{}_base.png", img_base),
                                Vec2::new(150.0, 96.0),
                                Color32::WHITE,
                            );

                            ui.vertical(|ui| {
                                let bp_lbl = if let Some((_, v)) = v_info {
                                    format!("{} ({})", v.ship_class, run.player_ship_blueprint_id)
                                } else {
                                    run.player_ship_blueprint_id.clone()
                                };
                                ui.label(
                                    RichText::new(bp_lbl)
                                        .size(11.5)
                                        .strong()
                                        .color(ACCENT_CYAN),
                                );

                                toolbar_row(ui, |ui| {
                                    let mut name_buf = run.player_ship_name.clone();
                                    if ui
                                        .add_sized(
                                            [195.0, 28.0],
                                            TextEdit::singleline(&mut name_buf)
                                                .vertical_align(Align::Center),
                                        )
                                        .changed()
                                    {
                                        run.set_ship_name_synced(name_buf);
                                        dirty = true;
                                    }

                                    ComboBox::from_id_salt("cont_diff_combo")
                                        .selected_text(match run.difficulty {
                                            0 => "EASY",
                                            2 => "HARD",
                                            _ => "NORMAL",
                                        })
                                        .width(95.0)
                                        .show_ui(ui, |ui| {
                                            if ui
                                                .selectable_value(&mut run.difficulty, 0, "EASY")
                                                .changed()
                                            {
                                                dirty = true;
                                            }
                                            if ui
                                                .selectable_value(&mut run.difficulty, 1, "NORMAL")
                                                .changed()
                                            {
                                                dirty = true;
                                            }
                                            if ui
                                                .selectable_value(&mut run.difficulty, 2, "HARD")
                                                .changed()
                                            {
                                                dirty = true;
                                            }
                                        });
                                });

                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(format!("SECTOR: {}", run.sector_number))
                                            .strong()
                                            .color(ACCENT_AMBER),
                                    );
                                    ui.label("Ships Defeated:");
                                    if ui
                                        .add(
                                            DragValue::new(&mut run.total_ships_defeated)
                                                .range(0..=99999),
                                        )
                                        .changed()
                                    {
                                        dirty = true;
                                    }
                                    ui.label("Beacons:");
                                    if ui
                                        .add(
                                            DragValue::new(&mut run.total_beacons_explored)
                                                .range(0..=99999),
                                        )
                                        .changed()
                                    {
                                        dirty = true;
                                    }
                                    ui.label("Total Scrap:");
                                    if ui
                                        .add(
                                            DragValue::new(&mut run.total_scrap_collected)
                                                .range(0..=999_999),
                                        )
                                        .changed()
                                    {
                                        dirty = true;
                                    }
                                });
                            });
                        });
                    });

                    // Right: Resources, Hull & Reactor Quick Boosts
                    ftl_panel_frame().show(&mut cols[1], |ui| {
                        ui.set_width(ui.available_width());
                        toolbar_row(ui, |ui| {
                            ui.label(
                                RichText::new("RESOURCES, HULL & REACTOR")
                                    .size(13.5)
                                    .strong()
                                    .color(ACCENT_AMBER),
                            );
                            if btn_accent(ui, "+500 SCRAP").clicked() {
                                undo_label_to_push = Some("+500 Scrap".to_string());
                                run.scrap_amt += 500;
                                dirty = true;
                            }
                            if ui.button("FULL HULL (30)").clicked() {
                                undo_label_to_push = Some("Full Hull (30)".to_string());
                                run.hull_amt = run.hull_amt.max(30);
                                dirty = true;
                            }
                            if ui.button("+25 SUPPLIES").clicked() {
                                undo_label_to_push = Some("+25 Supplies".to_string());
                                run.fuel_amt += 25;
                                run.missiles_amt += 25;
                                run.drone_parts_amt += 25;
                                dirty = true;
                            }
                            if ui.button("MAX REACTOR (25)").clicked() {
                                undo_label_to_push = Some("Max Reactor (25)".to_string());
                                run.reserve_power_capacity = run.reserve_power_capacity.max(25);
                                dirty = true;
                            }
                        });

                        ui.add_space(6.0);
                        Grid::new("cont_res_grid")
                            .num_columns(6)
                            .spacing([10.0, 6.0])
                            .show(ui, |ui| {
                                ui.label("HULL HP:");
                                if ui
                                    .add(DragValue::new(&mut run.hull_amt).range(1..=999))
                                    .changed()
                                {
                                    dirty = true;
                                }
                                ui.label("SCRAP:");
                                if ui
                                    .add(DragValue::new(&mut run.scrap_amt).range(0..=999_999))
                                    .changed()
                                {
                                    dirty = true;
                                }
                                ui.label("FUEL:");
                                if ui
                                    .add(DragValue::new(&mut run.fuel_amt).range(0..=9999))
                                    .changed()
                                {
                                    dirty = true;
                                }
                                ui.end_row();

                                ui.label("MISSILES:");
                                if ui
                                    .add(DragValue::new(&mut run.missiles_amt).range(0..=9999))
                                    .changed()
                                {
                                    dirty = true;
                                }
                                ui.label("DRONES:");
                                if ui
                                    .add(DragValue::new(&mut run.drone_parts_amt).range(0..=9999))
                                    .changed()
                                {
                                    dirty = true;
                                }
                                ui.label("REACTOR:");
                                if ui
                                    .add(
                                        DragValue::new(&mut run.reserve_power_capacity)
                                            .range(1..=60),
                                    )
                                    .changed()
                                {
                                    dirty = true;
                                }
                                ui.end_row();
                            });
                    });
                });

                ui.add_space(8.0);

                // Crew Roster & Skill Mastery
                ftl_panel_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    toolbar_row(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "CREW ROSTER & SKILL MASTERY ({} ABOARD)",
                                run.crew.len()
                            ))
                            .size(14.0)
                            .strong()
                            .color(ACCENT_AMBER),
                        );
                        if ui.button("HEAL ALL CREW").clicked() {
                            undo_label_to_push = Some("Heal All Crew".to_string());
                            for cm in &mut run.crew {
                                let target_hp = cm.max_health_display().max(cm.health);
                                cm.set_health_synced(target_hp);
                            }
                            dirty = true;
                            toast_to_show =
                                Some("Restored all crew aboard to full health.".to_string());
                        }
                        if btn_accent(ui, "MAX ALL CREW SKILLS (LV2)").clicked() {
                            undo_label_to_push = Some("Max All Crew Skills".to_string());
                            for cm in &mut run.crew {
                                cm.max_all_skills();
                            }
                            dirty = true;
                            toast_to_show = Some(
                                "Maxed all 6 skills (Lv.2 Mastery) for every crew member aboard!"
                                    .to_string(),
                            );
                        }
                    });

                    ui.separator();
                    let cols = 2usize;
                    let crew_len = run.crew.len();
                    let mut row_start = 0usize;
                    while row_start < crew_len {
                        if row_start > 0 {
                            ui.add_space(10.0);
                        }
                        let row_end = (row_start + cols).min(crew_len);
                        let row_slice = &mut run.crew[row_start..row_end];
                        ui.columns(cols, |columns| {
                            for (offset, cm) in row_slice.iter_mut().enumerate() {
                                let c_idx = row_start + offset;
                                let ui = &mut columns[offset];
                                let card_w = ui.available_width();
                                info_card_frame().show(ui, |ui| {
                                    ui.set_width((card_w - 20.0).max(240.0));
                                    toolbar_row(ui, |ui| {
                                        if ui
                                            .add_sized(
                                                [155.0, 28.0],
                                                TextEdit::singleline(&mut cm.name)
                                                    .vertical_align(Align::Center),
                                            )
                                            .changed()
                                        {
                                            dirty = true;
                                        }
                                        draw_badge_pill(
                                            ui,
                                            &cm.race,
                                            Color32::from_rgb(16, 40, 54),
                                            ACCENT_CYAN,
                                            BORDER_MUTED,
                                        );
                                        ui.label(
                                            RichText::new("HP:").size(12.0).color(TEXT_MUTED),
                                        );
                                        let mut hp_val = cm.health;
                                        if ui
                                            .add(DragValue::new(&mut hp_val).range(1..=9999))
                                            .changed()
                                        {
                                            cm.set_health_synced(hp_val);
                                            dirty = true;
                                        }
                                        if btn_accent(ui, "MAX LV2").clicked() {
                                            undo_label_to_push =
                                                Some(format!("Max Skills ({})", cm.name));
                                            cm.max_all_skills();
                                            dirty = true;
                                        }
                                    });

                                    ui.add_space(4.0);
                                    let mut skill_changed = false;
                                    Grid::new(format!("cm_skills_{}", c_idx))
                                        .num_columns(6)
                                        .spacing([8.0, 4.0])
                                        .show(ui, |ui| {
                                            let mut sk_cell =
                                                |ui: &mut Ui,
                                                 lbl: &str,
                                                 val: &mut i32,
                                                 t1: i32,
                                                 t2: i32| {
                                                    ui.vertical(|ui| {
                                                        let stars = if *val >= t2 {
                                                            "[MAX]"
                                                        } else if *val >= t1 {
                                                            "[LV1]"
                                                        } else {
                                                            "[--]"
                                                        };
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} {}",
                                                                lbl, stars
                                                            ))
                                                            .size(10.5)
                                                            .color(if *val >= t2 {
                                                                ACCENT_AMBER
                                                            } else if *val >= t1 {
                                                                ACCENT_CYAN
                                                            } else {
                                                                TEXT_MUTED
                                                            }),
                                                        );
                                                        if ui
                                                            .add(
                                                                DragValue::new(val).range(0..=999),
                                                            )
                                                            .changed()
                                                        {
                                                            skill_changed = true;
                                                        }
                                                    });
                                                };

                                            sk_cell(ui, "PILOT", &mut cm.pilot_skill, 15, 30);
                                            sk_cell(ui, "ENGINES", &mut cm.engine_skill, 15, 30);
                                            sk_cell(ui, "SHIELDS", &mut cm.shield_skill, 55, 110);
                                            sk_cell(ui, "WEAPONS", &mut cm.weapon_skill, 65, 130);
                                            sk_cell(ui, "REPAIR", &mut cm.repair_skill, 18, 36);
                                            sk_cell(ui, "COMBAT", &mut cm.combat_skill, 8, 16);
                                        });
                                    if skill_changed {
                                        cm.sync_mastery_bools();
                                        dirty = true;
                                    }
                                });
                            }
                        });
                        row_start = row_end;
                    }
                });

                app.continue_run = Some(run);
            }

            if dirty {
                if let Some(prev) = pre_edit_snapshot {
                    let is_discrete = undo_label_to_push.is_some();
                    let lbl =
                        undo_label_to_push.unwrap_or_else(|| "Edit Active Run".to_string());
                    // Coalesce continuous DragValue/TextEdit tweaks so dragging/typing doesn't flood Undo
                    let should_push = is_discrete
                        || app.last_continue_undo_label() != Some("Edit Active Run");
                    if should_push {
                        let prev_dirty = app.continue_dirty;
                        app.continue_undo_stack
                            .push(crate::app_state::ContinueUndoSnapshot {
                                label: lbl,
                                run: prev,
                                was_dirty: prev_dirty,
                            });
                        if app.continue_undo_stack.len() > 30 {
                            app.continue_undo_stack.remove(0);
                        }
                    }
                }
                app.continue_dirty = true;
            }
            if let Some(t) = toast_to_show {
                app.show_toast(t, false);
            }
        });
}
