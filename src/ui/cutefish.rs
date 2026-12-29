//! Cutefish's stock glass plates and glyphs, after cutefish-toolkit's
//! `src/ui/window_controls.cpp`: round glass controls with white rim light inside the top
//! and bottom edges, a half-pixel dark rim, a faint shadow on light pages, and the
//! toolkit's own window-control glyphs.

use egui::{Color32, ColorImage, Id, Pos2, Rect, Sense, TextureHandle, TextureOptions, Ui, Vec2, pos2, vec2};

use crate::theme;

/// The room the light plate's shadow takes around a plate, in points.
const PAD: f32 = 5.0;

/// The toolkit's window-control glyphs, on a 14 x 14 box.
pub const CLOSE: &str = "M3.967 3.967L10.033 10.033M10.033 3.967L3.967 10.033";
pub const MINIMIZE: &str = "M3.267 6.4H10.733";
pub const MAXIMIZE: &str = "M7.5 3.6H10.4V6.5M6.5 10.4H3.6V7.5";
pub const RESTORE: &str = "M8.45 3.05V5.55H10.95M5.55 10.95V8.45H3.05";
/// `data/icons/sidebar.svg`: a panel with its left column, on a 24 x 24 box.
pub const SIDEBAR: &str = "M7.5 7.5H16.5A2 2 0 0 1 18.5 9.5V14.5A2 2 0 0 1 16.5 16.5H7.5A2 2 0 0 1 5.5 14.5V9.5A2 2 0 0 1 7.5 7.5ZM9.5 7.5V16.5";
/// The back and forward chevrons, on a 16 x 16 box.
pub const CHEVRON_LEFT: &str = "M10.5 2.5l-5 5 5 5";
pub const CHEVRON_RIGHT: &str = "M5.5 2.5l5 5-5 5";
/// Lucide's rotate-cw, on a 24 x 24 box, for reload.
pub const REFRESH: &str = "M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8M21 3v5h-5";

/// What the dark plate adds to its body near its top and bottom edges, by depth inside
/// the outline in points, in 0..255 steps (the toolkit's kDarkTopLight/kDarkBottomLight).
const DARK_TOP: &[(f32, f32)] = &[
    (0.25, 58.0), (0.75, 38.0), (1.25, 14.0), (1.75, 11.0), (2.25, 8.0), (2.75, 7.0),
    (3.25, 5.5), (3.75, 4.5), (4.25, 3.0), (5.25, 3.0), (6.25, 2.0), (7.25, 1.0), (8.0, 0.0),
];
const DARK_BOTTOM: &[(f32, f32)] = &[
    (0.25, 82.0), (0.75, 41.0), (1.25, 11.0), (1.75, 9.0), (2.25, 7.0), (2.75, 5.0),
    (3.25, 4.0), (4.25, 3.0), (5.25, 2.0), (6.25, 1.0), (8.0, 0.0),
];

/// The light plate's rim light inside its top and bottom edges, by height.
const LIGHT_RIM: &[(f32, f32)] = &[
    (0.0, 1.0), (0.035, 1.0), (0.07, 0.5), (0.12, 0.25), (0.25, 0.0), (0.85, 0.0),
    (0.93, 0.3), (0.955, 0.6), (0.97, 1.0), (1.0, 1.0),
];

fn stops(table: &[(f32, f32)], t: f32) -> f32 {
    if t <= table[0].0 {
        return table[0].1;
    }
    for w in table.windows(2) {
        let ((t0, a0), (t1, a1)) = (w[0], w[1]);
        if t <= t1 {
            return a0 + (t - t0) / (t1 - t0) * (a1 - a0);
        }
    }
    table.last().map_or(0.0, |p| p.1)
}

/// A colour at `a` over a premultiplied RGBA pixel.
fn over(c: &mut [f32; 4], rgb: [f32; 3], a: f32) {
    let a = a.clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    for k in 0..3 {
        c[k] = rgb[k] * a + c[k] * (1.0 - a);
    }
    c[3] = a + c[3] * (1.0 - a);
}

/// White at `a` over a premultiplied RGBA pixel.
fn over_white(c: &mut [f32; 4], a: f32) {
    over(c, [1.0; 3], a);
}

/// Black at `a` over a premultiplied RGBA pixel.
fn over_black(c: &mut [f32; 4], a: f32) {
    over(c, [0.0; 3], a);
}

/// One subpixel of a glass plate `w` by `h` points, at (x, y) from its top left.
fn shade(dst: &mut [f32; 4], x: f32, y: f32, w: f32, h: f32, dark: bool) {
    if x < -PAD || y < -PAD || x > w + PAD || y > h + PAD {
        return;
    }
    let radius = h * 0.5;
    let sdf = |px: f32, py: f32| -> (f32, f32) {
        let qx = (px - w * 0.5).abs() - (w * 0.5 - radius);
        let qy = (py - h * 0.5).abs() - (h * 0.5 - radius);
        if qx > 0.0 && qy > 0.0 {
            let len = qx.hypot(qy);
            (len - radius, (qy * qy) / (len * len))
        } else if qx > qy {
            (qx - radius, 0.0)
        } else {
            (qy - radius, 1.0)
        }
    };
    // Light pages: a faint shadow under the plate (sigma h*0.1, offset h*0.06).
    if !dark {
        let sigma = h * 0.1;
        let (d, _) = sdf(x, y - h * 0.06);
        let t = (0.5 - d / (2.0 * sigma)).clamp(0.0, 1.0);
        over_black(dst, 0.04 * t * t * (3.0 - 2.0 * t));
    }
    let (distance, upright) = sdf(x, y);
    if distance >= 0.0 {
        // The dark plate's hairline: a half-point band just outside the sides, fading out
        // as the outline turns towards the top and bottom.
        if dark && distance < 0.75 {
            over_black(dst, 0.325 * (1.0 - upright) * (1.0 - distance / 0.75));
        }
        return;
    }
    let u = (x / w).clamp(0.0, 1.0);
    let v = (y / h).clamp(0.0, 1.0);
    // The body is clear glass, as the toolkit paints it in both modes: a sheen across it,
    // lightest in the middle of its lower half.
    let body = if dark { 0.25 } else { 1.0 };
    over_white(dst, body * (0.04 + 0.16 * (1.0 - (2.0 * u - 1.0).abs())));
    let lower = if v <= 0.3 {
        0.0
    } else if v >= 0.75 {
        body * 0.32
    } else {
        body * 0.32 * (v - 0.3) / 0.45
    };
    over_white(dst, lower);
    if !dark {
        // White along the inside of the top and bottom edges, then the hairline rim,
        // darkest at the middle of the height.
        over_white(dst, stops(LIGHT_RIM, v));
        if distance > -0.5 {
            let a = if v < 0.5 { 0.1 + 0.22 * (v / 0.5) } else { 0.32 - 0.18 * ((v - 0.5) / 0.5) };
            over_black(dst, a);
        }
    } else {
        // White light just inside the top and, brighter, the bottom, fading to none at the
        // sides and gone a few points in; the dark line over it at the sides.
        let depth = (-distance).max(0.0);
        if depth < 8.0 && upright > 0.0 {
            let table = if v < 0.5 { DARK_TOP } else { DARK_BOTTOM };
            // The toolkit normalises this light by a dark title bar's own grey, so the
            // inside of the top and bottom edges glows like the native window buttons.
            let inside = (0.5 - distance).clamp(0.0, 1.0);
            let over_dark = if v < 0.5 { 205.0 } else { 188.0 };
            over_white(dst, inside * upright * stops(table, depth) / over_dark);
        }
        if distance > -0.75 {
            over_black(dst, 0.325 * (1.0 - upright) * (1.0 + distance / 0.75).clamp(0.0, 1.0));
        }
    }
}

fn plate_image(px_w: usize, px_h: usize, w: f32, h: f32, dark: bool) -> ColorImage {
    // The texture holds the plate plus PAD of shadow room on every side.
    let (sw, sh) = ((w + PAD * 2.0) / px_w as f32, (h + PAD * 2.0) / px_h as f32);
    let mut pixels = vec![Color32::TRANSPARENT; px_w * px_h];
    const N: usize = 4;
    for py in 0..px_h {
        for px in 0..px_w {
            let mut acc = [0.0f32; 4];
            for sy in 0..N {
                for sx in 0..N {
                    let x = (px as f32 + (sx as f32 + 0.5) / N as f32) * sw - PAD;
                    let y = (py as f32 + (sy as f32 + 0.5) / N as f32) * sh - PAD;
                    let mut c = [0.0f32; 4];
                    shade(&mut c, x, y, w, h, dark);
                    for k in 0..4 {
                        acc[k] += c[k];
                    }
                }
            }
            // The sum of the N * N samples first, then clamped: clamping the sum would
            // flatten every plate to its faintest sample.
            let byte = |v: f32| ((v / (N * N) as f32).clamp(0.0, 1.0) * 255.0).round() as u8;
            pixels[py * px_w + px] = Color32::from_rgba_premultiplied(byte(acc[0]), byte(acc[1]), byte(acc[2]), byte(acc[3]));
        }
    }
    ColorImage { size: [px_w, px_h], source_size: vec2(px_w as f32, px_h as f32), pixels }
}

fn plate_texture(ui: &Ui, w: f32, h: f32, dark: bool) -> (TextureHandle, usize, usize) {
    let ppp = ui.ctx().pixels_per_point().max(0.5);
    let total = vec2(w + PAD * 2.0, h + PAD * 2.0);
    let px_w = ((total.x * ppp).round() as usize).clamp(8, 2048);
    let px_h = ((total.y * ppp).round() as usize).clamp(8, 2048);
    let key = Id::unique(("cutefish-plate", (w * 8.0).round() as u32, (h * 8.0).round() as u32, dark, px_w, px_h));
    let tex = ui.ctx().data_mut(|d| d.get_temp::<TextureHandle>(key)).unwrap_or_else(|| {
        let img = plate_image(px_w, px_h, w, h, dark);
        let tex = ui.ctx().load_texture(format!("cf-plate-{px_w}x{px_h}"), img, TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(key, tex.clone()));
        tex
    });
    (tex, px_w, px_h)
}

/// A Cutefish glass plate filling `rect` (a circle when `rect` is square, a pill
/// otherwise): the toolkit's glass body, rim light and dark hairline. `hover` animates the
/// whole-plate light 4% (dark: white, light: black), `down` gives 8%.
pub fn plate(ui: &Ui, rect: Rect, hover: f32, down: bool) {
    let dark = !theme::light();
    let (tex, px_w, px_h) = plate_texture(ui, rect.width(), rect.height(), dark);
    let ppp = ui.ctx().pixels_per_point().max(0.5);
    let min = (((rect.min.to_vec2() - Vec2::splat(PAD)) * ppp).round() / ppp).to_pos2();
    let draw = Rect::from_min_size(min, vec2(px_w as f32 / ppp, px_h as f32 / ppp));
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    ui.painter().image(tex.id(), draw, uv, Color32::WHITE);
    let a = if down { 0.08 } else { 0.04 * hover.clamp(0.0, 1.0) };
    if a > 0.001 {
        let tint = if dark { Color32::from_white_alpha((a * 255.0).round() as u8) } else { Color32::from_rgba_unmultiplied(0, 0, 0, (a * 255.0).round() as u8) };
        ui.painter().rect_filled(rect, egui::CornerRadius::same((rect.height() * 0.5).round().min(127.0) as u8), tint);
    }
}

fn ink_strength(alpha: f32) -> Color32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    if theme::light() {
        Color32::from_rgba_unmultiplied(0x0C, 0x0C, 0x0C, a)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, a)
    }
}

/// The toolkit's glyph ink (white in dark mode, #0C0C0C in light): 72% at rest, full while
/// hovered or pressed.
pub fn ink(hover: f32) -> Color32 {
    ink_strength(0.72 + 0.28 * hover.clamp(0.0, 1.0))
}

/// The Cutefish back/forward pill in the flow: one 26-point glass pill, two segments split
/// by a hairline, and the toolkit's chevrons (35% ink while disabled).
pub fn nav_pill(ui: &mut Ui, back_on: bool, forward_on: bool) -> (egui::Response, egui::Response, Rect) {
    let d = 26.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(d) * vec2(2.0, 1.0), Sense::hover());
    let (back, fwd) = nav_plate(ui, rect, back_on, forward_on, 18.0);
    (back, fwd, rect)
}

/// The same glass pill at `rect`: 22 points tall beside the round window buttons, on their
/// row, whenever the sidebar is open or collapsed.
pub fn nav_pill_at(ui: &mut Ui, rect: Rect, back_on: bool, forward_on: bool) -> (egui::Response, egui::Response) {
    nav_plate(ui, rect, back_on, forward_on, 15.0)
}

fn nav_plate(ui: &mut Ui, rect: Rect, back_on: bool, forward_on: bool, hit_half: f32) -> (egui::Response, egui::Response) {
    let d = rect.height();
    let back_r = Rect::from_min_size(rect.min, Vec2::splat(d));
    let fwd_r = Rect::from_min_size(pos2(rect.center().x, rect.top()), Vec2::splat(d));
    let back_hit = Rect::from_min_max(pos2(back_r.left(), rect.center().y - hit_half), pos2(back_r.right(), rect.center().y + hit_half));
    let fwd_hit = Rect::from_min_max(pos2(fwd_r.left(), rect.center().y - hit_half), pos2(fwd_r.right(), rect.center().y + hit_half));
    let mut back = super::widgets::named(ui.interact(back_hit, Id::unique("cf-nav-back"), Sense::click()), crate::tr!("nav-back")).on_hover_text(crate::tr!("nav-back"));
    let mut fwd = super::widgets::named(ui.interact(fwd_hit, Id::unique("cf-nav-forward"), Sense::click()), crate::tr!("nav-forward")).on_hover_text(crate::tr!("nav-forward"));
    if back_on {
        back = back.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    if forward_on {
        fwd = fwd.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    let hb = theme::anim_bool(ui.ctx(), back.id.with("h"), back_on && back.hovered(), 0.12);
    let hf = theme::anim_bool(ui.ctx(), fwd.id.with("h"), forward_on && fwd.hovered(), 0.12);
    let dark = !theme::light();
    let tint = |a: f32| if dark { Color32::from_white_alpha((a * 255.0).round() as u8) } else { Color32::from_rgba_unmultiplied(0, 0, 0, (a * 255.0).round() as u8) };
    plate(ui, rect, 0.0, false);
    let radius = (d * 0.5).round().min(127.0) as u8;
    let (db, df) = (back_on && back.is_pointer_button_down_on(), forward_on && fwd.is_pointer_button_down_on());
    let (ab, af) = (if db { 0.08 } else { 0.04 * hb }, if df { 0.08 } else { 0.04 * hf });
    if ab > 0.001 {
        ui.painter().rect_filled(back_r, egui::CornerRadius { nw: radius, sw: radius, ..Default::default() }, tint(ab));
    }
    if af > 0.001 {
        ui.painter().rect_filled(fwd_r, egui::CornerRadius { ne: radius, se: radius, ..Default::default() }, tint(af));
    }
    let divider = if dark { Color32::from_white_alpha(36) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 31) };
    let inset = (d * 0.24).round();
    ui.painter().vline(rect.center().x, (rect.top() + inset)..=(rect.bottom() - inset), egui::Stroke::new(1.0, divider));
    let (back_ink, fwd_ink) = (if back_on { ink(hb) } else { ink_strength(0.35) }, if forward_on { ink(hf) } else { ink_strength(0.35) });
    super::vector::cutefish(ui, "cf-chevron-left", CHEVRON_LEFT, 16.0, 1.25, back_r.center(), 16.0, back_ink);
    super::vector::cutefish(ui, "cf-chevron-right", CHEVRON_RIGHT, 16.0, 1.25, fwd_r.center(), 16.0, fwd_ink);
    super::widgets::focus_ring(ui, &back, back_r.shrink(1.0), (d * 0.5 - 1.0).max(2.0));
    super::widgets::focus_ring(ui, &fwd, fwd_r.shrink(1.0), (d * 0.5 - 1.0).max(2.0));
    (back, fwd)
}

/// A 26-point glass plate with the toolkit's sidebar glyph, centered on `center`.
pub fn sidebar_icon(ui: &Ui, center: Pos2, hover: f32, down: bool) {
    let r = Rect::from_center_size(center, Vec2::splat(26.0));
    plate(ui, r, hover, down);
    super::vector::cutefish(ui, "cf-sidebar", SIDEBAR, 24.0, 1.0, center, 24.0, ink(hover));
}
