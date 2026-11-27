//! Diagnostics used only by the screenshot command. No personal data or network access.
use super::*;
use serde_json::{json, Value};

impl CalcApp {
    /// Deterministic visual scenarios, isolated from the user's saved state.
    pub(super) fn prepare_screenshot_frame(&mut self, ctx: &egui::Context) {
        let i = self.screenshot_index % 16;
        self.state.language = if self.screenshot_index < 16 || self.screenshot_index == 32 {
            "en"
        } else {
            "it"
        }
        .into();
        i18n::select(&self.state.language);
        if self.screenshot_index >= 32 {
            self.change_mode(Mode::Basic);
            self.state.theme = if self.screenshot_index == 32 { 2 } else { 1 };
            self.settings = true;
            return;
        }
        if i == 0 {
            self.state.history.clear();
        }
        self.state.theme = if i < 6 || i == 12 || i == 14 { 2 } else { 1 };
        self.change_mode(if i < 12 {
            [
                Mode::Scientific,
                Mode::Programmer,
                Mode::Financial,
                Mode::Units,
                Mode::Currency,
                Mode::Basic,
            ][i % 6]
        } else {
            Mode::Basic
        });
        if i == 12 {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(460.0, 600.0)));
        }
        if i == 14 {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(980.0, 760.0)));
            for expression in ["9+6+3", "128/4", "1250*0.22", "42-15"] {
                self.clear();
                self.input(expression);
                self.equals();
            }
            self.clear();
        }
    }

    pub(super) fn run_screenshot_checks(&mut self, path: &std::path::Path) {
        let saved = std::mem::take(&mut self.state);
        let mut checks: Vec<Value> = Vec::new();
        for (name, mode, input, expected) in [
            ("basic addition", Mode::Basic, "350+52", "402"),
            ("exact decimal", Mode::Basic, "0.1+0.2", "0.3"),
            ("precedence", Mode::Basic, "2+3*4", "14"),
            ("parentheses", Mode::Basic, "(2+3)*4", "20"),
            ("percentage", Mode::Basic, "200+10%", "220"),
            ("scientific sine", Mode::Scientific, "sin(30)", "0.5"),
            (
                "scientific combinations",
                Mode::Scientific,
                "ncr(5;2)",
                "10",
            ),
            (
                "integer precision",
                Mode::Programmer,
                "9007199254740993+1",
                "9007199254740994",
            ),
            (
                "integer wrap",
                Mode::Programmer,
                "9223372036854775807+1",
                "-9223372036854775808",
            ),
            (
                "integer negation",
                Mode::Programmer,
                "neg(9007199254740993)",
                "-9007199254740993",
            ),
            (
                "integer square",
                Mode::Programmer,
                "square(100000001)",
                "10000000200000001",
            ),
        ] {
            self.change_mode(mode);
            self.clear();
            self.input(input);
            self.press("=");
            record(
                &mut checks,
                name,
                &self.expression,
                expected,
                self.error.is_empty() && self.expression == expected,
            );
        }
        self.change_mode(Mode::Basic);
        self.clear();
        for key in ["3", "5", "0", "+", "5", "2", "="] {
            self.press(key);
        }
        record(
            &mut checks,
            "keypad addition",
            &self.answer,
            "402",
            self.answer == "402",
        );
        self.press("+");
        self.press("8");
        self.press("=");
        record(
            &mut checks,
            "continue after equals",
            &self.answer,
            "410",
            self.answer == "410",
        );
        self.press("7");
        record(
            &mut checks,
            "fresh number after equals",
            &self.expression,
            "7",
            self.expression == "7",
        );
        self.clear();
        for key in ["1", "2", "+", "3", "4", "CE", "5", "="] {
            self.press(key);
        }
        record(
            &mut checks,
            "clear current entry",
            &self.answer,
            "17",
            self.answer == "17",
        );
        self.clear();
        self.input("12");
        self.memory_action("MS");
        self.clear();
        self.input("8");
        self.memory_action("M+");
        self.memory_action("MR");
        record(
            &mut checks,
            "memory add and recall",
            &self.expression,
            "20",
            self.expression == "20",
        );
        for (name, keys, expected) in [
            ("sign then more digits", vec!["5", "±", "2", "="], "-52"),
            ("toggle sign twice", vec!["5", "±", "±", "="], "5"),
            (
                "sign in expression",
                vec!["1", "2", "+", "5", "±", "2", "="],
                "-40",
            ),
        ] {
            self.clear();
            for key in keys {
                self.press(key)
            }
            record(
                &mut checks,
                name,
                &self.expression,
                expected,
                self.expression == expected,
            );
        }
        self.memory_action("MC");
        record(
            &mut checks,
            "memory clear",
            self.state.memory.len(),
            0,
            self.state.memory.is_empty(),
        );
        self.change_mode(Mode::Financial);
        self.clear();
        self.input("100");
        self.press("TAX+");
        record(
            &mut checks,
            "tax action",
            &self.expression,
            "120",
            self.expression == "120",
        );
        for input in [
            "(", "sin(", "sin", "1/0", "2+", "hello", "1..3", "1;2", "sqrt(-1)",
        ] {
            let result = engine::evaluate(input, Options::default());
            record(
                &mut checks,
                &format!("invalid input: {input}"),
                format!("{result:?}"),
                "error",
                result.is_err(),
            );
        }
        for (name, actual, expected) in [
            (
                "temperature",
                engine::convert(0.0, &self.units[self.unit_from], &self.units[self.unit_to]),
                32.0,
            ),
            (
                "zero-interest loan",
                finance::calculate(9, 1200.0, 12.0, 0.0, 12.0, false, &[]),
                100.0,
            ),
            (
                "future value",
                finance::calculate(0, 1000.0, 12.0, 12.0, 12.0, false, &[]),
                1126.8250301319698,
            ),
            ("cash-flow IRR", finance::irr(&[-100.0, 110.0]), 0.1),
        ] {
            let pass = actual.as_ref().is_ok_and(|v| (*v - expected).abs() < 1e-6);
            record(&mut checks, name, actual.ok(), expected, pass);
        }
        let serialized = serde_json::to_string(&self.state).ok();
        let restored = serialized.and_then(|s| serde_json::from_str::<State>(&s).ok());
        let pass = restored.as_ref().is_some_and(|s| {
            s.history.len() == self.state.history.len() && s.mode == self.state.mode
        });
        record(&mut checks, "saved state serialization", pass, true, pass);
        self.run_interface_checks(&mut checks);
        let failures = checks.iter().filter(|c| c["passed"] != true).count();
        let report = json!({
            "kind":"built-application smoke checks",
            "passed":failures==0,"count":checks.len(),"failures":failures,
            "scope":"Calculator actions, engine and egui pointer/keyboard event routing in the executable. Native OS input and live exchange rates are not tested.",
            "checks":checks
        });
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(
            path.with_extension("checks.json"),
            serde_json::to_vec_pretty(&report).unwrap_or_default(),
        );
        self.state = saved;
        self.base = 10;
        self.clear();
        self.panel = 0;
    }

    fn run_interface_checks(&mut self, checks: &mut Vec<Value>) {
        self.state = State::default();
        self.clear();
        let ctx = egui::Context::default();
        let mut time = 0.0;
        let size = Vec2::new(980.0, 760.0);
        // Screen coordinates are independent acceptance targets in the rendered layout.
        for (x, y) in [
            (140.0, 424.0),
            (455.0, 507.0),
            (350.0, 590.0),
            (455.0, 632.0),
        ] {
            self.ui_check_click(&ctx, size, &mut time, x, y);
        }
        record(
            checks,
            "UI pointer: 7 + 3 =",
            &self.answer,
            "10",
            self.answer == "10",
        );
        self.ui_check_click(&ctx, size, &mut time, 455.0, 257.0); // C
        self.ui_check_click(&ctx, size, &mut time, 750.0, 220.0); // History result
        record(
            checks,
            "UI history recall",
            &self.expression,
            "10",
            self.expression == "10",
        );
        self.ui_check_click(&ctx, size, &mut time, 823.0, 25.0);
        record(
            checks,
            "UI dark to light",
            self.state.theme,
            1,
            self.state.theme == 1,
        );
        self.ui_check_click(&ctx, size, &mut time, 823.0, 25.0);
        record(
            checks,
            "UI light to dark",
            self.state.theme,
            2,
            self.state.theme == 2,
        );
        self.ui_check_click(&ctx, size, &mut time, 32.0, 287.0); // Scientific
        record(
            checks,
            "UI scientific navigation",
            self.state.mode,
            Mode::Scientific,
            self.state.mode == Mode::Scientific,
        );
        self.ui_check_click(&ctx, size, &mut time, 32.0, 26.0); // Back
        record(
            checks,
            "UI back to basic",
            self.state.mode,
            Mode::Basic,
            self.state.mode == Mode::Basic,
        );
        self.ui_check_frame(
            &ctx,
            size,
            &mut time,
            vec![egui::Event::Text("12+8".into())],
        );
        self.ui_check_frame(
            &ctx,
            size,
            &mut time,
            vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        record(
            checks,
            "UI keyboard calculation",
            &self.answer,
            "20",
            self.answer == "20",
        );
        self.clear();
        let compact = Vec2::new(460.0, 600.0);
        self.ui_check_click(&ctx, compact, &mut time, 130.0, 338.0); // 7
        self.ui_check_click(&ctx, compact, &mut time, 393.0, 472.0); // Tall equals
        record(
            checks,
            "UI compact keypad",
            &self.answer,
            "7",
            self.answer == "7",
        );
        for (name, viewport, keys) in [
            (
                "UI wide zero keys",
                size,
                [(140.0, 591.0), (140.0, 675.0), (245.0, 675.0)],
            ),
            (
                "UI compact zero keys",
                compact,
                [(131.0, 462.0), (131.0, 525.0), (218.0, 525.0)],
            ),
        ] {
            self.clear();
            let [(one_x, one_y), (zero_x, zero_y), (triple_x, triple_y)] = keys;
            self.ui_check_click(&ctx, viewport, &mut time, one_x, one_y);
            self.ui_check_click(&ctx, viewport, &mut time, zero_x, zero_y);
            let single = self.expression.clone();
            self.ui_check_click(&ctx, viewport, &mut time, triple_x, triple_y);
            let actual = [single.as_str(), self.expression.as_str()];
            let expected = ["10", "10000"];
            record(checks, name, actual, expected, actual == expected);
        }
        self.ui_check_click(&ctx, compact, &mut time, 32.0, 83.0);
        record(checks, "UI compact menu opens", self.menu, true, self.menu);
        self.menu = false;
        self.clear();
        self.memory_menu = false;
        self.side_window = false;
    }

    fn ui_check_click(&mut self, ctx: &egui::Context, size: Vec2, time: &mut f64, x: f32, y: f32) {
        let pos = egui::pos2(x, y);
        self.ui_check_frame(ctx, size, time, vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.ui_check_frame(
                ctx,
                size,
                time,
                vec![egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
        }
    }

    fn ui_check_frame(
        &mut self,
        ctx: &egui::Context,
        size: Vec2,
        time: &mut f64,
        events: Vec<egui::Event>,
    ) {
        *time += 0.02;
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                time: Some(*time),
                events,
                ..Default::default()
            },
            |ctx| {
                theme::apply(ctx, self.state.theme == 2);
                self.keyboard(ctx);
                self.draw_interface(ctx);
            },
        );
    }
}
fn record(
    checks: &mut Vec<Value>,
    name: &str,
    actual: impl Serialize,
    expected: impl Serialize,
    passed: bool,
) {
    checks.push(json!({"name":name,"actual":actual,"expected":expected,"passed":passed}));
}
