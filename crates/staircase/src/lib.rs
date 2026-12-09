//! # staircase
//!
//! A product-neutral **meet/join staircase**: the single source of truth for the
//! context-selection discipline used across the portfolio (including orchestration
//! receipts, TICKET's customer-service context packs, and future consumers).
//!
//! The staircase has two steps:
//!
//! - **meet** — narrow a set of candidates to the ones that *survive* a relevance
//!   threshold, scoring each. Surviving fewer candidates than were considered is
//!   the point: a low [`MeetOutcome::survival_ratio`] is efficient selection, not
//!   a loss.
//! - **join** — fold the survivors into a bounded, **de-duplicated**, order-stable
//!   pack ([`JoinOutcome`]). The cap and dedup are what keep the downstream
//!   context small and non-redundant.
//!
//! [`climb`](Staircase::climb) runs both steps and emits a [`StaircaseReport`]
//! whose [`StaircaseReport::meet_survival_ratio`] and [`StaircaseReport::pack_size`]
//! make "accurate" and "efficient" inseparable.
//!
//! The crate is dependency-free and generic over the item and query types, so any
//! consumer can implement [`Staircase`] over its own corpus while sharing the
//! exact same report shape and survival math.

#![forbid(unsafe_code)]

use std::collections::BTreeSet;

/// A scored candidate produced during the meet step. `id` is a stable identifier
/// into the consumer's item space; `score` is a relevance score (higher = more
/// relevant) the meet step thresholds on.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub id: String,
    pub score: f64,
}

impl Candidate {
    pub fn new(id: impl Into<String>, score: f64) -> Candidate {
        Candidate {
            id: id.into(),
            score,
        }
    }
}

/// The result of a meet step: how many candidates were considered, and which
/// survived the threshold (already sorted by descending score).
#[derive(Clone, Debug, PartialEq)]
pub struct MeetOutcome {
    pub considered: usize,
    pub survivors: Vec<Candidate>,
}

impl MeetOutcome {
    /// Number of survivors.
    pub fn surviving_count(&self) -> usize {
        self.survivors.len()
    }

    /// Fraction of considered candidates that survived (0.0 when none were
    /// considered). A *smaller* ratio means tighter, more efficient selection.
    pub fn survival_ratio(&self) -> f64 {
        if self.considered == 0 {
            0.0
        } else {
            self.survivors.len() as f64 / self.considered as f64
        }
    }
}

/// The result of a join step: the bounded, de-duplicated, order-stable pack of
/// selected ids that the consumer composes its output from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JoinOutcome {
    pub selected: Vec<String>,
}

impl JoinOutcome {
    /// Number of ids in the pack.
    pub fn size(&self) -> usize {
        self.selected.len()
    }
}

/// A full meet→join record, mirroring the staircase shape used for
/// orchestration so consumers report survival efficiency identically.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaircaseReport {
    pub candidate_count: usize,
    pub surviving_candidate_count: usize,
    pub pack_size: usize,
    pub joined_summary: Vec<String>,
}

impl StaircaseReport {
    /// Fraction of candidates that survived the meet step (0.0 when there were no
    /// candidates).
    pub fn meet_survival_ratio(&self) -> f64 {
        if self.candidate_count == 0 {
            0.0
        } else {
            self.surviving_candidate_count as f64 / self.candidate_count as f64
        }
    }
}

/// Keep candidates whose score is at or above `threshold`, sorted by descending
/// score (ties keep input order). The reusable default meet rule.
pub fn survive(candidates: Vec<Candidate>, threshold: f64) -> MeetOutcome {
    let considered = candidates.len();
    let mut survivors: Vec<Candidate> = candidates
        .into_iter()
        .filter(|candidate| candidate.score >= threshold)
        .collect();
    survivors.sort_by(|left, right| right.score.total_cmp(&left.score));
    MeetOutcome {
        considered,
        survivors,
    }
}

/// Fold ids into a bounded, de-duplicated, order-stable pack: keep first
/// occurrence of each id, drop the rest, and stop at `cap` (a `cap` of 0 means
/// unbounded). The reusable default join rule.
pub fn fold(ids: impl IntoIterator<Item = String>, cap: usize) -> JoinOutcome {
    let mut seen = BTreeSet::new();
    let mut selected = Vec::new();
    for id in ids {
        if cap != 0 && selected.len() >= cap {
            break;
        }
        if seen.insert(id.clone()) {
            selected.push(id);
        }
    }
    JoinOutcome { selected }
}

/// A consumer that selects context from its own corpus via the meet/join
/// staircase. Implement [`meet`](Staircase::meet) and [`join`](Staircase::join);
/// [`climb`](Staircase::climb) composes them and reports survival efficiency.
pub trait Staircase {
    /// The corpus item type the consumer selects over.
    type Item;
    /// The query type (e.g. a ticket, a pulse intent) selection is driven by.
    type Query;

    /// Narrow and score `items` for `query`, returning the survivors.
    fn meet(&self, query: &Self::Query, items: &[Self::Item]) -> MeetOutcome;

    /// Fold the meet survivors into the final bounded, deduplicated pack.
    fn join(&self, items: &[Self::Item], meet: &MeetOutcome) -> JoinOutcome;

    /// Run meet then join and emit a [`StaircaseReport`].
    fn climb(&self, query: &Self::Query, items: &[Self::Item]) -> (JoinOutcome, StaircaseReport) {
        let meet = self.meet(query, items);
        let join = self.join(items, &meet);
        let report = StaircaseReport {
            candidate_count: meet.considered,
            surviving_candidate_count: meet.surviving_count(),
            pack_size: join.size(),
            joined_summary: join.selected.clone(),
        };
        (join, report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survive_thresholds_and_sorts_by_descending_score() {
        let outcome = survive(
            vec![
                Candidate::new("a", 0.2),
                Candidate::new("b", 0.9),
                Candidate::new("c", 0.5),
            ],
            0.5,
        );
        assert_eq!(outcome.considered, 3);
        assert_eq!(
            outcome
                .survivors
                .iter()
                .map(|candidate| candidate.id.as_str())
                .collect::<Vec<_>>(),
            vec!["b", "c"]
        );
    }

    #[test]
    fn survival_ratio_handles_empty_and_basic() {
        assert_eq!(survive(vec![], 0.5).survival_ratio(), 0.0);
        let outcome = MeetOutcome {
            considered: 10,
            survivors: vec![Candidate::new("x", 1.0); 4],
        };
        assert_eq!(outcome.survival_ratio(), 0.4);
        assert_eq!(outcome.surviving_count(), 4);
    }

    #[test]
    fn fold_dedups_keeps_first_and_caps() {
        let outcome = fold(["a", "b", "a", "c", "d"].into_iter().map(String::from), 3);
        assert_eq!(outcome.selected, vec!["a", "b", "c"]);
        assert_eq!(outcome.size(), 3);
    }

    #[test]
    fn fold_cap_zero_is_unbounded() {
        let outcome = fold(["a", "b", "c"].into_iter().map(String::from), 0);
        assert_eq!(outcome.size(), 3);
    }

    #[test]
    fn report_survival_ratio_matches_counts() {
        let report = StaircaseReport {
            candidate_count: 8,
            surviving_candidate_count: 2,
            pack_size: 2,
            joined_summary: vec!["a".to_string(), "b".to_string()],
        };
        assert_eq!(report.meet_survival_ratio(), 0.25);
        let empty = StaircaseReport {
            candidate_count: 0,
            surviving_candidate_count: 0,
            pack_size: 0,
            joined_summary: vec![],
        };
        assert_eq!(empty.meet_survival_ratio(), 0.0);
    }

    struct WordOverlap;

    impl Staircase for WordOverlap {
        type Item = (String, Vec<String>);
        type Query = Vec<String>;

        fn meet(&self, query: &Vec<String>, items: &[(String, Vec<String>)]) -> MeetOutcome {
            let candidates = items
                .iter()
                .map(|(id, tags)| {
                    let hits = tags.iter().filter(|tag| query.contains(tag)).count();
                    Candidate::new(id.clone(), hits as f64)
                })
                .collect();
            survive(candidates, 1.0)
        }

        fn join(&self, _items: &[(String, Vec<String>)], meet: &MeetOutcome) -> JoinOutcome {
            fold(
                meet.survivors.iter().map(|candidate| candidate.id.clone()),
                2,
            )
        }
    }

    #[test]
    fn climb_composes_meet_and_join_into_report() {
        let engine = WordOverlap;
        let items = vec![
            ("kb-1".to_string(), vec!["billing".to_string()]),
            (
                "kb-2".to_string(),
                vec!["billing".to_string(), "refund".to_string()],
            ),
            ("kb-3".to_string(), vec!["network".to_string()]),
        ];
        let query = vec!["billing".to_string(), "refund".to_string()];
        let (pack, report) = engine.climb(&query, &items);
        // kb-2 (2 hits) and kb-1 (1 hit) survive; kb-3 does not.
        assert_eq!(report.candidate_count, 3);
        assert_eq!(report.surviving_candidate_count, 2);
        assert_eq!(pack.selected, vec!["kb-2", "kb-1"]);
        assert_eq!(report.meet_survival_ratio(), 2.0 / 3.0);
    }
}
