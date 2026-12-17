use super::*;

const TAB_EXIT_SECONDS: f64 = 0.10;
const PAGE_ENTER_SECONDS: f64 = 0.26;
const PAGE_MIN_OPACITY: f32 = 0.24;

impl App {
    pub fn draw(
        &mut self,
        ctx: &Context,
        system_scale: f32,
        resized: bool,
        animate: bool,
        top_inset: f32,
    ) -> FrameOutput {
        let p = Palette::design(&self.design, self.light, &self.gradient);
        let multiplier = match self.size.as_str() {
            "Grande" => 1.15,
            "Molto grande" => 1.30,
            _ => 1.,
        };
        // Handwriting faces have a small x-height, so they get a little more size.
        let face = [1., 1.18, 1.08, 1., 1., 1., 1., 1., 1., 0.96, 1.04, 1.][DESIGN_IDS
            .iter()
            .position(|d| *d == self.design)
            .unwrap_or(0)];
        let scale = (system_scale * multiplier * face).clamp(0.85, 2.6);
        let fonts_key = egui::Id::new("fonts-for");
        let fonts_for: Option<String> = ctx.data(|d| d.get_temp(fonts_key));
        let mut kit = Kit {
            p,
            scale,
            out: FrameOutput::default(),
            resized,
            animate,
            click_rect: None,
            sound: None,
            display_ok: fonts_for.is_some(),
        };
        if fonts_for.as_deref() != Some(self.design.as_str()) {
            let n = DESIGN_IDS
                .iter()
                .position(|d| *d == self.design)
                .unwrap_or(0);
            ctx.set_fonts(super::fonts::definitions(n));
            ctx.data_mut(|d| d.insert_temp(fonts_key, self.design.clone()));
            ctx.request_repaint();
        }
        if ctx.style().visuals.dark_mode != p.dark {
            ctx.set_visuals(if p.dark {
                Visuals::dark()
            } else {
                Visuals::light()
            });
        }
        ctx.style_mut(|style| {
            style.visuals.selection.bg_fill = p.accent.gamma_multiply(0.4);
            style.visuals.text_cursor.stroke.color = p.accent;
            style.spacing.item_spacing = vec2(8., 10.);
            style.spacing.interact_size.y = 30.;
        });
        if !self.update.is_empty() && self.accepted && self.stack.is_empty() && !self.busy {
            self.push(Panel::Update);
        }
        if self.design_news
            && self.accepted
            && self.stack.is_empty()
            && !self.busy
            && self.update.is_empty()
        {
            self.design_news = false;
            self.appearance("DesignNews", "seen");
            self.push(Panel::News);
        }
        let top = self.stack.last().copied();
        let popup = top.filter(|p| p.is_popup());
        let panel = self.stack.iter().rev().copied().find(|p| !p.is_popup());
        let mut next_tab = None;
        let main = panel.is_none() && self.accepted && self.register.model.is_some();
        let can_navigate = main && !self.busy;
        let now = ctx.input(|i| i.time);
        if !can_navigate || popup.is_some() {
            self.tab_exit = None;
        } else if let Some((target, start, _)) = self.tab_exit {
            if !animate || now - start >= TAB_EXIT_SECONDS {
                if target == self.register.tab {
                    self.screen_since = now;
                }
                self.register.tab = target;
                self.toast.clear();
                self.tab_exit = None;
            }
        }
        let tab = self.register.tab;
        let screen = (tab, panel, self.accepted, main);
        if self.screen != Some(screen) {
            self.screen_since = if self.screen.is_some() && animate {
                now
            } else {
                now - 1.
            };
            self.screen = Some(screen);
            self.fling = 0.;
            self.release_speed = 0.;
        }
        let opacity = if let Some((_, start, from)) = self.tab_exit {
            let t = ((now - start) / TAB_EXIT_SECONDS).clamp(0., 1.) as f32;
            ctx.request_repaint();
            egui::lerp(from..=PAGE_MIN_OPACITY, t * t)
        } else if animate {
            let t = ((now - self.screen_since) / PAGE_ENTER_SECONDS).clamp(0., 1.) as f32;
            if t < 1. {
                ctx.request_repaint();
            }
            egui::lerp(PAGE_MIN_OPACITY..=1., t * t * (3. - 2. * t))
        } else {
            1.
        };
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            let full = ui.max_rect();
            kit::background(ui, full, p);
            let width = full.width().min(660.);
            let mut viewport = Rect::from_center_size(full.center(), vec2(width, full.height()));
            viewport.min.y += top_inset.clamp(0., viewport.height());
            if can_navigate {
                let stacked = width < 350. || scale > 1.3;
                let height = if stacked && full.height() > 440. {
                    120.
                } else {
                    68.
                };
                viewport.max.y -= height;
                let nav = Rect::from_min_max(
                    viewport.left_bottom(),
                    pos2(viewport.right(), full.bottom()),
                );
                let mut navigation = |ui: &mut Ui| {
                    if let Some(selected) = self.navigation(ui, &mut kit, nav, animate) {
                        next_tab = Some(selected);
                    }
                };
                if popup.is_some() {
                    ui.add_enabled_ui(false, |ui| {
                        ui.set_opacity(1.);
                        navigation(ui);
                    });
                } else {
                    navigation(ui);
                }
            }
            let now = ui.input(|i| i.time);
            if !self.toast.is_empty() {
                if self.toast_until == 0. {
                    self.toast_until = now + 3.0;
                }
                if now >= self.toast_until {
                    self.toast.clear();
                } else {
                    ctx.request_repaint_after(Duration::from_secs_f64(self.toast_until - now));
                }
            }
            if self.busy || !self.toast.is_empty() {
                let msg = if self.busy {
                    "Operazione in corso…"
                } else {
                    &self.toast
                };
                let text = ui.painter().layout(
                    msg.into(),
                    FontId::proportional(14. * scale),
                    p.on_accent,
                    width - 38.,
                );
                let h = text.size().y + 22.;
                let area = Rect::from_min_size(
                    pos2(viewport.min.x + 8., viewport.bottom() - h - 4.),
                    vec2(width - 16., h),
                );
                ui.painter().rect_filled(area, p.r_ctl, p.accent);
                ui.painter()
                    .galley(area.center() - text.size() * 0.5, text, p.on_accent);
                kit.node(ui, area, "text", msg);
                viewport.max.y -= h + 8.;
            }
            let id = (
                self.register.owner.as_str().to_owned(),
                tab,
                panel,
                self.signing_up,
                self.accepted,
            );
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(viewport)
                    .layout(Layout::top_down(egui::Align::Min)),
                |ui| {
                    ui.set_clip_rect(viewport);
                    if self.busy || popup.is_some() || self.tab_exit.is_some() {
                        ui.disable();
                    }
                    ui.set_opacity(opacity);
                    let mut scroll = ScrollArea::vertical()
                        .id_salt(id)
                        .auto_shrink([false, false]);
                    let previous = self.scroll_y;
                    if self.fling != 0. {
                        let dt = ctx.input(|i| i.stable_dt).clamp(0., 0.05);
                        scroll = scroll.vertical_scroll_offset(previous - self.fling * dt);
                        self.fling *= (-5. * dt).exp();
                    }
                    let result = scroll.show(ui, |ui| {
                        Frame::new().inner_margin(16).show(ui, |ui| {
                            ui.set_width((width - 32.).max(40.));
                            self.content(ui, &mut kit, panel);
                            ui.add_space(12.);
                        });
                    });
                    self.scroll_y = result.state.offset.y;
                    if self.fling.abs() < 30. || (self.scroll_y - previous).abs() < 0.1 {
                        self.fling = 0.;
                    }
                    // Batched touch input can leave egui without enough samples to estimate a fling.
                    if ctx.drag_stopped_id() == Some(result.id.with("area"))
                        && ctx.input(|i| i.pointer.velocity().y.abs()) < 120.
                        && self.release_speed.abs() > 350.
                    {
                        self.fling = self.release_speed;
                    }
                    if self.fling != 0. {
                        ctx.request_repaint();
                    }
                },
            );
        });
        if let Some(next) = next_tab {
            if let Some((target, _, _)) = &mut self.tab_exit {
                *target = next;
            } else if next != tab {
                if animate {
                    self.tab_exit = Some((next, now, opacity));
                } else {
                    self.register.tab = next;
                    self.toast.clear();
                }
                ctx.request_repaint();
            }
        }
        if let Some(popup) = popup {
            kit.out = FrameOutput::default();
            kit.click_rect = None;
            self.draw_popup(ctx, &mut kit, popup, top_inset);
        } else {
            self.popup_panel = None;
        }
        if top != self.stack.last().copied() {
            self.popup_anchor = self
                .stack
                .last()
                .filter(|panel| panel.is_popup())
                .and(kit.click_rect);
        } else if popup.is_none() {
            self.popup_anchor = None;
        }
        self.release_speed = 0.;
        if top != self.stack.last().copied()
            || tab != self.register.tab
            || next_tab.is_some()
            || !self.commands.is_empty()
        {
            ctx.memory_mut(|m| {
                if let Some(id) = m.focused() {
                    m.surrender_focus(id)
                }
            });
            kit.out.ime.clear();
            kit.out.note = None;
            ctx.request_repaint();
        }
        if let Some(kind) = kit.sound.take().filter(|_| self.sound) {
            self.send(json!({"op":"sound","kind":kind}));
        }
        kit.out
    }

    fn navigation(&self, ui: &mut Ui, kit: &mut Kit, rect: Rect, animate: bool) -> Option<usize> {
        let p = kit.p;
        ui.painter().rect_filled(rect, 0, p.card);
        ui.painter()
            .hline(rect.x_range(), rect.top(), egui::Stroke::new(1_f32, p.line));
        let columns = if rect.height() > 90. { 3 } else { 6 };
        let width = rect.width() / columns as f32;
        let height = rect.height() / (6 / columns) as f32;
        let small = ["Home", "Materie", "Voti", "Pagella", "Simula", "Opzioni"];
        let mut clicked = None;
        for i in 0..6 {
            let r = Rect::from_min_size(
                rect.min + vec2(width * (i % columns) as f32, height * (i / columns) as f32),
                vec2(width, height),
            );
            let hit = ui.interact(r, egui::Id::new(("tab", i)), Sense::click());
            let active = i == self.register.tab;
            let ink = if active { p.accent } else { p.muted };
            let center = r.center() - vec2(0., 10.);
            let highlight = if animate {
                ui.ctx().animate_bool_with_time(hit.id, active, 0.22)
            } else {
                f32::from(active)
            };
            if highlight > 0. {
                ui.painter().rect_filled(
                    Rect::from_center_size(center, vec2(46., 30.)),
                    14,
                    p.soft.gamma_multiply(highlight),
                );
            }
            let pressed = kit.pressed(ui, &hit);
            if pressed > 0. {
                ui.painter()
                    .circle_filled(center, 16., ink.gamma_multiply(0.12 * pressed));
            }
            kit::symbol(ui, center, i, ink);
            let label = if width >= 100. { TABS[i] } else { small[i] };
            let size = (11.5 * kit.scale)
                .min((width - 4.) / (label.chars().count() as f32 * 0.56))
                .min(15.);
            ui.painter().text(
                r.center() + vec2(0., 13.),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(size),
                ink,
            );
            kit.node(ui, r, if active { "selected" } else { "button" }, TABS[i]);
            if hit.clicked() {
                kit.sound = Some("tab");
                clicked = Some(i);
            }
        }
        clicked
    }

    pub(super) fn content(&mut self, ui: &mut Ui, kit: &mut Kit, panel: Option<Panel>) {
        if let Some(panel) = panel {
            if !panel.is_popup() && kit.button(ui, "‹  Indietro") {
                self.back();
                return;
            }
            match panel {
                Panel::Privacy => self.privacy(ui, kit, false),
                Panel::Details => self.details(ui, kit),
                Panel::Actions => self.actions(ui, kit),
                Panel::Edit => self.editor(ui, kit),
                Panel::Screenshot => self.screenshot(ui, kit),
                Panel::ScanEmpty(recognized) => self.scan_empty(ui, kit, recognized),
                Panel::Calendar => self.cutoff_calendar(ui, kit),
                Panel::Pick(pick) => self.pick(ui, kit, pick),
                Panel::News => {
                    kit.title(ui, "Nuove grafiche");
                    kit.body(ui, "Ora puoi scegliere tra 12 grafiche, ognuna con tema chiaro e scuro. Trovi anche suoni opzionali, uno stile per grafica.");
                    kit.sub(ui, "Impostazioni › Aspetto");
                    if kit.primary(ui, "Scegli la grafica") {
                        self.close();
                        self.push(Panel::Pick(Pick::Design));
                    }
                    if kit.button(ui, "Più tardi") {
                        self.close();
                    }
                }
                Panel::Message => {
                    kit.title(ui, &self.message);
                    if kit.primary(ui, "OK") {
                        self.close();
                    }
                }
                Panel::Update => self.update_notice(ui, kit),
                _ => self.confirm(ui, kit, panel),
            }
        } else if !self.accepted {
            self.privacy(ui, kit, true);
        } else if self.register.owner.is_empty() {
            self.login(ui, kit);
        } else if let Some(data) = self.register.model.clone() {
            self.header(ui, kit);
            match self.register.tab {
                0 => self.home(ui, kit, &data),
                1 => self.subjects(ui, kit, &data),
                2 => self.grades(ui, kit, &data),
                3 => self.report_card(ui, kit, &data),
                4 => self.simulator(ui, kit, &data),
                _ => self.settings(ui, kit, &data),
            }
        } else {
            kit.title(ui, "Registro Voti");
            if self.register.error.is_empty() {
                kit.sub(ui, "Caricamento del registro…");
            } else {
                kit.body(ui, &self.register.error);
                self.backup_controls(ui, kit);
            }
            if kit.button(ui, "Torna all’accesso") {
                self.send(json!({"op":"logout"}));
            }
        }
    }

    fn header(&mut self, ui: &mut Ui, kit: &mut Kit) {
        let tab = self.register.tab;
        ui.horizontal(|ui| {
            let width = ui.available_width() - if tab == 5 { 0. } else { 56. };
            ui.allocate_ui(vec2(width, 42.), |ui| {
                ui.set_width(width);
                kit.title(ui, if tab == 0 { "Registro Voti" } else { TABS[tab] });
            });
            if tab != 5 {
                let (r, hit) = ui.allocate_exact_size(vec2(48., 48.), Sense::click());
                kit.press_fill(
                    ui,
                    r,
                    kit.p.r_ctl.max(6) + 2,
                    &hit,
                    kit.p.accent,
                    kit.p.on_accent,
                );
                kit::symbol(ui, r.center(), 6, kit.p.on_accent);
                kit.node(ui, r, "button", "+ Nuovo voto");
                if hit.clicked() {
                    kit.click_rect = Some(r);
                    kit.sound = Some("click");
                    self.edit(None);
                }
            }
        });
        let r = &self.register;
        if tab == 0 || r.pending || !r.error.is_empty() {
            let status = if !r.error.is_empty() {
                r.error.as_str()
            } else if r.owner == "guest" {
                "Ospite · su questo dispositivo"
            } else if r.pending {
                "Salvato su questo dispositivo · sincronizzazione in attesa"
            } else if r.cached {
                "Dati in cache"
            } else {
                "Sincronizzato con il tuo account"
            };
            kit.text(
                ui,
                status,
                13.,
                if !r.error.is_empty() {
                    kit.p.danger
                } else if r.pending || r.cached || r.owner == "guest" {
                    kit.p.muted
                } else {
                    kit.p.good
                },
            );
        }
        if tab != 3 && tab != 5 {
            if let Some(period) = kit.segments(ui, &PERIODS, r.period) {
                self.period(period);
                ui.ctx().request_repaint();
            }
        }
    }
}
