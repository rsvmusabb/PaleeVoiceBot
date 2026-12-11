use crate::draw::{
    composite, draw_line, ellipse_outline, fill_ellipse, fill_polygon, fill_rect, rect_outline,
    FontKind,
};
use crate::render::star_points;
use crate::render::{Assets, GOLD, GOLD_DARK, INK, MUTED, PINK};
use image::RgbaImage;
use std::path::Path;

pub const CERT_W: i32 = 1200;
pub const CERT_H: i32 = 800;

pub fn make_certificate(
    milestone_label: &str,
    names_line: &str,
    date_str: &str,
    record_no: i64,
    out_path: &Path,
    assets: &Assets,
) -> Result<(), String> {
    let mut canvas: RgbaImage = assets.background(CERT_W as u32, CERT_H as u32);
    let fonts = &assets.fonts;

    fill_rect(&mut canvas, 60, 60, 1140, 740, crate::render::CREAM);
    rect_outline(&mut canvas, 24, 24, 1176, 776, GOLD, 4);
    rect_outline(&mut canvas, 72, 72, 1128, 728, GOLD, 2);

    let av = assets.avatar(170);
    ellipse_outline(&mut canvas, 600 - 92, 92, 600 + 92, 92 + 184, GOLD, 5);
    fill_ellipse(
        &mut canvas,
        600 - 86,
        98,
        600 + 86,
        98 + 172,
        crate::render::AVATAR_BG,
    );
    composite(&mut canvas, &av, 600 - 85, 95);

    fonts.draw_text_centered(
        &mut canvas,
        FontKind::Bold,
        62.0,
        CERT_W,
        292,
        "SERTIFIKAT REKOR",
        GOLD_DARK,
    );
    draw_line(&mut canvas, 400, 378, 575, 378, GOLD, 3);
    draw_line(&mut canvas, 625, 378, 800, 378, GOLD, 3);
    fill_polygon(&mut canvas, &star_points(600.0, 378.0, 14.0), GOLD);

    fonts.draw_text_centered(
        &mut canvas,
        FontKind::Italic,
        26.0,
        CERT_W,
        402,
        "Diberikan kepada",
        MUTED,
    );
    let name_size = fonts.fit_size(FontKind::Bold, names_line, 40.0, 1000.0, 24.0);
    fonts.draw_text_centered(
        &mut canvas,
        FontKind::Bold,
        name_size,
        CERT_W,
        438,
        names_line,
        INK,
    );
    fonts.draw_text_centered(
        &mut canvas,
        FontKind::Regular,
        24.0,
        CERT_W,
        498,
        "atas pencapaian luar biasa",
        MUTED,
    );
    let label_size = fonts.fit_size(FontKind::Bold, milestone_label, 38.0, 1000.0, 24.0);
    fonts.draw_text_centered(
        &mut canvas,
        FontKind::Bold,
        label_size,
        CERT_W,
        532,
        milestone_label,
        PINK,
    );
    fonts.draw_text_centered(
        &mut canvas,
        FontKind::Regular,
        24.0,
        CERT_W,
        592,
        "Server Hantam Tugas  •  Discord",
        MUTED,
    );

    for (sx, sy) in [(250, 300), (950, 300), (300, 640), (900, 640)] {
        fill_polygon(
            &mut canvas,
            &star_points(sx as f32, sy as f32, 10.0),
            crate::draw::rgba(212, 175, 55, 200),
        );
    }

    fonts.draw_text(
        &mut canvas,
        FontKind::Regular,
        22.0,
        180,
        640,
        date_str,
        MUTED,
    );
    draw_line(&mut canvas, 900, 650, 1080, 650, GOLD_DARK, 2);
    let tw = fonts.text_width(FontKind::Italic, 30.0, "Palee");
    fonts.draw_text(
        &mut canvas,
        FontKind::Italic,
        30.0,
        (990.0 - tw / 2.0).round() as i32,
        658,
        "Palee",
        INK,
    );
    let tw2 = fonts.text_width(FontKind::Regular, 18.0, "Penjaga Santai 24/7");
    fonts.draw_text(
        &mut canvas,
        FontKind::Regular,
        18.0,
        (990.0 - tw2 / 2.0).round() as i32,
        694,
        "Penjaga Santai 24/7",
        MUTED,
    );

    fonts.draw_text(
        &mut canvas,
        FontKind::Bold,
        20.0,
        100,
        92,
        &format!("Rekor #{record_no:03}"),
        GOLD_DARK,
    );

    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let rgb = image::DynamicImage::ImageRgba8(canvas).to_rgb8();
    rgb.save(out_path).map_err(|e| e.to_string())?;
    Ok(())
}
