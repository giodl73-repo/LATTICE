#![forbid(unsafe_code)]
//! Shared event types for WITNESS producers and adapters.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarnessEventKind {
    BootstrapContext,
    UserTurn,
    FileRead,
    FileEdit,
    Validation,
    Checkpoint,
    Rehydrate,
    ContextDelta,
    LatticeOperation,
}

impl HarnessEventKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BootstrapContext => "bootstrap_context",
            Self::UserTurn => "user_turn",
            Self::FileRead => "file_read",
            Self::FileEdit => "file_edit",
            Self::Validation => "validation",
            Self::Checkpoint => "checkpoint",
            Self::Rehydrate => "rehydrate",
            Self::ContextDelta => "context_delta",
            Self::LatticeOperation => "lattice_operation",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HarnessEvent {
    pub id: &'static str,
    pub kind: HarnessEventKind,
    pub summary: &'static str,
    pub source_pointer: Option<&'static str>,
    pub receipt: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualContextEvent {
    pub id: &'static str,
    pub motion: &'static str,
    pub lattice_contract: &'static str,
    pub user_feedback: &'static str,
    pub shape: &'static str,
}
