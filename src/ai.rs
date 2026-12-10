//! Stable Rust <-> Perl AI boundary. Rust remains authoritative for move legality.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct AiMoveCandidate {
    pub from: [u8; 2], pub to: [u8; 2],
    pub capture_value: i32, pub position_value: i32,
    pub mobility_value: i32, pub tie_breaker: i32,
}
#[derive(Debug, Serialize)]
pub struct AiRequest {
    pub protocol_version: u32, pub difficulty: String,
    pub legal_moves: Vec<AiMoveCandidate>,
}
#[derive(Debug, Deserialize)]
pub struct AiResponse {
    pub protocol_version: u32,
    pub selected_index: Option<usize>,
    pub reason: Option<String>,
    pub error: Option<String>,
}
#[derive(Debug)]
pub enum AiError {
    Serialization(serde_json::Error),
    RuntimeUnavailable(&'static str),
    ProcessFailed(String),
    InvalidSelection(usize),
    ProtocolMismatch(u32),
}
impl From<serde_json::Error> for AiError {
    fn from(value: serde_json::Error) -> Self { Self::Serialization(value) }
}
pub trait AiEngine { fn choose_move(&self, request: &AiRequest) -> Result<usize, AiError>; }

#[cfg(not(target_os = "android"))]
pub struct PerlProcessAi { pub perl_executable: String, pub bridge_script: String }

#[cfg(not(target_os = "android"))]
impl AiEngine for PerlProcessAi {
    fn choose_move(&self, request: &AiRequest) -> Result<usize, AiError> {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let mut child = Command::new(&self.perl_executable).arg(&self.bridge_script)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
            .spawn().map_err(|e| AiError::ProcessFailed(e.to_string()))?;
        let payload = serde_json::to_vec(request)?;
        let mut stdin = child.stdin.take()
            .ok_or_else(|| AiError::ProcessFailed("Perl stdin unavailable".into()))?;
        stdin.write_all(&payload).and_then(|_| stdin.write_all(b"\n"))
            .map_err(|e| AiError::ProcessFailed(e.to_string()))?;
        drop(stdin);
        let output = child.wait_with_output().map_err(|e| AiError::ProcessFailed(e.to_string()))?;
        if !output.status.success() {
            return Err(AiError::ProcessFailed(String::from_utf8_lossy(&output.stderr).into()));
        }
        let response: AiResponse = serde_json::from_slice(&output.stdout)?;
        if response.protocol_version != request.protocol_version {
            return Err(AiError::ProtocolMismatch(response.protocol_version));
        }
        if let Some(error) = response.error { return Err(AiError::ProcessFailed(error)); }
        let index = response.selected_index
            .ok_or_else(|| AiError::ProcessFailed("Perl returned no move".into()))?;
        if index >= request.legal_moves.len() { return Err(AiError::InvalidSelection(index)); }
        Ok(index)
    }
}

#[cfg(target_os = "android")]
pub struct PerlProcessAi;
#[cfg(target_os = "android")]
impl AiEngine for PerlProcessAi {
    fn choose_move(&self, _request: &AiRequest) -> Result<usize, AiError> {
        Err(AiError::RuntimeUnavailable("Android embedded Perl runtime is not integrated yet."))
    }
}
