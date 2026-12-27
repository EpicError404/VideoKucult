use eframe::egui::*;

pub const BRAND: Color32 = Color32::from_rgb(89, 71, 219);
pub fn accent(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(183, 171, 255)
    } else {
        BRAND
    }
}
pub fn soft(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(48, 44, 78)
    } else {
        Color32::from_rgb(239, 237, 255)
    }
}
pub fn muted(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(183, 190, 210)
    } else {
        Color32::from_rgb(91, 99, 126)
    }
}
pub fn border(ui: &Ui) -> Stroke {
    ui.visuals().widgets.noninteractive.bg_stroke
}
pub fn card(ui: &Ui) -> Frame {
    Frame::none()
        .rounding(15.)
        .stroke(border(ui))
        .inner_margin(20.)
        .fill(ui.visuals().panel_fill)
}
pub fn set(ctx: &Context, dark: bool) {
    let rgb = Color32::from_rgb;
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    let (base, card, field, line, text, hover) = if dark {
        (
            rgb(20, 22, 32),
            rgb(31, 34, 48),
            rgb(40, 44, 61),
            rgb(60, 64, 85),
            rgb(236, 237, 247),
            rgb(53, 57, 78),
        )
    } else {
        (
            rgb(244, 246, 251),
            Color32::WHITE,
            rgb(248, 249, 253),
            rgb(222, 226, 238),
            rgb(32, 37, 62),
            rgb(234, 236, 250),
        )
    };
    v.panel_fill = card;
    v.hyperlink_color = if dark { rgb(183, 171, 255) } else { BRAND };
    v.window_fill = card;
    v.extreme_bg_color = field;
    v.faint_bg_color = base;
    v.window_rounding = 12_f32.into();
    v.window_stroke = Stroke::new(1_f32, line);
    v.selection.bg_fill = BRAND;
    v.selection.stroke = Stroke::new(1_f32, Color32::WHITE);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.rounding = 8_f32.into();
        w.bg_stroke = Stroke::new(1_f32, line);
        w.bg_fill = field;
        w.weak_bg_fill = field;
        w.fg_stroke = Stroke::new(1.5_f32, text);
    }
    for w in [
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.weak_bg_fill = hover;
        w.bg_fill = hover;
        w.bg_stroke = Stroke::new(1_f32, rgb(145, 134, 240));
    }
    let theme = if dark { Theme::Dark } else { Theme::Light };
    ctx.set_theme(theme);
    ctx.set_visuals_of(theme, v);
    ctx.style_mut_of(theme, |s| {
        s.spacing.item_spacing = vec2(10., 8.);
        s.spacing.button_padding = vec2(12., 7.);
        s.spacing.interact_size.y = 34.;
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(14.));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(14.));
    });
}
pub fn primary(ui: &mut Ui, text: &str, width: f32) -> Response {
    let b = Button::new(RichText::new(text).size(15.).color(Color32::WHITE))
        .fill(BRAND)
        .stroke(Stroke::NONE)
        .rounding(9.);
    ui.add_sized([width, 40.], b)
        .on_hover_cursor(CursorIcon::PointingHand)
}
pub fn caption(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).color(muted(ui)).size(13.));
}
pub fn select(ui: &mut Ui, title: &str, index: &mut usize, values: &[&str]) -> bool {
    let old = *index;
    caption(ui, title);
    ComboBox::from_id_salt(title)
        .width(ui.available_width())
        .truncate()
        .selected_text(values[*index])
        .show_ui(ui, |ui| {
            for (i, v) in values.iter().enumerate() {
                ui.selectable_value(index, i, *v);
            }
        });
    old != *index
}
pub fn number(ui: &mut Ui, title: &str, n: &mut u32, max: u32) {
    caption(ui, title);
    ui.add_sized(
        [ui.available_width(), 34.],
        DragValue::new(n).range(0..=max),
    )
    .on_hover_text("Değeri yazmak için tıklayın veya sürükleyerek değiştirin.");
}
