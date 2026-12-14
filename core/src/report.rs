use crate::book::{date, parse_grade, Book, Mode};
use crate::Result;
use std::collections::BTreeMap;
use time::Duration;

#[derive(Default, Clone, Copy)]
struct Sum {
    total: f64,
    count: usize,
}

impl Sum {
    fn add(&mut self, value: f64) {
        self.total += value;
        self.count += 1;
    }

    fn mean(self) -> Option<f64> {
        (self.count != 0).then(|| self.total / self.count as f64)
    }
}

#[derive(Clone)]
pub struct Totals {
    mode: Mode,
    subjects: BTreeMap<String, Sum>,
    all: Sum,
}

impl Totals {
    pub fn new(mode: Mode) -> Self {
        Self {
            mode,
            subjects: BTreeMap::new(),
            all: Sum::default(),
        }
    }

    pub fn add(&mut self, subject: &str, value: f64) {
        self.subjects
            .entry(subject.to_owned())
            .or_default()
            .add(value);
        self.all.add(value);
    }

    pub fn mean(&self) -> Option<f64> {
        if self.mode == Mode::All {
            return self.all.mean();
        }
        let mut means = Sum::default();
        for entry in self.subjects.values() {
            means.add(entry.mean()?);
        }
        means.mean()
    }

    fn subject(&self, name: &str) -> Sum {
        self.subjects.get(name).copied().unwrap_or_default()
    }

    pub fn needed(&self, name: &str, raw: &str, general: bool) -> Option<[f64; 3]> {
        let target = raw
            .trim()
            .replace(',', ".")
            .parse::<f64>()
            .ok()
            .filter(|t| (2.0..=10.0).contains(t));
        let current = self.subject(name);
        target.map(|target| {
            let mut goal = target;
            let base = if general && self.mode == Mode::All {
                self.all
            } else {
                current
            };
            if general && self.mode == Mode::Subjects {
                for (other, entry) in &self.subjects {
                    if other != name {
                        goal += target - entry.mean().unwrap_or_default();
                    }
                }
            }
            [1.0, 2.0, 3.0].map(|n| {
                let value = (goal * (base.count as f64 + n) - base.total) / n;
                (value * 4.0 - 1e-9).ceil() / 4.0
            })
        })
    }

    pub fn predict(&self, name: &str, raw: &str) -> Option<(f64, f64)> {
        let (value, _) = parse_grade(raw)?;
        let mut future = self.clone();
        future.add(name, value);
        Some((future.subject(name).mean()?, future.mean()?))
    }
}

pub struct Day {
    pub date: String,
    pub mean: f64,
    pub indices: Vec<usize>,
}

pub struct Subject {
    pub indices: Vec<usize>,
    pub means: Vec<f64>,
    pub averages: [Option<f64>; 3],
    pub best: Option<f64>,
    pub worst: Option<f64>,
    pub recent: Option<f64>,
    pub types: Vec<(String, usize, f64)>,
}

pub struct Report {
    pub rows: Vec<usize>,
    pub latest: Vec<usize>,
    pub totals: Totals,
    pub subjects: BTreeMap<String, Subject>,
    pub subject_count: usize,
    pub timeline: Vec<Day>,
    pub averages: [Option<f64>; 3],
    pub previous: Option<f64>,
}

pub fn report(book: &Book, period: usize) -> Result<Report> {
    book.validate(false)?;
    if period > 2 {
        return Err("Periodo non valido.".into());
    }
    let grades = &book.grades;
    let mode = book.settings.mode;
    let mut terms = [Totals::new(mode), Totals::new(mode), Totals::new(mode)];
    let mut indices = Vec::new();
    for (i, grade) in grades.iter().enumerate() {
        let term = if grade.date <= book.settings.cutoff {
            1
        } else {
            2
        };
        terms[0].add(&grade.subject, grade.value);
        terms[term].add(&grade.subject, grade.value);
        if period == 0 || period == term {
            indices.push(i);
        }
    }
    let mut latest = indices.clone();
    latest.sort_by_key(|i| std::cmp::Reverse(grades[*i].ts()));
    latest.truncate(4);
    indices.sort_by_key(|i| (&grades[*i].date, grades[*i].ts()));
    let compare = indices
        .last()
        .and_then(|i| date(&grades[*i].date))
        .and_then(|day| day.checked_sub(Duration::days(14)))
        .map(|d| d.to_string());
    let mut timeline = Vec::new();
    let mut running = Totals::new(mode);
    let mut previous = None;
    for day in indices.chunk_by(|i, j| grades[*i].date == grades[*j].date) {
        let date = &grades[day[0]].date;
        for &i in day {
            running.add(&grades[i].subject, grades[i].value);
        }
        let mean = running.mean();
        if compare.as_ref().is_some_and(|limit| date <= limit) {
            previous = mean;
        }
        timeline.push(Day {
            date: date.clone(),
            mean: mean.unwrap(),
            indices: day.to_vec(),
        });
    }
    let mut subjects = BTreeMap::new();
    for name in &book.subjects {
        let rows: Vec<usize> = indices
            .iter()
            .copied()
            .filter(|&i| grades[i].subject == *name)
            .collect();
        let mut sum = Sum::default();
        let mut by_type = BTreeMap::new();
        let mut means = Vec::new();
        let mut best: Option<f64> = None;
        let mut worst: Option<f64> = None;
        let mut recent = Sum::default();
        for (pos, &i) in rows.iter().enumerate() {
            let row = &grades[i];
            sum.add(row.value);
            means.push(sum.mean().unwrap());
            by_type
                .entry(row.kind())
                .or_insert_with(Sum::default)
                .add(row.value);
            best = Some(best.unwrap_or(row.value).max(row.value));
            worst = Some(worst.unwrap_or(row.value).min(row.value));
            if pos + 3 >= rows.len() {
                recent.add(row.value);
            }
        }
        let types = by_type
            .into_iter()
            .map(|(kind, sum)| (kind.to_owned(), sum.count, sum.mean().unwrap()))
            .collect();
        let averages = terms.each_ref().map(|term| term.subject(name).mean());
        subjects.insert(
            name.clone(),
            Subject {
                indices: rows,
                means,
                averages,
                best,
                worst,
                recent: recent.mean(),
                types,
            },
        );
    }
    indices.reverse();
    let averages = terms.each_ref().map(Totals::mean);
    let totals = terms.into_iter().nth(period).unwrap();
    Ok(Report {
        rows: indices,
        latest,
        subjects,
        subject_count: totals.subjects.len(),
        totals,
        timeline,
        averages,
        previous,
    })
}
