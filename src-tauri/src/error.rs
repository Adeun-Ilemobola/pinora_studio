use serde::{Deserialize, Serialize};
use std::fmt;

/// Categorized backend error codes serialized over Tauri IPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    Io,
    InvalidPath,
    Config,
    Discovery,
    Registry,
    MissingExecutable,
    Process,
    Serialization,
    InvalidArgument,
    Unsupported,
    Busy,
    NotFound,
    StoreCorrupt,
    Internal,
}

/// Structured, serializable backend error returned across Tauri IPC.
///
/// Serializes directly as `{ "code": "...", "message": "...", "detail": "..." }`
/// while implementing `Display` and `std::error::Error` for Rust callers and logs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudioError {
    pub code: ErrorCode,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

pub type StudioResult<T> = Result<T, StudioError>;

impl StudioError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            detail: None,
        }
    }

    pub fn with_detail(mut self, detail: impl ToString) -> Self {
        let text = detail.to_string();
        if !text.is_empty() {
            self.detail = Some(text);
        }
        self
    }

    pub fn io(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Io, message)
    }

    pub fn invalid_path(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::InvalidPath, message)
    }

    pub fn config(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Config, message)
    }

    pub fn discovery(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Discovery, message)
    }

    pub fn registry(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Registry, message)
    }

    pub fn missing_executable(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::MissingExecutable, message)
    }

    pub fn process(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Process, message)
    }

    pub fn serialization(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Serialization, message)
    }

    pub fn invalid_argument(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::InvalidArgument, message)
    }

    pub fn unsupported(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Unsupported, message)
    }

    pub fn busy(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Busy, message)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::NotFound, message)
    }

    pub fn store_corrupt(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::StoreCorrupt, message)
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Internal, message)
    }
}

impl fmt::Display for StudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for StudioError {}
