#![forbid(unsafe_code)]

//! `ticket-core`: the product-neutral contract for a customer-service
//! ticket-resolution kernel whose core is meet/join over shared context.
//!
//! This crate defines only types and the [`ContextEngine`] contract. It
//! contains no concrete scoring or simulation logic.

/// The kind of evidence backing a resolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceLabel {
    Measured,
    Cited,
    Heuristic,
    Estimated,
}

impl EvidenceLabel {
    /// Returns `true` if this label is [`EvidenceLabel::Measured`].
    pub fn is_measured(self) -> bool {
        matches!(self, EvidenceLabel::Measured)
    }
}

/// The kind of context an item originates from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextKind {
    KbArticle,
    PriorTicket,
    AccountRecord,
    Entitlement,
}

/// Where a context item came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provenance {
    pub source: String,
    pub kind: ContextKind,
}

/// An incoming customer-service ticket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ticket {
    pub id: String,
    pub subject: String,
    pub body: String,
    pub category: String,
    pub tags: Vec<String>,
}

/// A single item in the shared context store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextItem {
    pub id: String,
    pub text: String,
    pub tags: Vec<String>,
    pub provenance: Provenance,
}

/// A scored candidate referencing a context item.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub item_id: String,
    pub score: f64,
}

impl Candidate {
    /// Constructs a new [`Candidate`].
    pub fn new(item_id: impl Into<String>, score: f64) -> Candidate {
        Candidate {
            item_id: item_id.into(),
            score,
        }
    }
}

/// The joined pack of surviving context, with its provenance and label.
#[derive(Clone, Debug, PartialEq)]
pub struct ContextPack {
    pub item_ids: Vec<String>,
    pub provenance: Vec<Provenance>,
    pub label: EvidenceLabel,
}

impl ContextPack {
    /// Returns the number of item ids in this pack.
    pub fn size(&self) -> usize {
        self.item_ids.len()
    }
}

/// A report describing how candidates flowed through meet/join.
#[derive(Clone, Debug, PartialEq)]
pub struct StaircaseReport {
    pub candidate_count: usize,
    pub surviving_candidate_count: usize,
    pub pack_size: usize,
    pub joined_summary: Vec<String>,
}

impl StaircaseReport {
    /// Returns the fraction of candidates that survived the meet step.
    ///
    /// Returns `0.0` when `candidate_count` is `0`.
    pub fn meet_survival_ratio(&self) -> f64 {
        if self.candidate_count == 0 {
            0.0
        } else {
            self.surviving_candidate_count as f64 / self.candidate_count as f64
        }
    }
}

/// The core contract: meet narrows the store to candidates, join folds
/// candidates into a context pack, and resolve composes the two.
pub trait ContextEngine {
    fn meet(&self, ticket: &Ticket, store: &[ContextItem]) -> Vec<Candidate>;

    fn join(&self, store: &[ContextItem], candidates: &[Candidate]) -> ContextPack;

    fn resolve(&self, ticket: &Ticket, store: &[ContextItem]) -> (ContextPack, StaircaseReport) {
        let candidates = self.meet(ticket, store);
        let surviving_candidate_count = candidates.len();
        let pack = self.join(store, &candidates);
        let report = StaircaseReport {
            candidate_count: store.len(),
            surviving_candidate_count,
            pack_size: pack.size(),
            joined_summary: pack.item_ids.clone(),
        };
        (pack, report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_label_is_measured() {
        assert!(EvidenceLabel::Measured.is_measured());
        assert!(!EvidenceLabel::Heuristic.is_measured());
    }

    #[test]
    fn survival_ratio_basic() {
        let report = StaircaseReport {
            candidate_count: 10,
            surviving_candidate_count: 4,
            pack_size: 4,
            joined_summary: Vec::new(),
        };
        assert_eq!(report.meet_survival_ratio(), 0.4);
    }

    #[test]
    fn survival_ratio_zero_candidates() {
        let report = StaircaseReport {
            candidate_count: 0,
            surviving_candidate_count: 0,
            pack_size: 0,
            joined_summary: Vec::new(),
        };
        assert_eq!(report.meet_survival_ratio(), 0.0);
    }

    #[test]
    fn context_pack_size() {
        let pack = ContextPack {
            item_ids: vec!["a".to_string(), "b".to_string(), "c".to_string()],
            provenance: Vec::new(),
            label: EvidenceLabel::Cited,
        };
        assert_eq!(pack.size(), 3);
    }
}
