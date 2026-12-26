//! Design tokens, elevated surfaces, and smooth Fragma-UI-inspired interaction helpers
//! tailored for native `eframe`/`egui` rendering across Light, Sepia, and Dark Obsidian themes.

use eframe::egui::{self, Color32, FontFamily, FontId, Pos2, Rounding, Sense, Shadow, Stroke, Vec2};

/// Four curated accent palettes: (Vietnamese label, Light/Sepia tone, Dark tone).
/// All pairs are tuned for >= 4.5:1 contrast when used as text or active buttons.
pub const ACCENTS: [(&str, Color32, Color32); 4] = [
    ("Xanh kỹ thuật", Color32::from_rgb(29, 78, 216), Color32::from_rgb(96, 165, 250)),
    ("Ngọc lục bảo", Color32::from_rgb(4, 120, 87), Color32::from_rgb(52, 211, 153)),
    ("Hổ phách ấm", Color32::from_rgb(180, 83, 9), Color32::from_rgb(251, 191, 36)),
    ("Tím Indigo", Color32::from_rgb(67, 56, 202), Color32::from_rgb(129, 140, 248)),
];

pub const STATUS_SAVED_LIGHT: Color32 = Color32::from_rgb(5, 150, 105);
pub const STATUS_SAVED_DARK: Color32 = Color32::from_rgb(52, 211, 153);
pub const STATUS_DIRTY_LIGHT: Color32 = Color32::from_rgb(217, 119, 6);
pub const STATUS_DIRTY_DARK: Color32 = Color32::from_rgb(251, 191, 36);

#[inline]
pub fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

#[inline]
pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

#[inline]
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// Relative luminance per WCAG 2.1 (used in theme contrast sanity tests).
#[cfg(test)]
pub fn rel_luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let s = v as f32 / 255.0;
        if s <= 0.03928 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// WCAG contrast ratio between two opaque colors (1.0 to 21.0).
#[cfg(test)]
pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let la = rel_luminance(a);
    let lb = rel_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// 5-tier surface palette inspired by Fragma-UI's crisp hairline + subtle elevation stack.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub tabstrip: Color32,
    pub chrome: Color32,
    pub canvas: Color32,
    pub paper: Color32,
    pub elevated: Color32,
    pub surface_muted: Color32,
    pub hairline: Color32,
    pub hairline_strong: Color32,
    pub ink: Color32,
    pub ink_muted: Color32,
    pub ink_subtle: Color32,
    pub code_bg: Color32,
    pub code_header: Color32,
    pub shadow_soft: Color32,
    pub shadow_pop: Color32,
}

pub fn palette(dark: bool, sepia: bool) -> Palette {
    if dark {
        Palette {
            tabstrip: rgb(11, 13, 18),
            chrome: rgb(17, 21, 30),
            canvas: rgb(14, 17, 24),
            paper: rgb(22, 27, 38),
            elevated: rgb(27, 33, 46),
            surface_muted: rgb(32, 39, 54),
            hairline: rgb(39, 48, 65),
            hairline_strong: rgb(56, 68, 92),
            ink: rgb(241, 245, 249),
            ink_muted: rgb(156, 170, 191),
            ink_subtle: rgb(118, 131, 152),
            code_bg: rgb(13, 17, 24),
            code_header: rgb(19, 24, 34),
            shadow_soft: rgba(0, 0, 0, 88),
            shadow_pop: rgba(0, 0, 0, 145),
        }
    } else if sepia {
        Palette {
            tabstrip: rgb(227, 217, 197),
            chrome: rgb(241, 233, 216),
            canvas: rgb(233, 223, 203),
            paper: rgb(251, 246, 236),
            elevated: rgb(253, 249, 241),
            surface_muted: rgb(236, 227, 208),
            hairline: rgb(208, 194, 168),
            hairline_strong: rgb(184, 167, 138),
            ink: rgb(51, 38, 24),
            ink_muted: rgb(95, 77, 55),
            ink_subtle: rgb(122, 102, 77),
            code_bg: rgb(242, 234, 216),
            code_header: rgb(234, 224, 202),
            shadow_soft: rgba(71, 49, 23, 26),
            shadow_pop: rgba(51, 38, 24, 52),
        }
    } else {
        Palette {
            tabstrip: rgb(232, 237, 245),
            chrome: rgb(246, 248, 252),
            canvas: rgb(238, 242, 247),
            paper: Color32::WHITE,
            elevated: Color32::WHITE,
            surface_muted: rgb(241, 245, 249),
            hairline: rgb(214, 222, 233),
            hairline_strong: rgb(187, 199, 216),
            ink: rgb(15, 23, 42),
            ink_muted: rgb(71, 85, 105),
            ink_subtle: rgb(100, 116, 139),
            code_bg: rgb(246, 248, 251),
            code_header: rgb(238, 242, 248),
            shadow_soft: rgba(15, 23, 42, 20),
            shadow_pop: rgba(15, 23, 42, 46),
        }
    }
}

/// Foreground color that reads cleanly on top of a filled accent button/pill.
pub fn on_accent(dark: bool) -> Color32 {
    if dark { rgb(10, 14, 22) } else { Color32::WHITE }
}

/// Smoothly animated hover factor (0.0 -> 1.0 over ~130ms).
pub fn smooth_hover(ctx: &egui::Context, id: egui::Id, active: bool) -> f32 {
    ctx.animate_bool_with_time(id, active, 0.13)
}

/// Smoothly gliding indicator rectangle (Fragma-UI `SlidingTabs` feel).
/// Returns `(current_x, current_w)` interpolated toward `(target_x, target_w)` with repaint requested while settling.
pub fn smooth_slide(ctx: &egui::Context, key: &str, target_x: f32, target_w: f32) -> (f32, f32) {
    let x_id = egui::Id::new(("fg-slide-x", key));
    let w_id = egui::Id::new(("fg-slide-w", key));
    let (cur_x, cur_w) = ctx.data(|d| {
        (
            d.get_temp::<f32>(x_id).unwrap_or(target_x),
            d.get_temp::<f32>(w_id).unwrap_or(target_w),
        )
    });
    let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
    // Critically-damped exponential approach (~22ms time constant -> snappy ~140ms glide)
    let k = 1.0 - (-dt * 20.0).exp();
    let nx = if (target_x - cur_x).abs() < 0.35 { target_x } else { lerp(cur_x, target_x, k) };
    let nw = if (target_w - cur_w).abs() < 0.35 { target_w } else { lerp(cur_w, target_w, k) };
    ctx.data_mut(|d| {
        d.insert_temp(x_id, nx);
        d.insert_temp(w_id, nw);
    });
    if nx != target_x || nw != target_w {
        ctx.request_repaint();
    }
    (nx, nw)
}

/// Soft editorial shadow for floating document paper.
pub fn paper_shadow(dark: bool, sepia: bool) -> Shadow {
    let p = palette(dark, sepia);
    Shadow {
        offset: Vec2::new(0.0, if dark { 4.0 } else { 3.0 }),
        blur: if dark { 18.0 } else { 14.0 },
        spread: 0.0,
        color: p.shadow_soft,
    }
}

/// Elevated popover / command palette shadow.
pub fn popover_shadow(dark: bool, sepia: bool) -> Shadow {
    let p = palette(dark, sepia);
    Shadow {
        offset: Vec2::new(0.0, 10.0),
        blur: 32.0,
        spread: 0.0,
        color: p.shadow_pop,
    }
}

/// Subtle pill shadow (used under the sliding segmented-control pill).
pub fn pill_shadow(dark: bool, sepia: bool) -> Shadow {
    let p = palette(dark, sepia);
    Shadow {
        offset: Vec2::new(0.0, 1.5),
        blur: 4.0,
        spread: 0.0,
        color: p.shadow_soft,
    }
}

/// Elevated card frame for dialogs, command palette, or Welcome cards.
pub fn card_frame(dark: bool, sepia: bool, radius: f32, margin: egui::Margin) -> egui::Frame {
    let p = palette(dark, sepia);
    egui::Frame::default()
        .fill(p.elevated)
        .stroke(Stroke::new(1.0_f32, p.hairline))
        .rounding(Rounding::same(radius))
        .inner_margin(margin)
}

/// Miniature keyboard shortcut cap (Fragma-UI monospace chip style).
pub fn kbd_cap(ui: &mut egui::Ui, label: &str, dark: bool, sepia: bool) -> egui::Response {
    let p = palette(dark, sepia);
    let font = FontId::new(10.5, FontFamily::Monospace);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, p.ink_muted);
    let size = Vec2::new(galley.size().x + 10.0, 19.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect_filled(rect, Rounding::same(5.0), p.surface_muted);
        painter.rect_stroke(rect, Rounding::same(5.0), Stroke::new(1.0_f32, p.hairline_strong));
        painter.galley(
            Pos2::new(rect.center().x - galley.size().x / 2.0, rect.center().y - galley.size().y / 2.0 - 0.5),
            galley,
            p.ink_muted,
        );
    }
    resp
}

/// Compact rounded badge pill (e.g., language tag, status dot pill).
pub fn badge_pill(ui: &mut egui::Ui, label: &str, fg: Color32, bg: Color32, border: Option<Color32>) -> egui::Response {
    let font = FontId::new(10.5, FontFamily::Name("InterSemiBold".into()));
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    let size = Vec2::new(galley.size().x + 12.0, 19.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect_filled(rect, Rounding::same(9.5), bg);
        if let Some(bd) = border {
            painter.rect_stroke(rect, Rounding::same(9.5), Stroke::new(1.0_f32, bd));
        }
        painter.galley(
            Pos2::new(rect.center().x - galley.size().x / 2.0, rect.center().y - galley.size().y / 2.0),
            galley,
            fg,
        );
    }
    resp
}

/// Subtle ghost pill button (used for code block Copy / Wrap actions).
pub fn ghost_pill_btn(ui: &mut egui::Ui, label: &str, tip: &str, active: bool, ac: Color32, dark: bool, sepia: bool) -> egui::Response {
    let p = palette(dark, sepia);
    let font = FontId::new(11.0, FontFamily::Name("InterSemiBold".into()));
    let fg_probe = if active { ac } else { p.ink_muted };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg_probe);
    let size = Vec2::new(galley.size().x + 14.0, 22.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let ht = smooth_hover(ui.ctx(), ui.make_persistent_id(("gpill", tip, label)), resp.hovered());
        let base_bg = if active { ac.gamma_multiply(if dark { 0.22 } else { 0.12 }) } else { Color32::TRANSPARENT };
        let hov_bg = if active { ac.gamma_multiply(if dark { 0.30 } else { 0.18 }) } else { p.surface_muted };
        let bg = if ht > 0.01 { mix(base_bg, hov_bg, ht) } else { base_bg };
        let stroke_col = if active {
            ac.gamma_multiply(0.55)
        } else if ht > 0.01 {
            mix(p.hairline, p.hairline_strong, ht)
        } else {
            p.hairline
        };
        let fg = if active { ac } else { mix(p.ink_muted, p.ink, ht) };
        let painter = ui.painter();
        if bg != Color32::TRANSPARENT {
            painter.rect_filled(rect, Rounding::same(6.0), bg);
        }
        painter.rect_stroke(rect, Rounding::same(6.0), Stroke::new(1.0_f32, stroke_col));
        painter.galley(
            Pos2::new(rect.center().x - galley.size().x / 2.0, rect.center().y - galley.size().y / 2.0),
            galley,
            fg,
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip)
}

/// Tactile primary or secondary action button for dialogs and Welcome screen.
pub fn primary_btn(ui: &mut egui::Ui, label: &str, ac: Color32, dark: bool) -> egui::Response {
    let fg = on_accent(dark);
    let font = FontId::new(13.0, FontFamily::Name("InterSemiBold".into()));
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    let size = Vec2::new((galley.size().x + 28.0).max(96.0), 32.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let enabled = ui.is_enabled();
        let ht = smooth_hover(ui.ctx(), ui.make_persistent_id(("pbtn", label)), resp.hovered() && enabled);
        let bg = if !enabled {
            ac.gamma_multiply(0.45)
        } else if resp.is_pointer_button_down_on() {
            mix(ac, Color32::BLACK, 0.14)
        } else {
            mix(ac, if dark { Color32::WHITE } else { Color32::BLACK }, ht * 0.10)
        };
        let painter = ui.painter();
        painter.rect_filled(rect, Rounding::same(8.0), bg);
        painter.galley(
            Pos2::new(rect.center().x - galley.size().x / 2.0, rect.center().y - galley.size().y / 2.0),
            galley,
            fg,
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Hairline horizontal divider with soft margins (much calmer than egui's default separator).
pub fn soft_rule(ui: &mut egui::Ui, color: Color32, pad_v: f32) {
    ui.add_space(pad_v);
    let r = ui.available_rect_before_wrap();
    let y = r.top();
    ui.painter().line_segment([Pos2::new(r.left(), y), Pos2::new(r.right(), y)], Stroke::new(1.0_f32, color));
    ui.add_space(pad_v + 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_text_contrast_meets_wcag_aa() {
        for (dark, sepia, name) in [(false, false, "light"), (false, true, "sepia"), (true, false, "dark")] {
            let p = palette(dark, sepia);
            let cr_paper = contrast_ratio(p.ink, p.paper);
            let cr_muted = contrast_ratio(p.ink_muted, p.paper);
            assert!(cr_paper >= 7.0, "{name} ink/paper contrast {cr_paper:.2} < 7.0");
            assert!(cr_muted >= 4.5, "{name} muted/paper contrast {cr_muted:.2} < 4.5");
            for (aname, lc, dc) in ACCENTS {
                let ac = if dark { dc } else { lc };
                let cr_ac = contrast_ratio(ac, p.paper);
                assert!(cr_ac >= 3.2, "{name}/{aname} accent contrast {cr_ac:.2} too low");
                let cr_on = contrast_ratio(on_accent(dark), ac);
                assert!(cr_on >= 4.5, "{name}/{aname} on_accent contrast {cr_on:.2} < 4.5");
            }
        }
    }

    #[test]
    fn color_mix_and_lerp_clamp() {
        let a = rgb(0, 0, 0);
        let b = rgb(200, 100, 50);
        assert_eq!(mix(a, b, -1.0), a);
        assert_eq!(mix(a, b, 2.0), b);
        assert_eq!(mix(a, b, 0.5), rgb(100, 50, 25));
        assert!((lerp(10.0, 20.0, 0.25) - 12.5).abs() < 1e-5);
        assert!((lerp(10.0, 20.0, 5.0) - 20.0).abs() < 1e-5);
    }

    #[test]
    fn smooth_slide_initializes_and_moves_toward_target() {
        let ctx = egui::Context::default();
        let (x0, w0) = smooth_slide(&ctx, "test-pill", 40.0, 80.0);
        assert_eq!((x0, w0), (40.0, 80.0));
        let (x1, w1) = smooth_slide(&ctx, "test-pill", 140.0, 100.0);
        assert!(x1 > 40.0 && x1 <= 140.0);
        assert!(w1 > 80.0 && w1 <= 100.0);
    }
}
