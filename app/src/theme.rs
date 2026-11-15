use eframe::egui::{self, Color32, Stroke};

/// Shared colors for the calculator, navigation, forms and floating windows.
#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub background: Color32,
    pub surface: Color32,
    pub elevated: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub number: Color32,
    pub number_border: Color32,
    pub operator: Color32,
    pub secondary: Color32,
    pub danger: Color32,
    pub dark: bool,
}

impl Palette {
    pub fn new(dark: bool) -> Self {
        let rgb = Color32::from_rgb;
        if dark {
            Self {
                background: rgb(12, 16, 25),
                surface: rgb(18, 23, 32),
                elevated: rgb(24, 31, 43),
                border: rgb(39, 48, 62),
                text: rgb(241, 245, 249),
                muted: rgb(148, 163, 184),
                accent: rgb(56, 189, 248),
                accent_soft: rgb(18, 48, 65),
                number: rgb(37, 48, 65),
                number_border: rgb(57, 70, 89),
                operator: rgb(234, 88, 12),
                secondary: rgb(207, 91, 20),
                danger: rgb(251, 113, 133),
                dark,
            }
        } else {
            Self {
                background: rgb(245, 248, 252),
                surface: rgb(251, 253, 255),
                elevated: Color32::WHITE,
                border: rgb(225, 232, 240),
                text: rgb(15, 23, 42),
                muted: rgb(91, 108, 131),
                accent: rgb(2, 132, 199),
                accent_soft: rgb(224, 242, 254),
                number: rgb(226, 232, 240),
                number_border: rgb(187, 199, 214),
                operator: rgb(234, 88, 12),
                secondary: rgb(217, 119, 6),
                danger: rgb(190, 18, 60),
                dark,
            }
        }
    }

    pub fn visuals(self) -> egui::Visuals {
        let mut v = if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        v.override_text_color = Some(self.text);
        v.panel_fill = self.background;
        v.window_fill = self.surface;
        v.window_stroke = Stroke::new(1.0_f32, self.border);
        v.window_corner_radius = 16.into();
        v.menu_corner_radius = 12.into();
        v.extreme_bg_color = self.elevated;
        v.faint_bg_color = self.surface;
        v.hyperlink_color = self.accent;
        v.selection.bg_fill = self.accent_soft;
        v.selection.stroke = Stroke::new(1.0_f32, self.accent);
        for widget in [
            &mut v.widgets.noninteractive,
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            widget.corner_radius = 9.into();
            widget.fg_stroke = Stroke::new(1.0_f32, self.text);
            widget.bg_stroke = Stroke::new(1.0_f32, self.border);
            widget.bg_fill = self.elevated;
            widget.weak_bg_fill = self.elevated;
            widget.expansion = 0.0;
        }
        v.widgets.hovered.bg_fill = self.accent_soft;
        v.widgets.hovered.weak_bg_fill = self.accent_soft;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, self.accent);
        v.widgets.active.bg_fill = self.accent_soft;
        v.widgets.active.weak_bg_fill = self.accent_soft;
        v.widgets.active.bg_stroke = Stroke::new(1.5_f32, self.accent);
        v
    }
}

pub(crate) fn apply(ctx: &egui::Context, dark: bool) {
    ctx.set_visuals(Palette::new(dark).visuals());
    // egui stores a separate style per theme. Keep the geometry identical in both.
    ctx.style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(14.0, 9.0);
        style.spacing.interact_size = egui::vec2(38.0, 32.0);
        style.spacing.window_margin = egui::Margin::same(20);
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(16.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(16.0));
    });
}
