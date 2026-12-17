mod calendar;
mod fonts;
mod forms;
mod kit;
mod popup;
mod register;
mod settings;
mod shell;
#[cfg(test)]
mod tests;

use crate::book::{Book, Change, Grade, TYPES};
use crate::report::{report, Report};
use crate::scan::{self, Row};
use egui::{
    pos2, vec2, Align2, CentralPanel, Context, FontId, Frame, Layout, Rect, ScrollArea, Sense, Ui,
    UiBuilder, Visuals,
};
pub use fonts::set_system_font;
pub use kit::{FrameOutput, Node};
use kit::{Kit, Palette, DESIGN_IDS, DESIGN_INFO};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const TABS: [&str; 6] = [
    "Panoramica",
    "Materie",
    "Voti",
    "Pagella",
    "Simulatore",
    "Impostazioni",
];
const PERIODS: [&str; 3] = ["Anno", "1° quadr.", "2° quadr."];
const GRADIENTS: [&str; 4] = ["Oceano", "Bosco", "Prugna", "Tramonto"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Pick {
    Subject,
    Filter,
    Type,
    Simulation,
    Unused,
    Ocr(usize),
    Gradient,
    Size,
    Design,
    Volume,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Panel {
    Privacy,
    Details,
    Actions,
    Edit,
    Screenshot,
    ScanEmpty(bool),
    Calendar,
    Pick(Pick),
    Discard,
    Remove,
    Clear,
    Restore,
    EraseAccount,
    Update,
    News,
    Message,
}

impl Panel {
    fn is_popup(self) -> bool {
        !matches!(self, Self::Privacy | Self::Details)
    }
}

struct Model {
    book: Book,
    report: Report,
}

struct Editor {
    old: Option<Grade>,
    original: Row,
    row: Row,
    note: String,
    id: String,
    ts: i64,
    another: bool,
}

fn millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

fn grade_label(g: &Grade) -> String {
    g.fields
        .get("label")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| g.value.to_string().replace('.', ","))
}

fn note(g: &Grade) -> &str {
    g.fields
        .get("note")
        .and_then(Value::as_str)
        .unwrap_or_default()
}

fn number(n: f64) -> String {
    format!("{n:.2}").replace('.', ",")
}
fn display(n: Option<f64>) -> String {
    n.map(number).unwrap_or_else(|| "—".into())
}
fn short(day: &str) -> String {
    if crate::book::date(day).is_some() {
        format!("{}/{}/{}", &day[8..], &day[5..7], &day[2..4])
    } else {
        day.into()
    }
}

impl Editor {
    fn new(old: Option<Grade>, subject: &str, today: &str) -> Self {
        let row = if let Some(g) = &old {
            Row {
                subject: g.subject.clone(),
                raw: grade_label(g),
                day: g.date.clone(),
                kind: g.kind().into(),
            }
        } else {
            Row {
                subject: subject.into(),
                raw: String::new(),
                day: today.into(),
                kind: TYPES[0].into(),
            }
        };
        let note = old.as_ref().map(note).unwrap_or_default().to_owned();
        Self {
            old,
            original: row.clone(),
            row,
            note,
            id: uuid::Uuid::new_v4().to_string(),
            ts: millis(),
            another: false,
        }
    }

    fn dirty(&self) -> bool {
        self.original != self.row || self.note != self.old.as_ref().map(note).unwrap_or_default()
    }
}

#[derive(Default)]
struct Register {
    owner: String,
    account: String,
    password_account: bool,
    model: Option<Arc<Model>>,
    cached: bool,
    pending: bool,
    tab: usize,
    period: usize,
    filter: String,
    filter_type: String,
    selected: Option<Grade>,
    subject: String,
    chart: usize,
    subject_chart: usize,
    target_subject: String,
    target: String,
    general: bool,
    hypothetical: String,
    new_subject: String,
    editor: Option<Editor>,
    rows: Vec<Row>,
    backup: Option<Book>,
    error: String,
}

#[derive(Default)]
pub struct App {
    accepted: bool,
    privacy_details: bool,
    controller: String,
    version: String,
    today: String,
    gradient: String,
    design: String,
    design_news: bool,
    sound: bool,
    volume: String,
    light: bool,
    size: String,
    register: Register,
    drafts: HashMap<String, Editor>,
    email: String,
    password: String,
    signing_up: bool,
    update: String,
    stack: Vec<Panel>,
    message: String,
    toast: String,
    toast_until: f64,
    screen: Option<(usize, Option<Panel>, bool, bool)>,
    screen_since: f64,
    tab_exit: Option<(usize, f64, f32)>,
    popup_panel: Option<Panel>,
    popup_depth: usize,
    popup_anchor: Option<Rect>,
    popup_since: f64,
    calendar: Option<(time::Date, time::Date)>,
    fling: f32,
    scroll_y: f32,
    release_speed: f32,
    busy: bool,
    pub commands: Vec<Value>,
}

impl App {
    #[cfg(target_os = "android")]
    pub fn popup_visible(&self) -> bool {
        self.stack.last().is_some_and(|p| p.is_popup())
    }

    #[cfg(target_os = "android")]
    pub fn cancel_fling(&mut self) {
        self.fling = 0.;
        self.release_speed = 0.;
    }

    #[cfg(target_os = "android")]
    pub fn release_velocity(&mut self, speed: f32) {
        self.release_speed = speed.clamp(-4500., 4500.);
    }

    fn push(&mut self, panel: Panel) {
        if panel.is_popup() && self.sound {
            self.send(json!({"op":"sound","kind":"open"}));
        }
        self.stack.push(panel);
    }
    fn close(&mut self) {
        if self.stack.pop() == Some(Panel::Calendar) {
            self.calendar = None;
        }
    }

    fn message(&mut self, text: impl Into<String>) {
        self.message = text.into();
        if self.stack.last() != Some(&Panel::Message) {
            self.push(Panel::Message);
        }
    }

    fn notify(&mut self, text: impl Into<String>) {
        self.toast = text.into();
        self.toast_until = 0.;
    }

    fn send(&mut self, mut command: Value) {
        command["owner"] = json!(self.register.owner);
        self.commands.push(command);
    }

    fn back(&mut self) {
        if self.busy || !self.accepted {
            return;
        }
        self.tab_exit = None;
        match self.stack.last().copied() {
            Some(Panel::Edit) if self.register.editor.as_ref().is_some_and(Editor::dirty) => {
                self.push(Panel::Discard)
            }
            Some(panel) => {
                match panel {
                    Panel::Edit => self.register.editor = None,
                    Panel::Screenshot => self.register.rows.clear(),
                    Panel::Restore => self.register.backup = None,
                    Panel::Update => self.update.clear(),
                    Panel::EraseAccount => self.password.clear(),
                    _ => {}
                }
                self.close();
            }
            None if self.register.tab != 0 => self.register.tab = 0,
            None if self.signing_up => self.signing_up = false,
            None => self.send(json!({"op":"exit"})),
        }
    }

    fn receive_book(&mut self, event: &Value) {
        let r = &mut self.register;
        r.cached = event["cached"] == true;
        r.pending = event["pending"] == true;
        let parsed = serde_json::from_value::<Book>(event["book"].clone())
            .map_err(|_| {
                "Registro non leggibile. Salva una copia prima di ripristinare un backup."
                    .to_owned()
            })
            .and_then(|book| {
                Ok(Model {
                    report: report(&book, r.period)?,
                    book,
                })
            });
        match parsed {
            Ok(data) => {
                if !data.book.subjects.contains(&r.target_subject) {
                    r.target_subject = data.book.subjects.first().cloned().unwrap_or_default();
                }
                if !data.book.subjects.contains(&r.filter) {
                    r.filter.clear();
                }
                if !data.book.subjects.contains(&r.subject)
                    && self.stack.last() == Some(&Panel::Details)
                {
                    self.stack.pop();
                }
                r.error.clear();
                r.chart = usize::MAX;
                r.model = Some(Arc::new(data));
                if let Some(editor) = self.drafts.remove(&r.owner) {
                    r.editor = Some(editor);
                    self.push(Panel::Edit);
                }
            }
            Err(reason) => {
                r.model = None;
                r.error = reason;
            }
        }
    }

    fn save(&mut self, change: Change) {
        if self.busy {
            return;
        }
        let Some(model) = &self.register.model else {
            return;
        };
        let mut book = model.book.clone();
        if let Err(error) = book.apply(change.clone()) {
            self.message(error);
            return;
        }
        self.busy = true;
        self.send(json!({"op":"commit","change":change}));
    }

    fn finish(&mut self, event: &Value) {
        self.busy = false;
        if let Some(error) = event["error"].as_str() {
            if error == "Tutti i voti sono già presenti." {
                self.register.rows.clear();
            }
            self.message(error);
            return;
        }
        match event["kind"].as_str().unwrap_or_default() {
            "save" => {
                let Some(editor) = self.register.editor.take() else {
                    return;
                };
                if editor.another {
                    self.register.editor =
                        Some(Editor::new(None, &editor.row.subject, &self.today));
                } else {
                    self.close();
                }
                self.notify("Voto salvato");
            }
            "delete" => {
                self.close();
                self.close();
                self.register.selected = None;
            }
            "import" => {
                self.register.rows.clear();
                self.close();
                if self.register.editor.as_ref().is_some_and(|e| !e.dirty()) {
                    self.register.editor = None;
                    self.close();
                }
                self.notify(if event["added"] == 1 {
                    "1 voto importato".into()
                } else {
                    format!("{} voti importati", event["added"])
                });
            }
            "restore" | "clear" => {
                self.stack.clear();
                self.register.backup = None;
                self.notify(if event["kind"] == "restore" {
                    "Backup importato"
                } else {
                    "Voti eliminati"
                });
            }
            "addSubject" => {
                self.register.new_subject.clear();
                self.notify("Materia aggiunta");
            }
            "setting" => self.notify("Impostazioni salvate"),
            _ => {}
        }
        if let Some(text) = event["message"].as_str() {
            self.notify(text);
        }
    }

    pub fn edit_note(&mut self, ctx: &Context, event: &Value) {
        use egui::{text::CCursor, text::CCursorRange, TextEdit};
        if self.busy
            || self.stack.last() != Some(&Panel::Edit)
            || event["owner"] != self.register.owner
        {
            return;
        }
        let Some(id) = ctx.memory(|m| m.focused()) else {
            return;
        };
        if event["field"] != format!("note:{}", id.value()) {
            return;
        }
        let Some(editor) = self.register.editor.as_mut() else {
            return;
        };
        let Some(text) = event["note"][0].as_str() else {
            return;
        };
        let mut state = TextEdit::load_state(ctx, id).unwrap_or_default();
        let end = text.chars().count();
        let cursor = |i: usize| {
            CCursor::new(
                event["note"][i]
                    .as_u64()
                    .unwrap_or(end as u64)
                    .min(end as u64) as usize,
            )
        };
        state
            .cursor
            .set_char_range(Some(CCursorRange::two(cursor(1), cursor(2))));
        TextEdit::store_state(ctx, id, state);
        editor.note = text.to_owned();
    }

    pub fn event(&mut self, event: Value) {
        let action = event["event"].as_str().unwrap_or_default();
        let string = |key: &str| event[key].as_str().unwrap_or_default().to_owned();
        if action != "session"
            && event.get("owner").is_some()
            && string("owner") != self.register.owner
        {
            return;
        }
        match action {
            "accepted" => {
                self.busy = false;
                self.accepted = true;
            }
            "reading" => self.busy = true,
            "boot" => {
                self.accepted = event["accepted"] == true;
                self.controller = string("controller");
                self.version = string("version");
                self.light = event["theme"] == "Chiaro";
                self.gradient = string("gradient");
                self.design = string("design");
                self.design_news = event["designnews"] == "new";
                self.sound = event["sound"] == "on";
                self.volume = string("volume");
                self.size = string("size");
                self.today = string("today");
            }
            "date" => self.today = string("today"),
            "session" => {
                let owner = string("owner");
                if owner != self.register.owner {
                    if let Some(draft) = self.register.editor.take().filter(Editor::dirty) {
                        self.drafts.insert(self.register.owner.clone(), draft);
                    }
                    self.register = Register {
                        owner,
                        account: string("account"),
                        password_account: event["password"] == true,
                        target: "7".into(),
                        ..Default::default()
                    };
                    self.busy = false;
                    self.signing_up = false;
                    self.email.clear();
                    self.password.clear();
                    self.message.clear();
                    self.toast.clear();
                    self.stack.clear();
                }
            }
            "book" => self.receive_book(&event),
            "sync" => {
                self.register.cached = event["cached"] == true;
                self.register.pending = event["pending"] == true;
            }
            "loadError" => {
                self.register.error = string("error");
                self.register.cached = true;
            }
            "result" => self.finish(&event),
            "notice" => self.notify(string("message")),
            "back" => self.back(),
            "update" => self.update = string("version"),
            "backup" => {
                self.busy = false;
                match Book::read(&string("text"), true) {
                    Ok(book) => {
                        self.register.backup = Some(book);
                        self.push(Panel::Restore);
                    }
                    Err(_) => self.message("Backup non valido. Il registro è rimasto invariato."),
                }
            }
            "scan" => {
                self.busy = false;
                let Some(model) = &self.register.model else {
                    return;
                };
                if self.stack.last() != Some(&Panel::Screenshot) {
                    return;
                }
                let rows: Vec<Row> =
                    serde_json::from_value(event["rows"].clone()).unwrap_or_default();
                let duplicate = scan::duplicates(&model.book, &rows);
                let recognized = !rows.is_empty();
                self.register.rows = rows
                    .into_iter()
                    .zip(duplicate)
                    .filter_map(|(r, d)| (!d).then_some(r))
                    .collect();
                if self.register.rows.is_empty() {
                    self.push(Panel::ScanEmpty(recognized));
                }
            }
            _ => {}
        }
    }

    fn period(&mut self, period: usize) {
        let r = &mut self.register;
        if let Some(model) = &r.model {
            if let Ok(report) = report(&model.book, period) {
                r.model = Some(Arc::new(Model {
                    book: model.book.clone(),
                    report,
                }));
                r.period = period;
                r.chart = usize::MAX;
            }
        }
    }

    fn edit(&mut self, grade: Option<Grade>) {
        let name = self
            .register
            .model
            .as_ref()
            .and_then(|m| m.book.subjects.first())
            .cloned()
            .unwrap_or_default();
        self.register.editor = Some(Editor::new(grade, &name, &self.today));
        self.push(Panel::Edit);
    }
}
