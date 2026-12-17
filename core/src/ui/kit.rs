use egui::{
    pos2, vec2, Align, Align2, Color32 as Color, CornerRadius, FontId, Frame, Label, Margin, Mesh,
    Pos2, Rect, Response, RichText, Sense, Shape, Stroke, TextEdit, Ui,
};
use serde::Serialize;

#[derive(Default)]
pub struct FrameOutput {
    pub nodes: Vec<Node>,
    pub ime: String,
    pub note: Option<(String, usize, usize)>,
}

#[derive(Serialize, PartialEq)]
pub struct Node([i32; 4], &'static str, String);

/// Identifiers of the graphics. The first is Classica.
pub const DESIGN_IDS: [&str; 12] = [
    "", "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11",
];
/// Name and one line description of each graphic, in the order of `DESIGN_IDS`.
pub const DESIGN_INFO: [(&str, &str); 12] = [
    (
        "Classica",
        "La grafica di sempre, con il gradiente a scelta.",
    ),
    (
        "Quaderno a quadretti",
        "Penna blu per i voti buoni, rossa per gli alti.",
    ),
    (
        "Lavagna",
        "Gesso su ardesia, oppure pennarelli su lavagna bianca.",
    ),
    ("Pagella", "Un documento con carta filigranata e timbro."),
    ("Svizzero", "Una griglia, un rosso, numeri enormi."),
    (
        "Neo-brutalista",
        "Bordi spessi, ombre piene, etichette colorate.",
    ),
    (
        "Terminale",
        "Monitor a fosfori ambra, oppure carta termica.",
    ),
    ("Vetro aero", "Cielo, vetro smerigliato e bottoni a gel."),
    ("Bento pastello", "Tessere pastello e una barra flottante."),
    ("Risograph", "Due inchiostri stampati fuori registro."),
    (
        "Cianotipia",
        "Disegno tecnico su blu, o inchiostro blu su carta.",
    ),
    (
        "Desktop anni 90",
        "Finestre, bottoni in rilievo e barra delle applicazioni.",
    ),
];
/// Corner of cards, corner of controls, border in tenths of a point, hard shadow offset.
const SHAPES: [[u32; 4]; 11] = [
    [10, 8, 15, 0],
    [6, 6, 15, 0],
    [4, 3, 12, 0],
    [0, 0, 15, 0],
    [6, 6, 25, 4],
    [0, 0, 10, 0],
    [18, 14, 10, 0],
    [26, 22, 10, 0],
    [4, 4, 20, 3],
    [2, 2, 12, 0],
    [0, 0, 20, 0],
];
/// [light, dark] colors of each graphic: bg, glow, card, soft, line, ink, muted, accent, on accent, danger, good.
const SKINS: [[[u32; 11]; 2]; 11] = [
    [
        [
            0xfbfcff, 0xcfe1f3, 0xffffff, 0xe8f0fb, 0xb9d0ec, 0x16295f, 0x566ba3, 0x1b3e9a,
            0xffffff, 0xd3222a, 0x1d6a3a,
        ],
        [
            0x101a33, 0x202f55, 0x131f3d, 0x1a2848, 0x33466f, 0xe6eeff, 0x95a9d8, 0xa9c4ff,
            0x101a33, 0xff8a8f, 0x8fe0b0,
        ],
    ],
    [
        [
            0xf6f7f4, 0xe4e8e2, 0xffffff, 0xeceee9, 0xb8bfc3, 0x1d2a33, 0x5d6c76, 0x1b61c9,
            0xffffff, 0xc2203b, 0x17683a,
        ],
        [
            0x1d2b28, 0x2a3d38, 0x16211f, 0x243531, 0x5a6a63, 0xf1efe4, 0xa7b0a8, 0x8ccbff,
            0x13201d, 0xff9fae, 0xa6e9b9,
        ],
    ],
    [
        [
            0xc8cfc7, 0xd8ded7, 0xffffff, 0xe3ebe2, 0x8fa89a, 0x1c2a26, 0x5b6d65, 0x1d5a43,
            0xffffff, 0xa8241c, 0x1d6a48,
        ],
        [
            0x0b1411, 0x13211c, 0x1b2c26, 0x223630, 0x4f7566, 0xe4efe8, 0x93ada1, 0x7fd6ae,
            0x0d1a15, 0xff958b, 0x7fd6ae,
        ],
    ],
    [
        [
            0xf4f4f2, 0xe9e9e6, 0xffffff, 0xe9e9e6, 0x111111, 0x111111, 0x6d6d6a, 0xe4002b,
            0xffffff, 0xe4002b, 0x1a7a43,
        ],
        [
            0x0c0c0c, 0x1e1e1e, 0x171717, 0x1e1e1e, 0xf4f4f2, 0xf4f4f2, 0x9a9a95, 0xff2d55,
            0x0c0c0c, 0xff5a78, 0x6fe39a,
        ],
    ],
    [
        [
            0xefeaff, 0xd9defe, 0xffffff, 0xfff3b0, 0x111111, 0x111111, 0x55507a, 0x2f4cff,
            0xffffff, 0xb0143a, 0x0a7a45,
        ],
        [
            0x150f29, 0x2c2a63, 0x241c3d, 0x33295a, 0xf3eeff, 0xf3eeff, 0xa99fd0, 0x8fa0ff,
            0x0d0a1f, 0xff8fa8, 0x5ff0a0,
        ],
    ],
    [
        [
            0xece7d8, 0xe4ddc9, 0xf8f4e9, 0xe4ddc9, 0x7a6f55, 0x1f1a10, 0x5f553f, 0x7a2e00,
            0xf8f4e9, 0xb3261e, 0x2f5d1a,
        ],
        [
            0x120d05, 0x2e1f08, 0x1a1307, 0x2a1d09, 0xa8700a, 0xffbf3d, 0xa97a1e, 0xffd37a,
            0x120d05, 0xff5a47, 0xffcf5c,
        ],
    ],
    [
        [
            0xcfeefc, 0x79d2ff, 0xf4fbff, 0xdff2ff, 0x8fc3e3, 0x0e3a5a, 0x3f6d8f, 0x0f6fb8,
            0xffffff, 0xc9302c, 0x0f7a3e,
        ],
        [
            0x0b1d4d, 0x1d3f86, 0x14224f, 0x243d78, 0x5476d0, 0xeaf2ff, 0xa5b8e8, 0x6fb4ff,
            0x071334, 0xff8d8d, 0x6fe3a8,
        ],
    ],
    [
        [
            0xfaf8f4, 0xe4dcfd, 0xffffff, 0xf1ecff, 0xe3e0ea, 0x1f1b3a, 0x716c94, 0x2b2bd9,
            0xffffff, 0xc2243a, 0x11743a,
        ],
        [
            0x13112a, 0x372f66, 0x26233f, 0x2f2b4d, 0x3a3660, 0xf2efff, 0xa29dc8, 0x9a9aff,
            0x13112a, 0xff8c9b, 0x6fe39a,
        ],
    ],
    [
        [
            0xf5f3ee, 0xffe1ef, 0xffffff, 0xffe8f3, 0x0a64b5, 0x102a4c, 0x5d7599, 0x0a64b5,
            0xffffff, 0xe0187c, 0x0b7a5a,
        ],
        [
            0x15131a, 0x2a2140, 0x1f1c27, 0x2b2336, 0x4aa8ff, 0xf1eee6, 0xa29e96, 0x4aa8ff,
            0x12101a, 0xff6fb7, 0x5fe0b0,
        ],
    ],
    [
        [
            0xf3f8ff, 0xffffff, 0xffffff, 0xe1ecf8, 0x7aa0c4, 0x0c3560, 0x4a77a5, 0x0c4378,
            0xf3f8ff, 0xb02a1b, 0x0a6a9c,
        ],
        [
            0x0c4378, 0x14609e, 0x0f4f8c, 0x176099, 0x6fa0cc, 0xeaf5ff, 0xaacbe8, 0xffffff,
            0x0c4378, 0xffb0a3, 0xbfeaff,
        ],
    ],
    [
        [
            0x00a0a0, 0x20c0c0, 0xc0c0c0, 0xd4d0c8, 0x808080, 0x000000, 0x404040, 0x000080,
            0xffffff, 0xa00000, 0x005000,
        ],
        [
            0x003c3c, 0x005858, 0x2c2c2c, 0x363636, 0x555555, 0xececec, 0xa8a8a8, 0x6c9bff,
            0x0a0a1a, 0xff7a7a, 0x6fe39a,
        ],
    ],
];

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color,
    pub glow: Color,
    pub card: Color,
    pub soft: Color,
    pub line: Color,
    pub ink: Color,
    pub muted: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub danger: Color,
    pub good: Color,
    pub r_card: u8,
    pub r_ctl: u8,
    pub stroke: f32,
    pub hard: i8,
    pub n: u8,
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    a.lerp_to_gamma(b, t)
}

pub(super) fn grade_colors(p: Palette, value: f64) -> (Color, Color) {
    let (low, high, t) = match (p.dark, value >= 6., value >= 5.) {
        (true, true, _) => ([174, 237, 180], [86, 188, 112], (value - 6.) / 4.),
        (false, true, _) => ([39, 119, 62], [14, 68, 38], (value - 6.) / 4.),
        (true, _, true) => ([244, 191, 62], [249, 226, 137], value - 5.),
        (false, _, true) => ([108, 72, 0], [130, 89, 11], value - 5.),
        (true, _, _) => ([244, 142, 152], [255, 188, 186], (value - 2.) / 3.),
        (false, _, _) => ([141, 27, 49], [172, 52, 68], (value - 2.) / 3.),
    };
    let rgb = |[r, g, b]: [u8; 3]| Color::from_rgb(r, g, b);
    let ink = mix(rgb(low), rgb(high), t.clamp(0., 1.) as f32);
    (mix(ink, p.card, 0.86), ink)
}

impl Palette {
    pub fn new(light: bool, gradient: &str) -> Self {
        let rgb = Color::from_rgb;
        let seed = match gradient {
            "Bosco" => rgb(33, 147, 106),
            "Prugna" => rgb(165, 84, 172),
            "Tramonto" => rgb(211, 95, 47),
            _ => rgb(41, 112, 212),
        };
        let white = Color::WHITE;
        let night = rgb(11, 17, 29);
        if light {
            let ink = rgb(19, 31, 53);
            Self {
                dark: false,
                bg: rgb(244, 247, 252),
                glow: mix(seed, white, 0.82),
                card: white,
                soft: mix(seed, white, 0.925),
                line: mix(seed, white, 0.79),
                ink,
                muted: rgb(73, 91, 117),
                accent: mix(seed, ink, 0.28),
                on_accent: white,
                danger: rgb(174, 49, 61),
                good: rgb(13, 106, 79),
                r_card: 20,
                r_ctl: 14,
                stroke: 1.0,
                hard: 0,
                n: 0,
            }
        } else {
            Self {
                dark: true,
                bg: night,
                glow: mix(seed, night, 0.63),
                card: mix(seed, rgb(20, 29, 44), 0.94),
                soft: mix(seed, rgb(25, 34, 51), 0.83),
                line: mix(seed, rgb(51, 63, 83), 0.86),
                ink: rgb(243, 247, 255),
                muted: rgb(176, 193, 215),
                accent: mix(seed, white, 0.53),
                on_accent: night,
                danger: rgb(255, 154, 157),
                good: rgb(99, 222, 186),
                r_card: 20,
                r_ctl: 14,
                stroke: 1.0,
                hard: 0,
                n: 0,
            }
        }
    }

    pub fn card(&self) -> Frame {
        let frame = Frame::new()
            .fill(self.card)
            .stroke(Stroke::new(self.stroke, self.line))
            .corner_radius(self.r_card)
            .inner_margin(Margin::same(16));
        if self.hard > 0 {
            frame.shadow(egui::epaint::Shadow {
                offset: [self.hard, self.hard],
                blur: 0,
                spread: 0,
                color: self.line,
            })
        } else {
            frame
        }
    }

    /// Palette of one of the twelve graphics. `id` is "" for Classica, "01" to "11" for the others.
    pub fn design(id: &str, light: bool, gradient: &str) -> Self {
        let Some(n) = DESIGN_IDS.iter().position(|d| *d == id).filter(|n| *n > 0) else {
            return Self::new(light, gradient);
        };
        let h = |v: u32| Color::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
        // bg, glow, card, soft, line, ink, muted, accent, on_accent, danger, good
        let t: [u32; 11] = SKINS[n - 1][usize::from(!light)];
        let [r_card, r_ctl, stroke, hard] = SHAPES[n - 1];
        Self {
            dark: !light,
            bg: h(t[0]),
            glow: h(t[1]),
            card: h(t[2]),
            soft: h(t[3]),
            line: h(t[4]),
            ink: h(t[5]),
            muted: h(t[6]),
            accent: h(t[7]),
            on_accent: h(t[8]),
            danger: h(t[9]),
            good: h(t[10]),
            r_card: r_card as u8,
            r_ctl: r_ctl as u8,
            stroke: stroke as f32 / 10.,
            hard: hard as i8,
            n: n as u8,
        }
    }
}

pub struct Kit {
    pub p: Palette,
    pub scale: f32,
    pub out: FrameOutput,
    pub resized: bool,
    pub animate: bool,
    pub click_rect: Option<Rect>,
    pub sound: Option<&'static str>,
    pub display_ok: bool,
}

impl Kit {
    pub fn pressed(&self, ui: &Ui, response: &Response) -> f32 {
        let down = response.is_pointer_button_down_on() || response.clicked();
        if self.animate {
            ui.ctx().animate_bool_with_time(
                response.id.with("press"),
                down,
                if down { 0.055 } else { 0.15 },
            )
        } else {
            f32::from(down)
        }
    }

    pub fn press_fill(
        &self,
        ui: &Ui,
        rect: Rect,
        radius: u8,
        response: &Response,
        fill: Color,
        ink: Color,
    ) {
        let press = self.pressed(ui, response);
        let inset = if self.animate { 1.4 * press } else { 0. };
        ui.painter()
            .rect_filled(rect.shrink(inset), radius, mix(fill, ink, 0.12 * press));
        if self.p.n == 11 {
            let (hi, sh) = if self.p.dark {
                (Color::from_rgb(0x6a, 0x6a, 0x6a), Color::BLACK)
            } else {
                (Color::WHITE, Color::from_rgb(0x40, 0x40, 0x40))
            };
            let (hi, sh) = if press > 0.5 { (sh, hi) } else { (hi, sh) };
            let r = rect.shrink(1.);
            let paint = ui.painter();
            paint.line_segment([r.left_bottom(), r.left_top()], Stroke::new(2_f32, hi));
            paint.line_segment([r.left_top(), r.right_top()], Stroke::new(2_f32, hi));
            paint.line_segment([r.right_top(), r.right_bottom()], Stroke::new(2_f32, sh));
            paint.line_segment([r.right_bottom(), r.left_bottom()], Stroke::new(2_f32, sh));
        }
    }

    pub fn node(&mut self, ui: &Ui, rect: Rect, role: &'static str, label: &str) {
        let r = ui.clip_rect().intersect(rect);
        if !r.is_positive() || label.is_empty() {
            return;
        }
        let d = ui.pixels_per_point();
        let bounds = [r.left(), r.top(), r.right(), r.bottom()].map(|v| (v * d).round() as i32);
        self.out.nodes.push(Node(bounds, role, label.into()));
    }

    pub fn text(&mut self, ui: &mut Ui, label: impl AsRef<str>, size: f32, color: Color) {
        let s = label.as_ref();
        let response = ui.add(
            Label::new(RichText::new(s).size(size * self.scale).color(color))
                .wrap()
                .selectable(false),
        );
        self.node(ui, response.rect, "text", s);
    }

    fn display_text(&mut self, ui: &mut Ui, label: impl AsRef<str>, size: f32) {
        let s = label.as_ref();
        let family = if self.display_ok {
            super::fonts::display()
        } else {
            egui::FontFamily::Proportional
        };
        let response = ui.add(
            Label::new(
                RichText::new(s)
                    .font(FontId::new(size * self.scale, family))
                    .color(self.p.ink),
            )
            .wrap()
            .selectable(false),
        );
        self.node(ui, response.rect, "text", s);
    }
    pub fn title(&mut self, ui: &mut Ui, label: impl AsRef<str>) {
        self.display_text(ui, label, 24.0);
    }
    pub fn heading(&mut self, ui: &mut Ui, label: impl AsRef<str>) {
        self.display_text(ui, label, 18.0);
    }
    pub fn body(&mut self, ui: &mut Ui, label: impl AsRef<str>) {
        self.text(ui, label, 15.0, self.p.ink);
    }
    pub fn sub(&mut self, ui: &mut Ui, label: impl AsRef<str>) {
        self.text(ui, label, 13.0, self.p.muted);
    }

    pub fn grade_text(&mut self, ui: &mut Ui, label: &str, value: f64, font: f32) {
        self.text(ui, label, font, grade_colors(self.p, value).1);
    }

    pub fn notice_header(&mut self, ui: &mut Ui, icon: usize, ink: Color, title: &str, body: &str) {
        ui.vertical_centered(|ui| {
            let (badge, _) = ui.allocate_exact_size(vec2(68., 68.), Sense::hover());
            ui.painter().circle_filled(badge.center(), 33., self.p.soft);
            ui.painter()
                .circle_stroke(badge.center(), 26., Stroke::new(1.0_f32, self.p.line));
            symbol(ui, badge.center(), icon, ink);
            self.title(ui, title);
            self.body(ui, body);
        });
    }

    pub fn appearance_choice(
        &mut self,
        ui: &mut Ui,
        label: &str,
        detail: &str,
        selected: bool,
        swatch: Option<Palette>,
        size: f32,
    ) -> bool {
        let p = self.p;
        let width = ui.available_width();
        let leading = if swatch.is_some() { 48. } else { 14. };
        let wrap = (width - leading - 14.).max(20.);
        let painter = ui.painter().clone();
        let lay = |text: &str, px: f32, color: Color| {
            painter.layout(
                text.into(),
                FontId::proportional(px * self.scale),
                color,
                wrap,
            )
        };
        let title = lay(label, size, p.ink);
        let note = (!detail.is_empty()).then(|| lay(detail, 12.5, p.muted));
        let badge = selected.then(|| lay("Selezionato!", 12.5, p.accent));
        let gap = 3.;
        let text_h = title.size().y
            + note.as_ref().map_or(0., |g| g.size().y + gap)
            + badge.as_ref().map_or(0., |g| g.size().y + gap);
        let (rect, hit) =
            ui.allocate_exact_size(vec2(width, (text_h + 22.).max(52.)), Sense::click());
        self.press_fill(ui, rect, p.r_ctl, &hit, p.soft, p.ink);
        if let Some(colors) = swatch {
            let chip =
                Rect::from_center_size(pos2(rect.left() + 24., rect.center().y), vec2(27., 27.));
            painter.rect_filled(chip, 8, colors.accent);
            painter.circle_filled(chip.center() + vec2(3., -3.), 6., colors.glow);
        }
        let mut y = rect.center().y - text_h * 0.5;
        for (galley, color) in [(Some(title), p.ink), (note, p.muted), (badge, p.accent)] {
            if let Some(g) = galley {
                let h = g.size().y;
                painter.galley(pos2(rect.left() + leading, y), g, color);
                y += h + gap;
            }
        }
        if selected {
            painter.rect_stroke(
                rect,
                p.r_ctl,
                Stroke::new(p.stroke.max(1.5), p.accent),
                egui::StrokeKind::Inside,
            );
            symbol(ui, pos2(rect.right() - 19., rect.top() + 24.), 2, p.accent);
        }
        self.node(
            ui,
            rect,
            if selected { "selected" } else { "button" },
            &if selected {
                format!("{label}, Selezionato")
            } else {
                label.to_string()
            },
        );
        if hit.clicked() {
            self.sound = Some("toggle");
        }
        hit.clicked()
    }

    pub fn button(&mut self, ui: &mut Ui, label: &str) -> bool {
        self.control(ui, label, self.p.soft, self.p.accent)
    }

    pub fn primary(&mut self, ui: &mut Ui, label: &str) -> bool {
        let clicked = self.control(ui, label, self.p.accent, self.p.on_accent);
        if clicked {
            self.sound = Some("ok");
        }
        clicked
    }

    pub fn danger(&mut self, ui: &mut Ui, label: &str) -> bool {
        self.control(
            ui,
            label,
            mix(self.p.danger, self.p.card, 0.88),
            self.p.danger,
        )
    }

    fn control(&mut self, ui: &mut Ui, label: &str, fill: Color, ink: Color) -> bool {
        let width = ui.available_width();
        let galley = ui.painter().layout(
            label.into(),
            FontId::proportional(15.0 * self.scale),
            ink,
            (width - 16.0).max(10.),
        );
        let (r, response) = ui.allocate_exact_size(
            vec2(width, (galley.size().y + 22.0).max(48.0)),
            Sense::click(),
        );
        if ui.is_rect_visible(r) {
            self.press_fill(ui, r, self.p.r_ctl, &response, fill, ink);
            ui.painter()
                .galley(r.center() - galley.size() * 0.5, galley, ink);
            self.node(ui, r, "button", label);
        }
        if response.clicked() {
            self.click_rect = Some(r);
            self.sound = Some(if ink == self.p.danger { "err" } else { "click" });
        }
        response.clicked()
    }

    pub fn field(
        &mut self,
        ui: &mut Ui,
        id: &str,
        label: &str,
        text: &mut String,
        kind: &str,
    ) -> bool {
        self.sub(ui, label);
        let widget_id = ui.make_persistent_id(id);
        let focused = ui.memory(|m| m.has_focus(widget_id));
        let frame = Frame::new()
            .fill(self.p.soft)
            .inner_margin(Margin::symmetric(12, 9))
            .corner_radius(self.p.r_ctl.min(13))
            .stroke(Stroke::new(
                1.2_f32,
                if focused { self.p.accent } else { self.p.line },
            ));
        let result = frame.show(ui, |ui| {
            ui.set_min_height(28.);
            let edit = if kind == "note" {
                TextEdit::multiline(text).desired_rows(2)
            } else {
                TextEdit::singleline(text)
            };
            ui.add(
                edit.id(widget_id)
                    .font(FontId::proportional(17.0 * self.scale))
                    .text_color(self.p.ink)
                    .password(kind == "password")
                    .frame(false)
                    .desired_width(ui.available_width())
                    .margin(Margin::symmetric(0, 3)),
            )
        });
        let response = result.inner;
        if result.response.interact(Sense::click()).clicked() {
            response.request_focus();
        }
        if response.has_focus() {
            self.out.ime = format!("{kind}:{}", widget_id.value());
            // The Android keyboard needs the selection when a touch or hardware key moves it.
            if kind == "note" {
                let selection = TextEdit::load_state(ui.ctx(), widget_id)
                    .and_then(|state| state.cursor.char_range());
                let end = text.chars().count();
                let (anchor, cursor) = selection
                    .map(|r| (r.secondary.index.min(end), r.primary.index.min(end)))
                    .unwrap_or((end, end));
                self.out.note = Some((text.clone(), anchor, cursor));
            }
            if response.gained_focus() || self.resized {
                response.scroll_to_me(Some(Align::Center));
            }
        }
        let name = if kind == "password" || text.is_empty() {
            label.into()
        } else {
            format!("{label} · {text}")
        };
        self.node(
            ui,
            result.response.rect,
            if kind == "password" {
                "password"
            } else {
                "field"
            },
            &name,
        );
        response.changed()
    }

    pub fn segments(&mut self, ui: &mut Ui, options: &[&str], selected: usize) -> Option<usize> {
        let mut clicked = None;
        let w = ui.available_width();
        let count = options.len();
        let piece = (w - 4. * (count - 1) as f32) / count as f32;
        let font = FontId::proportional(13.0 * self.scale);
        let labels: Vec<_> = options
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let ink = if i == selected {
                    self.p.on_accent
                } else {
                    self.p.ink
                };
                ui.painter()
                    .layout((*name).into(), font.clone(), ink, (piece - 8.).max(5.))
            })
            .collect();
        let height = labels.iter().map(|g| g.size().y + 16.).fold(44.0, f32::max);
        let (area, _) = ui.allocate_exact_size(vec2(w, height), Sense::hover());
        for (i, g) in labels.into_iter().enumerate() {
            let r = Rect::from_min_size(
                area.min + vec2(i as f32 * (piece + 4.), 0.),
                vec2(piece, height),
            );
            let hit = ui.interact(r, ui.auto_id_with(("segment", i)), Sense::click());
            self.press_fill(
                ui,
                r,
                self.p.r_ctl.min(12),
                &hit,
                if i == selected {
                    self.p.accent
                } else {
                    self.p.soft
                },
                if i == selected {
                    self.p.on_accent
                } else {
                    self.p.ink
                },
            );
            ui.painter()
                .galley(r.center() - g.size() * 0.5, g, self.p.ink);
            self.node(
                ui,
                r,
                if i == selected { "selected" } else { "button" },
                options[i],
            );
            if hit.clicked() {
                self.sound = Some("toggle");
                clicked = Some(i);
            }
        }
        clicked
    }

    pub fn row(
        &mut self,
        ui: &mut Ui,
        title: &str,
        subtitle: &str,
        value: &str,
        grade: Option<f64>,
    ) -> Response {
        let (fill, ink) = grade
            .map(|value| grade_colors(self.p, value))
            .unwrap_or((self.p.soft, self.p.muted));
        let width = ui.available_width();
        let painter = ui.painter().clone();
        let badge = painter.layout(
            value.into(),
            FontId::proportional(18. * self.scale),
            ink,
            width * 0.33,
        );
        let gutter = (badge.size().x + 34.).max(64.);
        let remaining = (width - gutter - 30.).max(20.);
        let heading = painter.layout(
            title.into(),
            FontId::proportional(16. * self.scale),
            self.p.ink,
            remaining,
        );
        let note = painter.layout(
            subtitle.into(),
            FontId::proportional(13. * self.scale),
            self.p.muted,
            remaining,
        );
        let h = (heading.size().y + note.size().y + 25.).max(badge.size().y + 26.);
        let (r, res) = ui.allocate_exact_size(vec2(width, h.max(66.)), Sense::click());
        if ui.is_rect_visible(r) {
            self.press_fill(ui, r, 15, &res, self.p.card, self.p.ink);
            painter.rect_stroke(
                r,
                15,
                Stroke::new(1_f32, self.p.line),
                egui::StrokeKind::Inside,
            );
            let area = Rect::from_center_size(
                pos2(r.right() - gutter * 0.5 - 6., r.center().y),
                vec2(gutter - 10., (badge.size().y + 12.).max(38.)),
            );
            painter.rect_filled(area, 12, fill);
            painter.galley(area.center() - badge.size() * 0.5, badge, ink);
            let y = r.center().y - (heading.size().y + note.size().y + 4.) * 0.5;
            painter.galley(
                pos2(r.left() + 14., y + heading.size().y + 4.),
                note,
                self.p.muted,
            );
            painter.galley(pos2(r.left() + 14., y), heading, self.p.ink);
            self.node(ui, r, "button", &format!("{title} · {value} · {subtitle}"));
        }
        if res.clicked() {
            self.click_rect = Some(r);
        }
        res
    }

    pub fn chart(&mut self, ui: &mut Ui, means: &[f64], scores: &[f64], selected: &mut usize) {
        if means.is_empty() {
            self.sub(ui, "Aggiungi il primo voto.");
            return;
        }
        let (r, hit) = ui.allocate_exact_size(vec2(ui.available_width(), 150.0), Sense::click());
        let axis = FontId::proportional((12. * self.scale).min(20.));
        let mut plot = r.shrink2(vec2(10., 12.));
        plot.min.x += axis.size * 1.4;
        let point = |i: usize, n: f64| {
            let t = if means.len() == 1 {
                0.5
            } else {
                i as f32 / (means.len() - 1) as f32
            };
            pos2(
                plot.left() + plot.width() * t,
                plot.bottom() - (n as f32 - 2.) * plot.height() / 8.,
            )
        };
        if let Some(pos) = hit.interact_pointer_pos() {
            *selected = (((pos.x - plot.left()) / plot.width()).clamp(0., 1.)
                * (means.len() - 1) as f32)
                .round() as usize;
        }
        *selected = (*selected).min(means.len() - 1);
        let painter = ui.painter();
        for n in [2., 4., 6., 8., 10.] {
            painter.text(
                pos2(plot.left() - 9., point(0, n).y),
                Align2::RIGHT_CENTER,
                n.to_string(),
                axis.clone(),
                self.p.muted,
            );
            painter.hline(
                plot.x_range(),
                point(0, n).y,
                Stroke::new(1_f32, self.p.line.gamma_multiply(0.65)),
            );
        }
        let points: Vec<_> = means
            .iter()
            .enumerate()
            .map(|(i, &n)| point(i, n))
            .collect();
        if points.len() > 1 {
            let mut mesh = Mesh::default();
            for (i, &pos) in points.iter().enumerate() {
                mesh.colored_vertex(pos, self.p.accent.gamma_multiply(0.10));
                mesh.colored_vertex(pos2(pos.x, plot.bottom()), Color::TRANSPARENT);
                if i > 0 {
                    let a = 2 * (i as u32 - 1);
                    mesh.add_triangle(a, a + 2, a + 1);
                    mesh.add_triangle(a + 1, a + 2, a + 3);
                }
            }
            painter.add(Shape::mesh(mesh));
        }
        if !scores.is_empty() {
            let dots: Vec<_> = scores
                .iter()
                .enumerate()
                .map(|(i, &n)| point(i, n))
                .collect();
            painter.add(Shape::line(
                dots,
                Stroke::new(1.3_f32, mix(self.p.good, self.p.card, 0.15)),
            ));
        }
        let selected_point = points[*selected];
        if points.len() > 1 {
            painter.add(Shape::line(points, Stroke::new(2.0_f32, self.p.accent)));
        }
        painter.vline(
            selected_point.x,
            plot.y_range(),
            Stroke::new(1_f32, self.p.accent.gamma_multiply(0.38)),
        );
        painter.circle_filled(selected_point, 4.5, self.p.accent);
        painter.circle_filled(selected_point, 2.2, self.p.card);
        self.node(ui, r, "text", "Andamento della media");
    }

    pub fn logo(&mut self, ui: &mut Ui) {
        let (r, _) = ui.allocate_exact_size(vec2(42., 42.), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(r, 13, self.p.accent);
        painter.rect_stroke(
            r.shrink2(vec2(11., 9.)),
            CornerRadius::same(4),
            Stroke::new(2_f32, self.p.on_accent),
            egui::StrokeKind::Inside,
        );
        let c = r.center();
        painter.add(Shape::line(
            vec![c + vec2(-4., 0.), c + vec2(-1., 3.), c + vec2(5., -4.)],
            Stroke::new(2.2_f32, self.p.on_accent),
        ));
    }
}

pub fn background(ui: &Ui, rect: Rect, p: Palette) {
    let mut mesh = Mesh::default();
    for (point, color) in [
        (rect.left_top(), p.glow),
        (rect.right_top(), mix(p.bg, p.glow, 0.3)),
        (rect.right_bottom(), p.bg),
        (rect.left_bottom(), p.bg),
    ] {
        mesh.colored_vertex(point, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(Shape::mesh(mesh));
    texture(ui, rect, p);
}

/// Paper, chalk, screen and print textures drawn over the gradient, one per graphic.
fn texture(ui: &Ui, rect: Rect, p: Palette) {
    let paint = ui.painter();
    let (w, h) = (rect.width(), rect.height());
    let at = |fx: f32, fy: f32| pos2(rect.left() + w * fx, rect.top() + h * fy);
    let line = |a: Pos2, b: Pos2, width: f32, color: Color| {
        paint.line_segment([a, b], Stroke::new(width, color));
    };
    let grid = |step: f32, width: f32, color: Color| {
        let mut x = rect.left();
        while x <= rect.right() {
            line(pos2(x, rect.top()), pos2(x, rect.bottom()), width, color);
            x += step;
        }
        let mut y = rect.top();
        while y <= rect.bottom() {
            line(pos2(rect.left(), y), pos2(rect.right(), y), width, color);
            y += step;
        }
    };
    match p.n {
        1 => {
            grid(22., 0.7, p.line.gamma_multiply(0.45));
            let x = rect.left() + 38.;
            line(
                pos2(x, rect.top()),
                pos2(x, rect.bottom()),
                1.2,
                p.danger.gamma_multiply(0.5),
            );
        }
        2 => {
            let haze = if p.dark { Color::WHITE } else { p.ink }.gamma_multiply(0.035);
            paint.circle_filled(at(0.2, 0.15), w * 0.55, haze);
            paint.circle_filled(at(0.95, 0.7), w * 0.5, haze);
        }
        3 => {
            for center in [at(0.88, 0.08), at(0.08, 0.92)] {
                let mut r = 18.;
                while r < w * 0.9 {
                    paint.circle_stroke(
                        center,
                        r,
                        Stroke::new(0.8_f32, p.line.gamma_multiply(0.2)),
                    );
                    r += 20.;
                }
            }
        }
        4 => {
            paint.rect_filled(Rect::from_min_size(rect.min, vec2(5., h)), 0, p.accent);
        }
        5 => {
            let mut y = rect.top() + 10.;
            while y < rect.bottom() {
                let mut x = rect.left() + 10.;
                while x < rect.right() {
                    paint.circle_filled(pos2(x, y), 1.3, p.ink.gamma_multiply(0.2));
                    x += 20.;
                }
                y += 20.;
            }
        }
        6 => {
            let (a, b) = if p.dark { (0.22, 0.3) } else { (0.05, 0.1) };
            let dark = Color::BLACK;
            let mut y = rect.top();
            while y < rect.bottom() {
                line(
                    pos2(rect.left(), y),
                    pos2(rect.right(), y),
                    1.,
                    dark.gamma_multiply(a),
                );
                y += 3.;
            }
            let edge = 46.;
            let clear = Color::TRANSPARENT;
            for (o, i) in [
                ([rect.left_top(), rect.right_top()], vec2(0., edge)),
                ([rect.left_bottom(), rect.right_bottom()], vec2(0., -edge)),
                ([rect.left_top(), rect.left_bottom()], vec2(edge, 0.)),
                ([rect.right_top(), rect.right_bottom()], vec2(-edge, 0.)),
            ] {
                let mut mesh = Mesh::default();
                for (point, color) in [
                    (o[0], dark.gamma_multiply(b)),
                    (o[1], dark.gamma_multiply(b)),
                    (o[1] + i, clear),
                    (o[0] + i, clear),
                ] {
                    mesh.colored_vertex(point, color);
                }
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                paint.add(Shape::mesh(mesh));
            }
        }
        7 => {
            if p.dark {
                let mut s = 7_u32;
                for _ in 0..34 {
                    s = s.wrapping_mul(1664525).wrapping_add(1013904223);
                    let x = (s >> 8 & 0xffff) as f32 / 65535.;
                    s = s.wrapping_mul(1664525).wrapping_add(1013904223);
                    let y = (s >> 8 & 0xffff) as f32 / 65535.;
                    paint.circle_filled(at(x, y * 0.7), 1.2, Color::WHITE.gamma_multiply(0.5));
                }
            } else {
                for (x, y, r) in [
                    (0.15, 0.1, 0.16),
                    (0.82, 0.06, 0.2),
                    (0.7, 0.5, 0.22),
                    (0.15, 0.82, 0.18),
                ] {
                    paint.circle_filled(at(x, y), w * r, Color::WHITE.gamma_multiply(0.3));
                }
            }
        }
        8 => {
            for (x, y, r) in [(0.0, 0.0, 0.5), (1.0, 0.45, 0.4), (0.1, 1.0, 0.45)] {
                paint.circle_filled(at(x, y), w * r, p.glow.gamma_multiply(0.45));
            }
        }
        9 => {
            for (shift, color, scale) in [(0., p.accent, 1.), (5.5, p.danger, 0.8)] {
                let mut y = rect.top() + 6. + shift;
                while y < rect.top() + h * 0.5 {
                    let size = 2.6 * scale * (1. - (y - rect.top()) / (h * 0.5));
                    let mut x = rect.left() + 6. + shift;
                    while x < rect.right() {
                        paint.circle_filled(pos2(x, y), size, color.gamma_multiply(0.3));
                        x += 11.;
                    }
                    y += 11.;
                }
            }
        }
        10 => {
            grid(16., 0.5, p.ink.gamma_multiply(0.09));
            grid(80., 0.9, p.ink.gamma_multiply(0.2));
        }
        _ => {}
    }
}

pub fn symbol(ui: &Ui, center: Pos2, icon: usize, ink: Color) {
    let painter = ui.painter();
    let line = |points: &[(f32, f32)]| {
        painter.add(Shape::line(
            points.iter().map(|&(x, y)| center + vec2(x, y)).collect(),
            Stroke::new(1.9_f32, ink),
        ));
    };
    match icon {
        0 => line(&[
            (-10., -1.),
            (0., -10.),
            (10., -1.),
            (8., -1.),
            (8., 9.),
            (2., 9.),
            (2., 2.),
            (-2., 2.),
            (-2., 9.),
            (-8., 9.),
            (-8., -1.),
            (-10., -1.),
        ]),
        1 => {
            for sign in [-1., 1.] {
                line(&[
                    (0., -6.),
                    (sign * 4., -8.),
                    (sign * 10., -8.),
                    (sign * 10., 7.),
                    (sign * 5., 7.),
                    (0., 9.),
                    (0., -6.),
                ]);
            }
        }
        2 => {
            painter.circle_stroke(center, 9.5, Stroke::new(1.9_f32, ink));
            line(&[(-5., 0.), (-1., 4.), (5., -4.)]);
        }
        3 => {
            line(&[(-7., -10.), (7., -10.), (7., 10.), (-7., 10.), (-7., -10.)]);
            for y in [-4., 0., 4.] {
                line(&[(-3., y), (3., y)]);
            }
        }
        4 => {
            line(&[(-10., 6.), (-3., -2.), (2., 2.), (10., -7.)]);
            line(&[(3., -7.), (10., -7.), (10., 0.)]);
        }
        5 => {
            for (x, y) in [(-4., -6.), (4., 0.), (-2., 6.)] {
                line(&[(-9., y), (x - 2., y)]);
                line(&[(x + 2., y), (9., y)]);
                painter.circle_stroke(center + vec2(x, y), 2.3, Stroke::new(1.8_f32, ink));
            }
        }
        7 => {
            for sign in [-1., 1.] {
                line(&[(sign * 10., -4.), (sign * 10., -10.), (sign * 4., -10.)]);
                line(&[(sign * 10., 4.), (sign * 10., 10.), (sign * 4., 10.)]);
            }
            line(&[(-6., 0.), (6., 0.)]);
        }
        8 => {
            line(&[(0., -9.), (0., 4.)]);
            line(&[(-5., -1.), (0., 4.), (5., -1.)]);
            line(&[(-9., 4.), (-9., 9.), (9., 9.), (9., 4.)]);
        }
        9 => {
            painter.circle_stroke(center, 9.5, Stroke::new(1.9_f32, ink));
            for (x, y) in [(-4., -1.), (0., -5.), (4., -1.), (0., 4.)] {
                painter.circle_filled(center + vec2(x, y), 1.4, ink);
            }
        }
        10 => {
            line(&[(-8., 7.), (-2., -8.), (4., 7.)]);
            line(&[(-6., 2.), (2., 2.)]);
            line(&[(6., 7.), (6., 0.), (10., 0.), (10., 7.)]);
        }
        _ => {
            painter.text(
                center,
                Align2::CENTER_CENTER,
                "+",
                FontId::proportional(26.),
                ink,
            );
        }
    }
}
