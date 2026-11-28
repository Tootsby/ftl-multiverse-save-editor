use crate::app_state::{ConfirmAction, ConfirmDialog, TrainerApp};
use crate::theme::*;
use eframe::egui::{
    self, Align, Align2, Color32, ComboBox, CornerRadius, Frame, Layout, Margin, Order, RichText,
    ScrollArea, Sense, Stroke, Vec2,
};

pub fn render_modals_and_toasts(app: &mut TrainerApp, ctx: &egui::Context) {
    if app.quest_modal.is_some() {
        render_quest_unlock_modal(app, ctx);
    }
    if app.show_presets_modal {
        render_presets_modal(app, ctx);
    }
    if app.show_backups_modal {
        render_profile_backups_modal(app, ctx);
    }
    if app.show_continue_backups_modal {
        render_continue_backups_modal(app, ctx);
    }
    if app.confirm_dialog.is_some() {
        render_confirm_dialog(app, ctx);
    }
    render_toasts(app, ctx);
}

fn draw_backdrop(ctx: &egui::Context, id_salt: &str) {
    egui::Area::new(egui::Id::new(id_salt))
        .order(Order::Middle)
        .fixed_pos(egui::Pos2::ZERO)
        .show(ctx, |ui| {
            let screen = ctx.screen_rect();
            ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(
                screen,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(2, 5, 9, 185),
            );
        });
}

fn render_quest_unlock_modal(app: &mut TrainerApp, ctx: &egui::Context) {
    draw_backdrop(ctx, "quest_modal_backdrop");

    let mut do_confirm = false;
    let mut do_cancel = false;

    egui::Window::new("QUEST / EVENT COMPLETION REWARDS")
        .order(Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(720.0, 540.0))
        .show(ctx, |ui| {
            let Some(mut modal) = app.quest_modal.take() else {
                return;
            };

            ui.horizontal(|ui| {
                draw_badge_pill(
                    ui,
                    &modal.cat_label,
                    Color32::from_rgb(16, 44, 58),
                    ACCENT_CYAN,
                    ACCENT_CYAN,
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("X").clicked() {
                        do_cancel = true;
                    }
                });
            });

            ui.label(
                RichText::new(&modal.title)
                    .size(17.5)
                    .strong()
                    .color(Color32::WHITE),
            );
            ui.add_space(4.0);

            info_card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("QUEST / EVENT REQUIREMENT")
                        .size(11.0)
                        .strong()
                        .color(ACCENT_CYAN),
                );
                ui.label(RichText::new(&modal.condition).size(12.5).color(TEXT_MAIN));
                if !modal.narrative.is_empty() {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&modal.event_code)
                            .size(10.5)
                            .color(ACCENT_AMBER),
                    );
                    ui.label(
                        RichText::new(format!("\"{}\"", modal.narrative))
                            .size(11.5)
                            .italics()
                            .color(TEXT_MUTED),
                    );
                }
            });

            ui.add_space(6.0);
            ui.label(
                RichText::new("SELECT RELEVANT SHIPS & REWARDS TO UNLOCK:")
                    .size(11.5)
                    .strong()
                    .color(ACCENT_AMBER),
            );

            let list_h = (ui.available_height() - 46.0).max(160.0);
            ScrollArea::vertical()
                .id_salt("quest_modal_rewards_scroll")
                .max_height(list_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let row_outer_w = (ui.available_width() - 12.0).max(320.0);
                    for (idx, reward) in modal.rewards.iter_mut().enumerate() {
                        if idx > 0 {
                            ui.add_space(6.0);
                        }
                        let border_c = if reward.checked {
                            if reward.is_cascade_style {
                                ACCENT_AMBER
                            } else {
                                ACCENT_GREEN
                            }
                        } else {
                            BORDER_MUTED
                        };
                        let prev_checked = reward.checked;
                        let mut cb_clicked = false;
                        let row_resp = Frame::NONE
                            .fill(if reward.checked {
                                Color32::from_rgb(13, 28, 25)
                            } else {
                                CARD_BG
                            })
                            .stroke(Stroke::new(1.2_f32, border_c))
                            .corner_radius(CornerRadius::same(4))
                            .inner_margin(Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.set_min_width((row_outer_w - 20.0).max(280.0));
                                ui.set_max_width((row_outer_w - 20.0).max(280.0));
                                ui.horizontal(|ui| {
                                    let cb_resp = ui.checkbox(&mut reward.checked, "");
                                    if cb_resp.clicked() || cb_resp.changed() {
                                        cb_clicked = true;
                                    }
                                    if app
                                        .textures
                                        .draw_fitted(
                                            ui,
                                            &reward.thumb_rel,
                                            Vec2::new(56.0, 36.0),
                                            Color32::WHITE,
                                        )
                                        .is_none()
                                    {
                                        app.textures.draw_fitted(
                                            ui,
                                            "badges/S_Q_on.png",
                                            Vec2::new(28.0, 28.0),
                                            Color32::WHITE,
                                        );
                                    }
                                    ui.vertical(|ui| {
                                        ui.set_max_width(430.0);
                                        ui.label(
                                            RichText::new(&reward.title)
                                                .size(12.5)
                                                .strong()
                                                .color(Color32::WHITE),
                                        );
                                        ui.label(
                                            RichText::new(&reward.subtitle)
                                                .size(11.0)
                                                .color(TEXT_MUTED),
                                        );
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let (bg, fg, bd) = if reward.is_cascade_style {
                                            (
                                                Color32::from_rgb(56, 40, 12),
                                                ACCENT_AMBER,
                                                ACCENT_AMBER,
                                            )
                                        } else {
                                            (
                                                Color32::from_rgb(16, 48, 30),
                                                ACCENT_GREEN,
                                                ACCENT_GREEN,
                                            )
                                        };
                                        draw_badge_pill(ui, &reward.badge_text, bg, fg, bd);
                                    });
                                });
                            })
                            .response
                            .interact(Sense::click());

                        if row_resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if row_resp.clicked() && !cb_clicked && reward.checked == prev_checked {
                            reward.checked = !reward.checked;
                        }
                    }
                });

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("CANCEL").clicked() {
                    do_cancel = true;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if btn_primary(ui, "UNLOCK SELECTED REWARDS", true).clicked() {
                        do_confirm = true;
                    }
                });
            });

            app.quest_modal = Some(modal);
        });

    if do_cancel {
        app.quest_modal = None;
    } else if do_confirm {
        app.confirm_quest_unlock_modal();
    }
}

fn render_presets_modal(app: &mut TrainerApp, ctx: &egui::Context) {
    draw_backdrop(ctx, "presets_modal_backdrop");

    let mut close_clicked = false;
    let mut preset_clicked: Option<&'static str> = None;
    let mut do_export = false;
    let mut do_import = false;
    let mut do_browse_mods = false;
    let mut do_reextract = false;

    let mods_valid = app
        .mods_dir
        .as_deref()
        .map(|d| crate::extractor::find_multiverse_archives(d).is_ok())
        .unwrap_or(false);

    egui::Window::new("PROFILE PRESETS & JSON SNAPSHOTS")
        .order(Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(660.0, 470.0))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                draw_badge_pill(
                    ui,
                    "PROFILE MANAGEMENT",
                    Color32::from_rgb(16, 44, 58),
                    ACCENT_CYAN,
                    ACCENT_CYAN,
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("X").clicked() {
                        close_clicked = true;
                    }
                });
            });

            ui.add_space(4.0);
            info_card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("ONE-CLICK MULTIVERSE PROGRESSION PRESETS")
                        .size(12.0)
                        .strong()
                        .color(ACCENT_AMBER),
                );
                ui.label(
                    RichText::new("Presets update your in-memory profile immediately — review your changes and click BACKUP & SAVE PROFILE to write to disk.")
                        .size(11.5)
                        .color(TEXT_MUTED),
                );
                ui.add_space(6.0);

                ui.columns(2, |cols| {
                    if cols[0]
                        .button("FRESH STARTER (MV KESTREL ONLY)")
                        .clicked()
                    {
                        preset_clicked = Some("starter");
                    }
                    if cols[1]
                        .button("PAGE 1 MULTIVERSE + PROTO-MV")
                        .clicked()
                    {
                        preset_clicked = Some("page1");
                    }
                    if cols[0]
                        .button("ALL FACTION CRUISERS — TYPE A (P1–13)")
                        .clicked()
                    {
                        preset_clicked = Some("factionA");
                    }
                    if cols[1]
                        .button("ALL UNIQUE CREW & CREWSERS (P14–15)")
                        .clicked()
                    {
                        preset_clicked = Some("crewsers");
                    }
                    if btn_accent(&mut cols[0], "ALL 60 JUDGE BOONS & GRANTS").clicked() {
                        preset_clicked = Some("boons");
                    }
                    if btn_primary(
                        &mut cols[1],
                        "100% COMPLETIONIST (342 SHIPS + BOONS)",
                        true,
                    )
                    .clicked()
                    {
                        preset_clicked = Some("complete100");
                    }
                });
            });

            ui.add_space(8.0);
            info_card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("EXPORT & IMPORT HUMAN-READABLE JSON SNAPSHOT")
                        .size(12.0)
                        .strong()
                        .color(ACCENT_CYAN),
                );
                ui.label(
                    RichText::new("Export your ships, ribbons, achievements, boons, stats, and high scores to a portable .json file, or import a snapshot.")
                        .size(11.5)
                        .color(TEXT_MUTED),
                );
                ui.add_space(6.0);
                toolbar_row(ui, |ui| {
                    if btn_accent(ui, "EXPORT PROFILE JSON...").clicked() {
                        do_export = true;
                    }
                    ComboBox::from_id_salt("import_json_mode_combo")
                        .selected_text(if app.import_replace_mode {
                            "IMPORT MODE: REPLACE PROFILE"
                        } else {
                            "IMPORT MODE: MERGE (KEEP EXISTING)"
                        })
                        .width(245.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut app.import_replace_mode,
                                false,
                                "IMPORT MODE: MERGE (KEEP EXISTING)",
                            );
                            ui.selectable_value(
                                &mut app.import_replace_mode,
                                true,
                                "IMPORT MODE: REPLACE PROFILE",
                            );
                        });
                    if ui.button("IMPORT JSON FILE...").clicked() {
                        do_import = true;
                    }
                });
            });

            ui.add_space(8.0);
            info_card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("LOCAL MOD ASSET EXTRACTOR (FROM YOUR FTL INSTALLATION)")
                        .size(11.5)
                        .strong()
                        .color(ACCENT_AMBER),
                );
                let mods_path_txt = app
                    .mods_dir
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "Not set — select your FTL 'mods' folder".to_string());
                ui.label(
                    RichText::new(mods_path_txt)
                        .size(11.0)
                        .monospace()
                        .color(if mods_valid { ACCENT_CYAN } else { TEXT_MUTED }),
                );
                ui.add_space(4.0);
                toolbar_row(ui, |ui| {
                    if ui.button("SET MODS FOLDER...").clicked() {
                        do_browse_mods = true;
                    }
                    if ui
                        .add_enabled(
                            mods_valid,
                            egui::Button::new(
                                RichText::new("RE-EXTRACT MOD ASSETS")
                                    .strong()
                                    .color(if mods_valid { Color32::WHITE } else { TEXT_MUTED }),
                            ),
                        )
                        .clicked()
                    {
                        do_reextract = true;
                    }
                });
            });
        });

    if close_clicked {
        app.show_presets_modal = false;
    }
    if let Some(pk) = preset_clicked {
        app.apply_preset(pk);
    }
    if do_export {
        app.export_profile_json_dialog();
    }
    if do_import {
        app.import_profile_json_dialog();
    }
    if do_browse_mods {
        app.browse_mods_dir();
    }
    if do_reextract {
        app.reextract_assets();
    }
}

fn render_profile_backups_modal(app: &mut TrainerApp, ctx: &egui::Context) {
    draw_backdrop(ctx, "prof_backups_backdrop");

    let mut close_clicked = false;
    let mut restore_req: Option<(std::path::PathBuf, String)> = None;

    egui::Window::new("PROFILE SAVE BACKUPS (hs_mv_prof.sav)")
        .order(Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(620.0, 440.0))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Every save automatically backs up hs_mv_prof.sav before writing. Click RESTORE to roll back.")
                        .size(11.5)
                        .color(TEXT_MUTED),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("X").clicked() {
                        close_clicked = true;
                    }
                });
            });
            ui.separator();

            ScrollArea::vertical()
                .id_salt("prof_backups_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if app.backups.is_empty() {
                        ui.label(
                            RichText::new("No backups found in current save directory yet.")
                                .color(TEXT_MUTED),
                        );
                    } else {
                        for b in &app.backups {
                            info_card_frame().show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(&b.name)
                                                .strong()
                                                .monospace()
                                                .color(Color32::WHITE),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{} • {} bytes",
                                                b.date_str, b.size
                                            ))
                                            .size(11.5)
                                            .color(TEXT_MUTED),
                                        );
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if btn_accent(ui, "RESTORE").clicked() {
                                            restore_req =
                                                Some((b.full_path.clone(), b.name.clone()));
                                        }
                                    });
                                });
                            });
                        }
                    }
                });
        });

    if close_clicked {
        app.show_backups_modal = false;
    }
    if let Some((b_path, b_name)) = restore_req {
        if app.is_dirty {
            app.confirm_dialog = Some(ConfirmDialog {
                title: "Restore Profile Backup?".to_string(),
                message: format!(
                    "You have unsaved changes that will be discarded. Restore {} anyway?",
                    b_name
                ),
                confirm_label: "RESTORE BACKUP".to_string(),
                danger: true,
                action: ConfirmAction::RestoreProfileBackup(b_path, b_name),
            });
        } else {
            app.execute_confirmed_action(
                ConfirmAction::RestoreProfileBackup(b_path, b_name),
                ctx,
            );
        }
    }
}

fn render_continue_backups_modal(app: &mut TrainerApp, ctx: &egui::Context) {
    draw_backdrop(ctx, "cont_backups_backdrop");

    let mut close_clicked = false;
    let mut restore_req: Option<(std::path::PathBuf, String)> = None;

    egui::Window::new("ACTIVE RUN BACKUPS (hs_mv_continue.sav)")
        .order(Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(620.0, 440.0))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Every active-run edit backs up hs_mv_continue.sav before writing. Click RESTORE to roll back.")
                        .size(11.5)
                        .color(TEXT_MUTED),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("X").clicked() {
                        close_clicked = true;
                    }
                });
            });
            ui.separator();

            ScrollArea::vertical()
                .id_salt("cont_backups_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if app.continue_backups.is_empty() {
                        ui.label(
                            RichText::new("No active-run backups found yet.").color(TEXT_MUTED),
                        );
                    } else {
                        for b in &app.continue_backups {
                            info_card_frame().show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(&b.name)
                                                .strong()
                                                .monospace()
                                                .color(Color32::WHITE),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{} • {} bytes",
                                                b.date_str, b.size
                                            ))
                                            .size(11.5)
                                            .color(TEXT_MUTED),
                                        );
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if btn_accent(ui, "RESTORE").clicked() {
                                            restore_req =
                                                Some((b.full_path.clone(), b.name.clone()));
                                        }
                                    });
                                });
                            });
                        }
                    }
                });
        });

    if close_clicked {
        app.show_continue_backups_modal = false;
    }
    if let Some((b_path, b_name)) = restore_req {
        if app.continue_dirty {
            app.confirm_dialog = Some(ConfirmDialog {
                title: "Restore Active Run Backup?".to_string(),
                message: format!(
                    "Discard unsaved run edits and restore {}?",
                    b_name
                ),
                confirm_label: "RESTORE RUN".to_string(),
                danger: true,
                action: ConfirmAction::RestoreContinueBackup(b_path, b_name),
            });
        } else {
            app.execute_confirmed_action(
                ConfirmAction::RestoreContinueBackup(b_path, b_name),
                ctx,
            );
        }
    }
}

fn render_confirm_dialog(app: &mut TrainerApp, ctx: &egui::Context) {
    draw_backdrop(ctx, "confirm_dialog_backdrop");

    let Some(dlg) = app.confirm_dialog.clone() else {
        return;
    };
    let mut confirmed = false;
    let mut cancelled = false;

    egui::Window::new(&dlg.title)
        .order(Order::Tooltip)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(460.0, 170.0))
        .show(ctx, |ui| {
            ui.add_space(6.0);
            ui.label(RichText::new(&dlg.message).size(13.0).color(TEXT_MAIN));
            ui.add_space(16.0);
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("CANCEL").clicked() {
                    cancelled = true;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let clicked = if dlg.danger {
                        btn_danger(ui, &dlg.confirm_label).clicked()
                    } else {
                        btn_primary(ui, &dlg.confirm_label, true).clicked()
                    };
                    if clicked {
                        confirmed = true;
                    }
                });
            });
        });

    if cancelled {
        app.confirm_dialog = None;
    } else if confirmed {
        app.confirm_dialog = None;
        app.execute_confirmed_action(dlg.action, ctx);
    }
}

fn render_toasts(app: &TrainerApp, ctx: &egui::Context) {
    if app.toasts.is_empty() {
        return;
    }
    egui::Area::new(egui::Id::new("toast_stack_area"))
        .order(Order::Tooltip)
        .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-18.0, -18.0))
        .interactable(false)
        .show(ctx, |ui| {
            ui.vertical(|ui| {
                for t in &app.toasts {
                    Frame::NONE
                        .fill(Color32::from_rgba_premultiplied(12, 22, 32, 245))
                        .stroke(Stroke::new(
                            1.8_f32,
                            if t.is_error { ACCENT_RED } else { ACCENT_CYAN },
                        ))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::symmetric(14, 9))
                        .show(ui, |ui| {
                            ui.set_max_width(480.0);
                            ui.label(
                                RichText::new(&t.text)
                                    .size(12.5)
                                    .strong()
                                    .color(if t.is_error {
                                        Color32::from_rgb(255, 175, 175)
                                    } else {
                                        Color32::WHITE
                                    }),
                            );
                        });
                }
            });
        });
}
