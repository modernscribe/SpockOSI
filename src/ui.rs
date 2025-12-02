//! SPOCK UI - Helm User Interface
//!
//! This module implements the macroquad-based visual helm interface,
//! including warp status displays, logos visualization, and control panels.

#![allow(dead_code)]

use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

use crate::commands::WarpMode;
use crate::state::{AlarmSeverity, HelmMode};
use crate::telemetry::ControllerStatus;

// ═══════════════════════════════════════════════════════════════════════════════
// COLORS
// ═══════════════════════════════════════════════════════════════════════════════

pub mod colors {
    use macroquad::prelude::Color;
    use crate::state::{AlarmSeverity, HelmMode};
    use crate::telemetry::ControllerStatus;

    pub const BACKGROUND: Color = Color::new(0.02, 0.02, 0.04, 1.0);
    pub const PANEL_BG: Color = Color::new(0.05, 0.05, 0.08, 0.95);
    pub const PANEL_BORDER: Color = Color::new(0.2, 0.2, 0.3, 1.0);
    pub const TEXT_PRIMARY: Color = Color::new(0.85, 0.85, 0.9, 1.0);
    pub const TEXT_SECONDARY: Color = Color::new(0.6, 0.6, 0.7, 1.0);
    pub const TEXT_DIM: Color = Color::new(0.4, 0.4, 0.5, 1.0);

    pub const STATUS_OK: Color = Color::new(0.3, 1.0, 0.45, 1.0);
    pub const STATUS_WARNING: Color = Color::new(1.0, 0.78, 0.24, 1.0);
    pub const STATUS_CRITICAL: Color = Color::new(1.0, 0.3, 0.3, 1.0);
    pub const STATUS_OFFLINE: Color = Color::new(0.4, 0.4, 0.5, 1.0);

    pub const WARP_IDLE: Color = Color::new(0.4, 0.4, 0.5, 1.0);
    pub const WARP_SPOOL: Color = Color::new(1.0, 0.78, 0.32, 1.0);
    pub const WARP_ALIGN: Color = Color::new(0.32, 0.7, 1.0, 1.0);
    pub const WARP_ENGAGE: Color = Color::new(0.32, 1.0, 0.47, 1.0);
    pub const WARP_EMERGENCY: Color = Color::new(1.0, 0.24, 0.24, 1.0);

    pub const LOGOS_BASE: Color = Color::new(0.8, 0.6, 0.2, 1.0);
    pub const LOGOS_BRIGHT: Color = Color::new(1.0, 0.95, 0.7, 1.0);
    pub const INVERSE_LIGHT: Color = Color::new(0.2, 0.15, 0.4, 1.0);

    pub const BUTTON_BG: Color = Color::new(0.12, 0.12, 0.16, 1.0);
    pub const BUTTON_HOVER: Color = Color::new(0.18, 0.18, 0.24, 1.0);
    pub const BUTTON_ACTIVE: Color = Color::new(0.25, 0.25, 0.35, 1.0);
    pub const BUTTON_BORDER: Color = Color::new(0.3, 0.3, 0.4, 1.0);

    pub const SLIDER_BG: Color = Color::new(0.08, 0.08, 0.12, 1.0);
    pub const SLIDER_FILL: Color = Color::new(0.3, 0.5, 0.8, 1.0);

    pub fn from_tuple(t: (u8, u8, u8)) -> Color {
        Color::from_rgba(t.0, t.1, t.2, 255)
    }

    pub fn mode_color(mode: HelmMode) -> Color {
        match mode {
            HelmMode::Idle => WARP_IDLE,
            HelmMode::Spooling => WARP_SPOOL,
            HelmMode::Aligning => WARP_ALIGN,
            HelmMode::Engaged => WARP_ENGAGE,
            HelmMode::EmergencyDump => WARP_EMERGENCY,
        }
    }

    pub fn status_color(status: ControllerStatus) -> Color {
        match status {
            ControllerStatus::Ok => STATUS_OK,
            ControllerStatus::Warning => STATUS_WARNING,
            ControllerStatus::Fault => STATUS_CRITICAL,
            ControllerStatus::Offline => STATUS_OFFLINE,
        }
    }

    pub fn alarm_color(severity: AlarmSeverity) -> Color {
        match severity {
            AlarmSeverity::Info => Color::new(0.4, 0.7, 1.0, 1.0),
            AlarmSeverity::Warning => STATUS_WARNING,
            AlarmSeverity::Critical => STATUS_CRITICAL,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// UI LAYOUT
// ═══════════════════════════════════════════════════════════════════════════════

pub struct Layout {
    pub screen_w: f32,
    pub screen_h: f32,
    pub left_panel_w: f32,
    pub right_panel_w: f32,
    pub center_x: f32,
    pub center_y: f32,
    pub center_w: f32,
    pub padding: f32,
}

impl Layout {
    pub fn compute() -> Self {
        let w = screen_width();
        let h = screen_height();
        let left_w = 280.0;
        let right_w = 260.0;
        Self {
            screen_w: w,
            screen_h: h,
            left_panel_w: left_w,
            right_panel_w: right_w,
            center_x: left_w,
            center_y: 0.0,
            center_w: w - left_w - right_w,
            padding: 12.0,
        }
    }

    pub fn center_point(&self) -> Vec2 {
        vec2(
            self.left_panel_w + self.center_w * 0.5,
            self.screen_h * 0.5,
        )
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// DRAWING UTILITIES
// ═══════════════════════════════════════════════════════════════════════════════

pub fn draw_panel(x: f32, y: f32, w: f32, h: f32, title: Option<&str>) {
    draw_rectangle(x, y, w, h, colors::PANEL_BG);
    draw_rectangle_lines(x, y, w, h, 2.0, colors::PANEL_BORDER);

    if let Some(t) = title {
        draw_rectangle(x, y, w, 28.0, Color::new(0.08, 0.08, 0.12, 1.0));
        draw_text(t, x + 10.0, y + 19.0, 16.0, colors::TEXT_PRIMARY);
        draw_line(x, y + 28.0, x + w, y + 28.0, 1.0, colors::PANEL_BORDER);
    }
}

pub fn draw_bar(x: f32, y: f32, w: f32, h: f32, value: f32, color: Color) {
    let v = value.clamp(0.0, 1.0);
    draw_rectangle(x, y, w, h, colors::SLIDER_BG);
    draw_rectangle(x, y, w * v, h, color);
    draw_rectangle_lines(x, y, w, h, 1.0, colors::PANEL_BORDER);
}

pub fn draw_bar_with_label(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    value: f32,
    color: Color,
    label: &str,
    show_percent: bool,
) {
    draw_text(label, x, y - 4.0, 14.0, colors::TEXT_SECONDARY);
    draw_bar(x, y, w, h, value, color);
    if show_percent {
        let text = format!("{:.1}%", value * 100.0);
        draw_text(&text, x + w + 6.0, y + h - 2.0, 14.0, colors::TEXT_DIM);
    }
}

pub fn draw_button(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    active: bool,
    hovered: bool,
) -> bool {
    let mouse = mouse_position();
    let in_bounds =
        mouse.0 >= x && mouse.0 <= x + w && mouse.1 >= y && mouse.1 <= y + h;
    let bg = if active {
        colors::BUTTON_ACTIVE
    } else if in_bounds || hovered {
        colors::BUTTON_HOVER
    } else {
        colors::BUTTON_BG
    };
    draw_rectangle(x, y, w, h, bg);
    draw_rectangle_lines(
        x,
        y,
        w,
        h,
        1.5,
        if active {
            colors::TEXT_PRIMARY
        } else {
            colors::BUTTON_BORDER
        },
    );

    let text_w = measure_text(label, None, 14, 1.0).width;
    draw_text(
        label,
        x + (w - text_w) * 0.5,
        y + h * 0.5 + 5.0,
        14.0,
        if active {
            colors::TEXT_PRIMARY
        } else {
            colors::TEXT_SECONDARY
        },
    );

    in_bounds && is_mouse_button_pressed(MouseButton::Left)
}

pub fn draw_status_badge(x: f32, y: f32, label: &str, status: ControllerStatus) {
    let w = 80.0;
    let h = 24.0;
    let color = colors::status_color(status);
    draw_rectangle(x, y, w, h, colors::BUTTON_BG);
    draw_rectangle_lines(x, y, w, h, 1.5, color);

    let text = format!("{}: {}", label, status.as_str());
    draw_text(&text, x + 6.0, y + 16.0, 12.0, color);
}

pub fn draw_value_display(x: f32, y: f32, label: &str, value: &str, color: Color) {
    draw_text(label, x, y, 13.0, colors::TEXT_DIM);
    draw_text(value, x, y + 16.0, 15.0, color);
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOGOS RING VISUALIZATION
// ═══════════════════════════════════════════════════════════════════════════════

pub fn draw_logos_ring(center: Vec2, radius: f32, logos: &[f32; 12], inverse: f32, t: f32) {
    let segment_arc = TAU / 12.0;

    // Draw the 12 logos segments
    for i in 0..12 {
        let angle_start = i as f32 * segment_arc - PI / 2.0;
        let angle_end = angle_start + segment_arc * 0.85;

        let intensity = logos[i].clamp(0.0, 1.0);
        let pulse = 1.0 + 0.1 * (t * 2.0 + i as f32 * 0.5).sin();
        let brightness = intensity * pulse;

        let color = Color::new(
            0.8 + 0.2 * brightness,
            0.6 + 0.35 * brightness,
            0.2 + 0.1 * brightness,
            0.4 + 0.5 * intensity,
        );

        // Draw arc segment
        let segments = 16;
        for j in 0..segments {
            let a0 = angle_start + (angle_end - angle_start) * (j as f32 / segments as f32);
            let a1 = angle_start + (angle_end - angle_start) * ((j + 1) as f32 / segments as f32);

            let inner_r = radius * 0.7;
            let outer_r = radius * (0.85 + 0.15 * intensity);

            let p0_inner = center + vec2(a0.cos(), a0.sin()) * inner_r;
            let p1_inner = center + vec2(a1.cos(), a1.sin()) * inner_r;
            let p0_outer = center + vec2(a0.cos(), a0.sin()) * outer_r;
            let p1_outer = center + vec2(a1.cos(), a1.sin()) * outer_r;

            draw_triangle(p0_inner, p0_outer, p1_outer, color);
            draw_triangle(p0_inner, p1_outer, p1_inner, color);
        }

        // Draw segment divider line
        let div_angle = angle_start;
        let p_inner = center + vec2(div_angle.cos(), div_angle.sin()) * (radius * 0.65);
        let p_outer = center + vec2(div_angle.cos(), div_angle.sin()) * (radius * 1.0);
        draw_line(
            p_inner.x,
            p_inner.y,
            p_outer.x,
            p_outer.y,
            1.0,
            Color::new(0.3, 0.3, 0.4, 0.6),
        );

        // Draw index number
        let label_angle = angle_start + segment_arc * 0.5;
        let label_pos = center + vec2(label_angle.cos(), label_angle.sin()) * (radius * 1.1);
        draw_text(
            &format!("{}", i + 1),
            label_pos.x - 4.0,
            label_pos.y + 4.0,
            12.0,
            colors::TEXT_DIM,
        );
    }

    // Draw center inverse light (13th element)
    let inv_intensity = (1.0 - inverse).clamp(0.0, 1.0);
    let center_r = radius * 0.35;
    let glow = (t * 3.0).sin().abs() * 0.3;

    // Dark inverse core
    draw_circle(
        center.x,
        center.y,
        center_r,
        Color::new(0.02, 0.02, 0.05, 0.95),
    );

    // Rim glow based on inverse light
    let rim_color = Color::new(
        0.4 + 0.4 * inv_intensity,
        0.3 + 0.5 * inv_intensity,
        0.8 + 0.2 * inv_intensity,
        0.3 + glow,
    );
    draw_circle_lines(center.x, center.y, center_r * 1.05, 3.0, rim_color);

    // Center text
    draw_text(
        "13",
        center.x - 8.0,
        center.y + 5.0,
        16.0,
        Color::new(0.5, 0.5, 0.7, 0.8),
    );
}

// ═══════════════════════════════════════════════════════════════════════════════
// WARP BUBBLE VISUALIZATION
// ═══════════════════════════════════════════════════════════════════════════════

pub fn draw_warp_bubble(
    center: Vec2,
    radius: f32,
    closure: f32,
    stability: f32,
    glory: f32,
    t: f32,
) {
    let segments = 64;

    // Outer shell - brightness based on closure and stability
    let shell_intensity = (closure * 0.6 + stability * 0.4).clamp(0.0, 1.0);
    for i in 0..segments {
        let a0 = i as f32 * TAU / segments as f32;
        let a1 = (i + 1) as f32 * TAU / segments as f32;

        // Varying radius based on field perturbations
        let perturb = 0.02 * (t * 2.0 + a0 * 4.0).sin() * (1.0 - stability);
        let r0 = radius * (1.0 + perturb);
        let r1 = radius * (1.0 + 0.02 * (t * 2.0 + a1 * 4.0).sin() * (1.0 - stability));

        let p0 = center + vec2(a0.cos(), a0.sin()) * r0;
        let p1 = center + vec2(a1.cos(), a1.sin()) * r1;

        let color = Color::new(
            0.2 + 0.3 * shell_intensity,
            0.4 + 0.4 * shell_intensity,
            0.6 + 0.4 * shell_intensity,
            0.15 + 0.25 * shell_intensity,
        );
        draw_line(p0.x, p0.y, p1.x, p1.y, 3.0 + 2.0 * glory, color);
    }

    // Glory halo - visible when glory > 0
    if glory > 0.1 {
        let halo_r = radius * 1.15;
        let halo_pulse = 1.0 + 0.05 * (t * 4.0).sin();
        let halo_color = Color::new(1.0, 0.95, 0.8, 0.1 + 0.15 * glory);
        draw_circle_lines(
            center.x,
            center.y,
            halo_r * halo_pulse,
            2.0 + 3.0 * glory,
            halo_color,
        );
    }

    // Inner core - darker with some field visibility
    let core_r = radius * 0.3;
    draw_circle(
        center.x,
        center.y,
        core_r,
        Color::new(0.02, 0.02, 0.04, 0.8),
    );

    // Core rim
    let core_rim_color = Color::new(0.3, 0.4, 0.6, 0.4 * closure);
    draw_circle_lines(center.x, center.y, core_r, 2.0, core_rim_color);
}

// ═══════════════════════════════════════════════════════════════════════════════
// FIELD EMISSION BACKGROUND
// ═══════════════════════════════════════════════════════════════════════════════

pub fn draw_field_emission(
    center: Vec2,
    radius: f32,
    closure: f32,
    stability: f32,
    glory: f32,
    t: f32,
) {
    let step = 12.0;
    let max_dist = radius * 1.5;

    let start_x = (center.x - max_dist).max(0.0);
    let end_x = (center.x + max_dist).min(screen_width());
    let start_y = (center.y - max_dist).max(0.0);
    let end_y = (center.y + max_dist).min(screen_height());

    let mut y = start_y;
    while y < end_y {
        let mut x = start_x;
        while x < end_x {
            let p = vec2(x + step * 0.5, y + step * 0.5);
            let rel = p - center;
            let dist = rel.length();

            if dist < max_dist && dist > radius * 0.25 {
                // Field intensity based on distance
                let norm_dist = dist / radius;
                let shell_factor = if norm_dist > 0.8 && norm_dist < 1.2 {
                    1.0 - ((norm_dist - 1.0).abs() / 0.2).min(1.0)
                } else {
                    0.2
                };

                let angle = rel.y.atan2(rel.x);
                let angular_var = 0.5 + 0.5 * (angle * 6.0 + t * 2.0).sin();
                let time_var = 0.8 + 0.2 * (t * 3.0 + dist * 0.01).sin();

                let intensity =
                    shell_factor * stability * closure * angular_var * time_var * 0.3;

                if intensity > 0.02 {
                    let whiteness = glory * shell_factor * 0.5;
                    let r = 0.15 + 0.2 * intensity + whiteness;
                    let g = 0.25 + 0.35 * intensity + whiteness;
                    let b = 0.4 + 0.4 * intensity + whiteness * 0.5;
                    let a = intensity.min(0.4);

                    let color = Color::new(r, g, b, a);
                    draw_rectangle(x, y, step, step, color);
                }
            }
            x += step;
        }
        y += step;
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// MODE BUTTONS
// ═══════════════════════════════════════════════════════════════════════════════

pub fn draw_mode_buttons(x: f32, y: f32, current_mode: HelmMode) -> Option<WarpMode> {
    let modes = [
        WarpMode::Idle,
        WarpMode::Spool,
        WarpMode::Align,
        WarpMode::Engage,
        WarpMode::EmergencyDump,
    ];
    let btn_w = 80.0;
    let btn_h = 32.0;
    let spacing = 4.0;

    let mut result = None;

    for (i, mode) in modes.iter().enumerate() {
        let btn_x = x;
        let btn_y = y + i as f32 * (btn_h + spacing);
        let active = HelmMode::from_warp_mode(*mode) == current_mode;

        let color = colors::from_tuple(mode.color());
        let bg = if active {
            Color::new(color.r * 0.3, color.g * 0.3, color.b * 0.3, 0.9)
        } else {
            colors::BUTTON_BG
        };

        let mouse = mouse_position();
        let hovered = mouse.0 >= btn_x
            && mouse.0 <= btn_x + btn_w
            && mouse.1 >= btn_y
            && mouse.1 <= btn_y + btn_h;

        let final_bg = if hovered && !active {
            Color::new(bg.r * 1.3, bg.g * 1.3, bg.b * 1.3, bg.a)
        } else {
            bg
        };

        draw_rectangle(btn_x, btn_y, btn_w, btn_h, final_bg);
        draw_rectangle_lines(
            btn_x,
            btn_y,
            btn_w,
            btn_h,
            if active { 2.0 } else { 1.0 },
            if active { color } else { colors::BUTTON_BORDER },
        );

        let label = mode.label();
        let text_w = measure_text(label, None, 13, 1.0).width;
        draw_text(
            label,
            btn_x + (btn_w - text_w) * 0.5,
            btn_y + btn_h * 0.5 + 4.0,
            13.0,
            if active { color } else { colors::TEXT_SECONDARY },
        );

        if hovered && is_mouse_button_pressed(MouseButton::Left) {
            result = Some(*mode);
        }
    }

    result
}
