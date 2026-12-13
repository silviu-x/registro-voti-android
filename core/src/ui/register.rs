use super::*;
use crate::book::date;
use egui::{Shape, Stroke};

fn grade_color(p: Palette, value: f64) -> egui::Color32 {
    if value >= 6.0 {
        p.good
    } else {
        p.danger
    }
}

impl App {
    pub(super) fn home(&mut self, ui: &mut Ui, k: &mut Kit, m: &Model) {
        let r = &m.report;
        let period = self.register.period;
        let avg = r.averages[period];
        let p = k.p;
        p.card().show(ui, |ui| {
            if let Some(today) = date(&self.today) {
                let year = today.year() - i32::from((today.month() as u8) < 9);
                k.sub(
                    ui,
                    format!("Anno scolastico {year}/{:02}", (year + 1) % 100),
                );
            }
            let width = ui.available_width();
            let radius = (width * 0.36).min(125.);
            let (gauge, _) = ui.allocate_exact_size(vec2(width, radius + 42.), Sense::hover());
            let center = gauge.center_bottom() - vec2(0., 18.);
            let mut halo = egui::Mesh::default();
            halo.colored_vertex(gauge.center(), p.soft);
            for corner in [
                gauge.left_top(),
                gauge.right_top(),
                gauge.right_bottom(),
                gauge.left_bottom(),
            ] {
                halo.colored_vertex(corner, egui::Color32::TRANSPARENT);
            }
            for i in 1..=4 {
                halo.add_triangle(0, i, 1 + i % 4);
            }
            ui.painter().add(Shape::mesh(halo));
            let meter = |fraction: f32, ink| {
                let points: Vec<_> = (0..=72)
                    .map(|i| {
                        let a = std::f32::consts::PI * (1. + fraction * i as f32 / 72.);
                        center + vec2(a.cos(), a.sin()) * radius
                    })
                    .collect();
                let end = *points.last().unwrap();
                ui.painter()
                    .add(Shape::line(points, Stroke::new(13_f32, ink)));
                if fraction < 1. {
                    ui.painter().circle_filled(end, 6.5, ink);
                }
            };
            meter(1., p.soft);
            if let Some(n) = avg {
                meter(n as f32 / 10., p.accent);
            }
            let value = display(avg);
            ui.painter().text(
                center - vec2(0., radius * 0.4),
                Align2::CENTER_CENTER,
                &value,
                FontId::proportional((44. * k.scale).min(radius * 0.48)),
                p.ink,
            );
            ui.painter().text(
                center,
                Align2::CENTER_CENTER,
                "MEDIA GENERALE",
                FontId::proportional((12. * k.scale).min(radius * 0.16)),
                p.muted,
            );
            k.node(ui, gauge, "text", &format!("Media generale {value}"));
            ui.vertical_centered(|ui| {
                let votes = if r.rows.len() == 1 { "voto" } else { "voti" };
                let subjects = if r.subject_count == 1 {
                    "materia"
                } else {
                    "materie"
                };
                k.body(
                    ui,
                    format!(
                        "{} {votes}  ·  {} {subjects}",
                        r.rows.len(),
                        r.subject_count
                    ),
                );
                if let (Some(n), Some(old)) = (avg, r.previous) {
                    let change = format!("{:+.2}", n - old).replace('.', ",");
                    k.sub(ui, format!("{change} rispetto a due settimane fa"));
                }
            });
            if k.primary(ui, "+  Aggiungi voto") {
                self.edit(None);
            }
        });
        if m.book.demo {
            p.card().show(ui, |ui| {
                k.heading(ui, "Dati di esempio");
                k.sub(ui, "Il primo voto che salvi sostituisce gli esempi.");
                if k.button(ui, "Inizia con i miei voti") {
                    self.save(Change::Start);
                }
            });
        }
        p.card().show(ui, |ui| {
            k.heading(ui, "Andamento della media");
            let means: Vec<_> = r.timeline.iter().map(|d| d.mean).collect();
            k.chart(ui, &means, &[], &mut self.register.chart);
            if let Some(day) = r.timeline.get(self.register.chart) {
                k.body(
                    ui,
                    format!("{} · Media {}", short(&day.date), number(day.mean)),
                );
                let labels = day
                    .indices
                    .iter()
                    .map(|&i| {
                        let g = &m.book.grades[i];
                        format!("{} {}", g.subject, grade_label(g))
                    })
                    .collect::<Vec<_>>();
                k.sub(ui, labels.join("  ·  "));
            }
        });
        k.heading(ui, "Ultimi voti inseriti");
        for &i in &r.latest {
            self.grade_row(ui, k, &m.book.grades[i], false);
        }
        k.heading(ui, "Medie per materia");
        let mut names: Vec<_> = m.book.subjects.iter().collect();
        names.sort_by(|a, b| {
            let mean = |s: &String| r.subjects[s].averages[period].unwrap_or_default();
            mean(b).total_cmp(&mean(a))
        });
        for name in names {
            self.subject_row(ui, k, name, m);
        }
    }

    fn grade_row(&mut self, ui: &mut Ui, k: &mut Kit, g: &Grade, show_note: bool) {
        let mut caption = format!("{} · {}", short(&g.date), g.kind());
        if show_note && !note(g).is_empty() {
            caption.push('\n');
            caption.push_str(note(g));
        }
        if k.row(
            ui,
            &g.subject,
            &caption,
            &grade_label(g),
            grade_color(k.p, g.value),
        )
        .clicked()
        {
            self.register.selected = Some(g.clone());
            self.push(Panel::Actions);
        }
    }

    pub(super) fn grades(&mut self, ui: &mut Ui, k: &mut Kit, m: &Model) {
        if k.button(
            ui,
            &format!(
                "Materia · {}",
                if self.register.filter.is_empty() {
                    "Tutte"
                } else {
                    &self.register.filter
                }
            ),
        ) {
            self.push(Panel::Pick(Pick::Filter));
        }
        if k.button(
            ui,
            &format!(
                "Prova · {}",
                if self.register.filter_type.is_empty() {
                    "Tutte"
                } else {
                    &self.register.filter_type
                }
            ),
        ) {
            self.push(Panel::Pick(Pick::Type));
        }
        let mut count = 0;
        for &i in &m.report.rows {
            let grade = &m.book.grades[i];
            if (!self.register.filter.is_empty() && grade.subject != self.register.filter)
                || (!self.register.filter_type.is_empty()
                    && grade.kind() != self.register.filter_type)
            {
                continue;
            }
            count += 1;
            self.grade_row(ui, k, grade, true);
        }
        if count == 0 {
            k.sub(
                ui,
                if m.book.grades.is_empty() {
                    "Il primo voto apparirà qui."
                } else {
                    "Nessun voto con questi filtri."
                },
            );
        }
    }

    fn subject_row(&mut self, ui: &mut Ui, k: &mut Kit, name: &str, m: &Model) {
        let stats = &m.report.subjects[name];
        let period = self.register.period;
        let n = stats.indices.len();
        let caption = if period == 0 && self.register.tab == 0 {
            format!(
                "1° quadr.  {}   ·   2° quadr.  {}",
                display(stats.averages[1]),
                display(stats.averages[2])
            )
        } else if n == 1 {
            "1 voto".to_owned()
        } else {
            format!("{n} voti")
        };
        let mean = stats.averages[period];
        let color = mean.map(|n| grade_color(k.p, n)).unwrap_or(k.p.muted);
        if k.row(ui, name, &caption, &display(mean), color).clicked() {
            self.register.subject = name.to_owned();
            self.register.subject_chart = usize::MAX;
            self.push(Panel::Details);
        }
    }

    pub(super) fn subjects(&mut self, ui: &mut Ui, k: &mut Kit, m: &Model) {
        if m.book.subjects.is_empty() {
            k.body(
                ui,
                "Aggiungi una materia dalle impostazioni o inserisci un voto.",
            );
        }
        for name in &m.book.subjects {
            self.subject_row(ui, k, name, m);
        }
    }

    pub(super) fn details(&mut self, ui: &mut Ui, k: &mut Kit) {
        let Some(m) = self.register.model.clone() else {
            return;
        };
        let Some(stats) = m.report.subjects.get(&self.register.subject) else {
            k.sub(ui, "Materia non disponibile.");
            return;
        };
        k.title(ui, &self.register.subject);
        if stats.indices.is_empty() {
            k.sub(ui, "Nessun voto nel periodo");
            return;
        }
        k.p.card().show(ui, |ui| {
            k.heading(
                ui,
                format!("Media  {}", display(stats.averages[self.register.period])),
            );
            k.sub(
                ui,
                format!(
                    "Migliore / peggiore   {} / {}",
                    display(stats.best),
                    display(stats.worst)
                ),
            );
            if stats.indices.len() > 1 {
                k.sub(
                    ui,
                    format!(
                        "Media ultimi {} voti   {}",
                        stats.indices.len().min(3),
                        display(stats.recent)
                    ),
                );
            }
            let scores: Vec<_> = stats
                .indices
                .iter()
                .map(|&i| m.book.grades[i].value)
                .collect();
            k.chart(ui, &stats.means, &scores, &mut self.register.subject_chart);
            let ix = self.register.subject_chart;
            let g = &m.book.grades[stats.indices[ix]];
            k.body(
                ui,
                format!(
                    "{} · Voto {} · Media {}",
                    short(&g.date),
                    grade_label(g),
                    number(stats.means[ix])
                ),
            );
            for (name, count, mean) in &stats.types {
                k.sub(ui, format!("{name} ({count})   {}", number(*mean)));
            }
        });
        for &i in stats.indices.iter().rev() {
            self.grade_row(ui, k, &m.book.grades[i], true);
        }
    }

    pub(super) fn report_card(&self, ui: &mut Ui, k: &mut Kit, m: &Model) {
        let summary =
            |ui: &mut Ui, k: &mut Kit, name: &str, averages: &[Option<f64>; 3], estimates: bool| {
                k.p.card().show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    k.heading(ui, name);
                    let columns = ui.available_width() >= 264. * k.scale;
                    let mut period = |ui: &mut Ui, i: usize| {
                        let n = averages[i];
                        k.sub(ui, PERIODS[i]);
                        k.text(
                            ui,
                            display(n),
                            21.,
                            n.map(|v| grade_color(k.p, v)).unwrap_or(k.p.muted),
                        );
                        if estimates {
                            if let Some(value) = n {
                                k.sub(ui, format!("Stima  {}", value.round()));
                            }
                        }
                    };
                    if columns {
                        ui.columns(3, |columns| {
                            for (column, index) in columns.iter_mut().zip([1, 2, 0]) {
                                period(column, index);
                            }
                        });
                    } else {
                        for i in [1, 2, 0] {
                            period(ui, i);
                        }
                    }
                });
            };
        summary(ui, k, "Riepilogo generale", &m.report.averages, false);
        k.heading(ui, "Pagella per materia");
        for name in &m.book.subjects {
            summary(ui, k, name, &m.report.subjects[name].averages, true);
        }
    }

    pub(super) fn simulator(&mut self, ui: &mut Ui, k: &mut Kit, m: &Model) {
        let subject = self.register.target_subject.clone();
        if subject.is_empty() {
            k.body(ui, "Prima aggiungi una materia.");
            return;
        }
        if k.button(ui, &format!("Materia · {subject}")) {
            self.push(Panel::Pick(Pick::Simulation));
        }
        let r = &mut self.register;
        k.p.card().show(ui, |ui| {
            k.heading(ui, "Che voto mi serve?");
            if let Some(i) = k.segments(ui, &["Materia", "Media generale"], usize::from(r.general))
            {
                r.general = i == 1;
            }
            k.field(
                ui,
                "target",
                "Media da raggiungere",
                &mut r.target,
                "decimal",
            );
            if let Some(values) = m.report.totals.needed(&subject, &r.target, r.general) {
                for (i, n) in values.iter().enumerate() {
                    let text = if *n <= 2. {
                        "Basta il voto minimo".into()
                    } else if *n > 10. {
                        "Obiettivo irraggiungibile".into()
                    } else {
                        number(*n)
                    };
                    k.body(
                        ui,
                        format!(
                            "Con {} {}    {text}",
                            i + 1,
                            if i == 0 { "voto" } else { "voti uguali" }
                        ),
                    );
                }
            } else {
                k.sub(ui, "Inserisci una media da 2 a 10");
            }
        });
        k.p.card().show(ui, |ui| {
            k.heading(ui, "E se prendo…");
            k.field(
                ui,
                "hypothetical",
                "Voto ipotetico",
                &mut r.hypothetical,
                "grade",
            );
            if let Some((next, future)) = m.report.totals.predict(&subject, &r.hypothetical) {
                let before = m.report.subjects[&subject].averages[r.period];
                for (name, old, new) in [
                    (&subject[..], before, next),
                    ("Media generale", m.report.averages[r.period], future),
                ] {
                    k.sub(ui, name);
                    k.heading(ui, format!("{}  →  {}", display(old), number(new)));
                    if let Some(n) = old {
                        k.sub(ui, format!("Differenza   {}", number(new - n)));
                    }
                }
            } else if !r.hypothetical.is_empty() {
                k.sub(ui, "Inserisci un voto da 2 a 10.");
            }
        });
    }
}
