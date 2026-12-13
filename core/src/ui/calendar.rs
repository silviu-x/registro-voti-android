use super::*;
use crate::book::date;
use egui::{Color32, Stroke};
use time::{Date, Month};

const MONTHS: [&str; 12] = [
    "Gennaio",
    "Febbraio",
    "Marzo",
    "Aprile",
    "Maggio",
    "Giugno",
    "Luglio",
    "Agosto",
    "Settembre",
    "Ottobre",
    "Novembre",
    "Dicembre",
];
const WEEK: [&str; 7] = ["L", "M", "M", "G", "V", "S", "D"];

fn adjacent_month(month: Date, forward: bool) -> Date {
    let m = month.month();
    let year = month.year()
        + if forward && m == Month::December {
            1
        } else if !forward && m == Month::January {
            -1
        } else {
            0
        };
    Date::from_calendar_date(year, if forward { m.next() } else { m.previous() }, 1)
        .unwrap_or(month)
}

fn days(month: Date) -> impl Iterator<Item = (usize, Date)> {
    let offset = usize::from(month.weekday().number_days_from_monday());
    (1..=31).map_while(move |day| {
        Date::from_calendar_date(month.year(), month.month(), day)
            .ok()
            .map(|date| (offset + usize::from(day) - 1, date))
    })
}

impl App {
    pub(super) fn open_cutoff_calendar(&mut self, cutoff: &str) {
        if let Some(selected) = date(cutoff).or_else(|| date(&self.today)) {
            self.calendar = Some((selected.replace_day(1).expect("first day exists"), selected));
            self.push(Panel::Calendar);
        }
    }

    pub(super) fn cutoff_calendar(&mut self, ui: &mut Ui, k: &mut Kit) {
        let Some((month, mut selected)) = self.calendar else {
            return;
        };
        let p = k.p;
        let name = MONTHS[month.month() as usize - 1];
        let today = date(&self.today);
        p.card().inner_margin(12).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical_centered(|ui| {
                k.title(ui, "Fine primo quadrimestre");
                k.body(ui, format!("{name} {}", month.year()));
            });
            if let Some(index) =
                k.segments(ui, &["‹ Mese precedente", "Mese successivo ›"], usize::MAX)
            {
                self.calendar = Some((adjacent_month(month, index == 1), selected));
            }

            let width = ui.available_width();
            let cell = width / 7.;
            let height = (38. * k.scale).clamp(43., 64.);
            let last = days(month).last().map_or(0, |(slot, _)| slot);
            let (grid, _) = ui.allocate_exact_size(
                vec2(width, 24. + (last / 7 + 1) as f32 * height),
                Sense::hover(),
            );
            let painter = ui.painter().clone();
            for (index, label) in WEEK.into_iter().enumerate() {
                painter.text(
                    grid.min + vec2((index as f32 + 0.5) * cell, 12.),
                    Align2::CENTER_CENTER,
                    label,
                    FontId::proportional((11. * k.scale).min(20.)),
                    p.muted,
                );
            }
            for (slot, day) in days(month) {
                let area = Rect::from_min_size(
                    grid.min + vec2((slot % 7) as f32 * cell, 24. + (slot / 7) as f32 * height),
                    vec2(cell, height),
                );
                let hit = ui.interact(area, ui.make_persistent_id(day), Sense::click());
                if hit.clicked() {
                    selected = day;
                    self.calendar = Some((month, day));
                }
                let ink = if day == selected { p.on_accent } else { p.ink };
                let fill = if day == selected {
                    p.accent
                } else {
                    Color32::TRANSPARENT
                };
                k.press_fill(ui, area.shrink(2.), 12, &hit, fill, ink);
                if Some(day) == today && day != selected {
                    painter.rect_stroke(
                        area.shrink(3.),
                        11,
                        Stroke::new(1.0_f32, p.accent),
                        egui::StrokeKind::Inside,
                    );
                }
                painter.text(
                    area.center(),
                    Align2::CENTER_CENTER,
                    day.day(),
                    FontId::proportional((14. * k.scale).min(cell * 0.57)),
                    ink,
                );
                k.node(
                    ui,
                    area,
                    if day == selected {
                        "selected"
                    } else {
                        "button"
                    },
                    &format!("{} {} {}", day.day(), name.to_lowercase(), day.year()),
                );
            }
            let selected_month = MONTHS[selected.month() as usize - 1].to_lowercase();
            k.sub(
                ui,
                format!(
                    "Data selezionata · {} {selected_month} {}",
                    selected.day(),
                    selected.year()
                ),
            );
            if k.primary(ui, "Salva data") {
                self.close();
                self.save(Change::Cutoff {
                    cutoff: selected.to_string(),
                });
            } else if k.button(ui, "Annulla") {
                self.close();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_handles_italian_week_order_and_month_boundaries() {
        let feb = date("2028-02-01").unwrap();
        assert_eq!(days(feb).next().unwrap().0, 1);
        assert_eq!(days(feb).last().unwrap().1.day(), 29);
        assert_eq!(days(date("2027-02-01").unwrap()).count(), 28);
        let dec = date("2026-12-01").unwrap();
        let jan = date("2027-01-01").unwrap();
        assert_eq!(adjacent_month(dec, true), jan);
        assert_eq!(adjacent_month(jan, false), dec);
    }
}
