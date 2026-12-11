use crate::draw::{
    composite, draw_line, ellipse_outline, fill_ellipse, fill_polygon, fill_rect,
    fill_rounded_rect, rect_outline, Color, FontKind,
};
use crate::fmt::{fmt_session, fmt_short, indonesian_date_now};
use crate::render::{crown_points, star_points};
use crate::render::{
    Assets, BRONZE, CREAM, GOLD, GOLD_DARK, INK, LINE, MUTED, PINK, ROW_PINK, SILVER, TRACK,
};
use image::RgbaImage;
use std::path::Path;

pub const BOARD_W: i32 = 1000;

pub fn make_leaderboard(
    entries: &[(String, i64)],
    session_seconds: i64,
    out_path: &Path,
    assets: &Assets,
) -> Result<(), String> {
    let entries: Vec<(String, i64)> = entries.iter().take(10).cloned().collect();
    let date_str = indonesian_date_now();
    let h = if entries.is_empty() {
        700
    } else {
        408 + entries.len().max(1) as i32 * 80 + 100
    };
    let top_y = 408;

    let mut canvas: RgbaImage = assets.background(BOARD_W as u32, h as u32);
    let fonts = &assets.fonts;

    fill_rect(&mut canvas, 48, 48, 952, h - 48, CREAM);
    rect_outline(&mut canvas, 20, 20, 980, h - 20, GOLD, 4);
    rect_outline(&mut canvas, 60, 60, 940, h - 60, GOLD, 2);

    let av = assets.avatar(128);
    ellipse_outline(&mut canvas, 500 - 70, 84, 500 + 70, 84 + 140, GOLD, 4);
    fill_ellipse(
        &mut canvas,
        500 - 64,
        90,
        500 + 64,
        90 + 128,
        crate::render::AVATAR_BG,
    );
    composite(&mut canvas, &av, 500 - 64, 88);

    fonts.draw_text_centered(
        &mut canvas,
        FontKind::Bold,
        54.0,
        BOARD_W,
        238,
        "LEADERBOARD",
        GOLD_DARK,
    );
    draw_line(&mut canvas, 380, 312, 478, 312, GOLD, 3);
    draw_line(&mut canvas, 522, 312, 620, 312, GOLD, 3);
    fill_polygon(&mut canvas, &star_points(500.0, 312.0, 13.0), GOLD);

    fonts.draw_text_centered(
        &mut canvas,
        FontKind::Italic,
        26.0,
        BOARD_W,
        330,
        "Top Nongkrong di Santai",
        MUTED,
    );
    fonts.draw_text_centered(
        &mut canvas,
        FontKind::Regular,
        22.0,
        BOARD_W,
        364,
        &format!("Sesi berjalan {}", fmt_session(session_seconds)),
        MUTED,
    );

    if entries.is_empty() {
        fonts.draw_text_centered(
            &mut canvas,
            FontKind::Italic,
            30.0,
            BOARD_W,
            500,
            "Belum ada yang nongkrong, ayo mulai!",
            MUTED,
        );
    } else {
        let leader = entries.iter().map(|(_, s)| *s).max().unwrap_or(0);
        let row_h = 80;
        for (i, (name, secs)) in entries.iter().enumerate() {
            let y = top_y + i as i32 * row_h;
            if i == 0 {
                fill_rect(&mut canvas, 72, y + 2, 928, y + row_h - 2, ROW_PINK);
            }
            let (cx, cy, r) = (118, y + 34, 25);
            let (fill, num_fill): (Color, Color) = if i == 0 {
                let (pts, band) = crown_points(cx as f32, (cy - r - 8) as f32, 36.0);
                fill_polygon(&mut canvas, &pts, GOLD);
                fill_rect(
                    &mut canvas,
                    band.0 as i32,
                    band.1 as i32,
                    band.2 as i32,
                    band.3 as i32,
                    GOLD,
                );
                (GOLD, CREAM)
            } else if i == 1 {
                (SILVER, crate::render::WHITE)
            } else if i == 2 {
                (BRONZE, CREAM)
            } else {
                (CREAM, GOLD_DARK)
            };
            fill_ellipse(&mut canvas, cx - r, cy - r, cx + r, cy + r, fill);
            ellipse_outline(&mut canvas, cx - r, cy - r, cx + r, cy + r, GOLD, 2);
            let num = (i + 1).to_string();
            let nw = fonts.text_width(FontKind::Bold, 28.0, &num);
            fonts.draw_text(
                &mut canvas,
                FontKind::Bold,
                28.0,
                (cx as f32 - nw / 2.0).round() as i32,
                cy - 16,
                &num,
                num_fill,
            );
            let name_size = fonts.fit_size(FontKind::Bold, name, 30.0, 470.0, 18.0);
            fonts.draw_text(
                &mut canvas,
                FontKind::Bold,
                name_size,
                158,
                y + 10,
                name,
                if i == 0 { GOLD_DARK } else { INK },
            );
            let time_txt = fmt_short(*secs);
            let tw = fonts.text_width(FontKind::Bold, 28.0, &time_txt);
            fonts.draw_text(
                &mut canvas,
                FontKind::Bold,
                28.0,
                (908.0 - tw).round() as i32,
                y + 12,
                &time_txt,
                if i == 0 { PINK } else { INK },
            );
            let frac = if leader > 0 {
                *secs as f64 / leader as f64
            } else {
                0.0
            };
            fill_rounded_rect(&mut canvas, 158, y + 56, 908, y + 63, 3, TRACK);
            if frac > 0.0 {
                let bw_bar = (750.0 * frac) as i32;
                let bw_bar = bw_bar.max(14);
                fill_rounded_rect(
                    &mut canvas,
                    158,
                    y + 56,
                    158 + bw_bar,
                    y + 63,
                    3,
                    if i == 0 { PINK } else { GOLD },
                );
            }
            if i + 1 < entries.len() {
                draw_line(&mut canvas, 96, y + row_h - 1, 904, y + row_h - 1, LINE, 1);
            }
        }
    }

    fonts.draw_text_centered(
        &mut canvas,
        FontKind::Regular,
        20.0,
        BOARD_W,
        h - 84,
        &format!("Server Hantam Tugas  •  {date_str}"),
        MUTED,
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
