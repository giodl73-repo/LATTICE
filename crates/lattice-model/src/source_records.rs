//! Shared source custody and ingest records.

use crate::{Bond, BondKind, FixtureTier, Grain, LaunchReadinessFixture, TinyModelFixture};

/// Documented migration default for the four custody fields added by the
/// Live Search L06 follow-on. Legacy TSV rows (9 columns) read back from
/// disk get this sentinel for `refresh_status`, `refresh_check`,
/// `custody_owner`, and `custody_distributor`. The same sentinel is also
/// used by the back-compat `SourcePointer::new` constructor so legacy
/// call sites (fixtures, synthetic generators, `registry add` flag-driven
/// requests that pre-date the four new flags) keep compiling.
///
/// **Registration boundary:** real registration paths (the `registry pilot`
/// CLI surface in particular) MUST use `SourcePointer::with_custody` and
/// supply real values. This sentinel is the *migration* default, never the
/// *registration* default; the pulse-card boundary forbids silent defaults
/// on the registration path.
pub const SOURCE_POINTER_LEGACY_CUSTODY_FIELD: &str = "unspecified-legacy-row";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourcePointer {
    pub source_id: String,
    pub owner_repo: String,
    pub work_id: String,
    pub fletch_registry_path: String,
    pub fletch_id: String,
    pub proof_ledger_path: String,
    pub proof_record_path: String,
    pub rights_policy: String,
    pub rights_boundary: String,
    pub refresh_status: String,
    pub refresh_check: String,
    pub custody_owner: String,
    pub custody_distributor: String,
}

impl SourcePointer {
    /// Back-compat 9-field constructor. The four custody fields added by the
    /// Live Search L06 follow-on (`refresh_status`, `refresh_check`,
    /// `custody_owner`, `custody_distributor`) are filled with the documented
    /// migration sentinel [`SOURCE_POINTER_LEGACY_CUSTODY_FIELD`].
    ///
    /// New registration paths should use [`SourcePointer::with_custody`] and
    /// supply real values for the four custody fields. This constructor is
    /// retained so existing fixtures, the synthetic generator pointers, and
    /// the legacy `registry add` flag set keep working.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        source_id: impl Into<String>,
        owner_repo: impl Into<String>,
        work_id: impl Into<String>,
        fletch_registry_path: impl Into<String>,
        fletch_id: impl Into<String>,
        proof_ledger_path: impl Into<String>,
        proof_record_path: impl Into<String>,
        rights_policy: impl Into<String>,
        rights_boundary: impl Into<String>,
    ) -> Self {
        Self::with_custody(
            source_id,
            owner_repo,
            work_id,
            fletch_registry_path,
            fletch_id,
            proof_ledger_path,
            proof_record_path,
            rights_policy,
            rights_boundary,
            SOURCE_POINTER_LEGACY_CUSTODY_FIELD,
            SOURCE_POINTER_LEGACY_CUSTODY_FIELD,
            SOURCE_POINTER_LEGACY_CUSTODY_FIELD,
            SOURCE_POINTER_LEGACY_CUSTODY_FIELD,
        )
    }

    /// Full 13-field constructor. Registration paths that have real values
    /// for the four custody fields (notably `registry pilot`, which sources
    /// them verbatim from L05's research doc) must use this constructor.
    #[allow(clippy::too_many_arguments)]
    pub fn with_custody(
        source_id: impl Into<String>,
        owner_repo: impl Into<String>,
        work_id: impl Into<String>,
        fletch_registry_path: impl Into<String>,
        fletch_id: impl Into<String>,
        proof_ledger_path: impl Into<String>,
        proof_record_path: impl Into<String>,
        rights_policy: impl Into<String>,
        rights_boundary: impl Into<String>,
        refresh_status: impl Into<String>,
        refresh_check: impl Into<String>,
        custody_owner: impl Into<String>,
        custody_distributor: impl Into<String>,
    ) -> Self {
        Self {
            source_id: source_id.into(),
            owner_repo: owner_repo.into(),
            work_id: work_id.into(),
            fletch_registry_path: fletch_registry_path.into(),
            fletch_id: fletch_id.into(),
            proof_ledger_path: proof_ledger_path.into(),
            proof_record_path: proof_record_path.into(),
            rights_policy: rights_policy.into(),
            rights_boundary: rights_boundary.into(),
            refresh_status: refresh_status.into(),
            refresh_check: refresh_check.into(),
            custody_owner: custody_owner.into(),
            custody_distributor: custody_distributor.into(),
        }
    }

    pub fn has_required_custody_fields(&self) -> bool {
        self.validate().is_ok()
    }

    pub fn validate(&self) -> SourcePointerValidation {
        let mut errors = Vec::new();
        validate_required(
            &mut errors,
            SourcePointerField::SourceId,
            &self.source_id,
            "source id is required",
        );
        validate_required(
            &mut errors,
            SourcePointerField::OwnerRepo,
            &self.owner_repo,
            "owner repo is required",
        );
        validate_required(
            &mut errors,
            SourcePointerField::WorkId,
            &self.work_id,
            "owner work id is required",
        );
        validate_required(
            &mut errors,
            SourcePointerField::FletchRegistryPath,
            &self.fletch_registry_path,
            "FLETCH registry path is required",
        );
        validate_required(
            &mut errors,
            SourcePointerField::FletchId,
            &self.fletch_id,
            "FLETCH id is required",
        );
        validate_required(
            &mut errors,
            SourcePointerField::ProofLedgerPath,
            &self.proof_ledger_path,
            "proof ledger path is required",
        );
        validate_required(
            &mut errors,
            SourcePointerField::ProofRecordPath,
            &self.proof_record_path,
            "proof record path is required",
        );
        validate_required(
            &mut errors,
            SourcePointerField::RightsPolicy,
            &self.rights_policy,
            "rights policy is required",
        );
        validate_required(
            &mut errors,
            SourcePointerField::RightsBoundary,
            &self.rights_boundary,
            "rights boundary is required",
        );

        SourcePointerValidation { errors }
    }
}

fn validate_required(
    errors: &mut Vec<SourcePointerValidationError>,
    field: SourcePointerField,
    value: &str,
    message: &'static str,
) {
    if value.trim().is_empty() {
        errors.push(SourcePointerValidationError { field, message });
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourcePointerValidation {
    pub errors: Vec<SourcePointerValidationError>,
}

impl SourcePointerValidation {
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourcePointerField {
    SourceId,
    OwnerRepo,
    WorkId,
    FletchRegistryPath,
    FletchId,
    ProofLedgerPath,
    ProofRecordPath,
    RightsPolicy,
    RightsBoundary,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourcePointerValidationError {
    pub field: SourcePointerField,
    pub message: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IngestOutcome {
    Normalized,
    Skipped,
    Rejected,
}

impl IngestOutcome {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Normalized => "normalized",
            Self::Skipped => "skipped",
            Self::Rejected => "rejected",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IngestReceipt {
    pub rule: String,
    pub outcome: IngestOutcome,
    pub source_id: String,
    pub note: String,
}

impl IngestReceipt {
    pub fn new(
        rule: impl Into<String>,
        outcome: IngestOutcome,
        source_id: impl Into<String>,
        note: impl Into<String>,
    ) -> Self {
        Self {
            rule: rule.into(),
            outcome,
            source_id: source_id.into(),
            note: note.into(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IngestRecord {
    pub source_id: String,
    pub owner_repo: String,
    pub work_id: String,
    pub rights_policy: String,
    pub rights_boundary: String,
    pub outcome: IngestOutcome,
    pub grains: Vec<Grain>,
    pub bonds: Vec<Bond>,
    pub receipts: Vec<IngestReceipt>,
}

impl IngestRecord {
    pub fn tiny_fixture(pointer: &SourcePointer) -> Self {
        Self::tier_fixture(pointer, FixtureTier::Tiny)
    }

    pub fn tier_fixture(pointer: &SourcePointer, tier: FixtureTier) -> Self {
        let validation = pointer.validate();
        if !validation.is_ok() {
            return Self::rejected(
                pointer,
                format!(
                    "source pointer failed {} custody validation check(s)",
                    validation.errors.len()
                ),
            );
        }

        let fixture = TinyModelFixture::from_tier(
            tier,
            pointer.source_id.clone(),
            pointer.rights_policy.clone(),
        );
        Self::normalized(
            pointer,
            fixture.grains,
            fixture.bonds,
            format!("lattice.ingest.{}-fixture", tier.as_str()),
            format!(
                "normalized synthetic {} fixture into grains and bonds",
                tier.as_str()
            ),
        )
    }

    pub fn launch_readiness_fixture(pointer: &SourcePointer) -> Self {
        Self::launch_readiness_fixture_with_generated_per_department(pointer, 45)
    }

    pub fn launch_readiness_fixture_with_generated_per_department(
        pointer: &SourcePointer,
        per_department: usize,
    ) -> Self {
        let validation = pointer.validate();
        if !validation.is_ok() {
            return Self::rejected(
                pointer,
                format!(
                    "source pointer failed {} custody validation check(s)",
                    validation.errors.len()
                ),
            );
        }

        let fixture = LaunchReadinessFixture::parse_with_generated_per_department_for_source(
            pointer.source_id.clone(),
            pointer.rights_policy.clone(),
            per_department,
        );
        let mut bonds = fixture.auto_bonds;
        bonds.extend(
            fixture
                .guidance_bonds
                .into_iter()
                .map(|bond| Bond::new(bond.from, bond.to, BondKind::Requires)),
        );
        Self::normalized(
            pointer,
            fixture.grains,
            bonds,
            "lattice.ingest.launch-readiness-fixture",
            format!(
                "normalized synthetic launch-readiness fixture with {} generated fact(s) per department",
                per_department
            ),
        )
    }

    pub fn skipped(pointer: &SourcePointer, note: impl Into<String>) -> Self {
        Self::empty(pointer, IngestOutcome::Skipped, note)
    }

    pub fn rejected(pointer: &SourcePointer, note: impl Into<String>) -> Self {
        Self::empty(pointer, IngestOutcome::Rejected, note)
    }

    fn empty(pointer: &SourcePointer, outcome: IngestOutcome, note: impl Into<String>) -> Self {
        let note = note.into();
        Self {
            source_id: pointer.source_id.clone(),
            owner_repo: pointer.owner_repo.clone(),
            work_id: pointer.work_id.clone(),
            rights_policy: pointer.rights_policy.clone(),
            rights_boundary: pointer.rights_boundary.clone(),
            outcome,
            grains: Vec::new(),
            bonds: Vec::new(),
            receipts: vec![IngestReceipt::new(
                "lattice.ingest.pointer-validation",
                outcome,
                pointer.source_id.clone(),
                note,
            )],
        }
    }

    fn normalized(
        pointer: &SourcePointer,
        grains: Vec<Grain>,
        bonds: Vec<Bond>,
        rule: impl Into<String>,
        note: impl Into<String>,
    ) -> Self {
        Self {
            source_id: pointer.source_id.clone(),
            owner_repo: pointer.owner_repo.clone(),
            work_id: pointer.work_id.clone(),
            rights_policy: pointer.rights_policy.clone(),
            rights_boundary: pointer.rights_boundary.clone(),
            outcome: IngestOutcome::Normalized,
            grains,
            bonds,
            receipts: vec![IngestReceipt::new(
                rule,
                IngestOutcome::Normalized,
                pointer.source_id.clone(),
                note,
            )],
        }
    }

    pub fn grain_count(&self) -> usize {
        self.grains.len()
    }

    pub fn bond_count(&self) -> usize {
        self.bonds.len()
    }
}
