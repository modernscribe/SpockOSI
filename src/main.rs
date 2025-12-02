//! SPOCK - Light Ship Helm Controller
//!
//! A production-grade helm controller for Paracletic warp-coil systems.
//!
//! SPOCK provides:
//! - Real-time telemetry visualization from warp core systems
//! - Warp mode control (Idle → Spool → Align → Engage)
//! - Attitude and inertial damper management
//! - Safety interlocks and alarm handling
//! - Universal stream protocol for controller communication
//!
//! Usage:
//!   spock              # Run in demo mode with simulated telemetry
//!   spock --live       # Run in live mode, reading from stdin
//!
//! In live mode, SPOCK expects JSONL frames on stdin and emits commands on stdout.

mod app;
mod commands;
mod helm_bus;
mod state;
mod telemetry;
mod ui;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "SPOCK - Light Ship Helm Controller".to_string(),
        window_width: 1400,
        window_height: 800,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // Check command line arguments for mode
    let args: Vec<String> = std::env::args().collect();
    let demo_mode = !args.iter().any(|a| a == "--live" || a == "-l");

    if demo_mode {
        println!("╔═══════════════════════════════════════════════════════════════╗");
        println!("║                    SPOCK HELM CONTROLLER                     ║");
        println!("║               Light Ship Operating System v1.0               ║");
        println!("╠═══════════════════════════════════════════════════════════════╣");
        println!("║  Running in DEMO MODE with simulated telemetry               ║");
        println!("║  Use --live flag to connect to actual warp core process      ║");
        println!("╚═══════════════════════════════════════════════════════════════╝");
    } else {
        eprintln!("SPOCK: Initializing in LIVE mode...");
        eprintln!("SPOCK: Waiting for warp core telemetry on stdin...");
    }

    let mut app = app::HelmApp::new(demo_mode);

    // Main loop
    loop {
        let dt = get_frame_time();

        // Handle input
        app.handle_input();

        // Update state
        app.update(dt);

        // Render
        app.render();

        // Check for exit
        if is_key_pressed(KeyCode::F10) {
            break;
        }

        next_frame().await;
    }

    // Clean shutdown
    app.shutdown();
    println!("SPOCK: Helm controller offline.");
}
