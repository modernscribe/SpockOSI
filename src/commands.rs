//! SPOCK Commands - Helm command schemas and builders
//!
//! This module defines all command types that the helm can send to controllers
//! via the HelmBus.

#![allow(dead_code)]

use crate::helm_bus::{FrameEnvelope, FrameKind, Role};
use serde::{Deserialize, Serialize};

// ═══════════════════════════════════════════════════════════════════════════════
// WARP MODE COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// Warp operating mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WarpMode {
    Idle,
    Spool,
    Align,
    Engage,
    EmergencyDump,
}

impl WarpMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            WarpMode::Idle => "idle",
            WarpMode::Spool => "spool",
            WarpMode::Align => "align",
            WarpMode::Engage => "engage",
            WarpMode::EmergencyDump => "emergency_dump",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            WarpMode::Idle => "IDLE",
            WarpMode::Spool => "SPOOL",
            WarpMode::Align => "ALIGN",
            WarpMode::Engage => "ENGAGE",
            WarpMode::EmergencyDump => "EMERGENCY",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            WarpMode::Idle => "Warp core offline - safe for maintenance",
            WarpMode::Spool => "Warp core energizing - building field coherence",
            WarpMode::Align => "Ladder alignment in progress - tuning resonance",
            WarpMode::Engage => "Warp drive engaged - bubble active",
            WarpMode::EmergencyDump => "Emergency shutdown - dumping field energy",
        }
    }

    /// Color for UI display (R, G, B)
    pub fn color(&self) -> (u8, u8, u8) {
        match self {
            WarpMode::Idle => (100, 100, 120),
            WarpMode::Spool => (255, 200, 80),
            WarpMode::Align => (80, 200, 255),
            WarpMode::Engage => (80, 255, 120),
            WarpMode::EmergencyDump => (255, 60, 60),
        }
    }
}

impl Default for WarpMode {
    fn default() -> Self {
        WarpMode::Idle
    }
}

/// Warp mode command payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WarpModeCommand {
    pub mode: WarpMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_drive_freq_hz: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_ladder_index: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_alignment_error: Option<f64>,
}

impl WarpModeCommand {
    pub fn new(mode: WarpMode) -> Self {
        Self {
            mode,
            target_drive_freq_hz: None,
            target_ladder_index: None,
            max_alignment_error: None,
        }
    }

    pub fn with_target_freq(mut self, freq: f64) -> Self {
        self.target_drive_freq_hz = Some(freq);
        self
    }

    pub fn with_ladder_index(mut self, idx: f64) -> Self {
        self.target_ladder_index = Some(idx);
        self
    }

    pub fn with_max_error(mut self, err: f64) -> Self {
        self.max_alignment_error = Some(err);
        self
    }

    pub fn to_frame(&self) -> FrameEnvelope {
        let payload = serde_json::to_value(self).unwrap_or_default();
        FrameEnvelope::new(
            Role::Helm,
            FrameKind::Command,
            "helm_ui",
            "warp_core",
            "helm.v1.command.warp_mode",
            payload,
        )
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// ATTITUDE COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// Reference frame for attitude commands
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttitudeFrame {
    Galactic,
    Local,
    Relative,
}

impl Default for AttitudeFrame {
    fn default() -> Self {
        AttitudeFrame::Local
    }
}

/// Heading in degrees (yaw, pitch, roll)
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub struct Heading {
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
}

impl Heading {
    pub fn new(yaw: f64, pitch: f64, roll: f64) -> Self {
        Self { yaw, pitch, roll }
    }

    pub fn normalize(&mut self) {
        self.yaw = normalize_angle(self.yaw);
        self.pitch = normalize_angle(self.pitch);
        self.roll = normalize_angle(self.roll);
    }
}

fn normalize_angle(angle: f64) -> f64 {
    let mut a = angle % 360.0;
    if a < 0.0 {
        a += 360.0;
    }
    a
}

/// Attitude command payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttitudeCommand {
    pub frame: AttitudeFrame,
    pub heading_deg: Heading,
    pub rate_limit_deg_per_s: f64,
}

impl AttitudeCommand {
    pub fn new(frame: AttitudeFrame, heading: Heading, rate_limit: f64) -> Self {
        Self {
            frame,
            heading_deg: heading,
            rate_limit_deg_per_s: rate_limit,
        }
    }

    pub fn to_frame(&self) -> FrameEnvelope {
        let payload = serde_json::to_value(self).unwrap_or_default();
        FrameEnvelope::new(
            Role::Helm,
            FrameKind::Command,
            "helm_ui",
            "attitude",
            "helm.v1.command.attitude",
            payload,
        )
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// INERTIAL DAMPER COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// Inertial damper mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InertialMode {
    Auto,
    Manual,
    Off,
}

impl Default for InertialMode {
    fn default() -> Self {
        InertialMode::Auto
    }
}

impl InertialMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            InertialMode::Auto => "AUTO",
            InertialMode::Manual => "MANUAL",
            InertialMode::Off => "OFF",
        }
    }
}

/// Inertial damper command payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InertialCommand {
    pub mode: InertialMode,
    pub damping_factor: f64,
    pub jerk_limit: f64,
}

impl InertialCommand {
    pub fn new(mode: InertialMode, damping: f64, jerk: f64) -> Self {
        Self {
            mode,
            damping_factor: damping.clamp(0.0, 1.0),
            jerk_limit: jerk.max(0.0),
        }
    }

    pub fn auto_default() -> Self {
        Self::new(InertialMode::Auto, 0.85, 10.0)
    }

    pub fn to_frame(&self) -> FrameEnvelope {
        let payload = serde_json::to_value(self).unwrap_or_default();
        FrameEnvelope::new(
            Role::Helm,
            FrameKind::Command,
            "helm_ui",
            "inertial_dampers",
            "helm.v1.command.inertial",
            payload,
        )
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// HELM VIEW COMMANDS (Internal)
// ═══════════════════════════════════════════════════════════════════════════════

/// Helm view mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HelmView {
    Warp,
    Navigation,
    Diagnostics,
}

impl Default for HelmView {
    fn default() -> Self {
        HelmView::Warp
    }
}

impl HelmView {
    pub fn label(&self) -> &'static str {
        match self {
            HelmView::Warp => "WARP",
            HelmView::Navigation => "NAV",
            HelmView::Diagnostics => "DIAG",
        }
    }
}

/// Helm mode command (internal, not forwarded)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelmModeCommand {
    pub view: HelmView,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
}

impl HelmModeCommand {
    pub fn new(view: HelmView) -> Self {
        Self { view, focus: None }
    }

    pub fn with_focus(mut self, controller: &str) -> Self {
        self.focus = Some(controller.to_string());
        self
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// COMMAND RECORD
// ═══════════════════════════════════════════════════════════════════════════════

/// Record of a sent command for history/audit
#[derive(Debug, Clone)]
pub struct CommandRecord {
    pub timestamp: String,
    pub target: String,
    pub schema: String,
    pub summary: String,
}

impl CommandRecord {
    pub fn from_frame(frame: &FrameEnvelope) -> Self {
        let summary = match frame.schema.as_str() {
            "helm.v1.command.warp_mode" => {
                if let Some(mode) = frame.payload.get("mode") {
                    format!("Warp mode → {}", mode)
                } else {
                    "Warp mode command".to_string()
                }
            }
            "helm.v1.command.attitude" => "Attitude adjustment".to_string(),
            "helm.v1.command.inertial" => "Inertial damper adjustment".to_string(),
            _ => frame.schema.clone(),
        };
        Self {
            timestamp: frame.ts.clone(),
            target: frame.target.clone(),
            schema: frame.schema.clone(),
            summary,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// SAFETY VALIDATION
// ═══════════════════════════════════════════════════════════════════════════════

/// Command validation result
#[derive(Debug)]
pub enum ValidationResult {
    Ok,
    Warning(String),
    Blocked(String),
}

/// Validate warp mode command against current state
pub fn validate_warp_command(
    cmd: &WarpModeCommand,
    stability_index: f64,
    closure_index: f64,
    glory_mode: &str,
    alignment_state: &str,
) -> ValidationResult {
    match cmd.mode {
        WarpMode::Engage => {
            if closure_index < 0.7 {
                return ValidationResult::Blocked(format!(
                    "Closure index {:.2} below 0.7 minimum",
                    closure_index
                ));
            }
            if stability_index < 0.7 {
                return ValidationResult::Blocked(format!(
                    "Stability index {:.2} below 0.7 minimum",
                    stability_index
                ));
            }
            if glory_mode == "glory_dormant" {
                return ValidationResult::Blocked("Glory not manifest - cannot engage".to_string());
            }
            if alignment_state == "ladder_detuned" {
                return ValidationResult::Warning(
                    "Ladder not locked - engage may be unstable".to_string(),
                );
            }
        }
        WarpMode::Align => {
            if stability_index < 0.5 {
                return ValidationResult::Warning(
                    "Low stability - alignment may take longer".to_string(),
                );
            }
        }
        WarpMode::Spool => {
            if stability_index > 0.9 && closure_index > 0.9 {
                return ValidationResult::Warning(
                    "Already at high coherence - spool may be unnecessary".to_string(),
                );
            }
        }
        _ => {}
    }

    // Validate frequency parameters if present
    if let Some(freq) = cmd.target_drive_freq_hz {
        if !freq.is_finite() || freq <= 0.0 {
            return ValidationResult::Blocked("Invalid drive frequency".to_string());
        }
    }

    ValidationResult::Ok
}

/// Clamp warp command parameters to safe ranges
pub fn clamp_warp_command(cmd: &mut WarpModeCommand, resonant_freq: f64) {
    // Clamp frequency to within 20% of resonance
    if let Some(ref mut freq) = cmd.target_drive_freq_hz {
        if resonant_freq > 0.0 {
            let min_freq = resonant_freq * 0.8;
            let max_freq = resonant_freq * 1.2;
            *freq = freq.clamp(min_freq, max_freq);
        }
    }

    // Clamp ladder index to reasonable range (0-200)
    if let Some(ref mut idx) = cmd.target_ladder_index {
        *idx = idx.clamp(0.0, 200.0);
    }

    // Clamp alignment error tolerance
    if let Some(ref mut err) = cmd.max_alignment_error {
        *err = err.clamp(0.001, 0.5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_warp_mode_command() {
        let cmd = WarpModeCommand::new(WarpMode::Spool)
            .with_target_freq(1_000_000.0)
            .with_ladder_index(67.0);
        assert_eq!(cmd.mode, WarpMode::Spool);
        assert_eq!(cmd.target_drive_freq_hz, Some(1_000_000.0));
    }

    #[test]
    fn test_engage_validation() {
        let cmd = WarpModeCommand::new(WarpMode::Engage);

        // Should block with low closure
        let result = validate_warp_command(&cmd, 0.9, 0.5, "glory_manifest", "ladder_locked");
        assert!(matches!(result, ValidationResult::Blocked(_)));

        // Should pass with good parameters
        let result = validate_warp_command(&cmd, 0.9, 0.9, "glory_manifest", "ladder_locked");
        assert!(matches!(result, ValidationResult::Ok));
    }

    #[test]
    fn test_heading_normalize() {
        let mut h = Heading::new(-90.0, 370.0, -380.0);
        h.normalize();
        assert!((h.yaw - 270.0).abs() < 0.001);
        assert!((h.pitch - 10.0).abs() < 0.001);
        assert!((h.roll - 340.0).abs() < 0.001);
    }
}
