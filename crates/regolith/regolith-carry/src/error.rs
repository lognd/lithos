//! Why a carry was refused: [`AcceptError`], one registered code per refusal.

use std::fmt;

use regolith_diag::{Code, Diagnostic};

/// The refusal classes of the acceptance matrix (lithos 4.8, 2.4.6 checks 2 and 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Refusal {
    /// `R00801 format_version_unsupported`.
    FormatVersionUnsupported,
    /// `R00802 header_order_invalid`.
    HeaderOrderInvalid,
    /// `R00803 kind_unregistered`.
    KindUnregistered,
    /// `R00804 record_order_invalid` (also every non-canonical text form, and an inline body
    /// over 64 KiB).
    RecordOrderInvalid,
    /// `R00805 number_not_exact`.
    NumberNotExact,
    /// `R00806 enclosure_malformed`.
    EnclosureMalformed,
    /// `R00807 profile_version_unsupported`.
    ProfileVersionUnsupported,
    /// `R00808 producer_version_unpinned`.
    ProducerVersionUnpinned,
    /// `R00809 origin_fields_missing`.
    OriginFieldsMissing,
    /// `R00810 signature_invalid`.
    SignatureInvalid,
    /// `R00811 status_invalid`.
    StatusInvalid,
    /// `R00812 claim_mode_invalid`.
    ClaimModeInvalid,
    /// `R00813 platform_scope_mismatch`.
    PlatformScopeMismatch,
    /// `R26002 registry_mismatch`: a registered type at another schema version or role.
    RegistryMismatch,
}

impl Refusal {
    /// The code and slug, e.g. `("R00801", "format_version_unsupported")`.
    pub fn code_text(self) -> (&'static str, &'static str) {
        match self {
            Refusal::FormatVersionUnsupported => ("R00801", "format_version_unsupported"),
            Refusal::HeaderOrderInvalid => ("R00802", "header_order_invalid"),
            Refusal::KindUnregistered => ("R00803", "kind_unregistered"),
            Refusal::RecordOrderInvalid => ("R00804", "record_order_invalid"),
            Refusal::NumberNotExact => ("R00805", "number_not_exact"),
            Refusal::EnclosureMalformed => ("R00806", "enclosure_malformed"),
            Refusal::ProfileVersionUnsupported => ("R00807", "profile_version_unsupported"),
            Refusal::ProducerVersionUnpinned => ("R00808", "producer_version_unpinned"),
            Refusal::OriginFieldsMissing => ("R00809", "origin_fields_missing"),
            Refusal::SignatureInvalid => ("R00810", "signature_invalid"),
            Refusal::StatusInvalid => ("R00811", "status_invalid"),
            Refusal::ClaimModeInvalid => ("R00812", "claim_mode_invalid"),
            Refusal::PlatformScopeMismatch => ("R00813", "platform_scope_mismatch"),
            Refusal::RegistryMismatch => ("R26002", "registry_mismatch"),
        }
    }
}

/// Every code this crate emits, with its slug; a test checks each against `CODES.md`.
pub const EMITTED_CODES: &[(&str, &str)] = &[
    ("R00801", "format_version_unsupported"),
    ("R00802", "header_order_invalid"),
    ("R00803", "kind_unregistered"),
    ("R00804", "record_order_invalid"),
    ("R00805", "number_not_exact"),
    ("R00806", "enclosure_malformed"),
    ("R00807", "profile_version_unsupported"),
    ("R00808", "producer_version_unpinned"),
    ("R00809", "origin_fields_missing"),
    ("R00810", "signature_invalid"),
    ("R00811", "status_invalid"),
    ("R00812", "claim_mode_invalid"),
    ("R00813", "platform_scope_mismatch"),
    ("R26002", "registry_mismatch"),
    ("R26003", "subject_unresolved"),
    ("R26004", "carry_hand_edited"),
    ("R26005", "carry_stale"),
    ("R26007", "carry_failed"),
    ("M00101", "lock_mismatch"),
    ("M00108", "lock_conflict_markers"),
];

/// A refused carry: the class, the 1-based line (0 when not tied to a line) and what was wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptError {
    /// The refusal class.
    pub refusal: Refusal,
    /// The 1-based line of the fault, 0 for the whole file.
    pub line: usize,
    /// What was wrong, for the note.
    pub detail: String,
}

impl AcceptError {
    pub(crate) fn new(refusal: Refusal, line: usize, detail: impl Into<String>) -> AcceptError {
        AcceptError {
            refusal,
            line,
            detail: detail.into(),
        }
    }

    /// The diagnostic code.
    ///
    /// # Panics
    /// Never: every code is a literal that parses (tested).
    pub fn code(&self) -> Code {
        self.refusal.code_text().0.parse().expect("a literal code")
    }

    /// The slug of the code.
    pub fn slug(&self) -> &'static str {
        self.refusal.code_text().1
    }

    /// The diagnostic, with the line and detail as note and witness.
    pub fn to_diag(&self) -> Diagnostic {
        Diagnostic::new(self.code())
            .witness("line", self.line.to_string())
            .note(self.detail.clone())
    }
}

impl fmt::Display for AcceptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (c, s) = self.refusal.code_text();
        write!(f, "{c} {s}: line {}: {}", self.line, self.detail)
    }
}

impl std::error::Error for AcceptError {}

/// A diagnostic for a code this crate emits outside parse (`R26003`..`R26007`, `M001xx`).
pub(crate) fn diag(code: &'static str) -> Diagnostic {
    Diagnostic::new(code.parse().expect("a literal code"))
}
