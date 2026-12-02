//! `particles --png`: the view `--find` opens on, as a picture for a
//! web page or a card. A step of the zoom is the model the terminal
//! shows in real pixels. The chart, which the terminal shows as text, is
//! painted here as tiles, with a small pixel font.

use crate::canvas::Canvas;
use crate::data::PARTICLES;
use crate::models::LEVELS;
use crate::{kind_rgb, model, short_mass, wrap, Hit, PITCH, YAW};

/// Pixels in one character cell, as earth and universe draw theirs:
/// 160 × 45 cells make a 1600 × 900 picture, 16:9.
const CELL: (u16, u16) = (10, 20);
/// Letters on a lit tile.
const INK: (u8, u8, u8) = (16, 16, 20);

/// "160x45" as columns and rows; earth's 120x50 when it is not given.
pub fn cells(s: Option<&str>) -> (u16, u16) {
    s.and_then(|s| {
        let (a, b) = s.split_once('x')?;
        Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
    })
    .filter(|&(c, r): &(u16, u16)| c > 0 && r > 0)
    .unwrap_or((120, 50))
}

/// What `hit` opens on, as a PNG of `cols` × `rows` cells.
pub fn png(hit: Hit, cols: u16, rows: u16) -> Vec<u8> {
    let mut out = glow::Canvas::with_cell(cols, rows, CELL);
    match hit {
        Hit::Level(l) => {
            let mut cv = Canvas::pixels(cols as usize, rows as usize, (out.w, out.h));
            model(LEVELS[l], YAW, PITCH, &mut cv);
            cv.paint(&mut out);
        }
        Hit::Particle(sel) => chart(&mut out, sel),
    }
    out.png()
}

/// The chart, six columns by four rows as on screen, `sel` lit and the
/// rest dimmed: symbol, name and mass on each tile.
fn chart(cv: &mut glow::Canvas, sel: usize) {
    let (w, h) = (cv.w as f64, cv.h as f64);
    let m = (w.min(h) / 30.0).round();
    let (px, py) = ((w - 2.0 * m) / 6.0, (h - 2.0 * m) / 4.0);
    let gap = (px.min(py) / 24.0).round().max(1.0);
    let (tw, th) = (px - gap, py - gap);
    let big = ((th * 0.33 / 7.0).min(tw * 0.6 / 11.0) as usize).max(1);
    let k = ((th * 0.11 / 7.0) as usize).max(1);
    let small = (k * 2 / 3).max(1);
    for (i, p) in PARTICLES.iter().enumerate() {
        let on = i == sel;
        let rgb = kind_rgb(p.kind);
        let (x, y) = (m + p.pos.0 as f64 * px, m + p.pos.1 as f64 * py);
        rect(cv, x, y, tw, th, if on { rgb } else { shade(rgb, 0.2) });
        let ink = if on { INK } else { shade(rgb, 0.85) };
        let mut ty = y + th * 0.06;
        centred(cv, x, tw, ty, p.symbol, big, ink);
        ty += 9.0 * big as f64 + 4.0;
        for line in wrap(p.name, ((tw * 0.96 / k as f64 + 1.0) / 6.0) as usize) {
            centred(cv, x, tw, ty, &line, k, ink);
            ty += 10.0 * k as f64;
        }
        let mass = short_mass(p.mass);
        let dim = if on { INK } else { shade(rgb, 0.6) };
        centred(cv, x, tw, y + th - 9.0 * small as f64 - th * 0.05, &mass, small, dim);
    }
}

fn centred(cv: &mut glow::Canvas, x: f64, w: f64, y: f64, s: &str, k: usize, rgb: (u8, u8, u8)) {
    text(cv, x + (w - width(s, k)) / 2.0, y, s, k, rgb);
}

/// A colour `k` of the way from black, for what is not lit.
fn shade(c: (u8, u8, u8), k: f64) -> (u8, u8, u8) {
    let f = |v: u8| (v as f64 * k).round() as u8;
    (f(c.0), f(c.1), f(c.2))
}

fn rect(cv: &mut glow::Canvas, x: f64, y: f64, w: f64, h: f64, rgb: (u8, u8, u8)) {
    for py in y.round() as usize..(y + h).round() as usize {
        for px in x.round() as usize..(x + w).round() as usize {
            cv.put(px, py, rgb);
        }
    }
}

/// Width in pixels of `s` at scale `k`: five dots and a space a letter.
fn width(s: &str, k: usize) -> f64 {
    ((s.chars().count() * 6).saturating_sub(1) * k) as f64
}

/// `s` with its top left at (`x`, `y`), each dot `k` pixels square.
fn text(cv: &mut glow::Canvas, x: f64, y: f64, s: &str, k: usize, rgb: (u8, u8, u8)) {
    let (mut x, y) = (x.round().max(0.0) as usize, y.round().max(0.0) as usize);
    for c in s.chars() {
        for (r, bits) in glyph(c).iter().enumerate() {
            for col in 0..5 {
                if bits & (0x10 >> col) != 0 {
                    for dy in 0..k {
                        for dx in 0..k {
                            cv.put(x + col * k + dx, y + r * k + dy, rgb);
                        }
                    }
                }
            }
        }
        x += 6 * k;
    }
}

/// A 5 × 7 letter, five bits a row with the high bit at the left, and
/// two rows below the line for the tails of g, j, p, q and y.
fn glyph(c: char) -> [u8; 9] {
    match c {
        'A' => [0x0E, 0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0, 0],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E, 0, 0],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E, 0, 0],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C, 0, 0],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F, 0, 0],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10, 0, 0],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F, 0, 0],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11, 0, 0],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E, 0, 0],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C, 0, 0],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11, 0, 0],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F, 0, 0],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11, 0, 0],
        'N' => [0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0, 0],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E, 0, 0],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10, 0, 0],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D, 0, 0],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11, 0, 0],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E, 0, 0],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0, 0],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E, 0, 0],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04, 0, 0],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A, 0, 0],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11, 0, 0],
        'Y' => [0x11, 0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0, 0],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F, 0, 0],
        'a' => [0, 0, 0x0E, 0x01, 0x0F, 0x11, 0x0F, 0, 0],
        'b' => [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x1E, 0, 0],
        'c' => [0, 0, 0x0E, 0x10, 0x10, 0x11, 0x0E, 0, 0],
        'd' => [0x01, 0x01, 0x0D, 0x13, 0x11, 0x11, 0x0F, 0, 0],
        'e' => [0, 0, 0x0E, 0x11, 0x1F, 0x10, 0x0E, 0, 0],
        'f' => [0x06, 0x09, 0x08, 0x1C, 0x08, 0x08, 0x08, 0, 0],
        'g' => [0, 0, 0x0F, 0x11, 0x11, 0x11, 0x0F, 0x01, 0x0E],
        'h' => [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x11, 0, 0],
        'i' => [0x04, 0, 0x0C, 0x04, 0x04, 0x04, 0x0E, 0, 0],
        'j' => [0x02, 0, 0x06, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'k' => [0x10, 0x10, 0x12, 0x14, 0x18, 0x14, 0x12, 0, 0],
        'l' => [0x0C, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E, 0, 0],
        'm' => [0, 0, 0x1A, 0x15, 0x15, 0x11, 0x11, 0, 0],
        'n' => [0, 0, 0x16, 0x19, 0x11, 0x11, 0x11, 0, 0],
        'o' => [0, 0, 0x0E, 0x11, 0x11, 0x11, 0x0E, 0, 0],
        'p' => [0, 0, 0x1E, 0x11, 0x11, 0x11, 0x1E, 0x10, 0x10],
        'q' => [0, 0, 0x0F, 0x11, 0x11, 0x11, 0x0F, 0x01, 0x01],
        'r' => [0, 0, 0x16, 0x19, 0x10, 0x10, 0x10, 0, 0],
        's' => [0, 0, 0x0F, 0x10, 0x0E, 0x01, 0x1E, 0, 0],
        't' => [0x08, 0x08, 0x1C, 0x08, 0x08, 0x09, 0x06, 0, 0],
        'u' => [0, 0, 0x11, 0x11, 0x11, 0x13, 0x0D, 0, 0],
        'v' => [0, 0, 0x11, 0x11, 0x11, 0x0A, 0x04, 0, 0],
        'w' => [0, 0, 0x11, 0x11, 0x15, 0x15, 0x0A, 0, 0],
        'x' => [0, 0, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0, 0],
        'y' => [0, 0, 0x11, 0x11, 0x11, 0x11, 0x0F, 0x01, 0x0E],
        'z' => [0, 0, 0x1F, 0x02, 0x04, 0x08, 0x1F, 0, 0],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E, 0, 0],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E, 0, 0],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F, 0, 0],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E, 0, 0],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02, 0, 0],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E, 0, 0],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E, 0, 0],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08, 0, 0],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E, 0, 0],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C, 0, 0],
        '-' => [0, 0, 0, 0, 0x0E, 0, 0, 0, 0],
        '.' => [0, 0, 0, 0, 0, 0x0C, 0x0C, 0, 0],
        ',' => [0, 0, 0, 0, 0, 0x0C, 0x0C, 0x04, 0x08],
        '<' => [0, 0, 0x02, 0x04, 0x08, 0x04, 0x02, 0, 0],
        'γ' => [0, 0, 0x11, 0x11, 0x0A, 0x0A, 0x04, 0x0A, 0x04],
        'μ' => [0, 0, 0x11, 0x11, 0x11, 0x13, 0x1D, 0x10, 0x10],
        'ν' => [0, 0, 0x11, 0x11, 0x11, 0x0A, 0x04, 0, 0],
        'τ' => [0, 0, 0x1F, 0x04, 0x04, 0x05, 0x02, 0, 0],
        _ => [0; 9],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_on_the_chart_has_a_glyph() {
        for p in PARTICLES.iter() {
            let words = format!("{}{}{}", p.symbol, p.name, short_mass(p.mass));
            for c in words.chars().filter(|c| *c != ' ') {
                assert_ne!(glyph(c), [0; 9], "no glyph for {c} in {}", p.name);
            }
        }
    }

    #[test]
    fn sizes_read_and_fall_back() {
        assert_eq!(cells(Some("160x45")), (160, 45));
        assert_eq!(cells(Some("wide")), (120, 50));
        assert_eq!(cells(None), (120, 50));
    }
}
