use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;

pub struct Badge {
    pub left: usize,
    pub right: usize,
    pub top: usize,
    pub bottom: usize,
}

impl Badge {
    fn similar(&self, other: &Self, width: f64) -> bool {
        (self.left.abs_diff(other.left) as f64) < width * 0.018
            && (self.right.abs_diff(other.right) as f64) < width * 0.027
    }
    pub fn center(&self) -> usize {
        (self.top + self.bottom) / 2
    }
}

#[derive(Deserialize)]
struct Glyph {
    raw: String,
    ratio: f64,
    bits: String,
}

fn channels(pixel: i32) -> [i32; 3] {
    [pixel & 255, (pixel >> 8) & 255, (pixel >> 16) & 255]
}

// Only the left strip of a screenshot can contain a grade badge.
pub struct Strip<'a> {
    pub pixels: &'a [i32],
    pub stride: usize,
    pub width: usize,
    pub height: usize,
}

impl Strip<'_> {
    fn pixel(&self, x: usize, y: usize) -> i32 {
        self.pixels[y * self.stride + x]
    }

    pub fn detect(&self) -> Vec<Badge> {
        let w = self.width as f64;
        let end = if w > self.height as f64 * 1.4 {
            self.width * 8 / 100
        } else {
            self.stride
        };
        let mut bands = Vec::new();
        let mut band: Option<Badge> = None;
        for y in 0..=self.height {
            let (mut left, mut right, mut count) = (end, 0, 0);
            if y < self.height {
                for x in 0..end {
                    let [b, g, r] = channels(self.pixel(x, y));
                    let max = r.max(g).max(b);
                    if max > 60 && max - r.min(g).min(b) > 45 {
                        left = left.min(x);
                        right = x;
                        count += 1;
                    }
                }
            }
            let width = (right + 1).saturating_sub(left) as f64;
            if width >= (w * 0.021).max(12.0) && width < w * 0.23 && count as f64 > width * 0.52 {
                let row = band.get_or_insert(Badge {
                    left,
                    right,
                    top: y,
                    bottom: y,
                });
                row.left = row.left.min(left);
                row.right = row.right.max(right);
                row.bottom = y;
            } else if let Some(row) = band.take() {
                let height = row.bottom - row.top + 1;
                let ratio = (row.right - row.left + 1) as f64 / height as f64;
                if height >= 8 && ratio > 1.25 && ratio < 4.5 {
                    bands.push(row);
                }
            }
        }
        let best = bands
            .iter()
            .enumerate()
            .rev()
            .max_by_key(|(_, a)| bands.iter().filter(|b| a.similar(b, w)).count())
            .map(|(i, _)| i);
        let Some(best) = best else {
            return bands;
        };
        let reference = &bands[best];
        let keep: Vec<bool> = bands.iter().map(|b| b.similar(reference, w)).collect();
        bands
            .into_iter()
            .zip(keep)
            .filter_map(|(b, keep)| keep.then_some(b))
            .collect()
    }

    pub fn bounds(&self, rows: &[Badge], i: usize) -> (usize, usize) {
        let row = &rows[i];
        let offset = (((row.right - row.left) as f64 * 0.13).round() as usize).max(4);
        let x = row.left.saturating_sub(offset);
        let (mut top, mut bottom) = (row.center(), row.center());
        let base = channels(self.pixel(x, top));
        let same = |y| {
            channels(self.pixel(x, y))
                .iter()
                .zip(base)
                .all(|(a, b)| (a - b).abs() < 8)
        };
        // Keep adjacent rows separate even if they have the same background.
        let min = if i == 0 {
            0
        } else {
            (rows[i - 1].center() + top) / 2 + 1
        };
        let max = rows
            .get(i + 1)
            .map(|r| (r.center() + bottom) / 2)
            .unwrap_or(self.height - 1);
        while top > min && same(top - 1) {
            top -= 1;
        }
        while bottom < max && same(bottom + 1) {
            bottom += 1;
        }
        (top, bottom)
    }

    pub fn glyph(&self, row: &Badge) -> Option<&'static str> {
        static GLYPHS: LazyLock<Vec<Glyph>> = LazyLock::new(|| {
            serde_json::from_str(include_str!("grade_glyphs.json")).expect("invalid bundled glyphs")
        });
        let ink = |x, y| channels(self.pixel(x, y)).iter().all(|v| *v > 150);
        let (mut l, mut r, mut t, mut b) = (row.right + 1, row.left, row.bottom + 1, row.top);
        for y in row.top..=row.bottom {
            for x in row.left..=row.right {
                if ink(x, y) {
                    l = l.min(x);
                    r = r.max(x);
                    t = t.min(y);
                    b = b.max(y);
                }
            }
        }
        if l > r || t > b {
            return None;
        }
        let (width, height) = (r - l + 1, b - t + 1);
        let mask: [u8; 384] = std::array::from_fn(|i| {
            let x = l + (2 * (i % 24) + 1) * width / 48;
            let y = t + (2 * (i / 24) + 1) * height / 32;
            if ink(x, y) {
                b'1'
            } else {
                b'0'
            }
        });
        let mut scores = BTreeMap::new();
        for glyph in GLYPHS.iter() {
            let diff = mask
                .iter()
                .zip(glyph.bits.as_bytes())
                .filter(|(a, b)| a != b)
                .count();
            let score = diff as f64 / 384.0
                + (width as f64 / height as f64 / glyph.ratio).ln().abs() * 0.28;
            let best = scores.entry(glyph.raw.as_str()).or_insert(score);
            *best = best.min(score);
        }
        let mut scores: Vec<_> = scores.into_iter().collect();
        scores.sort_by(|a, b| a.1.total_cmp(&b.1));
        let &(raw, best) = scores.first()?;
        let second = scores.get(1).map(|s| s.1).unwrap_or(1.0);
        (best < 0.12 && second - best > 0.045).then_some(raw)
    }
}
