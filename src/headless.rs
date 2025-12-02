//! SPOCK Headless - Non-GUI helm controller for testing and validation
//!
//! This binary runs the helm controller logic without any UI rendering,
//! useful for:
//! - Integration testing with warp core process
//! - Validating command/telemetry flow
//! - Running on headless servers
//!
//! Usage:
//!   spock-headless < telemetry.jsonl > commands.jsonl

#![allow(dead_code)]

mod commands;
mod helm_bus;
mod state;
mod telemetry;

use crate::helm_bus::{FrameEnvelope, FrameKind, HelmBus};
use crate::state::{check_auto_transition, HelmMode, HelmState};
use crate::telemetry::{GenericControllerTelemetry, WarpCoreSnapshot};

use std::io::{self, BufRead};
use std::time::{Duration, Instant};

fn main() {
    eprintln!("SPOCK Headless Controller v1.0.0");
    eprintln!("Reading telemetry from stdin, emitting commands to stdout");
    eprintln!("-----------------------------------------------------------");

    let mut state = HelmState::new();
    let mut bus = HelmBus::stdio();

    // Send handshake
    if let Err(e) = bus.send_handshake() {
        eprintln!("Failed to send handshake: {}", e);
    }

    let start_time = Instant::now();
    let mut last_telemetry_time = Instant::now();
    let mut frame_count = 0u64;

    // Simple read loop - in real usage would be async/non-blocking
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        match line {
            Ok(text) => {
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    continue;
                }

                match serde_json::from_str::<FrameEnvelope>(trimmed) {
                    Ok(frame) => {
                        if frame.stream != "helm_bus" {
                            eprintln!("Ignoring non-helm_bus frame: {}", frame.stream);
                            continue;
                        }

                        frame_count += 1;
                        process_frame(&mut state, &frame);
                        last_telemetry_time = Instant::now();

                        // Check for auto transitions
                        if let Some(new_mode) = check_auto_transition(&state) {
                            let cmd = commands::WarpModeCommand::new(new_mode.to_warp_mode());
                            if let Err(e) = bus.write_frame(&cmd.to_frame()) {
                                eprintln!("Failed to send auto-transition command: {}", e);
                            } else {
                                state.apply_mode_transition(new_mode);
                                eprintln!(
                                    "Auto-transition to {:?} (stability={:.2}, closure={:.2})",
                                    new_mode,
                                    state.warp_status.stability_index,
                                    state.warp_status.closure_index
                                );
                            }
                        }

                        // Run alarm checks
                        state.check_alarms();

                        // Print periodic status
                        if frame_count % 100 == 0 {
                            let elapsed = start_time.elapsed().as_secs_f64();
                            eprintln!(
                                "[{:.1}s] Frames: {} | Mode: {:?} | Stab: {:.2} | Close: {:.2} | Alarms: {}",
                                elapsed,
                                frame_count,
                                state.mode,
                                state.warp_status.stability_index,
                                state.warp_status.closure_index,
                                state.alarms.count_active()
                            );
                        }
                    }
                    Err(e) => {
                        eprintln!("JSON parse error: {} - line: {}", e, &trimmed[..trimmed.len().min(50)]);
                    }
                }
            }
            Err(e) => {
                eprintln!("Read error: {}", e);
                break;
            }
        }

        // Check for telemetry timeout
        if last_telemetry_time.elapsed() > Duration::from_secs(5) {
            if state.mode != HelmMode::Idle {
                eprintln!("WARNING: Telemetry timeout detected");
                state.alarms.raise_warning("helm", "Telemetry timeout");
            }
        }
    }

    // Send offline notification
    if let Err(e) = bus.send_offline() {
        eprintln!("Failed to send offline notification: {}", e);
    }

    let elapsed = start_time.elapsed().as_secs_f64();
    eprintln!("-----------------------------------------------------------");
    eprintln!(
        "SPOCK Headless shutdown. Processed {} frames in {:.1}s",
        frame_count, elapsed
    );
}

fn process_frame(state: &mut HelmState, frame: &FrameEnvelope) {
    match frame.kind {
        FrameKind::Telemetry => {
            if frame.source == "warp_core" {
                if let Some(snapshot) = WarpCoreSnapshot::from_json(&frame.payload) {
                    state
                        .telemetry
                        .update_warp_core(snapshot, frame.ts.clone());
                    state.update_from_telemetry();
                }
            } else {
                if let Ok(telem) =
                    serde_json::from_value::<GenericControllerTelemetry>(frame.payload.clone())
                {
                    state
                        .telemetry
                        .update_controller(&frame.source, telem, frame.ts.clone());
                }
            }
        }
        FrameKind::Event => {
            eprintln!("Event from {}: {:?}", frame.source, frame.payload);
        }
        FrameKind::Command => {
            // Commands from other sources - log but don't process
            eprintln!("Command from {} to {}: {}", frame.source, frame.target, frame.schema);
        }
        FrameKind::Handshake => {
            eprintln!("Handshake from {}: {:?}", frame.source, frame.payload);
        }
        FrameKind::Config => {
            eprintln!("Config from {}: {:?}", frame.source, frame.payload);
        }
    }
}
