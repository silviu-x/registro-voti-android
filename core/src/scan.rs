use crate::badges::Strip;
use crate::book::{date, parse_grade, Book, TYPES};
use crate::Result;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::LazyLock;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
pub struct Row {
    pub subject: String,
    pub raw: String,
    pub day: String,
    #[serde(rename = "type")]
    pub kind: String,
}

fn fold(name: &str) -> String {
    name.nfd()
        .filter(|c| !is_combining_mark(*c))
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn preferred(name: &str) -> &str {
    match fold(name).replace(' ', "").as_str() {
        "italiano" | "linguaeletteraturaitaliana" | "letteraturaitaliana" | "linguaitaliana" => {
            "Italiano"
        }
        "scienzemotorie" | "scienzemotorieesportive" | "educazionefisica" | "motoria" => {
            "Scienze motorie"
        }
        "inglese" | "linguainglese" | "linguastranierainglese" | "linguaeculturainglese" => {
            "Inglese"
        }
        "tpsit"
        | "tecnologieeprogettazionedisistemiinformaticieditelecomunicazioni"
        | "tecnologieeprogettazionedisistemiinformaticietelecomunicazioni" => "TPSIT",
        "educazionecivica" | "edcivica" => "Educazione civica",
        _ => name.trim(),
    }
}

pub fn key(name: &str) -> String {
    let folded = fold(preferred(name));
    if folded.is_empty() {
        name.trim().to_lowercase()
    } else {
        folded
    }
}

pub fn resolve(name: &str, names: &[String]) -> String {
    let preferred = preferred(name);
    let canonical = key(preferred);
    names
        .iter()
        .find(|s| fold(s) == canonical)
        .or_else(|| names.iter().find(|s| key(s) == canonical))
        .cloned()
        .unwrap_or_else(|| preferred.to_owned())
}

pub fn duplicates(book: &Book, rows: &[Row]) -> Vec<bool> {
    let mut keys = HashSet::new();
    for g in &book.grades {
        if book.demo && g.demo() {
            continue;
        }
        keys.insert((
            key(&g.subject),
            g.value.to_bits(),
            g.date.as_str(),
            g.kind(),
        ));
    }
    rows.iter()
        .map(|r| {
            let Some((score, _)) = parse_grade(&r.raw) else {
                return false;
            };
            !r.subject.trim().is_empty()
                && date(&r.day).is_some()
                && !keys.insert((
                    key(&r.subject),
                    score.to_bits(),
                    r.day.as_str(),
                    r.kind.as_str(),
                ))
        })
        .collect()
}

static DATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b([0-9]{1,2})\s*[/.-]\s*([0-9]{1,2})\s*[/.-]\s*([0-9]{4}|[0-9]{2})\b").unwrap()
});

fn day(line: &str) -> String {
    let Some(m) = DATE.captures(line) else {
        return String::new();
    };
    let year = if m[3].len() == 2 {
        format!("20{}", &m[3])
    } else {
        m[3].into()
    };
    let iso = format!("{year}-{:0>2}-{:0>2}", &m[2], &m[1]);
    if date(&iso).is_some() {
        iso
    } else {
        String::new()
    }
}

fn kind(line: &str) -> String {
    let lower = line.to_lowercase();
    TYPES
        .iter()
        .find(|k| lower.contains(&k.to_lowercase()))
        .unwrap_or(&TYPES[0])
        .to_string()
}

// ML Kit supplies text and the four edges of its bounding box.
#[derive(Deserialize)]
struct Word(String, i32, i32, i32, i32);

impl Word {
    fn x(&self) -> i32 {
        self.1.midpoint(self.3)
    }
    fn y(&self) -> i32 {
        self.2.midpoint(self.4)
    }
    fn height(&self) -> i32 {
        self.4.saturating_sub(self.2)
    }
}

#[derive(Deserialize)]
pub struct Image {
    width: usize,
    height: usize,
    names: Vec<String>,
    lines: Vec<Word>,
    words: Vec<Word>,
}

fn visual_lines(mut words: Vec<&Word>) -> Vec<String> {
    words.sort_by_key(|w| w.y());
    let mut lines: Vec<Vec<&Word>> = Vec::new();
    for word in words {
        if let Some(line) = lines.last_mut() {
            let first = line[0];
            if word.y().abs_diff(first.y()) <= (word.height().min(first.height()) / 2) as u32 {
                line.push(word);
                continue;
            }
        }
        lines.push(vec![word]);
    }
    lines
        .into_iter()
        .map(|mut line| {
            line.sort_by_key(|w| w.1);
            line.into_iter()
                .map(|w| w.0.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

impl Image {
    fn text_rows(&self) -> Vec<Row> {
        static TIME: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"\b[0-9]{1,2}:[0-9]{2}\b").unwrap());
        static NAME: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^\p{L}[\p{L} ’'-]{1,39}$").unwrap());
        let mut subject = String::new();
        let mut rows = Vec::new();
        for line in visual_lines(self.lines.iter().collect()) {
            let without_dates = DATE.replace_all(&line, " ");
            let text = TIME.replace_all(&without_dates, " ");
            let kind = kind(&line);
            let mut labels = Vec::new();
            let mut words = Vec::new();
            for word in text.split(|c: char| c.is_whitespace() || c == '|' || c == ';') {
                if parse_grade(word).is_some() {
                    labels.push(word);
                } else if !word.is_empty() && !word.eq_ignore_ascii_case(&kind) {
                    words.push(word);
                }
            }
            let guess = words.join(" ");
            let resolved = resolve(&guess, &self.names);
            let lower = line.to_lowercase();
            if resolved != guess || self.names.contains(&resolved) {
                subject = resolved;
            } else if let Some(known) = self
                .names
                .iter()
                .filter(|n| lower.contains(&n.to_lowercase()))
                .max_by_key(|n| n.len())
            {
                subject = known.clone();
            } else if NAME.is_match(&guess) {
                subject = guess;
            }
            for raw in labels {
                rows.push(Row {
                    subject: subject.clone(),
                    raw: raw.into(),
                    day: day(&line),
                    kind: kind.clone(),
                });
            }
        }
        rows
    }

    pub fn recognize(&self, pixels: &[i32]) -> Result<Vec<Row>> {
        if !(1..=4096).contains(&self.width) || !(1..=4096).contains(&self.height) {
            return Err("Dimensioni dello screenshot non valide.".into());
        }
        let stride = (self.width * 26 / 100).max(1);
        if pixels.len() != stride * self.height {
            return Err("Immagine non leggibile.".into());
        }
        let strip = Strip {
            pixels,
            stride,
            width: self.width,
            height: self.height,
        };
        let regions = strip.detect();
        let mut rows = Vec::new();
        for (i, badge) in regions.iter().enumerate() {
            let width = (badge.right - badge.left) as f64;
            let mobile = width > self.width as f64 * 0.09;
            let start = badge.right + (width * if mobile { 0.08 } else { 1.5 }).round() as usize;
            let end = (self.width as f64 * if mobile { 0.89 } else { 0.49 }) as i32;
            let (top, bottom) = strip.bounds(&regions, i);
            let mut details: Vec<_> = self
                .words
                .iter()
                .filter(|w| {
                    (start as i32..=end).contains(&w.x())
                        && (top as i32..=bottom as i32).contains(&w.y())
                })
                .collect();
            details.sort_by_key(|w| w.1);
            let boundary = details.iter().find(|w| DATE.is_match(&w.0)).copied();
            let line = details
                .iter()
                .map(|w| w.0.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            let day = day(boundary.map(|w| w.0.as_str()).unwrap_or(&line));
            let words = details
                .into_iter()
                .filter(|w| match boundary {
                    Some(b) if mobile => w.y() < b.2,
                    Some(b) => w.x() < b.1,
                    None if !mobile => w.x() < self.width as i32 / 4,
                    None => {
                        w.0.chars().any(char::is_alphabetic)
                            && !TYPES.iter().any(|k| k.eq_ignore_ascii_case(&w.0))
                    }
                })
                .collect();
            let name = visual_lines(words).join(" ");
            let raw = strip.glyph(badge).map(str::to_owned).unwrap_or_else(|| {
                let mut inside: Vec<_> = self
                    .words
                    .iter()
                    .filter(|w| {
                        (badge.left as i32..=badge.right as i32).contains(&w.x())
                            && (badge.top as i32..=badge.bottom as i32).contains(&w.y())
                    })
                    .collect();
                inside.sort_by_key(|w| w.1);
                inside.into_iter().map(|w| w.0.as_str()).collect()
            });
            if name.trim().is_empty() || parse_grade(&raw).is_none() {
                continue;
            }
            rows.push(Row {
                subject: resolve(&name, &self.names),
                raw,
                day,
                kind: kind(&line),
            });
        }
        if rows.is_empty() {
            rows = self.text_rows();
        }
        if rows.len() > 500 {
            return Err("Troppi voti. Ritaglia una porzione più piccola.".into());
        }
        Ok(rows)
    }
}
