//! SPOCK State - Helm state machine, mode transitions, and alarm management
//!
//! This module implements the core state machine for the helm controller,
//! including mode transitions, safety interlocks, and alarm handling.

#![allow(dead_code)]

use crate::commands::{HelmView, InertialMode, WarpMode};
use crate::telemetry::{ControllerStatus, LogosState, TelemetryStore, WarpStatus};
use std::collections::VecDeque;

// ═══════════════════════════════════════════════════════════════════════════════
// HELM MODE
// ═══════════════════════════════════════════════════════════════════════════════

/// Overall helm operating mode (derived from warp mode + controller states)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelmMode {
    Idle,
    Spooling,
    Aligning,
    Engaged,
    EmergencyDump,
}

impl Default for HelmMode {
    fn default() -> Self {
        HelmMode::Idle
    }
}

impl HelmMode {
    pub fn from_warp_mode(mode: WarpMode) -> Self {
        match mode {
            WarpMode::Idle => HelmMode::Idle,
            WarpMode::Spool => HelmMode::Spooling,
            WarpMode::Align => HelmMode::Aligning,
            WarpMode::Engage => HelmMode::Engaged,
            WarpMode::EmergencyDump => HelmMode::EmergencyDump,
        }
    }

    pub fn to_warp_mode(&self) -> WarpMode {
        match self {
            HelmMode::Idle => WarpMode::Idle,
            HelmMode::Spooling => WarpMode::Spool,
            HelmMode::Aligning => WarpMode::Align,
            HelmMode::Engaged => WarpMode::Engage,
            HelmMode::EmergencyDump => WarpMode::EmergencyDump,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            HelmMode::Idle => "IDLE",
            HelmMode::Spooling => "SPOOLING",
            HelmMode::Aligning => "ALIGNING",
            HelmMode::Engaged => "ENGAGED",
            HelmMode::EmergencyDump => "EMERGENCY",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            HelmMode::Idle => "Warp core offline - systems in standby",
            HelmMode::Spooling => "Warp core energizing - building coherent field",
            HelmMode::Aligning => "Tuning ladder resonance - preparing for engagement",
            HelmMode::Engaged => "Warp bubble active - FTL travel mode",
            HelmMode::EmergencyDump => "EMERGENCY - Dumping field energy",
        }
    }

    pub fn color(&self) -> (u8, u8, u8) {
        match self {
            HelmMode::Idle => (100, 100, 130),
            HelmMode::Spooling => (255, 200, 80),
            HelmMode::Aligning => (80, 180, 255),
            HelmMode::Engaged => (80, 255, 120),
            HelmMode::EmergencyDump => (255, 60, 60),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// ALARMS
// ═══════════════════════════════════════════════════════════════════════════════

/// Alarm severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AlarmSeverity {
    Info,
    Warning,
    Critical,
}

impl AlarmSeverity {
    pub fn color(&self) -> (u8, u8, u8) {
        match self {
            AlarmSeverity::Info => (100, 180, 255),
            AlarmSeverity::Warning => (255, 200, 60),
            AlarmSeverity::Critical => (255, 80, 80),
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            AlarmSeverity::Info => "INFO",
            AlarmSeverity::Warning => "WARN",
            AlarmSeverity::Critical => "CRIT",
        }
    }
}

/// An active alarm
#[derive(Debug, Clone)]
pub struct HelmAlarm {
    pub id: u32,
    pub severity: AlarmSeverity,
    pub source: String,
    pub message: String,
    pub timestamp: String,
    pub acknowledged: bool,
}

impl HelmAlarm {
    pub fn new(id: u32, severity: AlarmSeverity, source: &str, message: &str) -> Self {
        Self {
            id,
            severity,
            source: source.to_string(),
            message: message.to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            acknowledged: false,
        }
    }

    pub fn critical(id: u32, source: &str, message: &str) -> Self {
        Self::new(id, AlarmSeverity::Critical, source, message)
    }

    pub fn warning(id: u32, source: &str, message: &str) -> Self {
        Self::new(id, AlarmSeverity::Warning, source, message)
    }

    pub fn info(id: u32, source: &str, message: &str) -> Self {
        Self::new(id, AlarmSeverity::Info, source, message)
    }
}

/// Alarm manager
#[derive(Debug, Default)]
pub struct AlarmManager {
    alarms: Vec<HelmAlarm>,
    next_id: u32,
    max_alarms: usize,
}

impl AlarmManager {
    pub fn new(max_alarms: usize) -> Self {
        Self {
            alarms: Vec::with_capacity(max_alarms),
            next_id: 1,
            max_alarms,
        }
    }

    pub fn raise(&mut self, severity: AlarmSeverity, source: &str, message: &str) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let alarm = HelmAlarm::new(id, severity, source, message);
        self.alarms.push(alarm);

        // Trim old alarms if over limit
        while self.alarms.len() > self.max_alarms {
            self.alarms.remove(0);
        }

        id
    }

    pub fn raise_critical(&mut self, source: &str, message: &str) -> u32 {
        self.raise(AlarmSeverity::Critical, source, message)
    }

    pub fn raise_warning(&mut self, source: &str, message: &str) -> u32 {
        self.raise(AlarmSeverity::Warning, source, message)
    }

    pub fn raise_info(&mut self, source: &str, message: &str) -> u32 {
        self.raise(AlarmSeverity::Info, source, message)
    }

    pub fn acknowledge(&mut self, id: u32) {
        if let Some(alarm) = self.alarms.iter_mut().find(|a| a.id == id) {
            alarm.acknowledged = true;
        }
    }

    pub fn acknowledge_all(&mut self) {
        for alarm in &mut self.alarms {
            alarm.acknowledged = true;
        }
    }

    pub fn clear_acknowledged(&mut self) {
        self.alarms.retain(|a| !a.acknowledged);
    }

    pub fn clear_all(&mut self) {
        self.alarms.clear();
    }

    pub fn active(&self) -> impl Iterator<Item = &HelmAlarm> {
        self.alarms.iter().filter(|a| !a.acknowledged)
    }

    pub fn all(&self) -> &[HelmAlarm] {
        &self.alarms
    }

    pub fn has_critical(&self) -> bool {
        self.alarms
            .iter()
            .any(|a| a.severity == AlarmSeverity::Critical && !a.acknowledged)
    }

    pub fn has_warnings(&self) -> bool {
        self.alarms
            .iter()
            .any(|a| a.severity == AlarmSeverity::Warning && !a.acknowledged)
    }

    pub fn count_active(&self) -> usize {
        self.alarms.iter().filter(|a| !a.acknowledged).count()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// HELM STATE
// ═══════════════════════════════════════════════════════════════════════════════

/// Complete helm state
pub struct HelmState {
    // Operating mode
    pub mode: HelmMode,
    pub requested_mode: Option<HelmMode>,

    // Derived status from telemetry
    pub warp_status: WarpStatus,
    pub logos_state: LogosState,

    // Controller statuses
    pub attitude_status: ControllerStatus,
    pub inertial_status: ControllerStatus,
    pub inertial_mode: InertialMode,
    pub damping_factor: f32,

    // Telemetry
    pub telemetry: TelemetryStore,

    // Command history
    pub command_history: VecDeque<String>,
    pub command_history_max: usize,

    // Alarms
    pub alarms: AlarmManager,

    // UI state
    pub ui_view: HelmView,
    pub selected_controller: Option<String>,

    // Timing
    pub last_warp_telemetry_time: f64,
    pub telemetry_timeout_s: f64,
    pub startup_time: f64,

    // Target parameters for helm controls
    pub target_ladder_index: f32,
    pub target_heading: (f32, f32, f32), // yaw, pitch, roll
}

impl Default for HelmState {
    fn default() -> Self {
        Self {
            mode: HelmMode::Idle,
            requested_mode: None,
            warp_status: WarpStatus::default(),
            logos_state: LogosState::default(),
            attitude_status: ControllerStatus::Offline,
            inertial_status: ControllerStatus::Offline,
            inertial_mode: InertialMode::Auto,
            damping_factor: 0.85,
            telemetry: TelemetryStore::new(),
            command_history: VecDeque::with_capacity(50),
            command_history_max: 50,
            alarms: AlarmManager::new(100),
            ui_view: HelmView::Warp,
            selected_controller: None,
            last_warp_telemetry_time: 0.0,
            telemetry_timeout_s: 5.0,
            startup_time: 0.0,
            target_ladder_index: 67.0,
            target_heading: (0.0, 0.0, 0.0),
        }
    }
}

impl HelmState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Update derived state from telemetry
    pub fn update_from_telemetry(&mut self) {
        self.warp_status = WarpStatus::from_telemetry(&self.telemetry);

        if let Some(ref warp) = self.telemetry.warp_core {
            self.logos_state = LogosState::from_telemetry(&warp.paracletic_logos_telemetry);
        }

        // Update controller statuses
        self.attitude_status = self.telemetry.controller_status("attitude");
        self.inertial_status = self.telemetry.controller_status("inertial_dampers");
    }

    /// Run alarm rules based on current state
    pub fn check_alarms(&mut self) {
        let ws = &self.warp_status;

        // Check warp shell stability
        if ws.closure_index < 0.3 && self.mode != HelmMode::Idle {
            self.alarms
                .raise_critical("warp_core", "Warp shell unstable - closure index critical");
        } else if ws.closure_index < 0.5 && self.mode == HelmMode::Engaged {
            self.alarms
                .raise_warning("warp_core", "Warp shell degrading - closure index low");
        }

        // Check stability index
        if ws.stability_index < 0.5 && self.mode != HelmMode::Idle {
            self.alarms
                .raise_warning("warp_core", "Field stability below nominal");
        }

        // Check glory mode
        if ws.glory_mode == "glory_dormant" && self.mode == HelmMode::Engaged {
            self.alarms
                .raise_critical("warp_core", "Glory collapsed during engagement");
        }

        // Check ladder alignment
        if ws.alignment_state == "ladder_detuned" && self.mode == HelmMode::Aligning {
            self.alarms.raise_info("warp_core", "Ladder alignment in progress");
        }
    }

    /// Check if mode transition is allowed
    pub fn can_transition_to(&self, target: HelmMode) -> Result<(), String> {
        match (self.mode, target) {
            // Always allow emergency dump
            (_, HelmMode::EmergencyDump) => Ok(()),

            // Always allow return to idle
            (_, HelmMode::Idle) => Ok(()),

            // Idle -> Spooling
            (HelmMode::Idle, HelmMode::Spooling) => Ok(()),

            // Spooling -> Aligning requires minimum stability
            (HelmMode::Spooling, HelmMode::Aligning) => {
                if self.warp_status.stability_index > 0.6 {
                    Ok(())
                } else {
                    Err(format!(
                        "Stability index {:.2} below 0.6 threshold",
                        self.warp_status.stability_index
                    ))
                }
            }

            // Aligning -> Engaged requires full checks
            (HelmMode::Aligning, HelmMode::Engaged) => {
                if self.warp_status.stability_index < 0.7 {
                    return Err(format!(
                        "Stability index {:.2} below 0.7 threshold",
                        self.warp_status.stability_index
                    ));
                }
                if self.warp_status.closure_index < 0.7 {
                    return Err(format!(
                        "Closure index {:.2} below 0.7 threshold",
                        self.warp_status.closure_index
                    ));
                }
                if self.warp_status.alignment_state == "ladder_detuned" {
                    return Err("Ladder not locked - cannot engage".to_string());
                }
                if self.warp_status.glory_mode == "glory_dormant" {
                    return Err("Glory not manifest - cannot engage".to_string());
                }
                Ok(())
            }

            // Direct jumps not allowed
            (from, to) => Err(format!(
                "Cannot transition directly from {:?} to {:?}",
                from, to
            )),
        }
    }

    /// Attempt to transition to a new mode
    pub fn request_mode(&mut self, target: HelmMode) -> Result<(), String> {
        let result = self.can_transition_to(target);
        if result.is_ok() {
            self.requested_mode = Some(target);
            self.add_command(format!("Mode request: {:?}", target));
        }
        result
    }

    /// Apply mode transition (called after command sent)
    pub fn apply_mode_transition(&mut self, target: HelmMode) {
        self.mode = target;
        self.requested_mode = None;
        self.add_command(format!("Mode changed to: {:?}", target));
    }

    /// Add command to history
    pub fn add_command(&mut self, cmd: String) {
        self.command_history.push_back(cmd);
        while self.command_history.len() > self.command_history_max {
            self.command_history.pop_front();
        }
    }

    /// Check if telemetry has timed out
    pub fn is_telemetry_timeout(&self, current_time: f64) -> bool {
        if self.last_warp_telemetry_time == 0.0 {
            // Grace period at startup
            return current_time - self.startup_time > self.telemetry_timeout_s;
        }
        current_time - self.last_warp_telemetry_time > self.telemetry_timeout_s
    }

    /// Update target ladder index with clamping
    pub fn adjust_ladder_index(&mut self, delta: f32) {
        self.target_ladder_index = (self.target_ladder_index + delta).clamp(0.0, 200.0);
    }

    /// Update target heading
    pub fn adjust_heading(&mut self, yaw_delta: f32, pitch_delta: f32, roll_delta: f32) {
        self.target_heading.0 = (self.target_heading.0 + yaw_delta) % 360.0;
        self.target_heading.1 = (self.target_heading.1 + pitch_delta).clamp(-90.0, 90.0);
        self.target_heading.2 = (self.target_heading.2 + roll_delta) % 360.0;
    }

    /// Cycle inertial mode
    pub fn cycle_inertial_mode(&mut self) {
        self.inertial_mode = match self.inertial_mode {
            InertialMode::Auto => InertialMode::Manual,
            InertialMode::Manual => InertialMode::Off,
            InertialMode::Off => InertialMode::Auto,
        };
    }

    /// Adjust damping factor
    pub fn adjust_damping(&mut self, delta: f32) {
        self.damping_factor = (self.damping_factor + delta).clamp(0.0, 1.0);
    }

    /// Cycle UI view
    pub fn cycle_view(&mut self) {
        self.ui_view = match self.ui_view {
            HelmView::Warp => HelmView::Navigation,
            HelmView::Navigation => HelmView::Diagnostics,
            HelmView::Diagnostics => HelmView::Warp,
        };
    }

    /// Get summary string for display
    pub fn status_summary(&self) -> String {
        format!(
            "{} | Stab: {:.1}% | Close: {:.1}% | Glory: {}",
            self.mode.label(),
            self.warp_status.stability_index * 100.0,
            self.warp_status.closure_index * 100.0,
            self.warp_status.glory_mode
        )
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// MODE TRANSITION TABLE
// ═══════════════════════════════════════════════════════════════════════════════

/// Get all valid transitions from a given mode
pub fn valid_transitions(from: HelmMode) -> Vec<HelmMode> {
    match from {
        HelmMode::Idle => vec![HelmMode::Spooling, HelmMode::EmergencyDump],
        HelmMode::Spooling => vec![HelmMode::Idle, HelmMode::Aligning, HelmMode::EmergencyDump],
        HelmMode::Aligning => vec![
            HelmMode::Idle,
            HelmMode::Spooling,
            HelmMode::Engaged,
            HelmMode::EmergencyDump,
        ],
        HelmMode::Engaged => vec![HelmMode::Idle, HelmMode::Aligning, HelmMode::EmergencyDump],
        HelmMode::EmergencyDump => vec![HelmMode::Idle],
    }
}

/// Check if automatic transition should occur based on telemetry
pub fn check_auto_transition(state: &HelmState) -> Option<HelmMode> {
    match state.mode {
        HelmMode::Spooling => {
            // Auto-transition to Aligning when stability threshold reached
            if state.warp_status.stability_index > 0.6 {
                Some(HelmMode::Aligning)
            } else {
                None
            }
        }
        HelmMode::Engaged => {
            // Auto-transition to Emergency if critical failure
            if state.warp_status.closure_index < 0.3 || state.warp_status.stability_index < 0.3 {
                Some(HelmMode::EmergencyDump)
            } else {
                None
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mode_transitions() {
        let mut state = HelmState::new();

        // Should allow idle -> spooling
        assert!(state.can_transition_to(HelmMode::Spooling).is_ok());

        // Should not allow idle -> engaged
        assert!(state.can_transition_to(HelmMode::Engaged).is_err());

        // Should always allow emergency dump
        assert!(state.can_transition_to(HelmMode::EmergencyDump).is_ok());
    }

    #[test]
    fn test_alarm_manager() {
        let mut alarms = AlarmManager::new(10);
        let id = alarms.raise_critical("test", "Test alarm");
        assert!(alarms.has_critical());

        alarms.acknowledge(id);
        assert!(!alarms.has_critical());
    }

    #[test]
    fn test_ladder_index_clamping() {
        let mut state = HelmState::new();
        state.target_ladder_index = 190.0;
        state.adjust_ladder_index(20.0);
        assert_eq!(state.target_ladder_index, 200.0);

        state.adjust_ladder_index(-250.0);
        assert_eq!(state.target_ladder_index, 0.0);
    }
}
