use crate::draw::{rgba, Color, FontSet};
use image::{imageops, RgbaImage};
use std::path::Path;

pub const GOLD: Color = rgba(197, 160, 70, 255);
pub const GOLD_DARK: Color = rgba(150, 115, 40, 255);
pub const CREAM: Color = rgba(255, 248, 240, 238);
pub const INK: Color = rgba(70, 45, 55, 255);
pub const PINK: Color = rgba(224, 80, 145, 255);
pub const MUTED: Color = rgba(120, 90, 100, 255);
pub const SILVER: Color = rgba(158, 158, 172, 255);
pub const BRONZE: Color = rgba(178, 118, 68, 255);
pub const TRACK: Color = rgba(235, 220, 214, 255);
pub const ROW_PINK: Color = rgba(255, 232, 244, 255);
pub const LINE: Color = rgba(220, 195, 150, 255);
pub const AVATAR_BG: Color = rgba(255, 235, 245, 255);
pub const WHITE: Color = rgba(255, 255, 255, 255);

pub struct Assets {
    pub fonts: FontSet,
    pub dir: std::path::PathBuf,
}

impl Assets {
    pub fn load(dir: &Path) -> Result<Assets, String> {
        Ok(Assets {
            fonts: FontSet::load(dir)?,
            dir: dir.to_path_buf(),
        })
    }

    pub fn background(&self, w: u32, h: u32) -> RgbaImage {
        let path = self.dir.join("bg-classy.webp");
        let img = image::open(path).expect("bg-classy.webp harus ada di assets");
        let rgb = img.to_rgb8();
        let (bw, bh) = rgb.dimensions();
        let target = w as f32 / h as f32;
        let cropped = if bw as f32 / bh as f32 > target {
            let nw = (bh as f32 * target) as u32;
            let x0 = (bw - nw) / 2;
            imageops::crop_imm(&rgb, x0, 0, nw, bh).to_image()
        } else {
            let nh = (bw as f32 / target) as u32;
            let y0 = (bh - nh) / 2;
            imageops::crop_imm(&rgb, 0, y0, bw, nh).to_image()
        };
        let resized = imageops::resize(&cropped, w, h, imageops::FilterType::Lanczos3);
        let mut canvas = image::DynamicImage::ImageRgb8(resized).to_rgba8();
        let overlay = RgbaImage::from_pixel(w, h, rgba(60, 30, 45, 70));
        crate::draw::composite(&mut canvas, &overlay, 0, 0);
        canvas
    }

    pub fn avatar(&self, size: u32) -> RgbaImage {
        let path = self.dir.join("palee-anime-nobg.png");
        let img = image::open(path).expect("palee-anime-nobg.png harus ada di assets");
        let rgba_img = img.to_rgba8();
        imageops::resize(&rgba_img, size, size, imageops::FilterType::Lanczos3)
    }
}

pub fn star_points(cx: f32, cy: f32, r: f32) -> Vec<(f32, f32)> {
    let mut pts = Vec::with_capacity(8);
    for i in 0..8 {
        let ang = std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::FRAC_PI_4;
        let rr = if i % 2 == 0 { r } else { r * 0.35 };
        pts.push((cx + rr * ang.cos(), cy - rr * ang.sin()));
    }
    pts
}

pub type CrownShape = (Vec<(f32, f32)>, (f32, f32, f32, f32));

pub fn crown_points(cx: f32, cy: f32, w: f32) -> CrownShape {
    let h = w * 0.6;
    let pts = vec![
        (cx - w / 2.0, cy + h / 2.0),
        (cx - w / 2.0, cy - h / 2.0 + 3.0),
        (cx - w / 4.0, cy + 1.0),
        (cx, cy - h / 2.0),
        (cx + w / 4.0, cy + 1.0),
        (cx + w / 2.0, cy - h / 2.0 + 3.0),
        (cx + w / 2.0, cy + h / 2.0),
    ];
    let band = (
        cx - w / 2.0,
        cy + h / 2.0 - 2.0,
        cx + w / 2.0,
        cy + h / 2.0 + 3.0,
    );
    (pts, band)
}
