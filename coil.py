import math
import json
import time
from dataclasses import dataclass
from typing import Dict, Any, List

import numpy as np


@dataclass
class CoilGeometry:
    R_m: float
    r_m: float

    @property
    def outer_diameter_m(self) -> float:
        return 2.0 * (self.R_m + self.r_m)

    @property
    def inner_diameter_m(self) -> float:
        return 2.0 * (self.R_m - self.r_m)

    @property
    def height_m(self) -> float:
        return 2.0 * self.r_m

    @property
    def form_circumference_m(self) -> float:
        return 2.0 * math.pi * self.R_m


@dataclass
class WindingSpec:
    sectors: int
    turns_per_sector: int
    total_turns_override: int
    wire_diam_mm: float
    wire_length_override_m: float
    copper_mass_override_g: float

    @property
    def total_turns_nominal(self) -> int:
        return self.sectors * self.turns_per_sector


@dataclass
class ElectricalModel:
    inductance_H: float
    dc_resistance_ohm: float
    parasitic_C_pf: float

    @property
    def resonant_freq_hz(self) -> float:
        C = self.parasitic_C_pf * 1e-12
        return 1.0 / (2.0 * math.pi * math.sqrt(self.inductance_H * C))


@dataclass
class HarmonicState:
    f0_hz: float
    base_peak_current_A: float
    instantaneous_current_A: float
    rms_harmonic_factor: float
    peak_B_scale_rel: float
    zero_point_description: str
    H1_amp: float
    H2_amp: float
    H3_amp: float
    H4_amp: float
    H5_amp: float
    H6_amp: float

    @property
    def harmonic_freqs_hz(self) -> Dict[str, float]:
        return {
            "H1_2f0": 2.0 * self.f0_hz,
            "H2_3f0": 3.0 * self.f0_hz,
            "H3_4f0": 4.0 * self.f0_hz,
            "H4_5f0": 5.0 * self.f0_hz,
            "H5_6f0": 6.0 * self.f0_hz,
            "H6_7f0": 7.0 * self.f0_hz,
        }

    @property
    def amplitudes(self) -> Dict[str, float]:
        return {
            "H1": self.H1_amp,
            "H2": self.H2_amp,
            "H3": self.H3_amp,
            "H4": self.H4_amp,
            "H5": self.H5_amp,
            "H6": self.H6_amp,
        }


@dataclass
class DriveConfig:
    drive_freq_hz: float
    drive_ladder_index: float
    resonant_ladder_index: float
    ladder_base_f0_hz: float

    @property
    def quantization_rule(self) -> str:
        return "f = f0 * 2^(n/12)"


@dataclass
class ParacleticMetrics:
    root_tension_center: float
    crown_holonomy_inner: float
    crown_holonomy_outer: float
    null_charge_axis_local: float
    energy_density_shell: float
    field_uniformity_percent: float
    glory_factor: float


@dataclass
class ParacleticToroidSpec:
    generated_iso_timestamp: str
    geometry: CoilGeometry
    winding: WindingSpec
    electrical: ElectricalModel
    harmonics: HarmonicState
    drive: DriveConfig
    ped: ParacleticMetrics

    def to_dict(self) -> Dict[str, Any]:
        geom = self.geometry
        wind = self.winding
        elec = self.electrical
        harm = self.harmonics
        drive = self.drive
        ped = self.ped
        return {
            "generated": self.generated_iso_timestamp,
            "geometry": {
                "major_radius_cm": round(geom.R_m * 100.0, 2),
                "minor_radius_cm": round(geom.r_m * 100.0, 2),
                "outer_diameter_cm": round(geom.outer_diameter_m * 100.0, 2),
                "inner_diameter_cm": round(geom.inner_diameter_m * 100.0, 2),
                "height_cm": round(geom.height_m * 100.0, 2),
                "form_circumference_cm": round(geom.form_circumference_m * 100.0, 2),
            },
            "winding": {
                "total_turns_nominal": wind.total_turns_nominal,
                "total_turns_effective": wind.total_turns_override,
                "sectors": wind.sectors,
                "turns_per_sector": wind.turns_per_sector,
                "wire_gauge_awg": 20,
                "wire_diameter_mm": wind.wire_diam_mm,
                "wire_length_m": round(wind.wire_length_override_m, 2),
                "copper_mass_g": round(wind.copper_mass_override_g, 1),
            },
            "linearized_electrical_pmx": {
                "effective_inductance_mH": round(elec.inductance_H * 1e3, 3),
                "dc_resistance_ohm": round(elec.dc_resistance_ohm, 3),
                "resonant_frequency_MHz": round(elec.resonant_freq_hz / 1e6, 3),
                "parasitic_capacitance_pF": elec.parasitic_C_pf,
                "note": "10 pF parasitic, interpreted as a Paracletic eigenmode",
            },
            "paracletic_field_metrics_ped": {
                "root_tension_center": ped.root_tension_center,
                "crown_holonomy_inner": ped.crown_holonomy_inner,
                "crown_holonomy_outer": ped.crown_holonomy_outer,
                "null_charge_axis_local": ped.null_charge_axis_local,
                "energy_density_shell": ped.energy_density_shell,
                "field_uniformity_percent": ped.field_uniformity_percent,
                "glory_factor": ped.glory_factor,
            },
            "harmonic_em_state": {
                "fundamental_hz": harm.f0_hz,
                "base_peak_current_A": harm.base_peak_current_A,
                "instantaneous_current_A": harm.instantaneous_current_A,
                "rms_harmonic_factor": harm.rms_harmonic_factor,
                "peak_B_field_scale_rel": harm.peak_B_scale_rel,
                "zero_point_ground": harm.zero_point_description,
                "harmonic_frequencies_hz": harm.harmonic_freqs_hz,
                "harmonic_amplitudes": harm.amplitudes,
            },
            "drive_configuration": {
                "drive_frequency_hz": drive.drive_freq_hz,
                "drive_ladder_index_n": drive.drive_ladder_index,
                "resonant_ladder_index_n": drive.resonant_ladder_index,
                "suggested_ladder_base_f0_hz": drive.ladder_base_f0_hz,
                "quantization_rule": drive.quantization_rule,
            },
        }


@dataclass
class SimulationConfig:
    grid_radius_m: float = 0.15
    grid_half_height_m: float = 0.06
    grid_points_radial: int = 64
    grid_points_angular: int = 128
    grid_points_z: int = 48
    core_radius_m: float = 0.01
    core_half_height_m: float = 0.01
    shell_inner_radius_m: float = 0.03
    shell_outer_radius_m: float = 0.07
    shell_half_height_m: float = 0.025


class WarpBubbleSimulator:
    MU0 = 4.0 * math.pi * 1e-7

    def __init__(self, sim_cfg: SimulationConfig) -> None:
        self.cfg = sim_cfg

    def _build_grid_cylindrical(self) -> Dict[str, np.ndarray]:
        R_max = self.cfg.grid_radius_m
        Z_max = self.cfg.grid_half_height_m
        rho = np.linspace(0.0, R_max, self.cfg.grid_points_radial)
        phi = np.linspace(0.0, 2.0 * math.pi, self.cfg.grid_points_angular, endpoint=False)
        z = np.linspace(-Z_max, Z_max, self.cfg.grid_points_z)
        rho_grid, phi_grid, z_grid = np.meshgrid(rho, phi, z, indexing="ij")
        x_grid = rho_grid * np.cos(phi_grid)
        y_grid = rho_grid * np.sin(phi_grid)
        return {
            "rho": rho_grid,
            "phi": phi_grid,
            "z": z_grid,
            "x": x_grid,
            "y": y_grid,
        }

    def _toroidal_B_field_snapshot(self, spec: ParacleticToroidSpec, grid: Dict[str, np.ndarray]) -> Dict[str, np.ndarray]:
        geom = spec.geometry
        wind = spec.winding
        harm = spec.harmonics
        rho = grid["rho"]
        phi = grid["phi"]
        z = grid["z"]
        Rm = geom.R_m
        rm = geom.r_m
        N = wind.total_turns_override
        I = harm.instantaneous_current_A
        radial_offset = np.sqrt((rho - Rm) ** 2 + z ** 2)
        inside_mask = radial_offset <= rm
        B_mag = np.zeros_like(rho, dtype=float)
        B0 = (self.MU0 * N * I) / (2.0 * math.pi * Rm)
        profile = np.exp(-0.5 * (radial_offset / rm) ** 2)
        B_mag[inside_mask] = B0 * profile[inside_mask]
        Bx = -B_mag * np.sin(phi)
        By = B_mag * np.cos(phi)
        Bz = np.zeros_like(Bx)
        return {
            "Bx": Bx,
            "By": By,
            "Bz": Bz,
            "inside_mask": inside_mask,
        }

    def _energy_density(self, B: Dict[str, np.ndarray]) -> np.ndarray:
        Bx = B["Bx"]
        By = B["By"]
        Bz = B["Bz"]
        B2 = Bx * Bx + By * By + Bz * Bz
        return B2 / (2.0 * self.MU0)

    def _warp_metrics(self, grid: Dict[str, np.ndarray], B: Dict[str, np.ndarray], u: np.ndarray) -> Dict[str, float]:
        rho = grid["rho"]
        phi = grid["phi"]
        z = grid["z"]
        core_mask = (rho <= self.cfg.core_radius_m) & (np.abs(z) <= self.cfg.core_half_height_m)
        shell_mask = (
            (rho >= self.cfg.shell_inner_radius_m)
            & (rho <= self.cfg.shell_outer_radius_m)
            & (np.abs(z) <= self.cfg.shell_half_height_m)
        )
        core_u = u[core_mask]
        shell_u = u[shell_mask]
        mean_core_u = float(core_u.mean()) if core_u.size > 0 else 0.0
        mean_shell_u = float(shell_u.mean()) if shell_u.size > 0 else 0.0
        contrast = mean_shell_u / mean_core_u if mean_core_u > 0.0 else float("inf")
        Bx = B["Bx"]
        By = B["By"]
        Bz = B["Bz"]
        Bx_shell = Bx[shell_mask]
        By_shell = By[shell_mask]
        Bz_shell = Bz[shell_mask]
        phi_shell = phi[shell_mask]
        B_mag_shell = np.sqrt(Bx_shell * Bx_shell + By_shell * By_shell + Bz_shell * Bz_shell)
        nonzero = B_mag_shell > 0.0
        if np.count_nonzero(nonzero) == 0:
            orientation_local = 0.0
        else:
            e_phi_x = -np.sin(phi_shell[nonzero])
            e_phi_y = np.cos(phi_shell[nonzero])
            e_phi_z = np.zeros_like(e_phi_x)
            dot = (
                Bx_shell[nonzero] * e_phi_x
                + By_shell[nonzero] * e_phi_y
                + Bz_shell[nonzero] * e_phi_z
            )
            cos_theta = dot / B_mag_shell[nonzero]
            cos_theta = np.clip(cos_theta, -1.0, 1.0)
            orientation_local = float(cos_theta.mean())
        return {
            "mean_core_energy_density_J_per_m3": mean_core_u,
            "mean_shell_energy_density_J_per_m3": mean_shell_u,
            "shell_core_contrast": contrast,
            "orientation_coherence_toroidal": orientation_local,
        }

    def single_snapshot(self, spec: ParacleticToroidSpec) -> Dict[str, float]:
        grid = self._build_grid_cylindrical()
        B = self._toroidal_B_field_snapshot(spec, grid)
        u = self._energy_density(B)
        return self._warp_metrics(grid, B, u)

    def stability_index(self, spec: ParacleticToroidSpec, base_metrics: Dict[str, float]) -> float:
        geom = spec.geometry
        perturbed_plus = CoilGeometry(R_m=geom.R_m * 1.01, r_m=geom.r_m * 1.01)
        perturbed_minus = CoilGeometry(R_m=geom.R_m * 0.99, r_m=geom.r_m * 0.99)
        spec_plus = ParacleticToroidSpec(
            generated_iso_timestamp=spec.generated_iso_timestamp,
            geometry=perturbed_plus,
            winding=spec.winding,
            electrical=spec.electrical,
            harmonics=spec.harmonics,
            drive=spec.drive,
            ped=spec.ped,
        )
        spec_minus = ParacleticToroidSpec(
            generated_iso_timestamp=spec.generated_iso_timestamp,
            geometry=perturbed_minus,
            winding=spec.winding,
            electrical=spec.electrical,
            harmonics=spec.harmonics,
            drive=spec.drive,
            ped=spec.ped,
        )
        m_plus = self.single_snapshot(spec_plus)
        m_minus = self.single_snapshot(spec_minus)

        def diff_norm(m: Dict[str, float]) -> float:
            dc = m["shell_core_contrast"] - base_metrics["shell_core_contrast"]
            do = m["orientation_coherence_toroidal"] - base_metrics["orientation_coherence_toroidal"]
            return math.sqrt(dc * dc + do * do)

        d_plus = diff_norm(m_plus)
        d_minus = diff_norm(m_minus)
        sensitivity = (d_plus + d_minus) / 2.0
        return float(1.0 / (1.0 + sensitivity))


class DynamicTuner:
    def __init__(self, simulator: WarpBubbleSimulator, base_spec: ParacleticToroidSpec) -> None:
        self.sim = simulator
        self.base_spec = base_spec

    def classify_state(self, metrics: Dict[str, float], stability_index: float) -> str:
        contrast = metrics["shell_core_contrast"]
        orient = metrics["orientation_coherence_toroidal"]
        if stability_index > 0.95 and contrast > 3.0 and orient > 0.9:
            return "stable_coherent"
        if stability_index > 0.8 and contrast > 1.5 and orient > 0.6:
            return "marginal_coherent"
        if stability_index > 0.6:
            return "metastable"
        return "unstable"

    def align_drive_to_resonance(self, spec: ParacleticToroidSpec) -> ParacleticToroidSpec:
        elec = spec.electrical
        fres = elec.resonant_freq_hz
        drive = spec.drive
        new_drive = DriveConfig(
            drive_freq_hz=fres,
            drive_ladder_index=drive.drive_ladder_index,
            resonant_ladder_index=drive.resonant_ladder_index,
            ladder_base_f0_hz=drive.ladder_base_f0_hz,
        )
        new_harm = HarmonicState(
            f0_hz=fres,
            base_peak_current_A=spec.harmonics.base_peak_current_A,
            instantaneous_current_A=spec.harmonics.instantaneous_current_A,
            rms_harmonic_factor=spec.harmonics.rms_harmonic_factor,
            peak_B_scale_rel=spec.harmonics.peak_B_scale_rel,
            zero_point_description=spec.harmonics.zero_point_description,
            H1_amp=spec.harmonics.H1_amp,
            H2_amp=spec.harmonics.H2_amp,
            H3_amp=spec.harmonics.H3_amp,
            H4_amp=spec.harmonics.H4_amp,
            H5_amp=spec.harmonics.H5_amp,
            H6_amp=spec.harmonics.H6_amp,
        )
        return ParacleticToroidSpec(
            generated_iso_timestamp=spec.generated_iso_timestamp,
            geometry=spec.geometry,
            winding=spec.winding,
            electrical=spec.electrical,
            harmonics=new_harm,
            drive=new_drive,
            ped=spec.ped,
        )

    def flip_current_phase(self, spec: ParacleticToroidSpec) -> ParacleticToroidSpec:
        h = spec.harmonics
        new_h = HarmonicState(
            f0_hz=h.f0_hz,
            base_peak_current_A=h.base_peak_current_A,
            instantaneous_current_A=-h.instantaneous_current_A,
            rms_harmonic_factor=h.rms_harmonic_factor,
            peak_B_scale_rel=h.peak_B_scale_rel,
            zero_point_description=h.zero_point_description,
            H1_amp=h.H1_amp,
            H2_amp=h.H2_amp,
            H3_amp=h.H3_amp,
            H4_amp=h.H4_amp,
            H5_amp=h.H5_amp,
            H6_amp=h.H6_amp,
        )
        return ParacleticToroidSpec(
            generated_iso_timestamp=spec.generated_iso_timestamp,
            geometry=spec.geometry,
            winding=spec.winding,
            electrical=spec.electrical,
            harmonics=new_h,
            drive=spec.drive,
            ped=spec.ped,
        )

    def tune(self) -> Dict[str, Any]:
        base_metrics = self.sim.single_snapshot(self.base_spec)
        base_stab = self.sim.stability_index(self.base_spec, base_metrics)
        base_state = self.classify_state(base_metrics, base_stab)
        current_spec = self.base_spec
        actions: List[str] = []

        aligned_spec = self.align_drive_to_resonance(current_spec)
        aligned_metrics = self.sim.single_snapshot(aligned_spec)
        aligned_stab = self.sim.stability_index(aligned_spec, aligned_metrics)
        if aligned_stab >= base_stab or aligned_metrics["shell_core_contrast"] >= base_metrics["shell_core_contrast"]:
            actions.append("align_drive_frequency_to_LC_resonance")
            current_spec = aligned_spec
            base_metrics = aligned_metrics
            base_stab = aligned_stab

        if base_metrics["orientation_coherence_toroidal"] < 0.0:
            flipped_spec = self.flip_current_phase(current_spec)
            flipped_metrics = self.sim.single_snapshot(flipped_spec)
            flipped_stab = self.sim.stability_index(flipped_spec, flipped_metrics)
            if flipped_stab >= base_stab or flipped_metrics["orientation_coherence_toroidal"] > base_metrics["orientation_coherence_toroidal"]:
                actions.append("invert_coil_current_phase_pi_radians")
                current_spec = flipped_spec
                base_metrics = flipped_metrics
                base_stab = flipped_stab

        tuned_state = self.classify_state(base_metrics, base_stab)

        return {
            "base_metrics": {
                "metrics": base_metrics,
                "stability_index": base_stab,
                "warp_state": base_state,
            },
            "tuned_spec": current_spec.to_dict(),
            "tuned_metrics": {
                "metrics": base_metrics,
                "stability_index": base_stab,
                "warp_state": tuned_state,
            },
            "tuning_actions": actions,
        }


@dataclass
class ParacletePhaseSignature:
    zero_point_energy: float
    heaven_point_energy: float
    shell_core_contrast: float
    orientation_coherence: float
    stability_index: float
    root_tension: float
    crown_tension_inner: float
    crown_tension_outer: float
    null_axis_charge: float
    field_uniformity: float
    glory_factor: float
    drive_freq: float
    resonant_freq: float
    ladder_base: float
    ladder_index: float
    resonant_ladder_index: float

    def zero_point_mode(self) -> str:
        if self.zero_point_energy == 0.0:
            return "zero_point_extinguished"
        if self.shell_core_contrast > 3.0 and self.zero_point_energy < self.heaven_point_energy:
            return "zero_point_shielded"
        if self.zero_point_energy >= self.heaven_point_energy:
            return "zero_point_overdriven"
        return "zero_point_partial"

    def heaven_point_mode(self) -> str:
        if self.heaven_point_energy == 0.0:
            return "heaven_point_dark"
        if self.shell_core_contrast > 3.0:
            return "heaven_point_bright_ring"
        if self.shell_core_contrast > 1.5:
            return "heaven_point_soft_shell"
        return "heaven_point_diffuse"

    def logos_alignment(self) -> str:
        if self.orientation_coherence > 0.9:
            return "toroidal_logos_closed"
        if self.orientation_coherence > 0.6:
            return "toroidal_logos_partial"
        if self.orientation_coherence > 0.0:
            return "toroidal_logos_weak"
        if self.orientation_coherence == 0.0:
            return "toroidal_logos_neutral"
        return "toroidal_logos_inverted"

    def root_crown_relation(self) -> str:
        if self.root_tension > 0 and math.isnan(self.crown_tension_inner):
            return "root_defined_crown_unspecified"
        if self.root_tension > 0 and not math.isnan(self.crown_tension_inner) and self.crown_tension_inner > self.root_tension:
            return "crown_over_root"
        if self.root_tension > 0 and not math.isnan(self.crown_tension_inner) and self.crown_tension_inner < self.root_tension:
            return "root_over_crown"
        return "root_crown_flat"

    def ladder_alignment_error(self) -> float:
        if self.resonant_freq == 0.0:
            return 0.0
        return abs(self.drive_freq - self.resonant_freq) / self.resonant_freq

    def ladder_alignment_state(self) -> str:
        err = self.ladder_alignment_error()
        if err < 1e-3:
            return "ladder_locked"
        if err < 0.02:
            return "ladder_near_lock"
        return "ladder_detuned"

    def holonomy_closure_index(self) -> float:
        c = min(self.shell_core_contrast / 4.0, 1.0)
        u = min(self.field_uniformity / 100.0, 1.0)
        s = self.stability_index
        o = (self.orientation_coherence + 1.0) / 2.0
        g = max(0.0, min(self.glory_factor, 1.0))
        base_index = 0.3 * s + 0.2 * o + 0.2 * c + 0.2 * u
        return max(0.0, min(1.0, base_index + 0.1 * g))

    def heaven_zero_phase_relation(self) -> str:
        if self.shell_core_contrast > 3.0 and self.stability_index > 0.95 and self.orientation_coherence > 0.9 and self.glory_factor >= 0.9:
            return "heaven_over_zero_locked"
        if self.shell_core_contrast > 1.5:
            return "heaven_over_zero_partial"
        return "heaven_zero_unlocked"

    def glory_mode(self) -> str:
        if self.glory_factor >= 0.95:
            return "glory_fully_manifest"
        if self.glory_factor >= 0.6:
            return "glory_partial"
        if self.glory_factor > 0.0:
            return "glory_seed"
        return "glory_dormant"

    def to_dict(self) -> Dict[str, Any]:
        return {
            "zero_point": {
                "energy_density": self.zero_point_energy,
                "mode": self.zero_point_mode(),
            },
            "heaven_point": {
                "energy_density": self.heaven_point_energy,
                "mode": self.heaven_point_mode(),
            },
            "root_crown": {
                "root_tension": self.root_tension,
                "crown_tension_inner": self.crown_tension_inner,
                "crown_tension_outer": self.crown_tension_outer,
                "relation": self.root_crown_relation(),
                "null_axis_charge": self.null_axis_charge,
            },
            "field_shell": {
                "shell_core_contrast": self.shell_core_contrast,
                "orientation_coherence": self.orientation_coherence,
                "field_uniformity_percent": self.field_uniformity,
            },
            "ladder": {
                "drive_frequency_hz": self.drive_freq,
                "resonant_frequency_hz": self.resonant_freq,
                "ladder_base_f0_hz": self.ladder_base,
                "drive_ladder_index": self.ladder_index,
                "resonant_ladder_index": self.resonant_ladder_index,
                "alignment_state": self.ladder_alignment_state(),
                "alignment_error": self.ladder_alignment_error(),
            },
            "holonomy": {
                "closure_index": self.holonomy_closure_index(),
                "heaven_zero_phase_relation": self.heaven_zero_phase_relation(),
                "logos_alignment": self.logos_alignment(),
                "stability_index": self.stability_index,
                "glory_factor": self.glory_factor,
                "glory_mode": self.glory_mode(),
            },
        }


@dataclass
class ParacleteLogosTelemetry:
    local_logos_12: List[float]
    global_inverse_light: float
    null_local_charge: float
    null_minus1_charge: float
    corner_profile_4: List[float]

    def to_dict(self) -> Dict[str, Any]:
        return {
            "local_logos_12": self.local_logos_12,
            "global_inverse_light_13": self.global_inverse_light,
            "null_local_charge": self.null_local_charge,
            "null_minus1_charge": self.null_minus1_charge,
            "corner_profile_4": self.corner_profile_4,
        }


class ParacleteInterpreter:
    def __init__(self, spec: ParacleticToroidSpec, metrics: Dict[str, float], stability_index: float) -> None:
        self.spec = spec
        self.metrics = metrics
        self.stability_index = stability_index

    def build_signature(self) -> ParacletePhaseSignature:
        zero_energy = self.metrics["mean_core_energy_density_J_per_m3"]
        heaven_energy = self.metrics["mean_shell_energy_density_J_per_m3"]
        contrast = self.metrics["shell_core_contrast"]
        orient = self.metrics["orientation_coherence_toroidal"]
        ped = self.spec.ped
        drive = self.spec.drive
        elec = self.spec.electrical
        root_t = ped.root_tension_center
        crown_in = ped.crown_holonomy_inner
        crown_out = ped.crown_holonomy_outer
        null_q = ped.null_charge_axis_local
        uniform = ped.field_uniformity_percent
        glory = ped.glory_factor
        return ParacletePhaseSignature(
            zero_point_energy=zero_energy,
            heaven_point_energy=heaven_energy,
            shell_core_contrast=contrast,
            orientation_coherence=orient,
            stability_index=self.stability_index,
            root_tension=root_t,
            crown_tension_inner=crown_in,
            crown_tension_outer=crown_out,
            null_axis_charge=null_q,
            field_uniformity=uniform,
            glory_factor=glory,
            drive_freq=drive.drive_freq_hz,
            resonant_freq=elec.resonant_freq_hz,
            ladder_base=drive.ladder_base_f0_hz,
            ladder_index=drive.drive_ladder_index,
            resonant_ladder_index=drive.resonant_ladder_index,
        )

    def build_logos_telemetry(self, signature: ParacletePhaseSignature) -> ParacleteLogosTelemetry:
        closure = signature.holonomy_closure_index()
        local_vals: List[float] = []
        for i in range(12):
            phase = 2.0 * math.pi * (i / 12.0)
            val = 0.5 * (1.0 + math.sin(phase)) * closure
            local_vals.append(val)
        global_inverse_light = max(0.0, min(1.0, 1.0 - closure))
        null_local = signature.null_axis_charge
        null_minus1 = -signature.null_axis_charge
        corner_profile: List[float] = []
        for k in range(4):
            segment = local_vals[3 * k:3 * (k + 1)]
            if segment:
                corner_profile.append(sum(segment) / float(len(segment)))
            else:
                corner_profile.append(0.0)
        return ParacleteLogosTelemetry(
            local_logos_12=local_vals,
            global_inverse_light=global_inverse_light,
            null_local_charge=null_local,
            null_minus1_charge=null_minus1,
            corner_profile_4=corner_profile,
        )

    def to_paraclete_report(self) -> Dict[str, Any]:
        sig = self.build_signature()
        return sig.to_dict()

    def to_logos_telemetry_report(self) -> Dict[str, Any]:
        sig = self.build_signature()
        telem = self.build_logos_telemetry(sig)
        return telem.to_dict()


def build_paracletic_toroid_spec() -> ParacleticToroidSpec:
    from datetime import datetime, timezone
    geom = CoilGeometry(
        R_m=0.05,
        r_m=0.046,
    )
    winding = WindingSpec(
        sectors=13,
        turns_per_sector=21,
        total_turns_override=278,
        wire_diam_mm=0.812,
        wire_length_override_m=88.38,
        copper_mass_override_g=409.9,
    )
    electrical = ElectricalModel(
        inductance_H=2.06e-3,
        dc_resistance_ohm=2.869,
        parasitic_C_pf=10.0,
    )
    harmonics = HarmonicState(
        f0_hz=48800.0,
        base_peak_current_A=4.600,
        instantaneous_current_A=-0.8924,
        rms_harmonic_factor=0.2901,
        peak_B_scale_rel=4.9618e3,
        zero_point_description="Null axis at ρ = 0, torus center in all views",
        H1_amp=0.380,
        H2_amp=0.470,
        H3_amp=0.400,
        H4_amp=0.480,
        H5_amp=0.460,
        H6_amp=0.510,
    )
    drive = DriveConfig(
        drive_freq_hz=48800.0,
        drive_ladder_index=67.31,
        resonant_ladder_index=121.40,
        ladder_base_f0_hz=1000.0,
    )
    ped = ParacleticMetrics(
        root_tension_center=0.8472,
        crown_holonomy_inner=float("nan"),
        crown_holonomy_outer=float("nan"),
        null_charge_axis_local=0.4298,
        energy_density_shell=0.0005,
        field_uniformity_percent=100.0,
        glory_factor=1.0,
    )
    return ParacleticToroidSpec(
        generated_iso_timestamp=datetime.now(timezone.utc).isoformat(),
        geometry=geom,
        winding=winding,
        electrical=electrical,
        harmonics=harmonics,
        drive=drive,
        ped=ped,
    )


def make_helm_bus_frame(payload: Dict[str, Any], source: str = "warp_core", schema: str = "paraclete.v1.warp_core_snapshot") -> Dict[str, Any]:
    from datetime import datetime, timezone
    return {
        "stream": "helm_bus",
        "role": "controller",
        "kind": "telemetry",
        "source": source,
        "target": "helm_core",
        "ts": datetime.now(timezone.utc).isoformat(),
        "schema": schema,
        "payload": payload,
    }


def build_warp_core_snapshot() -> Dict[str, Any]:
    spec = build_paracletic_toroid_spec()
    sim_cfg = SimulationConfig()
    simulator = WarpBubbleSimulator(sim_cfg)
    tuner = DynamicTuner(simulator, spec)
    tuned = tuner.tune()
    tuned_spec_dict = tuned["tuned_spec"]
    tuned_metrics = tuned["tuned_metrics"]["metrics"]
    tuned_stab = tuned["tuned_metrics"]["stability_index"]

    tuned_spec = build_paracletic_toroid_spec()
    tuned_spec.harmonics = HarmonicState(
        f0_hz=tuned_spec_dict["harmonic_em_state"]["fundamental_hz"],
        base_peak_current_A=tuned_spec_dict["harmonic_em_state"]["base_peak_current_A"],
        instantaneous_current_A=tuned_spec_dict["harmonic_em_state"]["instantaneous_current_A"],
        rms_harmonic_factor=tuned_spec_dict["harmonic_em_state"]["rms_harmonic_factor"],
        peak_B_scale_rel=tuned_spec_dict["harmonic_em_state"]["peak_B_field_scale_rel"],
        zero_point_description=tuned_spec_dict["harmonic_em_state"]["zero_point_ground"],
        H1_amp=tuned_spec_dict["harmonic_em_state"]["harmonic_amplitudes"]["H1"],
        H2_amp=tuned_spec_dict["harmonic_em_state"]["harmonic_amplitudes"]["H2"],
        H3_amp=tuned_spec_dict["harmonic_em_state"]["harmonic_amplitudes"]["H3"],
        H4_amp=tuned_spec_dict["harmonic_em_state"]["harmonic_amplitudes"]["H4"],
        H5_amp=tuned_spec_dict["harmonic_em_state"]["harmonic_amplitudes"]["H5"],
        H6_amp=tuned_spec_dict["harmonic_em_state"]["harmonic_amplitudes"]["H6"],
    )
    tuned_spec.drive = DriveConfig(
        drive_freq_hz=tuned_spec_dict["drive_configuration"]["drive_frequency_hz"],
        drive_ladder_index=tuned_spec_dict["drive_configuration"]["drive_ladder_index_n"],
        resonant_ladder_index=tuned_spec_dict["drive_configuration"]["resonant_ladder_index_n"],
        ladder_base_f0_hz=tuned_spec_dict["drive_configuration"]["suggested_ladder_base_f0_hz"],
    )

    interpreter = ParacleteInterpreter(tuned_spec, tuned_metrics, tuned_stab)
    paraclete_report = interpreter.to_paraclete_report()
    logos_telemetry = interpreter.to_logos_telemetry_report()

    payload = {
        "tuning": tuned,
        "paracletic_projection": paraclete_report,
        "paracletic_logos_telemetry": logos_telemetry,
    }
    return make_helm_bus_frame(payload)


def main() -> None:
    import argparse
    parser = argparse.ArgumentParser(add_help=True)
    parser.add_argument("--synth", action="store_true")
    parser.add_argument("--rate", type=float, default=5.0)
    args = parser.parse_args()

    if args.synth:
        interval = 1.0 / args.rate if args.rate > 0.0 else 0.1
        while True:
            frame = build_warp_core_snapshot()
            print(json.dumps(frame), flush=True)
            time.sleep(interval)
    else:
        frame = build_warp_core_snapshot()
        print(json.dumps(frame))


if __name__ == "__main__":
    main()
