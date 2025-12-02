//! SPOCK HelmBus - Universal Bidirectional I/O Stream Adapter
//!
//! This module implements the line-delimited JSON (JSONL) protocol for
//! cross-controller communication in the Light Ship helm system.

#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{self, BufRead, BufReader, Write};

// ═══════════════════════════════════════════════════════════════════════════════
// ERROR TYPES
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug)]
pub enum HelmBusError {
    IoError(io::Error),
    JsonError(serde_json::Error),
    InvalidStream(String),
    MissingField(String),
    InvalidFrame(String),
}

impl From<io::Error> for HelmBusError {
    fn from(e: io::Error) -> Self {
        HelmBusError::IoError(e)
    }
}

impl From<serde_json::Error> for HelmBusError {
    fn from(e: serde_json::Error) -> Self {
        HelmBusError::JsonError(e)
    }
}

impl std::fmt::Display for HelmBusError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HelmBusError::IoError(e) => write!(f, "I/O error: {}", e),
            HelmBusError::JsonError(e) => write!(f, "JSON error: {}", e),
            HelmBusError::InvalidStream(s) => write!(f, "Invalid stream identifier: {}", s),
            HelmBusError::MissingField(s) => write!(f, "Missing required field: {}", s),
            HelmBusError::InvalidFrame(s) => write!(f, "Invalid frame: {}", s),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// FRAME TYPES
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrameKind {
    Telemetry,
    Command,
    Config,
    Handshake,
    Event,
}

impl FrameKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            FrameKind::Telemetry => "telemetry",
            FrameKind::Command => "command",
            FrameKind::Config => "config",
            FrameKind::Handshake => "handshake",
            FrameKind::Event => "event",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Controller,
    Helm,
    Monitor,
}

// ═══════════════════════════════════════════════════════════════════════════════
// FRAME ENVELOPE
// ═══════════════════════════════════════════════════════════════════════════════

/// Universal frame envelope for all HelmBus communication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameEnvelope {
    /// Must always be "helm_bus"
    pub stream: String,
    /// Role of the sender
    pub role: Role,
    /// Type of frame
    pub kind: FrameKind,
    /// Source identifier (e.g., "warp_core", "helm_ui")
    pub source: String,
    /// Target identifier (e.g., "helm_core", "broadcast")
    pub target: String,
    /// ISO 8601 timestamp
    pub ts: String,
    /// Schema identifier for payload interpretation
    pub schema: String,
    /// Domain-specific payload
    pub payload: Value,
}

impl FrameEnvelope {
    /// Create a new frame envelope with current timestamp
    pub fn new(
        role: Role,
        kind: FrameKind,
        source: impl Into<String>,
        target: impl Into<String>,
        schema: impl Into<String>,
        payload: Value,
    ) -> Self {
        Self {
            stream: "helm_bus".to_string(),
            role,
            kind,
            source: source.into(),
            target: target.into(),
            ts: chrono::Utc::now().to_rfc3339(),
            schema: schema.into(),
            payload,
        }
    }

    /// Create a handshake frame from helm
    pub fn handshake(capabilities: Vec<&str>, ui_version: &str) -> Self {
        let payload = serde_json::json!({
            "capabilities": capabilities,
            "ui_version": ui_version,
            "protocol_version": "helm_bus.v1"
        });
        Self::new(
            Role::Helm,
            FrameKind::Handshake,
            "helm_core",
            "broadcast",
            "helm.v1.handshake",
            payload,
        )
    }

    /// Create a helm offline event frame
    pub fn helm_offline() -> Self {
        let payload = serde_json::json!({
            "status": "offline",
            "reason": "shutdown"
        });
        Self::new(
            Role::Helm,
            FrameKind::Event,
            "helm_core",
            "broadcast",
            "helm.v1.event.offline",
            payload,
        )
    }

    /// Validate the frame envelope
    pub fn validate(&self) -> Result<(), HelmBusError> {
        if self.stream != "helm_bus" {
            return Err(HelmBusError::InvalidStream(self.stream.clone()));
        }
        if self.source.is_empty() {
            return Err(HelmBusError::MissingField("source".to_string()));
        }
        if self.target.is_empty() {
            return Err(HelmBusError::MissingField("target".to_string()));
        }
        if self.schema.is_empty() {
            return Err(HelmBusError::MissingField("schema".to_string()));
        }
        Ok(())
    }

    /// Check if this frame is targeted at us or is a broadcast
    pub fn is_for_helm(&self) -> bool {
        self.target == "helm_core" || self.target == "broadcast"
    }

    /// Check if this frame is from the warp core
    pub fn is_from_warp_core(&self) -> bool {
        self.source == "warp_core"
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// STREAM I/O TRAIT
// ═══════════════════════════════════════════════════════════════════════════════

/// Trait for pluggable stream backends (stdin/stdout, TCP, WebSocket)
pub trait StreamIo {
    fn read_line(&mut self, buf: &mut String) -> io::Result<usize>;
    fn write_line(&mut self, line: &str) -> io::Result<()>;
    fn flush(&mut self) -> io::Result<()>;
}

/// Standard I/O implementation
pub struct StdioStream {
    reader: BufReader<io::Stdin>,
    writer: io::Stdout,
}

impl StdioStream {
    pub fn new() -> Self {
        Self {
            reader: BufReader::new(io::stdin()),
            writer: io::stdout(),
        }
    }
}

impl Default for StdioStream {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamIo for StdioStream {
    fn read_line(&mut self, buf: &mut String) -> io::Result<usize> {
        self.reader.read_line(buf)
    }

    fn write_line(&mut self, line: &str) -> io::Result<()> {
        writeln!(self.writer, "{}", line)?;
        self.writer.flush()
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// HELM BUS
// ═══════════════════════════════════════════════════════════════════════════════

/// HelmBus - the universal stream adapter for controller communication
pub struct HelmBus<S: StreamIo> {
    stream: S,
    line_buffer: String,
}

impl HelmBus<StdioStream> {
    /// Create a new HelmBus using standard I/O
    pub fn stdio() -> Self {
        Self::new(StdioStream::new())
    }
}

impl<S: StreamIo> HelmBus<S> {
    /// Create a new HelmBus with a custom stream backend
    pub fn new(stream: S) -> Self {
        Self {
            stream,
            line_buffer: String::with_capacity(4096),
        }
    }

    /// Attempt to read a frame from the stream (non-blocking semantics depend on backend)
    pub fn read_frame(&mut self) -> Result<Option<FrameEnvelope>, HelmBusError> {
        self.line_buffer.clear();
        match self.stream.read_line(&mut self.line_buffer) {
            Ok(0) => Ok(None), // EOF
            Ok(_) => {
                let trimmed = self.line_buffer.trim();
                if trimmed.is_empty() {
                    return Ok(None);
                }
                let frame: FrameEnvelope = serde_json::from_str(trimmed)?;
                frame.validate()?;
                Ok(Some(frame))
            }
            Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => Ok(None),
            Err(e) => Err(HelmBusError::IoError(e)),
        }
    }

    /// Write a frame to the stream
    pub fn write_frame(&mut self, frame: &FrameEnvelope) -> Result<(), HelmBusError> {
        frame.validate()?;
        let json = serde_json::to_string(frame)?;
        self.stream.write_line(&json)?;
        Ok(())
    }

    /// Send a handshake frame
    pub fn send_handshake(&mut self) -> Result<(), HelmBusError> {
        let frame = FrameEnvelope::handshake(
            vec!["warp_mode_control", "attitude_control", "inertial_control"],
            "1.0.0",
        );
        self.write_frame(&frame)
    }

    /// Send an offline notification
    pub fn send_offline(&mut self) -> Result<(), HelmBusError> {
        let frame = FrameEnvelope::helm_offline();
        self.write_frame(&frame)
    }

    /// Flush the underlying stream
    pub fn flush(&mut self) -> Result<(), HelmBusError> {
        self.stream.flush()?;
        Ok(())
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// FRAME BUFFER FOR ASYNC PROCESSING
// ═══════════════════════════════════════════════════════════════════════════════

/// A buffer for accumulating frames for batch processing
pub struct FrameBuffer {
    frames: Vec<FrameEnvelope>,
    capacity: usize,
}

impl FrameBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            frames: Vec::with_capacity(capacity),
            capacity,
        }
    }

    pub fn push(&mut self, frame: FrameEnvelope) -> bool {
        if self.frames.len() < self.capacity {
            self.frames.push(frame);
            true
        } else {
            false
        }
    }

    pub fn drain(&mut self) -> Vec<FrameEnvelope> {
        std::mem::take(&mut self.frames)
    }

    pub fn len(&self) -> usize {
        self.frames.len()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    pub fn is_full(&self) -> bool {
        self.frames.len() >= self.capacity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_envelope_creation() {
        let frame = FrameEnvelope::new(
            Role::Helm,
            FrameKind::Command,
            "helm_ui",
            "warp_core",
            "helm.v1.command.warp_mode",
            serde_json::json!({"mode": "spool"}),
        );
        assert_eq!(frame.stream, "helm_bus");
        assert_eq!(frame.source, "helm_ui");
        assert!(frame.validate().is_ok());
    }

    #[test]
    fn test_frame_validation() {
        let mut frame = FrameEnvelope::handshake(vec!["test"], "1.0.0");
        assert!(frame.validate().is_ok());

        frame.stream = "invalid".to_string();
        assert!(frame.validate().is_err());
    }
}
