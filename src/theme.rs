use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Frame, Margin, RichText, Stroke, TextStyle,
    Ui, Vec2,
};

pub const BG_DARK: Color32 = Color32::from_rgb(7, 11, 16);
pub const PANEL_BG: Color32 = Color32::from_rgba_premultiplied(11, 18, 26, 236);
pub const PANEL_BG_SOLID: Color32 = Color32::from_rgb(13, 22, 32);
pub const CARD_BG: Color32 = Color32::from_rgb(10, 18, 27);
pub const CARD_HEADER_BG: Color32 = Color32::from_rgb(18, 32, 46);
pub const CARD_LOWER_BG: Color32 = Color32::from_rgb(12, 23, 34);
pub const INPUT_BG: Color32 = Color32::from_rgb(6, 11, 16);

pub const PANEL_BORDER: Color32 = Color32::from_rgb(61, 91, 110);
pub const BORDER_MUTED: Color32 = Color32::from_rgb(44, 68, 84);

pub const TEXT_MAIN: Color32 = Color32::from_rgb(234, 244, 248);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(142, 169, 184);

pub const ACCENT_CYAN: Color32 = Color32::from_rgb(92, 225, 230);
pub const ACCENT_AMBER: Color32 = Color32::from_rgb(255, 190, 59);
pub const ACCENT_GREEN: Color32 = Color32::from_rgb(82, 229, 117);
pub const ACCENT_RED: Color32 = Color32::from_rgb(255, 87, 87);

pub fn apply_ftl_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(11.0, 5.0);
    style.spacing.interact_size.y = 26.0;
    style.spacing.window_margin = Margin::same(14);

    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(11.5, FontFamily::Monospace),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(13.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(12.5, FontFamily::Monospace),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(12.5, FontFamily::Monospace),
    );
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(18.0, FontFamily::Monospace),
    );

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_DARK;
    visuals.window_fill = PANEL_BG_SOLID;
    visuals.extreme_bg_color = INPUT_BG;
    visuals.faint_bg_color = CARD_BG;
    visuals.override_text_color = Some(TEXT_MAIN);
    visuals.window_stroke = Stroke::new(2.0_f32, PANEL_BORDER);
    visuals.window_corner_radius = CornerRadius::same(4);

    visuals.widgets.noninteractive.bg_fill = CARD_BG;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_MUTED);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_MAIN);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(3);

    visuals.widgets.inactive.bg_fill = Color32::from_rgb(26, 42, 56);
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(26, 42, 56);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.5_f32, Color32::from_rgb(89, 121, 142));
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(3);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(42, 68, 88);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(42, 68, 88);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.5_f32, ACCENT_AMBER);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, ACCENT_AMBER);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(3);

    visuals.widgets.active.bg_fill = Color32::from_rgb(30, 52, 68);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(30, 52, 68);
    visuals.widgets.active.bg_stroke = Stroke::new(2.0_f32, ACCENT_CYAN);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(3);

    visuals.selection.bg_fill = Color32::from_rgba_premultiplied(92, 225, 230, 55);
    visuals.selection.stroke = Stroke::new(1.5_f32, ACCENT_CYAN);

    style.visuals = visuals;
    ctx.set_style(style);
}

pub fn ftl_panel_frame() -> Frame {
    Frame::NONE
        .fill(PANEL_BG)
        .stroke(Stroke::new(2.0_f32, PANEL_BORDER))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::same(12))
}

pub fn info_card_frame() -> Frame {
    Frame::NONE
        .fill(CARD_BG)
        .stroke(Stroke::new(1.0_f32, BORDER_MUTED))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::same(10))
}

/// Left-to-right wrapping toolbar where Buttons, ComboBoxes, TextEdits, and badges share
/// the exact same 28px control height and vertical center alignment.
///
/// NOTE: `egui`'s `ui.horizontal_wrapped(...)` reads `self.spacing().interact_size.y` *before*
/// entering its closure to set `initial_size.y` (the row band height). Therefore we MUST set
/// `interact_size.y = 28.0` inside `ui.scope(...)` *prior* to calling `ui.horizontal_wrapped(...)`.
/// Never replace `ui.horizontal_wrapped` with raw `ui.with_layout(Layout::left_to_right(...))`
/// inside a `TopBottomPanel`, because raw `with_layout` does not cap `initial_size.y` and lets
/// `Frame`/`separator` widgets expand to full window height.
pub fn toolbar_row(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
        ui.spacing_mut().interact_size.y = 28.0;
        ui.spacing_mut().button_padding = Vec2::new(10.0, 5.0);
        ui.horizontal_wrapped(|ui| {
            add_contents(ui);
        });
    });
}

pub fn btn_primary(ui: &mut Ui, label: &str, enabled: bool) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .strong()
            .color(if enabled { Color32::WHITE } else { TEXT_MUTED }),
    )
    .fill(if enabled {
        Color32::from_rgb(34, 84, 46)
    } else {
        Color32::from_rgb(22, 36, 30)
    })
    .stroke(Stroke::new(
        2.0_f32,
        if enabled { ACCENT_GREEN } else { BORDER_MUTED },
    ))
    .corner_radius(CornerRadius::same(3));
    ui.add_enabled(enabled, btn)
}

pub fn btn_accent(ui: &mut Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).strong().color(Color32::WHITE))
            .fill(Color32::from_rgb(24, 68, 84))
            .stroke(Stroke::new(1.5_f32, ACCENT_CYAN))
            .corner_radius(CornerRadius::same(3)),
    )
}

pub fn btn_danger(ui: &mut Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).strong().color(Color32::from_rgb(255, 210, 210)))
            .fill(Color32::from_rgb(76, 26, 26))
            .stroke(Stroke::new(1.5_f32, ACCENT_RED))
            .corner_radius(CornerRadius::same(3)),
    )
}

pub fn btn_source(ui: &mut Ui, label: &str, is_active: bool) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .strong()
            .size(11.5)
            .color(if is_active { ACCENT_CYAN } else { Color32::WHITE }),
    )
    .fill(if is_active {
        Color32::from_rgb(20, 56, 72)
    } else {
        Color32::from_rgb(26, 42, 56)
    })
    .stroke(Stroke::new(
        1.5_f32,
        if is_active {
            ACCENT_CYAN
        } else {
            Color32::from_rgb(89, 121, 142)
        },
    ))
    .corner_radius(CornerRadius::same(3));
    ui.add(btn)
}

pub fn btn_mode_tab(ui: &mut Ui, label: &str, active: bool) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .strong()
            .size(12.5)
            .color(if active { ACCENT_AMBER } else { TEXT_MUTED }),
    )
    .fill(if active {
        Color32::from_rgb(27, 49, 66)
    } else {
        Color32::from_rgb(11, 19, 27)
    })
    .stroke(Stroke::new(
        2.0_f32,
        if active {
            ACCENT_AMBER
        } else {
            Color32::from_rgb(53, 76, 92)
        },
    ))
    .corner_radius(CornerRadius::same(3));
    ui.add(btn)
}

pub fn draw_status_pill(ui: &mut Ui, text: &str, is_dirty: bool, is_inactive: bool) {
    let (bg, fg, border) = if is_inactive {
        (
            Color32::from_rgb(22, 32, 42),
            TEXT_MUTED,
            BORDER_MUTED,
        )
    } else if is_dirty {
        (
            Color32::from_rgba_premultiplied(80, 58, 14, 210),
            ACCENT_AMBER,
            ACCENT_AMBER,
        )
    } else {
        (
            Color32::from_rgba_premultiplied(18, 62, 32, 210),
            ACCENT_GREEN,
            ACCENT_GREEN,
        )
    };
    Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).strong().color(fg));
        });
}

pub fn draw_badge_pill(ui: &mut Ui, text: &str, bg: Color32, fg: Color32, border: Color32) {
    Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).strong().color(fg));
        });
}
