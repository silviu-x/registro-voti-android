use crate::{scan, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::sync::LazyLock;
use time::{macros::format_description, Date, Month};

const LIMIT: &str = "Limite di materie o voti raggiunto";
const CONFLICT: &str = "Il voto è cambiato. Riaprilo.";
const INVALID: &str = "Registro non valido. Controlla il backup.";
pub const TYPES: [&str; 4] = ["Scritto", "Orale", "Pratico", "Laboratorio"];

pub fn date(s: &str) -> Option<Date> {
    Date::parse(s, format_description!("[year]-[month]-[day]")).ok()
}

pub fn parse_grade(raw: &str) -> Option<(f64, String)> {
    static SCORE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^([0-9]{1,2})(?:\.([0-9]{1,2})|/([0-9]{1,2})|([+½-]))?$").unwrap()
    });
    let text = raw
        .split_whitespace()
        .collect::<String>()
        .replace(',', ".")
        .replace(['−', '–'], "-");
    let m = SCORE.captures(&text)?;
    let base: u8 = m[1].parse().ok()?;
    let (value, label) = if let Some(pair) = m.get(3) {
        let other: u8 = pair.as_str().parse().ok()?;
        if base.abs_diff(other) != 1 {
            return None;
        }
        (
            f64::from(base + other) / 2.0,
            format!("{}/{}", base.min(other), base.max(other)),
        )
    } else if m.get(2).is_some() {
        let number: f64 = text.parse().ok()?;
        let label = if number.fract() == 0.5 {
            format!("{base}½")
        } else {
            text.replace('.', ",")
        };
        (number, label)
    } else {
        let suffix = match m.get(4).map(|p| p.as_str()) {
            Some("+") => 0.25,
            Some("-") => -0.25,
            Some("½") => 0.5,
            _ => 0.0,
        };
        (f64::from(base) + suffix, text)
    };
    (2.0..=10.0).contains(&value).then_some((value, label))
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Grade {
    pub id: String,
    pub subject: String,
    pub value: f64,
    pub date: String,
    // Preserve optional and legacy fields, including the distinction between absent and empty.
    #[serde(flatten)]
    pub fields: Map<String, Value>,
}

impl Grade {
    pub fn ts(&self) -> i64 {
        self.fields
            .get("ts")
            .and_then(Value::as_i64)
            .unwrap_or_default()
    }

    pub fn kind(&self) -> &str {
        self.fields
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or(TYPES[0])
    }

    pub fn demo(&self) -> bool {
        self.fields.get("demo") == Some(&Value::Bool(true))
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Subjects,
    All,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Settings {
    pub cutoff: String,
    pub mode: Mode,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Book {
    v: u8,
    #[serde(rename = "savedAt", default)]
    saved_at: i64,
    pub demo: bool,
    pub subjects: Vec<String>,
    pub grades: Vec<Grade>,
    pub settings: Settings,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Change {
    Save {
        old: Option<Grade>,
        draft: scan::Row,
        note: String,
        id: String,
        ts: i64,
    },
    Delete {
        row: Grade,
    },
    Import {
        rows: Vec<scan::Row>,
        ids: Vec<String>,
        ts: i64,
    },
    AddSubject {
        name: String,
    },
    RemoveSubject {
        name: String,
    },
    Cutoff {
        cutoff: String,
    },
    Mode {
        mode: Mode,
    },
    Clear,
    Start,
}

impl Book {
    pub fn empty(today: &str) -> Result<Self> {
        let day = date(today).ok_or("Data non valida")?;
        let end = day.year() + i32::from(day.month() >= Month::September);
        Ok(Self {
            v: 1,
            saved_at: 0,
            demo: false,
            subjects: [
                "Italiano",
                "Storia",
                "Inglese",
                "Matematica",
                "Informatica",
                "Sistemi e reti",
                "TPSIT",
                "Telecomunicazioni",
                "Scienze motorie",
            ]
            .map(String::from)
            .into(),
            grades: Vec::new(),
            settings: Settings {
                cutoff: format!("{end:04}-01-31"),
                mode: Mode::Subjects,
            },
        })
    }

    pub fn read(text: &str, strict: bool) -> Result<Self> {
        if strict && text.len() > 2 * 1024 * 1024 {
            return Err("Il backup supera 2 MiB.".into());
        }
        let book: Book =
            serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| INVALID)?;
        book.validate(strict)?;
        Ok(book)
    }

    pub fn validate(&self, strict: bool) -> Result<()> {
        if self.v != 1
            || self.subjects.len() > 60
            || self.grades.len() > 500
            || date(&self.settings.cutoff).is_none()
            || self.subjects.iter().any(|s| s.trim().is_empty())
        {
            return Err(INVALID.into());
        }
        let mut ids = HashSet::new();
        for row in &self.grades {
            if !ids.insert(&row.id)
                || !self.subjects.contains(&row.subject)
                || !(2.0..=10.0).contains(&row.value)
                || date(&row.date).is_none()
            {
                return Err(INVALID.into());
            }
            if strict
                && (row.id.trim().is_empty()
                    || ["note", "label", "type"]
                        .iter()
                        .any(|k| row.fields.get(*k).is_some_and(|v| !v.is_string())))
            {
                return Err(INVALID.into());
            }
        }
        Ok(())
    }

    fn start(&mut self) {
        if self.demo {
            self.grades.retain(|g| !g.demo());
            self.demo = false;
        }
    }

    fn save(
        &mut self,
        old: Option<Grade>,
        draft: scan::Row,
        note: String,
        id: String,
        ts: i64,
    ) -> Result<bool> {
        let name = draft.subject.trim();
        let problem = "Controlla materia, voto (2–10) e data.";
        let (value, label) = parse_grade(&draft.raw).ok_or(problem)?;
        if name.is_empty() || date(&draft.day).is_none() {
            return Err(problem.into());
        }
        let subject = self
            .subjects
            .iter()
            .find(|s| s.to_lowercase() == name.to_lowercase())
            .cloned()
            .unwrap_or_else(|| name.into());
        let id = old.as_ref().map(|g| g.id.clone()).unwrap_or(id);
        if id.trim().is_empty() {
            return Err("Il voto non ha un identificativo valido.".into());
        }
        let mut fields = old.as_ref().map(|g| g.fields.clone()).unwrap_or_default();
        fields.remove("demo");
        fields.insert("label".into(), label.into());
        fields.insert("type".into(), draft.kind.into());
        fields.insert("note".into(), note.into());
        fields.entry("ts").or_insert(ts.into());
        let entry = Grade {
            id,
            subject,
            value,
            date: draft.day,
            fields,
        };
        let current = self.grades.iter().find(|g| g.id == entry.id);
        if current == Some(&entry) {
            return Ok(false);
        }
        if current != old.as_ref() {
            return Err(CONFLICT.into());
        }
        if old.is_some() {
            self.grades.retain(|g| g.id != entry.id);
        }
        self.start();
        if !self.subjects.contains(&entry.subject) {
            self.subjects.push(entry.subject.clone());
        }
        if self.subjects.len() > 60 || self.grades.len() >= 500 {
            return Err(LIMIT.into());
        }
        self.grades.push(entry);
        Ok(true)
    }

    pub fn apply(&mut self, change: Change) -> Result<Value> {
        self.validate(false)?;
        let mut added = 0;
        match change {
            Change::Save {
                old,
                draft,
                note,
                id,
                ts,
            } => {
                if !self.save(old, draft, note, id, ts)? {
                    return Ok(json!({}));
                }
            }
            Change::Delete { row } => {
                if row.id.trim().is_empty() {
                    return Err("Il voto non ha un identificativo valido.".into());
                }
                let Some(i) = self.grades.iter().position(|g| g.id == row.id) else {
                    return Ok(json!({}));
                };
                if self.grades[i] != row {
                    return Err(CONFLICT.into());
                }
                self.grades.remove(i);
            }
            Change::Import { rows, ids, ts } => {
                if ids.len() != rows.len() || rows.len() > 500 {
                    return Err(LIMIT.into());
                }
                let duplicates = scan::duplicates(self, &rows);
                for (i, (mut row, id)) in rows.into_iter().zip(ids).enumerate() {
                    if duplicates[i] {
                        continue;
                    }
                    if row.subject.trim().is_empty()
                        || parse_grade(&row.raw).is_none()
                        || date(&row.day).is_none()
                    {
                        return Err(format!(
                            "Controlla materia, voto e data nella riga {}.",
                            i + 1
                        ));
                    }
                    row.subject = scan::resolve(&row.subject, &self.subjects);
                    if self.save(None, row, String::new(), id, ts)? {
                        added += 1;
                    }
                }
                if added == 0 {
                    return Err("Tutti i voti sono già presenti.".into());
                }
            }
            Change::AddSubject { name } => {
                let name = name.trim();
                if name.is_empty()
                    || self.subjects.len() >= 60
                    || self
                        .subjects
                        .iter()
                        .any(|s| s.to_lowercase() == name.to_lowercase())
                {
                    return Err("Materia già presente o limite raggiunto".into());
                }
                self.subjects.push(name.into());
            }
            Change::RemoveSubject { name } => {
                if self.grades.iter().any(|g| g.subject == name) {
                    return Err("La materia contiene voti.".into());
                }
                self.subjects.retain(|s| s != &name);
            }
            Change::Cutoff { cutoff } => {
                if date(&cutoff).is_none() {
                    return Err("Data non valida".into());
                }
                self.settings.cutoff = cutoff;
            }
            Change::Mode { mode } => self.settings.mode = mode,
            Change::Clear => {
                self.grades.clear();
                self.demo = false;
            }
            Change::Start => self.start(),
        }
        Ok(json!({"book": self, "added": added}))
    }
}
