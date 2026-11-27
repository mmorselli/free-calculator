use super::*;
use crate::theme::Palette;
use egui::{pos2, vec2, Align2, Rect, Sense};

impl CalcApp {
    pub(super) fn draw_interface(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new())
            .show(ctx, |ui| {
                let bounds = ui.max_rect();
                let w = bounds.width();
                let h = bounds.height();
                let p = Palette::new(ui.visuals().dark_mode);
                let nav = if self.menu && w >= 900.0 { 210.0 } else { 64.0 };
                ui.painter().rect_filled(bounds, 0, p.background);
                ui.painter().rect_filled(
                    Rect::from_min_max(pos2(0.0, 52.0), pos2(nav, h)),
                    0,
                    p.surface,
                );
                ui.painter().line_segment(
                    [pos2(nav, 52.0), pos2(nav, h)],
                    Stroke::new(1.0_f32, p.border),
                );

                let title_rect = Rect::from_min_max(pos2(64.0, 0.0), pos2(w - 174.0, 52.0));
                let title_response = ui.interact(
                    title_rect,
                    ui.id().with("title-drag"),
                    Sense::click_and_drag(),
                );
                if title_response.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if title_response.double_clicked() {
                    let m = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!m));
                }
                ui.painter().rect_filled(
                    Rect::from_min_max(bounds.min, pos2(w, 52.0)),
                    0,
                    p.surface,
                );
                ui.painter().line_segment(
                    [pos2(0.0, 52.0), pos2(w, 52.0)],
                    Stroke::new(1.0_f32, p.border),
                );
                if rail_button(ui, 64.0, 6.0, "←", "Back to the standard calculator", false) {
                    self.change_mode(Mode::Basic);
                    self.menu = false;
                }
                ui.painter().text(
                    pos2(78.0, 26.0),
                    Align2::LEFT_CENTER,
                    tr(if self.state.mode == Mode::Basic {
                        "Standard calculator"
                    } else {
                        self.state.mode.label()
                    }),
                    FontId::proportional(18.0),
                    p.text,
                );
                let theme_rect = Rect::from_min_size(pos2(w - 174.0, 8.0), vec2(34.0, 34.0));
                let theme_response = ui
                    .put(theme_rect, egui::Button::new("").frame(false))
                    .on_hover_text(tr(if p.dark {
                        "Switch to light theme"
                    } else {
                        "Switch to dark theme"
                    }));
                draw_icon(
                    ui.painter(),
                    theme_rect.center(),
                    if p.dark { "sun" } else { "moon" },
                    p.muted,
                );
                if theme_response.clicked() {
                    self.state.theme = if p.dark { 1 } else { 2 };
                }
                for (i, name) in ["Minimize", "Maximize / restore", "Close"]
                    .iter()
                    .enumerate()
                {
                    let rect = Rect::from_min_size(
                        pos2(w - 132.0 + i as f32 * 42.0, 8.0),
                        vec2(36.0, 34.0),
                    );
                    let r = ui
                        .put(rect, egui::Button::new("").frame(false))
                        .on_hover_text(tr(name));
                    if r.hovered() {
                        ui.painter().rect_filled(
                            rect,
                            8,
                            if i == 2 { p.danger } else { p.elevated },
                        );
                    }
                    draw_icon(
                        ui.painter(),
                        rect.center(),
                        ["minimize", "maximize", "close"][i],
                        if i == 2 && r.hovered() {
                            Color32::WHITE
                        } else {
                            p.muted
                        },
                    );
                    if r.clicked() {
                        match i {
                            0 => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                            1 => {
                                let m = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!m));
                            }
                            _ => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                        }
                    }
                }

                if rail_button(ui, nav, 64.0, "☰", "Modes", self.menu) {
                    self.menu = !self.menu;
                }
                ui.painter().line_segment(
                    [pos2(20.0, 114.0), pos2(nav - 20.0, 114.0)],
                    Stroke::new(1.0_f32, p.border),
                );
                // Compact spacing keeps every navigation action visible at minimum height.
                let step = ((h - 202.0) / 10.0).clamp(38.0, 48.0);
                for (i, (mode, icon)) in mode_items().iter().enumerate() {
                    if rail_button(
                        ui,
                        nav,
                        124.0 + i as f32 * step,
                        icon,
                        mode.label(),
                        self.state.mode == *mode,
                    ) {
                        self.change_mode(*mode);
                    }
                }
                for (i, (icon, label)) in [
                    ("M", "Memory"),
                    ("◷", "History"),
                    ("☆", "Favorite conversions"),
                    ("?", "Help"),
                ]
                .iter()
                .enumerate()
                {
                    if rail_button(ui, nav, 124.0 + (6 + i) as f32 * step, icon, label, false) {
                        match i {
                            0 => {
                                self.panel = 1;
                                self.memory_menu = true;
                            }
                            1 => {
                                self.panel = 0;
                                self.side_window =
                                    w - nav < 700.0 || self.state.mode != Mode::Basic;
                            }
                            2 => self.change_mode(Mode::Units),
                            _ => self.help = true,
                        }
                    }
                }
                if rail_button(ui, nav, h - 52.0, "⚙", "Settings", false) {
                    self.settings = true;
                }

                if self.state.mode == Mode::Basic {
                    let wide = w - nav >= 700.0;
                    let calc_width = if wide {
                        ((w - nav) * 0.51).clamp(368.0, 540.0)
                    } else {
                        w - nav
                    };
                    let margin = if calc_width < 380.0 { 18.0 } else { 28.0 };
                    let left = nav + margin;
                    let right = nav + calc_width - margin;
                    let keypad_top = (h * 0.29).clamp(182.0, 246.0);
                    let keypad = Rect::from_min_max(pos2(left, keypad_top), pos2(right, h - 48.0));
                    self.basic_display(
                        ui,
                        Rect::from_min_max(pos2(left, 76.0), pos2(right, keypad_top - 22.0)),
                    );
                    self.basic_keypad(ui, keypad);
                    ui.painter().text(
                        pos2(left, h - 25.0),
                        Align2::LEFT_CENTER,
                        tr("Enter  =     Esc  C"),
                        FontId::proportional(11.0),
                        p.muted,
                    );
                    if wide {
                        let side = Rect::from_min_max(pos2(nav + calc_width, 52.0), pos2(w, h));
                        ui.painter().rect_filled(side, 0, p.surface);
                        ui.painter().line_segment(
                            [side.left_top(), side.left_bottom()],
                            Stroke::new(1.0_f32, p.border),
                        );
                        self.reference_side(ui, side.shrink2(vec2(24.0, 22.0)));
                    }
                } else {
                    let has_side = w - nav >= 1000.0
                        && !matches!(self.state.mode, Mode::Units | Mode::Currency);
                    let end = if has_side { w - 300.0 } else { w - 28.0 };
                    let content = Rect::from_min_max(pos2(nav + 28.0, 78.0), pos2(end, h - 30.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("calculator-scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                match self.state.mode {
                                    Mode::Units | Mode::Currency => {
                                        ui.set_max_width(ui.available_width().min(680.0));
                                        egui::Frame::new()
                                            .fill(p.surface)
                                            .stroke(Stroke::new(1.0_f32, p.border))
                                            .corner_radius(18)
                                            .inner_margin(22)
                                            .show(ui, |ui| {
                                                if self.state.mode == Mode::Units {
                                                    self.converter(ui);
                                                } else {
                                                    self.currency(ui);
                                                }
                                            });
                                    }
                                    _ => self.calculator(ui),
                                }
                                if !has_side
                                    && !matches!(self.state.mode, Mode::Units | Mode::Currency)
                                {
                                    ui.add_space(16.0);
                                    egui::CollapsingHeader::new(tr(
                                        "History, memory and statistics",
                                    ))
                                    .show(ui, |ui| self.side_content(ui));
                                }
                            });
                    });
                    if has_side {
                        ui.scope_builder(
                            egui::UiBuilder::new().max_rect(Rect::from_min_max(
                                pos2(w - 274.0, 78.0),
                                pos2(w - 24.0, h - 24.0),
                            )),
                            |ui| self.side_content(ui),
                        );
                    }
                }
                if !self.status.is_empty() {
                    let r = Rect::from_min_max(pos2(nav + 24.0, h - 20.0), pos2(w - 24.0, h));
                    ui.put(
                        r,
                        egui::Label::new(RichText::new(&self.status).size(11.0).color(p.muted))
                            .truncate(),
                    )
                    .on_hover_text(&self.status);
                }
            });
        // Expanded navigation overlays compact windows instead of squeezing the keypad.
        if self.menu && ctx.screen_rect().width() < 900.0 {
            egui::Area::new("mode-menu".into())
                .fixed_pos(pos2(64.0, 62.0))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style())
                        .inner_margin(12)
                        .show(ui, |ui| {
                            ui.set_min_width(200.0);
                            ui.label(RichText::new(tr("Modes")).small().weak());
                            for mode in Mode::ALL {
                                if ui
                                    .add_sized(
                                        [200.0, 38.0],
                                        egui::Button::new(tr(mode.label()))
                                            .selected(self.state.mode == mode),
                                    )
                                    .clicked()
                                {
                                    self.change_mode(mode);
                                    self.menu = false;
                                }
                            }
                        });
                });
        }
        if self.memory_menu {
            let mut open = true;
            egui::Window::new(tr("Memory"))
                .id(egui::Id::new("memory-window"))
                .open(&mut open)
                .default_width(340.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        for action in ["MC", "MR", "M+", "M−", "MS"] {
                            if ui.button(tr(action)).clicked() {
                                self.memory_action(action)
                            }
                        }
                    });
                    ui.label(
                        RichText::new(tr("MS stores the value. M+ adds, M− subtracts."))
                            .small()
                            .weak(),
                    );
                    self.side_content(ui);
                });
            self.memory_menu = open;
        }
        if self.side_window {
            let mut open = true;
            egui::Window::new(tr("History and memory"))
                .id(egui::Id::new("history-window"))
                .open(&mut open)
                .default_width(340.0)
                .show(ctx, |ui| self.side_content(ui));
            self.side_window = open;
        }
    }

    fn basic_display(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let p = Palette::new(ui.visuals().dark_mode);
        ui.painter()
            .rect_filled(rect, 18, if p.dark { p.background } else { p.elevated });
        if !p.dark {
            ui.painter().rect_stroke(
                rect,
                18,
                Stroke::new(1.0_f32, p.border),
                egui::StrokeKind::Inside,
            );
        }
        let result = if self.just_equal {
            self.answer.clone()
        } else {
            self.value().map(|n| self.formatted(n)).unwrap_or_else(|_| {
                self.expression
                    .rsplit(['+', '*', '/'])
                    .next()
                    .unwrap_or("0")
                    .to_string()
            })
        };
        let edit_rect = Rect::from_min_max(
            rect.min + vec2(16.0, 12.0),
            pos2(rect.right() - 16.0, rect.top() + 38.0),
        );
        let response = ui.put(
            edit_rect,
            egui::TextEdit::singleline(&mut self.expression)
                .hint_text(RichText::new(tr("Enter an expression")).color(p.muted))
                .text_color(p.muted)
                .font(FontId::proportional(14.0))
                .horizontal_align(Align::RIGHT)
                .frame(false),
        );
        if response.changed() {
            self.just_equal = false;
            self.error.clear();
        }
        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.equals();
        }
        let result_rect = Rect::from_min_max(
            pos2(rect.left() + 16.0, rect.top() + 38.0),
            rect.max - vec2(16.0, 12.0),
        );
        fitted_text(
            ui,
            result_rect,
            &result,
            (result_rect.height() * 0.82).clamp(32.0, 62.0),
            p.text,
            Align2::RIGHT_CENTER,
        );
        if !self.error.is_empty() {
            let r = Rect::from_min_max(
                pos2(rect.left(), rect.bottom() + 2.0),
                pos2(rect.right(), rect.bottom() + 20.0),
            );
            ui.put(
                r,
                egui::Label::new(RichText::new(&self.error).size(12.0).color(p.danger)).truncate(),
            )
            .on_hover_text(&self.error);
        }
    }

    fn basic_keypad(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let gap = 10.0;
        let cell = vec2(
            (rect.width() - gap * 3.0) / 4.0,
            (rect.height() - gap * 5.0) / 6.0,
        );
        let keys = [
            ("Mem.", 0, 0, 1, 1),
            ("⌫", 1, 0, 1, 1),
            ("CE", 2, 0, 1, 1),
            ("C", 3, 0, 1, 1),
            ("±", 0, 1, 1, 1),
            ("%", 1, 1, 1, 1),
            ("÷", 2, 1, 1, 1),
            ("×", 3, 1, 1, 1),
            ("7", 0, 2, 1, 1),
            ("8", 1, 2, 1, 1),
            ("9", 2, 2, 1, 1),
            ("−", 3, 2, 1, 1),
            ("4", 0, 3, 1, 1),
            ("5", 1, 3, 1, 1),
            ("6", 2, 3, 1, 1),
            ("+", 3, 3, 1, 1),
            ("1", 0, 4, 1, 1),
            ("2", 1, 4, 1, 1),
            ("3", 2, 4, 1, 1),
            ("=", 3, 4, 1, 2),
            ("0", 0, 5, 1, 1),
            ("000", 1, 5, 1, 1),
            (",", 2, 5, 1, 1),
        ];
        for (label, x, y, cw, ch) in keys {
            let r = Rect::from_min_size(
                rect.min + vec2(x as f32 * (cell.x + gap), y as f32 * (cell.y + gap)),
                vec2(
                    cw as f32 * (cell.x + gap) - gap,
                    ch as f32 * (cell.y + gap) - gap,
                ),
            );
            if keypad_button(ui, r, label, true, true).clicked() {
                if label == "Mem." {
                    self.memory_menu = true;
                    self.panel = 1;
                } else {
                    self.press(label);
                }
            }
        }
    }

    fn reference_side(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let p = Palette::new(ui.visuals().dark_mode);
        for (i, (panel, label)) in [(1, "Memory"), (0, "History")].iter().enumerate() {
            let r = Rect::from_min_size(rect.min + vec2(i as f32 * 104.0, 0.0), vec2(94.0, 42.0));
            if ui
                .put(
                    r,
                    egui::Button::new(RichText::new(tr(label)).size(15.0).color(
                        if self.panel == *panel {
                            p.text
                        } else {
                            p.muted
                        },
                    ))
                    .frame(false),
                )
                .clicked()
            {
                self.panel = *panel;
            }
            if self.panel == *panel {
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        pos2(r.left() + 8.0, r.bottom() - 4.0),
                        pos2(r.right() - 8.0, r.bottom() - 1.0),
                    ),
                    2,
                    p.accent,
                );
            }
        }
        ui.painter().line_segment(
            [
                rect.min + vec2(0.0, 46.0),
                pos2(rect.right(), rect.top() + 46.0),
            ],
            Stroke::new(1.0_f32, p.border),
        );
        let clear_rect = Rect::from_min_size(rect.min + vec2(0.0, 58.0), vec2(104.0, 32.0));
        let has_values = if self.panel == 1 {
            !self.state.memory.is_empty()
        } else {
            !self.state.history.is_empty()
        };
        let response = ui
            .scope(|ui| {
                if !has_values {
                    ui.disable();
                }
                ui.put(
                    clear_rect,
                    egui::Button::new(RichText::new(tr("     Clear")).size(12.0).color(p.muted))
                        .frame(false),
                )
            })
            .inner;
        if response.clicked() {
            if self.panel == 1 {
                self.state.memory.clear();
            } else {
                self.state.history.clear();
            }
        }
        draw_icon(
            ui.painter(),
            clear_rect.left_center() + vec2(14.0, 0.0),
            "trash",
            p.muted,
        );
        let content = Rect::from_min_max(rect.min + vec2(0.0, 106.0), rect.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
            egui::ScrollArea::vertical().id_salt("reference-history").auto_shrink([false, false]).show(ui, |ui| {
                if self.panel == 1 {
                    if ui.add_sized([ui.available_width(), 38.0], egui::Button::new(tr("+  Store value in memory"))).clicked() { self.memory_action("MS"); }
                    if self.state.memory.is_empty() { empty(ui, "Memory is empty", "Store a value to find it here."); }
                    let values = self.state.memory.clone();
                    for (i, value) in values.iter().enumerate() {
                        if history_card(ui, &trf!("Memory {0}", i + 1), value).clicked() { self.recall(value); }
                    }
                    ui.add_space(8.0);
                    if ui.button(tr("Statistics")).clicked() { self.panel = 2; self.side_window = true; }
                } else {
                    if self.state.history.is_empty() {
                        ui.add_space(40.0);
                        ui.vertical_centered(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 24.0, p.elevated);
                            draw_icon(ui.painter(), r.center(), "◷", p.muted);
                            ui.add_space(12.0);
                            ui.label(RichText::new(tr("Your history, here")).size(17.0).color(p.text));
                            ui.add_space(4.0);
                            ui.label(RichText::new(tr("Your calculations will appear here.\nSelect a result to reuse it.")).size(13.0).color(p.muted));
                        });
                    }
                    let mut selected = None;
                    for (i, h) in self.state.history.iter().enumerate() {
                        let value = engine::evaluate(&h.result, Options { mode: h.mode, ..Default::default() })
                            .map(|n| self.formatted(n)).unwrap_or_else(|_| h.result.clone());
                        let expression = format!("{} =", history_expression(&h.expression).replace('*', "×").replace('/', "÷").replace('.', ","));
                        if history_card(ui, &expression, &value).clicked() { selected = Some(i); }
                    }
                    if let Some(i) = selected { let h = self.state.history[i].clone(); self.change_mode(h.mode); self.recall(&h.result); }
                }
            });
        });
    }
}

fn mode_items() -> [(Mode, &'static str); 6] {
    [
        (Mode::Basic, "±"),
        (Mode::Financial, "%"),
        (Mode::Programmer, "01"),
        (Mode::Scientific, "√"),
        (Mode::Currency, "€"),
        (Mode::Units, "kg"),
    ]
}

/// Shared rendering keeps every keypad consistent while preserving its actions.
pub(super) fn keypad_button(
    ui: &mut egui::Ui,
    rect: Rect,
    label: &str,
    enabled: bool,
    large: bool,
) -> egui::Response {
    let p = Palette::new(ui.visuals().dark_mode);
    let numeric = label.chars().all(|c| c.is_ascii_digit()) || label == ",";
    let command = matches!(label, "Mem." | "CE" | "C" | "⌫");
    let operator = matches!(label, "+" | "−" | "×" | "÷" | "=");
    let secondary = matches!(label, "±" | "%");
    let fill = if command {
        Color32::from_rgb(2, 151, 213)
    } else if operator {
        p.operator
    } else if secondary {
        p.secondary
    } else if numeric {
        p.number
    } else {
        p.elevated
    };
    let color = if command || operator || secondary {
        Color32::WHITE
    } else {
        p.text
    };
    let border = if numeric {
        p.number_border
    } else if command || operator || secondary {
        fill.gamma_multiply(1.25)
    } else {
        p.border
    };
    let response = ui
        .scope(|ui| {
            if !enabled {
                ui.disable();
            }
            ui.put(
                rect,
                egui::Button::new("")
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::NONE),
            )
        })
        .inner;
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, tr(label)));
    let down = response.is_pointer_button_down_on();
    let hover = response.hovered() || response.has_focus();
    let r = if down {
        rect.translate(vec2(0.0, 1.0))
    } else {
        rect
    };
    let radius = if large { 14 } else { 10 };
    if enabled {
        ui.painter().rect_filled(
            r.translate(vec2(0.0, 2.0)),
            radius,
            Color32::from_black_alpha(if p.dark { 38 } else { 15 }),
        );
    }
    let fill = if !enabled {
        fill.gamma_multiply(0.4)
    } else if down {
        fill.gamma_multiply(0.88)
    } else if hover {
        fill.lerp_to_gamma(Color32::WHITE, if p.dark { 0.12 } else { 0.2 })
    } else {
        fill
    };
    ui.painter().rect_filled(r, radius, fill);
    ui.painter().rect_stroke(
        r,
        radius,
        Stroke::new(
            if response.has_focus() {
                2.0_f32
            } else {
                1.0_f32
            },
            if response.has_focus() {
                p.accent
            } else if enabled {
                border
            } else {
                p.border
            },
        ),
        egui::StrokeKind::Inside,
    );
    let color = if enabled {
        color
    } else {
        p.muted.gamma_multiply(0.55)
    };
    if label == "⌫" {
        draw_icon(ui.painter(), r.center(), "backspace", color);
    } else {
        let size = if label == "=" {
            if large {
                32.0
            } else {
                23.0
            }
        } else if label.chars().count() > 3 {
            if large {
                16.0
            } else {
                14.0
            }
        } else if large {
            if numeric || operator || secondary {
                24.0
            } else {
                17.0
            }
        } else {
            18.0
        };
        fitted_text(
            ui,
            r.shrink(7.0),
            &tr(if label == "∛x" { "³√x" } else { label }),
            size,
            color,
            Align2::CENTER_CENTER,
        );
    }
    response.on_hover_text(tr(match label {
        "⌫" => "Delete the last digit · Backspace",
        "CE" => "Clear the current entry",
        "C" => "Clear all · Esc",
        "=" => "Calculate · Enter",
        "Mem." => "Memory commands",
        _ => label,
    }))
}

pub(super) fn history_card(ui: &mut egui::Ui, expression: &str, result: &str) -> egui::Response {
    let p = Palette::new(ui.visuals().dark_mode);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 80.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            ui.is_enabled(),
            format!("{expression} {result}"),
        )
    });
    ui.painter().rect_filled(
        rect,
        12,
        if response.hovered() {
            p.accent_soft
        } else {
            p.elevated
        },
    );
    ui.painter().rect_stroke(
        rect,
        12,
        Stroke::new(
            1.0_f32,
            if response.hovered() || response.has_focus() {
                p.accent
            } else {
                p.border
            },
        ),
        egui::StrokeKind::Inside,
    );
    fitted_text(
        ui,
        Rect::from_min_max(
            rect.min + vec2(16.0, 12.0),
            rect.right_top() + vec2(-16.0, 32.0),
        ),
        expression,
        13.0,
        p.muted,
        Align2::RIGHT_CENTER,
    );
    fitted_text(
        ui,
        Rect::from_min_max(rect.min + vec2(16.0, 35.0), rect.max - vec2(16.0, 10.0)),
        result,
        25.0,
        p.text,
        Align2::RIGHT_CENTER,
    );
    response.on_hover_text(trf!(
        "{0} {1}\nSelect to reuse the result",
        expression,
        result
    ))
}

fn fitted_text(ui: &egui::Ui, rect: Rect, text: &str, size: f32, color: Color32, align: Align2) {
    let painter = ui.painter().with_clip_rect(rect);
    let pixel = ui.ctx().pixels_per_point().recip();
    let inner = rect.shrink2(vec2(pixel * 0.5, 0.0));
    let min_size = size.min(11.0);
    let mut font = FontId::proportional(size);
    let mut galley = painter.layout_no_wrap(text.into(), font.clone(), color);
    let mut bounds = galley.rect.union(galley.mesh_bounds);

    // Glyph advances are rounded to physical pixels, so recheck the measured width after scaling.
    while bounds.width() > inner.width() && font.size > min_size {
        font.size = (font.size * inner.width() / bounds.width())
            .min(font.size - pixel)
            .max(min_size);
        galley = painter.layout_no_wrap(text.into(), font.clone(), color);
        bounds = galley.rect.union(galley.mesh_bounds);
    }
    if bounds.width() > inner.width() {
        let mut job = egui::text::LayoutJob::simple_singleline(text.into(), font, color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(inner.width());
        galley = painter.layout_job(job);
        bounds = galley.rect.union(galley.mesh_bounds);
    }

    let anchor = if align == Align2::RIGHT_CENTER {
        inner.right_center()
    } else {
        inner.center()
    };
    let position = align.anchor_size(anchor, vec2(bounds.width(), galley.size().y)).min;
    painter.galley(position - vec2(bounds.left(), 0.0), galley, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_results_fit_inside_the_display() {
        let ctx = egui::Context::default();
        if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/segoeui.ttf") {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "Segoe UI".into(),
                egui::FontData::from_owned(bytes).into(),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "Segoe UI".into());
            ctx.set_fonts(fonts);
        }

        for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
            for (width, height) in [(308.0, 34.0), (380.0, 72.0), (452.0, 98.0)] {
                let rect = Rect::from_min_size(pos2(108.0, 114.0), vec2(width, height));
                for result in [
                    "3,2615786040443574690150032616",
                    "−123\u{202f}456,12345678901234567890123",
                    "−79\u{202f}228\u{202f}162\u{202f}514\u{202f}264\u{202f}337\u{202f}593\u{202f}543\u{202f}950\u{202f}335",
                ] {
                    let mut input = egui::RawInput::default();
                    input
                        .viewports
                        .get_mut(&egui::ViewportId::ROOT)
                        .unwrap()
                        .native_pixels_per_point = Some(scale);
                    let output = ctx.run(input, |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            fitted_text(
                                ui,
                                rect,
                                result,
                                (height * 0.82).clamp(32.0, 62.0),
                                Color32::WHITE,
                                Align2::RIGHT_CENTER,
                            );
                        });
                    });
                    let shape = output
                        .shapes
                        .into_iter()
                        .find(|s| matches!(s.shape, egui::Shape::Text(_)))
                        .unwrap();
                    let egui::Shape::Text(text) = &shape.shape else {
                        unreachable!()
                    };
                    assert_eq!(text.galley.text(), result);
                    assert!(!text.galley.elided);
                    let primitives = ctx.tessellate(vec![shape], output.pixels_per_point);
                    let egui::epaint::Primitive::Mesh(mesh) = &primitives[0].primitive else {
                        unreachable!()
                    };
                    let bounds = mesh.calc_bounds();
                    assert!(
                        rect.contains_rect(bounds),
                        "{result} at scale {scale} and width {width}: {bounds:?} exceeds {rect:?}",
                    );
                }
            }
        }
    }
}

fn rail_button(
    ui: &mut egui::Ui,
    width: f32,
    y: f32,
    icon: &str,
    label: &str,
    selected: bool,
) -> bool {
    let p = Palette::new(ui.visuals().dark_mode);
    let rect = Rect::from_min_size(pos2(10.0, y), vec2(width - 20.0, 38.0));
    let response = ui
        .put(rect, egui::Button::new("").frame(false))
        .on_hover_text(tr(label));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tr(label)));
    if selected || response.hovered() || response.has_focus() {
        ui.painter()
            .rect_filled(rect, 11, if selected { p.accent_soft } else { p.elevated });
        if selected {
            ui.painter().rect_stroke(
                rect,
                11,
                Stroke::new(1.0_f32, p.accent.gamma_multiply(0.5)),
                egui::StrokeKind::Inside,
            );
        }
    }
    let color = if selected { p.accent } else { p.muted };
    draw_icon(ui.painter(), pos2(32.0, y + 19.0), icon, color);
    if width > 100.0 {
        ui.painter().text(
            pos2(62.0, y + 19.0),
            Align2::LEFT_CENTER,
            tr(label),
            FontId::proportional(13.0),
            color,
        );
    }
    response.clicked()
}

fn draw_icon(painter: &egui::Painter, center: egui::Pos2, icon: &str, color: Color32) {
    let stroke = Stroke::new(1.6_f32, color);
    let line = |a: (f32, f32), b: (f32, f32)| {
        painter.line_segment([center + vec2(a.0, a.1), center + vec2(b.0, b.1)], stroke);
    };
    match icon {
        "◷" => {
            painter.circle_stroke(center, 8.0, stroke);
            line((0.0, -4.0), (0.0, 0.0));
            line((0.0, 0.0), (4.0, 3.0));
        }
        "☰" => {
            for y in [-6.0, 0.0, 6.0] {
                line((-8.0, y), (8.0, y));
            }
        }
        "←" => {
            line((-7.0, 0.0), (7.0, 0.0));
            line((-7.0, 0.0), (-1.0, -6.0));
            line((-7.0, 0.0), (-1.0, 6.0));
        }
        "minimize" => line((-5.0, 0.0), (5.0, 0.0)),
        "maximize" => {
            painter.rect_stroke(
                Rect::from_center_size(center, vec2(11.0, 11.0)),
                2,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        "close" => {
            line((-5.0, -5.0), (5.0, 5.0));
            line((-5.0, 5.0), (5.0, -5.0));
        }
        "backspace" => {
            painter.add(egui::Shape::closed_line(
                vec![
                    center + vec2(-10.0, 0.0),
                    center + vec2(-3.0, -7.0),
                    center + vec2(9.0, -7.0),
                    center + vec2(9.0, 7.0),
                    center + vec2(-3.0, 7.0),
                ],
                stroke,
            ));
            line((-1.0, -3.0), (5.0, 3.0));
            line((-1.0, 3.0), (5.0, -3.0));
        }
        "trash" => {
            line((-7.0, -6.0), (7.0, -6.0));
            line((-2.0, -9.0), (2.0, -9.0));
            painter.rect_stroke(
                Rect::from_min_max(center + vec2(-5.0, -5.0), center + vec2(5.0, 8.0)),
                2,
                stroke,
                egui::StrokeKind::Inside,
            );
            line((-2.0, -2.0), (-2.0, 5.0));
            line((2.0, -2.0), (2.0, 5.0));
        }
        "sun" | "⚙" => {
            painter.circle_stroke(center, if icon == "sun" { 4.0 } else { 5.0 }, stroke);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let d = vec2(a.cos(), a.sin());
                painter.line_segment([center + d * 7.0, center + d * 10.0], stroke);
            }
            if icon == "⚙" {
                painter.circle_stroke(center, 1.0, stroke);
            }
        }
        "moon" => {
            let points = (0..=24)
                .map(|i| {
                    let a = 0.6 + i as f32 / 24.0 * 4.7;
                    center + vec2(a.cos(), a.sin()) * 8.0
                })
                .collect();
            painter.add(egui::Shape::line(points, stroke));
            line((6.6, 4.5), (0.0, 3.0));
            line((0.0, 3.0), (-3.0, -2.0));
            line((-3.0, -2.0), (4.4, -6.7));
        }
        _ => {
            painter.text(
                center,
                Align2::CENTER_CENTER,
                icon,
                FontId::proportional(if icon == "01" || icon == "kg" {
                    15.0
                } else {
                    21.0
                }),
                color,
            );
        }
    }
}
