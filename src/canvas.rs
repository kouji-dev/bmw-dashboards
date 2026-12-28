//! A transparent sheet the size of the screen for text and shapes. It is redrawn only when something on it changes.

use crate::theme::Rgb;
use ab_glyph::{Font, FontRef, GlyphId, PxScale, ScaleFont, VariableFont, point};
use tiny_skia::{Color, FillRule, Paint, Path, PathBuilder, Pixmap, PremultipliedColorU8, Stroke, StrokeDash, Transform};

pub const W: usize = 1280;
pub const H: usize = 480;

/// Hanken Grotesk, one file with every weight (open font licence, assets/font/OFL.txt).
static FONT: &[u8] = include_bytes!("../assets/font/HankenGrotesk.ttf");

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy)]
pub struct Text {
    pub size: f32,
    pub weight: u16,
    pub color: Rgb,
    pub align: Align,
    /// extra space between letters, as a part of the size
    pub tracking: f32,
    /// every digit equally wide, so a changing number stands still
    pub tabular: bool,
    pub alpha: f32,
}

impl Text {
    pub fn new(size: f32, weight: u16, color: Rgb) -> Self {
        Self { size, weight, color, align: Align::Left, tracking: 0.0, tabular: false, alpha: 1.0 }
    }
    pub fn align(self, align: Align) -> Self {
        Self { align, ..self }
    }
    pub fn tracking(self, tracking: f32) -> Self {
        Self { tracking, ..self }
    }
    pub fn tabular(self) -> Self {
        Self { tabular: true, ..self }
    }
}

pub struct Canvas {
    pub pixels: Pixmap,
    fonts: Vec<(u16, FontRef<'static>)>,
}

fn paint(color: Rgb, alpha: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(Color::from_rgba(color[0], color[1], color[2], alpha).expect("colours stay between 0 and 1"));
    p.anti_alias = true;
    p
}

impl Canvas {
    pub fn new() -> Self {
        let fonts = [300, 400, 500, 600, 700].map(|weight| {
            let mut font = FontRef::try_from_slice(FONT).expect("the built-in font is readable");
            font.set_variation(b"wght", weight as f32);
            (weight, font)
        });
        Self { pixels: Pixmap::new(W as u32, H as u32).expect("the size is not zero"), fonts: fonts.into() }
    }

    pub fn clear(&mut self) {
        self.pixels.fill(Color::TRANSPARENT);
    }

    fn font(&self, weight: u16) -> &FontRef<'static> {
        &self.fonts.iter().find(|f| f.0 == weight).expect("one of the five weights").1
    }

    /// Letters with their place, and the width of the whole line.
    fn lay_out(&self, text: &str, t: &Text) -> (Vec<(GlyphId, f32)>, f32, PxScale) {
        let font = self.font(t.weight);
        // CSS sizes are per em, this library's are per line height
        let scale = PxScale::from(t.size * font.height_unscaled() / font.units_per_em().unwrap_or(1000.0));
        let sized = font.as_scaled(scale);
        let (digit, mut x, mut before, mut out) = (sized.h_advance(sized.glyph_id('0')), 0.0, None, Vec::new());
        for c in text.chars() {
            let id = sized.glyph_id(c);
            let wide = sized.h_advance(id);
            if t.tabular && c.is_ascii_digit() {
                out.push((id, x + (digit - wide) / 2.0));
                x += digit;
                before = None;
            } else {
                x += before.map_or(0.0, |b| sized.kern(b, id));
                out.push((id, x));
                x += wide;
                before = Some(id);
            }
            x += t.tracking * t.size;
        }
        (out, x, scale)
    }

    pub fn width(&self, text: &str, t: &Text) -> f32 {
        self.lay_out(text, t).1
    }

    /// Draws text with its baseline at `y`; gives back where it ends.
    pub fn text(&mut self, x: f32, y: f32, text: &str, t: &Text) -> f32 {
        let (letters, wide, scale) = self.lay_out(text, t);
        let x = match t.align {
            Align::Left => x,
            Align::Center => x - wide / 2.0,
            Align::Right => x - wide,
        };
        let font = self.fonts.iter().find(|f| f.0 == t.weight).expect("one of the five weights").1.clone();
        let sheet = self.pixels.pixels_mut();
        for (id, at) in letters {
            let Some(shape) = font.outline_glyph(id.with_scale_and_position(scale, point(x + at, y))) else { continue };
            let b = shape.px_bounds();
            shape.draw(|gx, gy, cover| {
                let (px, py) = (b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32);
                if (0..W as i32).contains(&px) && (0..H as i32).contains(&py) {
                    over(&mut sheet[py as usize * W + px as usize], t.color, cover.min(1.0) * t.alpha);
                }
            });
        }
        x + wide
    }

    /// The baseline of a line of text in a CSS line box.
    pub fn baseline(&self, top: f32, line_height: f32, size: f32) -> f32 {
        let f = self.font(400);
        let em = size / f.units_per_em().unwrap_or(1000.0);
        let (up, down) = (f.ascent_unscaled() * em, -f.descent_unscaled() * em);
        top + (line_height - up - down) / 2.0 + up
    }

    /// The baseline that puts the middle of the letters' box at `y`.
    pub fn centred(&self, y: f32, size: f32) -> f32 {
        self.baseline(y - size / 2.0, size, size)
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Rgb) {
        if let Some(r) = tiny_skia::Rect::from_xywh(x, y, w, h) {
            self.pixels.fill_rect(r, &paint(color, 1.0), Transform::identity(), None);
        }
    }

    pub fn line(&mut self, points: &[(f32, f32)], width: f32, color: Rgb, alpha: f32, dash: Option<[f32; 2]>) {
        let Some(path) = path(points) else { return };
        let stroke = Stroke { width, dash: dash.and_then(|d| StrokeDash::new(d.to_vec(), 0.0)), miter_limit: 10.0, ..Stroke::default() };
        self.pixels.stroke_path(&path, &paint(color, alpha), &stroke, Transform::identity(), None);
    }

    pub fn dot(&mut self, x: f32, y: f32, radius: f32, color: Rgb) {
        if let Some(path) = PathBuilder::from_circle(x, y, radius) {
            self.pixels.fill_path(&path, &paint(color, 1.0), FillRule::Winding, Transform::identity(), None);
        }
    }

    /// The part of the rev scale to stay out of: leaning stripes.
    pub fn stripes(&mut self, x: f32, y: f32, w: f32, h: f32, color: Rgb, ground: Rgb) {
        self.rect(x, y, w, h, ground);
        for py in y.max(0.0) as usize..((y + h) as usize).min(H) {
            for px in x.max(0.0) as usize..((x + w) as usize).min(W) {
                let at = (px as f32 + 0.5 + (py as f32 + 0.5) * 0.4663).rem_euclid(14.0);
                let cover = (at + 0.5).min(8.5 - at).clamp(0.0, 1.0).max((at - 13.5).max(0.0));
                over(&mut self.pixels.pixels_mut()[py * W + px], color, cover);
            }
        }
    }
}

fn path(points: &[(f32, f32)]) -> Option<Path> {
    let mut b = PathBuilder::new();
    let (first, rest) = points.split_first()?;
    b.move_to(first.0, first.1);
    rest.iter().for_each(|p| b.line_to(p.0, p.1));
    b.finish()
}

fn over(p: &mut PremultipliedColorU8, color: Rgb, cover: f32) {
    if cover <= 0.0 {
        return;
    }
    let keep = 1.0 - cover;
    let a = (cover * 255.0 + p.alpha() as f32 * keep).round().min(255.0) as u8;
    let mix = |c: f32, old: u8| ((c * 255.0 * cover + old as f32 * keep).round() as u8).min(a);
    let (r, g, b) = (mix(color[0], p.red()), mix(color[1], p.green()), mix(color[2], p.blue()));
    *p = PremultipliedColorU8::from_rgba(r, g, b, a).expect("no colour above its alpha");
}
