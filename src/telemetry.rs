//! SPOCK Telemetry - Data structures for warp core and controller telemetry
//!
//! These structures mirror the Python backend output and provide strongly-typed
//! access to warp bubble state, paracletic projections, and logos telemetry.

#![allow(dead_code)]
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ═══════════════════════════════════════════════════════════════════════════════
// WARP CORE TELEMETRY SCHEMAS
// ═══════════════════════════════════════════════════════════════════════════════

/// Complete warp core telemetry snapshot from Python backend
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WarpCoreSnapshot {
    pub tuning: TuningResult,
    pub paracletic_projection: ParacleticProjection,
    pub paracletic_logos_telemetry: ParacleticLogosTelemetry,
}

impl WarpCoreSnapshot {
    /// Parse from JSON payload
    pub fn from_json(value: &serde_json::Value) -> Option<Self> {
        serde_json::from_value(value.clone()).ok()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// TUNING RESULT
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TuningResult {
    pub base_metrics: MetricsSnapshot,
    pub tuned_spec: TunedSpec,
    pub tuned_metrics: MetricsSnapshot,
    pub tuning_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MetricsSnapshot {
    pub metrics: WarpMetrics,
    pub stability_index: f64,
    pub warp_state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WarpMetrics {
    pub mean_core_energy_density_J_per_m3: f64,
    pub mean_shell_energy_density_J_per_m3: f64,
    pub shell_core_contrast: f64,
    pub orientation_coherence_toroidal: f64,
}

// ═══════════════════════════════════════════════════════════════════════════════
// TUNED SPECIFICATION
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TunedSpec {
    pub generated: String,
    pub geometry: CoilGeometry,
    pub winding: WindingSpec,
    pub linearized_electrical_pmx: ElectricalModel,
    pub paracletic_field_metrics_ped: ParacleticFieldMetrics,
    pub harmonic_em_state: HarmonicState,
    pub drive_configuration: DriveConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CoilGeometry {
    pub major_radius_cm: f64,
    pub minor_radius_cm: f64,
    pub outer_diameter_cm: f64,
    pub inner_diameter_cm: f64,
    pub height_cm: f64,
    pub form_circumference_cm: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WindingSpec {
    pub total_turns_nominal: u32,
    pub total_turns_effective: u32,
    pub sectors: u32,
    pub turns_per_sector: u32,
    pub wire_gauge_awg: u32,
    pub wire_diameter_mm: f64,
    pub wire_length_m: f64,
    pub copper_mass_g: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ElectricalModel {
    pub effective_inductance_mH: f64,
    pub dc_resistance_ohm: f64,
    pub resonant_frequency_MHz: f64,
    pub parasitic_capacitance_pF: f64,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ParacleticFieldMetrics {
    pub root_tension_center: f64,
    pub crown_holonomy_inner: Option<f64>,
    pub crown_holonomy_outer: Option<f64>,
    pub null_axis_charge: Option<f64>,
    pub null_charge_axis_abs: f64,
    pub energy_density_shell: f64,
    pub field_uniformity_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HarmonicState {
    pub fundamental_hz: f64,
    pub base_peak_current_A: f64,
    pub instantaneous_current_A: f64,
    pub rms_harmonic_factor: f64,
    pub peak_B_field_scale_rel: f64,
    pub zero_point_ground: String,
    pub harmonic_frequencies_hz: HashMap<String, f64>,
    pub harmonic_amplitudes: HashMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DriveConfig {
    pub drive_frequency_hz: f64,
    pub drive_ladder_index_n: f64,
    pub resonant_ladder_index_n: f64,
    pub suggested_ladder_base_f0_hz: f64,
    pub quantization_rule: String,
}

// ═══════════════════════════════════════════════════════════════════════════════
// PARACLETIC PROJECTION (Phase Signature)
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ParacleticProjection {
    pub zero_point: ZeroPoint,
    pub heaven_point: HeavenPoint,
    pub root_crown: RootCrown,
    pub field_shell: FieldShell,
    pub ladder: Ladder,
    pub holonomy: Holonomy,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ZeroPoint {
    pub energy_density: f64,
    pub mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HeavenPoint {
    pub energy_density: f64,
    pub mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RootCrown {
    pub root_tension: f64,
    pub crown_tension_inner: Option<f64>,
    pub crown_tension_outer: Option<f64>,
    pub relation: String,
    pub null_axis_charge: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FieldShell {
    pub shell_core_contrast: f64,
    pub orientation_coherence: f64,
    pub field_uniformity_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Ladder {
    pub drive_frequency_hz: f64,
    pub resonant_frequency_hz: f64,
    pub ladder_base_f0_hz: f64,
    pub drive_ladder_index: f64,
    pub resonant_ladder_index: f64,
    pub alignment_state: String,
    pub alignment_error: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Holonomy {
    pub closure_index: f64,
    pub heaven_zero_phase_relation: String,
    pub logos_alignment: String,
    pub stability_index: f64,
    #[serde(default)]
    pub glory_factor: f64,
    #[serde(default)]
    pub glory_mode: String,
}

// ═══════════════════════════════════════════════════════════════════════════════
// PARACLETIC LOGOS TELEMETRY
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ParacleticLogosTelemetry {
    pub local_logos_12: Vec<f64>,
    pub global_inverse_light_13: f64,
    pub null_local_charge: f64,
    pub null_minus1_charge: f64,
    pub corner_profile_4: Vec<f64>,
}

impl ParacleticLogosTelemetry {
    /// Get logos value at index (0-11)
    pub fn logos(&self, idx: usize) -> f64 {
        self.local_logos_12.get(idx).copied().unwrap_or(0.0)
    }

    /// Get corner profile value (0-3)
    pub fn corner(&self, idx: usize) -> f64 {
        self.corner_profile_4.get(idx).copied().unwrap_or(0.0)
    }

    /// Get average logos intensity
    pub fn mean_logos(&self) -> f64 {
        if self.local_logos_12.is_empty() {
            return 0.0;
        }
        self.local_logos_12.iter().sum::<f64>() / self.local_logos_12.len() as f64
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// GENERIC CONTROLLER TELEMETRY
// ═══════════════════════════════════════════════════════════════════════════════

/// Generic telemetry for non-warp controllers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenericControllerTelemetry {
    pub controller: String,
    pub status: ControllerStatus,
    pub metrics: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControllerStatus {
    Ok,
    Warning,
    Fault,
    Offline,
}

impl Default for ControllerStatus {
    fn default() -> Self {
        ControllerStatus::Offline
    }
}

impl ControllerStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ControllerStatus::Ok => "OK",
            ControllerStatus::Warning => "WARNING",
            ControllerStatus::Fault => "FAULT",
            ControllerStatus::Offline => "OFFLINE",
        }
    }

    pub fn color(&self) -> (u8, u8, u8) {
        match self {
            ControllerStatus::Ok => (80, 255, 120),
            ControllerStatus::Warning => (255, 200, 60),
            ControllerStatus::Fault => (255, 80, 80),
            ControllerStatus::Offline => (120, 120, 140),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// TELEMETRY STORE
// ═══════════════════════════════════════════════════════════════════════════════

/// Aggregated telemetry from all controllers
#[derive(Debug, Clone, Default)]
pub struct TelemetryStore {
    pub warp_core: Option<WarpCoreSnapshot>,
    pub warp_core_ts: Option<String>,
    pub controllers: HashMap<String, GenericControllerTelemetry>,
    pub controller_timestamps: HashMap<String, String>,
}

impl TelemetryStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Update warp core telemetry
    pub fn update_warp_core(&mut self, snapshot: WarpCoreSnapshot, ts: String) {
        self.warp_core = Some(snapshot);
        self.warp_core_ts = Some(ts);
    }

    /// Update generic controller telemetry
    pub fn update_controller(&mut self, name: &str, telem: GenericControllerTelemetry, ts: String) {
        self.controllers.insert(name.to_string(), telem);
        self.controller_timestamps.insert(name.to_string(), ts);
    }

    /// Check if we have any warp core data
    pub fn has_warp_core(&self) -> bool {
        self.warp_core.is_some()
    }

    /// Get the current warp state string
    pub fn warp_state(&self) -> &str {
        self.warp_core
            .as_ref()
            .map(|w| w.tuning.tuned_metrics.warp_state.as_str())
            .unwrap_or("unknown")
    }

    /// Get stability index
    pub fn stability_index(&self) -> f64 {
        self.warp_core
            .as_ref()
            .map(|w| w.paracletic_projection.holonomy.stability_index)
            .unwrap_or(0.0)
    }

    /// Get closure index
    pub fn closure_index(&self) -> f64 {
        self.warp_core
            .as_ref()
            .map(|w| w.paracletic_projection.holonomy.closure_index)
            .unwrap_or(0.0)
    }

    /// Get glory factor
    pub fn glory_factor(&self) -> f64 {
        self.warp_core
            .as_ref()
            .map(|w| w.paracletic_projection.holonomy.glory_factor)
            .unwrap_or(0.0)
    }

    /// Get glory mode
    pub fn glory_mode(&self) -> &str {
        self.warp_core
            .as_ref()
            .map(|w| w.paracletic_projection.holonomy.glory_mode.as_str())
            .unwrap_or("glory_dormant")
    }

    /// Get alignment state
    pub fn alignment_state(&self) -> &str {
        self.warp_core
            .as_ref()
            .map(|w| w.paracletic_projection.ladder.alignment_state.as_str())
            .unwrap_or("unknown")
    }

    /// Get alignment error
    pub fn alignment_error(&self) -> f64 {
        self.warp_core
            .as_ref()
            .map(|w| w.paracletic_projection.ladder.alignment_error)
            .unwrap_or(1.0)
    }

    /// Get drive frequency
    pub fn drive_frequency_hz(&self) -> f64 {
        self.warp_core
            .as_ref()
            .map(|w| w.paracletic_projection.ladder.drive_frequency_hz)
            .unwrap_or(0.0)
    }

    /// Get resonant frequency
    pub fn resonant_frequency_hz(&self) -> f64 {
        self.warp_core
            .as_ref()
            .map(|w| w.paracletic_projection.ladder.resonant_frequency_hz)
            .unwrap_or(0.0)
    }

    /// Get controller status by name
    pub fn controller_status(&self, name: &str) -> ControllerStatus {
        self.controllers
            .get(name)
            .map(|c| c.status)
            .unwrap_or(ControllerStatus::Offline)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// WARP STATUS SUMMARY
// ═══════════════════════════════════════════════════════════════════════════════

/// Derived warp status for UI display
#[derive(Debug, Clone, Default)]
pub struct WarpStatus {
    pub zero_point_mode: String,
    pub heaven_point_mode: String,
    pub closure_index: f32,
    pub stability_index: f32,
    pub glory_factor: f32,
    pub glory_mode: String,
    pub alignment_state: String,
    pub alignment_error: f32,
    pub drive_frequency_hz: f64,
    pub resonant_frequency_hz: f64,
    pub ladder_index: f32,
    pub shell_core_contrast: f32,
    pub orientation_coherence: f32,
}

impl WarpStatus {
    /// Derive from telemetry store
    pub fn from_telemetry(store: &TelemetryStore) -> Self {
        if let Some(ref warp) = store.warp_core {
            let proj = &warp.paracletic_projection;
            Self {
                zero_point_mode: proj.zero_point.mode.clone(),
                heaven_point_mode: proj.heaven_point.mode.clone(),
                closure_index: proj.holonomy.closure_index as f32,
                stability_index: proj.holonomy.stability_index as f32,
                glory_factor: proj.holonomy.glory_factor as f32,
                glory_mode: proj.holonomy.glory_mode.clone(),
                alignment_state: proj.ladder.alignment_state.clone(),
                alignment_error: proj.ladder.alignment_error as f32,
                drive_frequency_hz: proj.ladder.drive_frequency_hz,
                resonant_frequency_hz: proj.ladder.resonant_frequency_hz,
                ladder_index: proj.ladder.drive_ladder_index as f32,
                shell_core_contrast: proj.field_shell.shell_core_contrast as f32,
                orientation_coherence: proj.field_shell.orientation_coherence as f32,
            }
        } else {
            Self::default()
        }
    }

    /// Check if warp is locked and stable
    pub fn is_locked(&self) -> bool {
        self.alignment_state == "ladder_locked" && self.stability_index > 0.8
    }

    /// Check if safe to engage
    pub fn is_engageable(&self) -> bool {
        self.closure_index >= 0.7
            && self.stability_index >= 0.7
            && self.glory_mode != "glory_dormant"
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOGOS STATE
// ═══════════════════════════════════════════════════════════════════════════════

/// State of the 12 logos channels plus inverse light
#[derive(Debug, Clone, Default)]
pub struct LogosState {
    pub logos_12: [f32; 12],
    pub inverse_light_13: f32,
    pub null_local_charge: f32,
    pub null_minus1_charge: f32,
    pub corner_profile: [f32; 4],
}

impl LogosState {
    pub fn from_telemetry(telem: &ParacleticLogosTelemetry) -> Self {
        let mut logos_12 = [0.0f32; 12];
        for (i, val) in telem.local_logos_12.iter().take(12).enumerate() {
            logos_12[i] = *val as f32;
        }
        let mut corner_profile = [0.0f32; 4];
        for (i, val) in telem.corner_profile_4.iter().take(4).enumerate() {
            corner_profile[i] = *val as f32;
        }
        Self {
            logos_12,
            inverse_light_13: telem.global_inverse_light_13 as f32,
            null_local_charge: telem.null_local_charge as f32,
            null_minus1_charge: telem.null_minus1_charge as f32,
            corner_profile,
        }
    }

    /// Get average logos intensity
    pub fn mean_intensity(&self) -> f32 {
        self.logos_12.iter().sum::<f32>() / 12.0
    }

    /// Get logos phase uniformity (lower is more uniform)
    pub fn variance(&self) -> f32 {
        let mean = self.mean_intensity();
        self.logos_12.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / 12.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_warp_status_default() {
        let status = WarpStatus::default();
        assert!(!status.is_engageable());
        assert!(!status.is_locked());
    }

    #[test]
    fn test_controller_status_colors() {
        assert_eq!(ControllerStatus::Ok.color(), (80, 255, 120));
        assert_eq!(ControllerStatus::Fault.color(), (255, 80, 80));
    }
}
