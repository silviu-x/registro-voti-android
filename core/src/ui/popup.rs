use super::*;
use egui::{Align2, Color32, Id, Modal, Order, Shape, Stroke, StrokeKind};

const POPUP_SECONDS: f32 = 0.28;

impl App {
    pub(super) fn draw_popup(
        &mut self,
        ctx: &Context,
        kit: &mut Kit,
        popup: Panel,
        top_inset: f32,
    ) {
        let now = ctx.input(|i| i.time);
        if self.popup_panel != Some(popup) {
            let returning = self.popup_panel.is_some() && self.stack.len() < self.popup_depth;
            self.popup_panel = Some(popup);
            self.popup_depth = self.stack.len();
            self.popup_since = if returning { now - 1. } else { now };
        }
        let phase = if kit.animate {
            ((now - self.popup_since) as f32 / POPUP_SECONDS).clamp(0., 1.)
        } else {
            1.
        };
        if phase < 1. {
            ctx.request_repaint();
        }
        let mut safe = ctx.content_rect().shrink(12.);
        safe.min.y += top_inset.clamp(0., safe.height());
        let stacked = popup != Panel::Edit
            && self
                .stack
                .windows(2)
                .any(|p| p == [Panel::Edit, Panel::Screenshot]);
        if stacked {
            self.paint_popup(ctx, kit, Panel::Edit, safe, None, false);
            kit.out = FrameOutput::default();
            safe = safe.shrink2(vec2(12., safe.height().clamp(0., 64.) * 0.25));
        }
        self.paint_popup(ctx, kit, popup, safe, Some(phase), stacked);
        if phase < 1. {
            kit.out = FrameOutput::default();
        }
    }

    fn paint_popup(
        &mut self,
        ctx: &Context,
        kit: &mut Kit,
        popup: Panel,
        safe: Rect,
        phase: Option<f32>,
        stacked: bool,
    ) {
        let interactive = phase.is_some();
        let phase = phase.unwrap_or(1.);
        let progress = 1. - (1. - phase).powi(3);
        let width = safe.width().clamp(80., if stacked { 454. } else { 490. });
        let p = kit.p;
        let anchor = self
            .popup_anchor
            .filter(|r| r.intersects(safe))
            .map(|r| r.intersect(safe));
        let id = Id::new(("popup", popup));
        let editor_id = self
            .register
            .editor
            .as_ref()
            .filter(|_| popup == Panel::Edit)
            .map(|editor| editor.id.clone());
        let mut area = Modal::default_area(id)
            .anchor(
                Align2::CENTER_CENTER,
                safe.center() - ctx.content_rect().center(),
            )
            .fade_in(false);
        if !interactive {
            // Keep the covered editor below the active modal even when reopening a dialog.
            area = area.order(Order::Middle).interactable(false);
        }
        let dim = if stacked { 72. } else { 125. };
        let modal = Modal::new(id)
            .area(area)
            .backdrop_color(Color32::from_black_alpha((dim * progress) as u8))
            .frame(Frame::NONE);
        let response = modal.show(ctx, |ui| {
            ui.set_width(width);
            let painter = ui.painter().clone();
            let shell = painter.add(Shape::Noop);
            let body = Frame::new().inner_margin(14).show(ui, |ui| {
                ui.set_width((width - 28.).max(40.));
                let height = (safe.height() - 28.).max(48.);
                ui.set_max_height(height);
                if !interactive || phase < 1. || self.busy {
                    ui.disable();
                }
                let alpha = ((progress - 0.55) / 0.45).clamp(0., 1.);
                ui.set_opacity(alpha);
                ScrollArea::vertical()
                    .id_salt(editor_id.as_deref())
                    .max_height(height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| self.content(ui, kit, Some(popup)));
            });
            let end = body.response.rect;
            let from =
                anchor.unwrap_or_else(|| Rect::from_center_size(end.center(), end.size() * 0.84));
            let rect = Rect::from_min_max(
                from.min.lerp(end.min, progress),
                from.max.lerp(end.max, progress),
            );
            painter.set(shell, Shape::rect_filled(rect, p.r_card, p.card));
            painter.rect_stroke(
                rect,
                p.r_card,
                Stroke::new(p.stroke, p.line),
                StrokeKind::Inside,
            );
        });
        if interactive && self.stack.last() == Some(&popup) && response.should_close() {
            self.back();
        }
    }
}
