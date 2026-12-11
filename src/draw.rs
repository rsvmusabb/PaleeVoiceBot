use ab_glyph::{Font, FontArc, Glyph, GlyphId, PxScale, PxScaleFont, ScaleFont};
use image::{Rgba, RgbaImage};
use std::path::{Path, PathBuf};

pub type Color = Rgba<u8>;

pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Rgba([r, g, b, a])
}

pub fn put(img: &mut RgbaImage, x: i32, y: i32, color: Color) {
    if x >= 0 && y >= 0 && (x as u32) < img.width() && (y as u32) < img.height() {
        img.put_pixel(x as u32, y as u32, color);
    }
}

pub fn fill_rect(img: &mut RgbaImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Color) {
    let (w, h) = (img.width() as i32, img.height() as i32);
    let x0 = x0.max(0);
    let y0 = y0.max(0);
    let x1 = x1.min(w - 1);
    let y1 = y1.min(h - 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            img.put_pixel(x as u32, y as u32, color);
        }
    }
}

pub fn rect_outline(
    img: &mut RgbaImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: Color,
    width: i32,
) {
    for w in 0..width {
        let (ax0, ay0, ax1, ay1) = (x0 + w, y0 + w, x1 - w, y1 - w);
        if ax1 < ax0 || ay1 < ay0 {
            break;
        }
        fill_rect(img, ax0, ay0, ax1, ay0, color);
        fill_rect(img, ax0, ay1, ax1, ay1, color);
        fill_rect(img, ax0, ay0, ax0, ay1, color);
        fill_rect(img, ax1, ay0, ax1, ay1, color);
    }
}

fn ellipse_inside(x: i32, y: i32, x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
    let cx = (x0 + x1) as f32 / 2.0;
    let cy = (y0 + y1) as f32 / 2.0;
    let rx = (x1 - x0 + 1) as f32 / 2.0;
    let ry = (y1 - y0 + 1) as f32 / 2.0;
    let dx = (x as f32 - cx) / rx;
    let dy = (y as f32 - cy) / ry;
    dx * dx + dy * dy <= 1.0
}

pub fn fill_ellipse(img: &mut RgbaImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Color) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            if ellipse_inside(x, y, x0, y0, x1, y1) {
                put(img, x, y, color);
            }
        }
    }
}

pub fn ellipse_outline(
    img: &mut RgbaImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: Color,
    width: i32,
) {
    let (ix0, iy0, ix1, iy1) = (x0 + width, y0 + width, x1 - width, y1 - width);
    for y in y0..=y1 {
        for x in x0..=x1 {
            if ellipse_inside(x, y, x0, y0, x1, y1) && !ellipse_inside(x, y, ix0, iy0, ix1, iy1) {
                put(img, x, y, color);
            }
        }
    }
}

pub fn fill_polygon(img: &mut RgbaImage, pts: &[(f32, f32)], color: Color) {
    if pts.len() < 3 {
        return;
    }
    let ymin = pts
        .iter()
        .map(|p| p.1)
        .fold(f32::INFINITY, f32::min)
        .floor() as i32;
    let ymax = pts
        .iter()
        .map(|p| p.1)
        .fold(f32::NEG_INFINITY, f32::max)
        .ceil() as i32;
    for y in ymin..=ymax {
        let sy = y as f32 + 0.5;
        let mut xs: Vec<f32> = Vec::new();
        for i in 0..pts.len() {
            let (x0, y0) = pts[i];
            let (x1, y1) = pts[(i + 1) % pts.len()];
            if (y0 <= sy && y1 > sy) || (y1 <= sy && y0 > sy) {
                let t = (sy - y0) / (y1 - y0);
                xs.push(x0 + t * (x1 - x0));
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for pair in xs.chunks(2) {
            if pair.len() == 2 {
                let x_start = pair[0].floor() as i32;
                let x_end = pair[1].ceil() as i32;
                for x in x_start..=x_end {
                    put(img, x, y, color);
                }
            }
        }
    }
}

pub fn draw_line(
    img: &mut RgbaImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: Color,
    width: i32,
) {
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();
    let steps = dx.max(dy).max(1);
    let half_lo = width / 2;
    let half_hi = (width - 1) / 2;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = (x0 as f32 + t * (x1 - x0) as f32).round() as i32;
        let y = (y0 as f32 + t * (y1 - y0) as f32).round() as i32;
        fill_rect(
            img,
            x - half_lo,
            y - half_lo,
            x + half_hi,
            y + half_hi,
            color,
        );
    }
}

pub fn fill_rounded_rect(
    img: &mut RgbaImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    radius: i32,
    color: Color,
) {
    let r = radius.min((x1 - x0 + 1) / 2).min((y1 - y0 + 1) / 2);
    fill_rect(img, x0 + r, y0, x1 - r, y1, color);
    fill_rect(img, x0, y0 + r, x1, y1 - r, color);
    fill_ellipse(img, x0, y0, x0 + 2 * r, y0 + 2 * r, color);
    fill_ellipse(img, x1 - 2 * r, y0, x1, y0 + 2 * r, color);
    fill_ellipse(img, x0, y1 - 2 * r, x0 + 2 * r, y1, color);
    fill_ellipse(img, x1 - 2 * r, y1 - 2 * r, x1, y1, color);
}

pub fn composite(dst: &mut RgbaImage, top: &RgbaImage, dx: i32, dy: i32) {
    for y in 0..top.height() as i32 {
        for x in 0..top.width() as i32 {
            let px = top.get_pixel(x as u32, y as u32);
            let a = px[3] as f32 / 255.0;
            if a <= 0.0 {
                continue;
            }
            let (tx, ty) = (dx + x, dy + y);
            if tx < 0 || ty < 0 || tx as u32 >= dst.width() || ty as u32 >= dst.height() {
                continue;
            }
            let d = *dst.get_pixel(tx as u32, ty as u32);
            let da = d[3] as f32 / 255.0;
            let out_a = a + da * (1.0 - a);
            let mix = |tc: u8, dc: u8| -> u8 {
                if out_a <= 0.0 {
                    0
                } else {
                    ((tc as f32 * a + dc as f32 * da * (1.0 - a)) / out_a).round() as u8
                }
            };
            dst.put_pixel(
                tx as u32,
                ty as u32,
                Rgba([
                    mix(px[0], d[0]),
                    mix(px[1], d[1]),
                    mix(px[2], d[2]),
                    (out_a * 255.0).round() as u8,
                ]),
            );
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FontKind {
    Bold,
    Regular,
    Italic,
}

pub struct FontSet {
    bold: FontArc,
    regular: FontArc,
    italic: FontArc,
}

impl FontSet {
    pub fn load(assets: &Path) -> Result<FontSet, String> {
        let fonts_dir = assets.join("fonts");
        let load_one = |name: &str| -> Result<FontArc, String> {
            let candidates: Vec<PathBuf> = vec![
                fonts_dir.join(name),
                PathBuf::from(format!("/usr/share/fonts/truetype/dejavu/{name}")),
                PathBuf::from(format!("/usr/share/fonts/truetype/liberation/{name}")),
            ];
            for p in candidates {
                if let Ok(bytes) = std::fs::read(&p) {
                    return FontArc::try_from_vec(bytes)
                        .map_err(|e| format!("font {} rusak: {e}", p.display()));
                }
            }
            Err(format!("font {name} tidak ketemu di assets maupun sistem"))
        };
        Ok(FontSet {
            bold: load_one("DejaVuSerif-Bold.ttf")?,
            regular: load_one("DejaVuSerif.ttf")?,
            italic: load_one("LiberationSerif-Italic.ttf")?,
        })
    }

    fn font(&self, kind: FontKind) -> &FontArc {
        match kind {
            FontKind::Bold => &self.bold,
            FontKind::Regular => &self.regular,
            FontKind::Italic => &self.italic,
        }
    }

    fn em_scale(&self, kind: FontKind, size: f32) -> PxScale {
        let font = self.font(kind);
        let factor = font.height_unscaled() / font.units_per_em().unwrap_or(2048.0);
        PxScale::from(size * factor)
    }

    fn layout_glyphs(scaled: &PxScaleFont<&FontArc>, text: &str) -> (Vec<Glyph>, f32) {
        let mut glyphs = Vec::new();
        let mut pen_x = 0.0f32;
        let mut prev: Option<GlyphId> = None;
        for ch in text.chars() {
            let id = scaled.glyph_id(ch);
            if let Some(p) = prev {
                pen_x += scaled.kern(p, id);
            }
            glyphs.push(Glyph {
                id,
                scale: scaled.scale(),
                position: ab_glyph::Point { x: pen_x, y: 0.0 },
            });
            pen_x += scaled.h_advance(id);
            prev = Some(id);
        }
        (glyphs, pen_x)
    }

    pub fn text_width(&self, kind: FontKind, size: f32, text: &str) -> f32 {
        let font = self.font(kind);
        let scaled = font.as_scaled(self.em_scale(kind, size));
        Self::layout_glyphs(&scaled, text).1
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_text(
        &self,
        img: &mut RgbaImage,
        kind: FontKind,
        size: f32,
        x: i32,
        y_top: i32,
        text: &str,
        color: Color,
    ) {
        let font = self.font(kind);
        let scaled = font.as_scaled(self.em_scale(kind, size));
        let baseline = y_top as f32 + scaled.ascent();
        let (glyphs, _) = Self::layout_glyphs(&scaled, text);
        for mut glyph in glyphs {
            glyph.position.x = (x as f32 + glyph.position.x).round();
            glyph.position.y = baseline.round();
            if let Some(outlined) = scaled.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();
                let ink_a = color[3] as f32 / 255.0;
                outlined.draw(|gx, gy, coverage| {
                    let alpha = coverage * ink_a;
                    if alpha <= 0.0 {
                        return;
                    }
                    let px = bounds.min.x as i32 + gx as i32;
                    let py = bounds.min.y as i32 + gy as i32;
                    if px < 0 || py < 0 || px as u32 >= img.width() || py as u32 >= img.height() {
                        return;
                    }
                    let d = *img.get_pixel(px as u32, py as u32);
                    let da = d[3] as f32 / 255.0;
                    let out_a = alpha + da * (1.0 - alpha);
                    let mix = |tc: u8, dc: u8| -> u8 {
                        if out_a <= 0.0 {
                            0
                        } else {
                            ((tc as f32 * alpha + dc as f32 * da * (1.0 - alpha)) / out_a).round()
                                as u8
                        }
                    };
                    img.put_pixel(
                        px as u32,
                        py as u32,
                        Rgba([
                            mix(color[0], d[0]),
                            mix(color[1], d[1]),
                            mix(color[2], d[2]),
                            (out_a * 255.0).round() as u8,
                        ]),
                    );
                });
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_text_centered(
        &self,
        img: &mut RgbaImage,
        kind: FontKind,
        size: f32,
        canvas_w: i32,
        y_top: i32,
        text: &str,
        color: Color,
    ) {
        let w = self.text_width(kind, size, text);
        let x = ((canvas_w as f32 - w) / 2.0).round() as i32;
        self.draw_text(img, kind, size, x, y_top, text, color);
    }

    pub fn fit_size(
        &self,
        kind: FontKind,
        text: &str,
        start: f32,
        max_w: f32,
        min_size: f32,
    ) -> f32 {
        let mut size = start;
        while size > min_size {
            if self.text_width(kind, size, text) <= max_w {
                return size;
            }
            size -= 2.0;
        }
        min_size
    }
}
