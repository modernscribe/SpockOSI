//! SPOCK App - Main application loop and panel rendering
//!
//! This module implements the main helm controller loop, including
//! frame processing, state updates, UI rendering, and command dispatch.

#![allow(dead_code)]

use macroquad::prelude::*;
use std::f32::consts::TAU;

use crate::commands::{
    clamp_warp_command, validate_warp_command, AttitudeCommand, AttitudeFrame, Heading,
    HelmView, InertialCommand, ValidationResult, WarpMode, WarpModeCommand,
};
use crate::helm_bus::{FrameEnvelope, FrameKind, HelmBus, HelmBusError, StdioStream};
use crate::state::{check_auto_transition, HelmMode, HelmState};
use crate::telemetry::{ControllerStatus, GenericControllerTelemetry, WarpCoreSnapshot};
use crate::ui::{self, colors, draw_panel, Layout};

// ═══════════════════════════════════════════════════════════════════════════════
// HELM APPLICATION
// ═══════════════════════════════════════════════════════════════════════════════

pub struct HelmApp {
    pub state: HelmState,
    pub bus: Option<HelmBus<StdioStream>>,
    pub t: f32,
    pub demo_mode: bool,
    pub show_help: bool,
    pub paused: bool,
}

impl Default for HelmApp {
    fn default() -> Self {
        Self::new(true) // Demo mode by default
    }
}

impl HelmApp {
    pub fn new(demo_mode: bool) -> Self {
        let mut state = HelmState::new();
        state.startup_time = get_time();

        let bus = if !demo_mode {
            match Self::init_bus() {
                Ok(b) => Some(b),
                Err(e) => {
                    eprintln!("Failed to initialize HelmBus: {}", e);
                    None
                }
            }
        } else {
            None
        };

        // In demo mode, populate with sample telemetry
        if demo_mode {
            Self::populate_demo_telemetry(&mut state);
        }

        Self {
            state,
            bus,
            t: 0.0,
            demo_mode,
            show_help: false,
            paused: false,
        }
    }

    fn init_bus() -> Result<HelmBus<StdioStream>, HelmBusError> {
        let mut bus = HelmBus::stdio();
        bus.send_handshake()?;
        Ok(bus)
    }

    fn populate_demo_telemetry(state: &mut HelmState) {
        // Create demo warp core snapshot
        let demo_snapshot = WarpCoreSnapshot {
            tuning: crate::telemetry::TuningResult {
                tuned_metrics: crate::telemetry::MetricsSnapshot {
                    stability_index: 0.978,
                    warp_state: "stable_coherent".to_string(),
                    metrics: crate::telemetry::WarpMetrics {
                        mean_core_energy_density_J_per_m3: 0.0901,
                        mean_shell_energy_density_J_per_m3: 0.3335,
                        shell_core_contrast: 3.703,
                        orientation_coherence_toroidal: 1.0,
                    },
                },
                ..Default::default()
            },
            paracletic_projection: crate::telemetry::ParacleticProjection {
                zero_point: crate::telemetry::ZeroPoint {
                    energy_density: 0.0901,
                    mode: "zero_point_shielded".to_string(),
                },
                heaven_point: crate::telemetry::HeavenPoint {
                    energy_density: 0.3335,
                    mode: "heaven_point_bright_ring".to_string(),
                },
                field_shell: crate::telemetry::FieldShell {
                    shell_core_contrast: 3.703,
                    orientation_coherence: 1.0,
                    field_uniformity_percent: 100.0,
                },
                ladder: crate::telemetry::Ladder {
                    drive_frequency_hz: 1_108_885.0,
                    resonant_frequency_hz: 1_108_885.0,
                    ladder_base_f0_hz: 1000.0,
                    drive_ladder_index: 67.31,
                    resonant_ladder_index: 121.4,
                    alignment_state: "ladder_locked".to_string(),
                    alignment_error: 0.0,
                },
                holonomy: crate::telemetry::Holonomy {
                    closure_index: 0.978,
                    heaven_zero_phase_relation: "heaven_over_zero_locked".to_string(),
                    logos_alignment: "toroidal_logos_closed".to_string(),
                    stability_index: 0.978,
                    glory_factor: 0.85,
                    glory_mode: "glory_manifest".to_string(),
                },
                ..Default::default()
            },
            paracletic_logos_telemetry: crate::telemetry::ParacleticLogosTelemetry {
                local_logos_12: vec![
                    0.489, 0.733, 0.897, 0.978, 0.968, 0.867, 0.693, 0.474, 0.245, 0.041, 0.0, 0.103,
                ],
                global_inverse_light_13: 0.022,
                null_local_charge: 0.4298,
                null_minus1_charge: -0.4298,
                corner_profile_4: vec![0.706, 0.938, 0.471, 0.048],
            },
        };

        state
            .telemetry
            .update_warp_core(demo_snapshot, chrono::Utc::now().to_rfc3339());
        state.update_from_telemetry();
        state.last_warp_telemetry_time = get_time();

        // Set demo controller statuses
        state.attitude_status = ControllerStatus::Ok;
        state.inertial_status = ControllerStatus::Ok;
    }

    /// Process incoming frames from the bus
    pub fn process_frames(&mut self) {
        // Collect frames first to avoid double mutable borrow
        let frames: Vec<FrameEnvelope> = if let Some(ref mut bus) = self.bus {
            let mut collected = Vec::new();
            for _ in 0..10 {
                match bus.read_frame() {
                    Ok(Some(frame)) => collected.push(frame),
                    Ok(None) => break,
                    Err(e) => {
                        eprintln!("Frame read error: {}", e);
                        break;
                    }
                }
            }
            collected
        } else {
            Vec::new()
        };

        // Now process collected frames
        for frame in frames {
            self.handle_frame(frame);
        }
    }

    /// Handle a single incoming frame
    fn handle_frame(&mut self, frame: FrameEnvelope) {
        if !frame.is_for_helm() {
            return;
        }

        match frame.kind {
            FrameKind::Telemetry => {
                if frame.is_from_warp_core() {
                    if let Some(snapshot) = WarpCoreSnapshot::from_json(&frame.payload) {
                        self.state
                            .telemetry
                            .update_warp_core(snapshot, frame.ts.clone());
                        self.state.last_warp_telemetry_time = get_time();
                        self.state.update_from_telemetry();
                    }
                } else {
                    // Generic controller telemetry
                    if let Ok(telem) =
                        serde_json::from_value::<GenericControllerTelemetry>(frame.payload.clone())
                    {
                        self.state
                            .telemetry
                            .update_controller(&frame.source, telem, frame.ts);
                    }
                }
            }
            FrameKind::Event => {
                // Handle events (e.g., controller offline)
                if let Some(status) = frame.payload.get("status") {
                    if status == "offline" {
                        self.state.alarms.raise_warning(
                            &frame.source,
                            &format!("Controller {} went offline", frame.source),
                        );
                    }
                }
            }
            _ => {}
        }
    }

    /// Send a warp mode command
    pub fn send_warp_command(&mut self, mode: WarpMode) {
        let mut cmd = WarpModeCommand::new(mode);

        // Add target parameters if relevant
        if mode == WarpMode::Align || mode == WarpMode::Engage {
            cmd = cmd.with_ladder_index(self.state.target_ladder_index as f64);
        }

        // Validate
        let validation = validate_warp_command(
            &cmd,
            self.state.warp_status.stability_index as f64,
            self.state.warp_status.closure_index as f64,
            &self.state.warp_status.glory_mode,
            &self.state.warp_status.alignment_state,
        );

        match validation {
            ValidationResult::Blocked(reason) => {
                self.state.alarms.raise_warning("helm", &reason);
                return;
            }
            ValidationResult::Warning(msg) => {
                self.state.alarms.raise_info("helm", &msg);
            }
            ValidationResult::Ok => {}
        }

        // Clamp parameters
        clamp_warp_command(&mut cmd, self.state.warp_status.resonant_frequency_hz);

        // Send frame
        if let Some(ref mut bus) = self.bus {
            let frame = cmd.to_frame();
            if let Err(e) = bus.write_frame(&frame) {
                eprintln!("Failed to send command: {}", e);
            } else {
                self.state.apply_mode_transition(HelmMode::from_warp_mode(mode));
            }
        } else {
            // Demo mode - just update state
            self.state.apply_mode_transition(HelmMode::from_warp_mode(mode));
        }
    }

    /// Send attitude command
    pub fn send_attitude_command(&mut self) {
        let heading = Heading::new(
            self.state.target_heading.0 as f64,
            self.state.target_heading.1 as f64,
            self.state.target_heading.2 as f64,
        );
        let cmd = AttitudeCommand::new(AttitudeFrame::Local, heading, 5.0);

        if let Some(ref mut bus) = self.bus {
            if let Err(e) = bus.write_frame(&cmd.to_frame()) {
                eprintln!("Failed to send attitude command: {}", e);
            }
        }
    }

    /// Send inertial damper command
    pub fn send_inertial_command(&mut self) {
        let cmd = InertialCommand::new(
            self.state.inertial_mode,
            self.state.damping_factor as f64,
            10.0,
        );

        if let Some(ref mut bus) = self.bus {
            if let Err(e) = bus.write_frame(&cmd.to_frame()) {
                eprintln!("Failed to send inertial command: {}", e);
            }
        }
    }

    /// Process keyboard input
    pub fn handle_input(&mut self) {
        // Toggle pause
        if is_key_pressed(KeyCode::Space) {
            self.paused = !self.paused;
        }

        // Toggle help
        if is_key_pressed(KeyCode::H) || is_key_pressed(KeyCode::F1) {
            self.show_help = !self.show_help;
        }

        // Warp mode shortcuts
        if is_key_pressed(KeyCode::W) {
            // Cycle warp mode
            let next_mode = match self.state.mode {
                HelmMode::Idle => WarpMode::Spool,
                HelmMode::Spooling => WarpMode::Align,
                HelmMode::Aligning => WarpMode::Engage,
                HelmMode::Engaged => WarpMode::Idle,
                HelmMode::EmergencyDump => WarpMode::Idle,
            };
            if self.state.can_transition_to(HelmMode::from_warp_mode(next_mode)).is_ok() {
                self.send_warp_command(next_mode);
            }
        }

        // Emergency dump
        if is_key_pressed(KeyCode::E) {
            self.send_warp_command(WarpMode::EmergencyDump);
        }

        // Ladder index adjustment
        if is_key_down(KeyCode::A) {
            self.state.adjust_ladder_index(-0.5);
        }
        if is_key_down(KeyCode::D) {
            self.state.adjust_ladder_index(0.5);
        }

        // Heading adjustment
        if is_key_down(KeyCode::Q) {
            self.state.adjust_heading(-1.0, 0.0, 0.0);
        }
        if is_key_down(KeyCode::Z) || is_key_down(KeyCode::Y) {
            self.state.adjust_heading(1.0, 0.0, 0.0);
        }

        // Inertial mode toggle
        if is_key_pressed(KeyCode::I) {
            self.state.cycle_inertial_mode();
            self.send_inertial_command();
        }

        // View toggle
        if is_key_pressed(KeyCode::V) {
            self.state.cycle_view();
        }

        // Acknowledge alarms
        if is_key_pressed(KeyCode::Escape) {
            self.state.alarms.acknowledge_all();
        }
    }

    /// Update state (called each frame)
    pub fn update(&mut self, dt: f32) {
        if !self.paused {
            self.t += dt;
        }

        // Process incoming frames
        self.process_frames();

        // Check for auto transitions
        if let Some(new_mode) = check_auto_transition(&self.state) {
            self.send_warp_command(new_mode.to_warp_mode());
        }

        // Check for telemetry timeout
        if self.state.is_telemetry_timeout(get_time()) && !self.demo_mode {
            if self.state.mode != HelmMode::Idle {
                self.state.alarms.raise_critical(
                    "helm",
                    "Warp core telemetry timeout - recommend Idle mode",
                );
            }
        }

        // Run alarm checks
        self.state.check_alarms();

        // Update demo mode telemetry with time-varying values
        if self.demo_mode && !self.paused {
            self.update_demo_telemetry();
        }
    }

    /// Update demo telemetry with time-varying values
    fn update_demo_telemetry(&mut self) {
        if let Some(ref mut warp) = self.state.telemetry.warp_core {
            // Vary logos values over time
            for i in 0..12 {
                let phase = TAU * (i as f32 / 12.0);
                let base = 0.5 + 0.5 * (phase + self.t * 0.5).sin();
                let closure = warp.paracletic_projection.holonomy.closure_index as f32;
                warp.paracletic_logos_telemetry.local_logos_12[i] = (base * closure) as f64;
            }

            // Slight stability variation
            let base_stab = 0.978;
            let var = 0.01 * (self.t * 0.3).sin();
            warp.paracletic_projection.holonomy.stability_index = base_stab + var as f64;

            // Update glory factor based on mode
            warp.paracletic_projection.holonomy.glory_factor = match self.state.mode {
                HelmMode::Engaged => 0.95 + 0.05 * (self.t * 2.0).sin() as f64,
                HelmMode::Aligning => 0.6 + 0.3 * (self.t * 0.5).sin().abs() as f64,
                HelmMode::Spooling => 0.3 + 0.2 * (self.t * 0.8).sin().abs() as f64,
                _ => 0.0,
            };
        }
        self.state.update_from_telemetry();
    }

    /// Render the helm interface
    pub fn render(&self) {
        clear_background(colors::BACKGROUND);

        let layout = Layout::compute();

        // Draw field emission background
        if self.state.ui_view == HelmView::Warp {
            let center = layout.center_point();
            let radius = layout.screen_h.min(layout.center_w) * 0.35;

            ui::draw_field_emission(
                center,
                radius,
                self.state.warp_status.closure_index,
                self.state.warp_status.stability_index,
                self.state.warp_status.glory_factor,
                self.t,
            );

            // Draw warp bubble
            ui::draw_warp_bubble(
                center,
                radius,
                self.state.warp_status.closure_index,
                self.state.warp_status.stability_index,
                self.state.warp_status.glory_factor,
                self.t,
            );

            // Draw logos ring
            ui::draw_logos_ring(
                center,
                radius * 0.6,
                &self.state.logos_state.logos_12,
                self.state.logos_state.inverse_light_13,
                self.t,
            );
        }

        // Draw panels
        self.render_left_panel(&layout);
        self.render_right_panel(&layout);

        // Draw help overlay
        if self.show_help {
            self.render_help(&layout);
        }

        // Draw title bar
        self.render_title_bar(&layout);
    }

    fn render_left_panel(&self, layout: &Layout) {
        let x = 0.0;
        let y = 32.0;
        let w = layout.left_panel_w;
        let h = layout.screen_h - 32.0;

        draw_panel(x, y, w, h, Some("SHIP STATUS"));

        let mut py = y + 45.0;
        let px = x + 12.0;
        let bar_w = w - 70.0;

        // Mode display
        let mode_color = colors::mode_color(self.state.mode);
        draw_rectangle(px, py, w - 24.0, 40.0, Color::new(0.08, 0.08, 0.12, 1.0));
        draw_rectangle_lines(px, py, w - 24.0, 40.0, 2.0, mode_color);
        draw_text(self.state.mode.label(), px + 10.0, py + 26.0, 22.0, mode_color);
        py += 50.0;

        draw_text(
            self.state.mode.description(),
            px,
            py,
            12.0,
            colors::TEXT_DIM,
        );
        py += 25.0;

        // Warp metrics
        ui::draw_bar_with_label(
            px,
            py,
            bar_w,
            14.0,
            self.state.warp_status.stability_index,
            colors::STATUS_OK,
            "Stability",
            true,
        );
        py += 32.0;

        ui::draw_bar_with_label(
            px,
            py,
            bar_w,
            14.0,
            self.state.warp_status.closure_index,
            colors::WARP_ALIGN,
            "Closure",
            true,
        );
        py += 32.0;

        ui::draw_bar_with_label(
            px,
            py,
            bar_w,
            14.0,
            self.state.warp_status.glory_factor,
            colors::LOGOS_BRIGHT,
            "Glory",
            true,
        );
        py += 32.0;

        // Alignment state
        draw_text("Ladder State:", px, py, 13.0, colors::TEXT_DIM);
        let align_color = if self.state.warp_status.alignment_state == "ladder_locked" {
            colors::STATUS_OK
        } else {
            colors::STATUS_WARNING
        };
        draw_text(
            &self.state.warp_status.alignment_state,
            px + 85.0,
            py,
            13.0,
            align_color,
        );
        py += 22.0;

        draw_text("Alignment Error:", px, py, 13.0, colors::TEXT_DIM);
        draw_text(
            &format!("{:.4}", self.state.warp_status.alignment_error),
            px + 110.0,
            py,
            13.0,
            colors::TEXT_SECONDARY,
        );
        py += 30.0;

        // Zero/Heaven points
        draw_text("Zero Point:", px, py, 13.0, colors::TEXT_DIM);
        draw_text(
            &self.state.warp_status.zero_point_mode,
            px + 80.0,
            py,
            12.0,
            colors::TEXT_SECONDARY,
        );
        py += 18.0;

        draw_text("Heaven Point:", px, py, 13.0, colors::TEXT_DIM);
        draw_text(
            &self.state.warp_status.heaven_point_mode,
            px + 95.0,
            py,
            12.0,
            colors::TEXT_SECONDARY,
        );
        py += 30.0;

        // Controller statuses
        draw_text("CONTROLLERS", px, py, 14.0, colors::TEXT_PRIMARY);
        py += 20.0;

        ui::draw_status_badge(px, py, "ATT", self.state.attitude_status);
        ui::draw_status_badge(px + 90.0, py, "IDS", self.state.inertial_status);
        py += 35.0;

        // Alarms section
        let alarm_count = self.state.alarms.count_active();
        let alarm_label = if alarm_count > 0 {
            format!("ALARMS ({})", alarm_count)
        } else {
            "ALARMS".to_string()
        };
        draw_text(&alarm_label, px, py, 14.0, colors::TEXT_PRIMARY);
        py += 20.0;

        // Draw active alarms (up to 5)
        for alarm in self.state.alarms.active().take(5) {
            let color = colors::alarm_color(alarm.severity);
            draw_rectangle(px, py - 2.0, w - 24.0, 18.0, Color::new(0.05, 0.05, 0.08, 0.8));
            draw_text(&format!("[{}]", alarm.severity.label()), px + 2.0, py + 10.0, 11.0, color);
            draw_text(&alarm.message, px + 40.0, py + 10.0, 11.0, color);
            py += 20.0;
        }
    }

    fn render_right_panel(&self, layout: &Layout) {
        let x = layout.screen_w - layout.right_panel_w;
        let y = 32.0;
        let w = layout.right_panel_w;
        let h = layout.screen_h - 32.0;

        draw_panel(x, y, w, h, Some("HELM CONTROLS"));

        let mut py = y + 45.0;
        let px = x + 12.0;

        // Warp mode buttons
        draw_text("WARP MODE", px, py, 14.0, colors::TEXT_PRIMARY);
        py += 18.0;

        if let Some(mode) = ui::draw_mode_buttons(px, py, self.state.mode) {
            // Mode button clicked - this is read-only render, actual click handling in update
            let _ = mode;
        }
        py += 5.0 * 36.0 + 20.0;

        // Ladder index slider
        draw_text("TARGET LADDER INDEX", px, py, 14.0, colors::TEXT_PRIMARY);
        py += 18.0;

        let ladder_norm = self.state.target_ladder_index / 200.0;
        ui::draw_bar(px, py, w - 24.0, 20.0, ladder_norm, colors::SLIDER_FILL);
        draw_text(
            &format!("{:.1}", self.state.target_ladder_index),
            px + w - 60.0,
            py + 15.0,
            14.0,
            colors::TEXT_PRIMARY,
        );
        py += 35.0;

        // Inertial controls
        draw_text("INERTIAL DAMPERS", px, py, 14.0, colors::TEXT_PRIMARY);
        py += 18.0;

        let inertial_color = match self.state.inertial_mode {
            crate::commands::InertialMode::Auto => colors::STATUS_OK,
            crate::commands::InertialMode::Manual => colors::STATUS_WARNING,
            crate::commands::InertialMode::Off => colors::STATUS_OFFLINE,
        };
        draw_text(
            &format!("Mode: {}", self.state.inertial_mode.as_str()),
            px,
            py,
            13.0,
            inertial_color,
        );
        py += 20.0;

        ui::draw_bar_with_label(
            px,
            py,
            w - 80.0,
            14.0,
            self.state.damping_factor,
            colors::SLIDER_FILL,
            "Damping",
            true,
        );
        py += 35.0;

        // Heading display
        draw_text("HEADING", px, py, 14.0, colors::TEXT_PRIMARY);
        py += 18.0;

        let (yaw, pitch, roll) = self.state.target_heading;
        draw_text(
            &format!("YAW:   {:>6.1}°", yaw),
            px,
            py,
            13.0,
            colors::TEXT_SECONDARY,
        );
        py += 16.0;
        draw_text(
            &format!("PITCH: {:>6.1}°", pitch),
            px,
            py,
            13.0,
            colors::TEXT_SECONDARY,
        );
        py += 16.0;
        draw_text(
            &format!("ROLL:  {:>6.1}°", roll),
            px,
            py,
            13.0,
            colors::TEXT_SECONDARY,
        );
        py += 30.0;

        // View toggle
        draw_text("VIEW MODE", px, py, 14.0, colors::TEXT_PRIMARY);
        py += 18.0;

        let views = [HelmView::Warp, HelmView::Navigation, HelmView::Diagnostics];
        for (i, view) in views.iter().enumerate() {
            let btn_x = px + i as f32 * 72.0;
            let active = self.state.ui_view == *view;
            ui::draw_button(btn_x, py, 68.0, 26.0, view.label(), active, false);
        }
        py += 40.0;

        // Frequency display
        draw_text("DRIVE FREQUENCY", px, py, 14.0, colors::TEXT_PRIMARY);
        py += 18.0;
        draw_text(
            &format!("{:.0} Hz", self.state.warp_status.drive_frequency_hz),
            px,
            py,
            16.0,
            colors::TEXT_PRIMARY,
        );
    }

    fn render_title_bar(&self, layout: &Layout) {
        // Title bar background
        draw_rectangle(
            0.0,
            0.0,
            layout.screen_w,
            32.0,
            Color::new(0.06, 0.06, 0.1, 1.0),
        );
        draw_line(
            0.0,
            32.0,
            layout.screen_w,
            32.0,
            1.0,
            colors::PANEL_BORDER,
        );

        // Title
        draw_text("SPOCK", 12.0, 22.0, 20.0, colors::TEXT_PRIMARY);
        draw_text(
            "LIGHT SHIP HELM CONTROLLER",
            80.0,
            22.0,
            14.0,
            colors::TEXT_DIM,
        );

        // Status summary
        let summary = self.state.status_summary();
        draw_text(
            &summary,
            layout.screen_w * 0.5 - 150.0,
            22.0,
            14.0,
            colors::TEXT_SECONDARY,
        );

        // Time and help
        let time_str = format!("T+{:.1}s", self.t);
        draw_text(
            &time_str,
            layout.screen_w - 100.0,
            22.0,
            14.0,
            colors::TEXT_DIM,
        );

        draw_text(
            "[H] HELP",
            layout.screen_w - 180.0,
            22.0,
            12.0,
            colors::TEXT_DIM,
        );

        if self.demo_mode {
            draw_text(
                "DEMO",
                layout.screen_w - 250.0,
                22.0,
                12.0,
                colors::STATUS_WARNING,
            );
        }

        if self.paused {
            draw_text(
                "PAUSED",
                layout.screen_w - 320.0,
                22.0,
                12.0,
                colors::STATUS_CRITICAL,
            );
        }
    }

    fn render_help(&self, layout: &Layout) {
        let w = 400.0;
        let h = 300.0;
        let x = (layout.screen_w - w) * 0.5;
        let y = (layout.screen_h - h) * 0.5;

        // Backdrop
        draw_rectangle(
            0.0,
            0.0,
            layout.screen_w,
            layout.screen_h,
            Color::new(0.0, 0.0, 0.0, 0.7),
        );

        draw_panel(x, y, w, h, Some("HELM CONTROLS"));

        let mut py = y + 50.0;
        let px = x + 20.0;
        let col2 = px + 120.0;

        let bindings = [
            ("SPACE", "Pause/Resume"),
            ("W", "Cycle warp mode"),
            ("E", "Emergency dump"),
            ("A/D", "Adjust ladder index"),
            ("Q/Z", "Adjust heading (yaw)"),
            ("I", "Cycle inertial mode"),
            ("V", "Cycle view mode"),
            ("H/F1", "Toggle help"),
            ("ESC", "Acknowledge alarms"),
        ];

        for (key, desc) in bindings {
            draw_text(key, px, py, 14.0, colors::TEXT_PRIMARY);
            draw_text(desc, col2, py, 14.0, colors::TEXT_SECONDARY);
            py += 22.0;
        }
    }

    /// Cleanup on exit
    pub fn shutdown(&mut self) {
        if let Some(ref mut bus) = self.bus {
            let _ = bus.send_offline();
        }
    }
}
