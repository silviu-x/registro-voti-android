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
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    a.lerp_to_gamma(b, t)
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
            }
        }
    }

    pub fn card(&self) -> Frame {
        Frame::new()
            .fill(self.card)
            .stroke(Stroke::new(1.0_f32, self.line))
            .corner_radius(20)
            .inner_margin(Margin::same(16))
    }
}

pub struct Kit {
    pub p: Palette,
    pub scale: f32,
    pub out: FrameOutput,
    pub resized: bool,
}

impl Kit {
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

    pub fn title(&mut self, ui: &mut Ui, label: impl AsRef<str>) {
        self.text(ui, label, 24.0, self.p.ink);
    }
    pub fn heading(&mut self, ui: &mut Ui, label: impl AsRef<str>) {
        self.text(ui, label, 18.0, self.p.ink);
    }
    pub fn body(&mut self, ui: &mut Ui, label: impl AsRef<str>) {
        self.text(ui, label, 15.0, self.p.ink);
    }
    pub fn sub(&mut self, ui: &mut Ui, label: impl AsRef<str>) {
        self.text(ui, label, 13.0, self.p.muted);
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

    pub fn button(&mut self, ui: &mut Ui, label: &str) -> bool {
        self.control(ui, label, self.p.soft, self.p.accent)
    }

    pub fn primary(&mut self, ui: &mut Ui, label: &str) -> bool {
        self.control(ui, label, self.p.accent, self.p.on_accent)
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
            let color = if response.is_pointer_button_down_on() {
                mix(fill, ink, 0.12)
            } else {
                fill
            };
            ui.painter().rect_filled(r, 14, color);
            ui.painter()
                .galley(r.center() - galley.size() * 0.5, galley, ink);
            self.node(ui, r, "button", label);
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
            .corner_radius(13)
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
            ui.painter().rect_filled(
                r,
                12,
                if i == selected {
                    self.p.accent
                } else {
                    self.p.soft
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
        ink: Color,
    ) -> Response {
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
            painter.rect_filled(
                r,
                15,
                if res.is_pointer_button_down_on() {
                    self.p.soft
                } else {
                    self.p.card
                },
            );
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
            painter.rect_filled(area, 12, mix(ink, self.p.card, 0.86));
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
