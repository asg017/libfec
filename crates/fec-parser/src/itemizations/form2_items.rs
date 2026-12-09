//! Form 2 supplements: the additional authorized committees (`F2S`) of a
//! Statement of Candidacy.

use crate::covers::fields::{text, text_or_empty, Fields};
use crate::covers::Form2Committee;

/// One `F2S` record: a further committee the candidate authorizes, beyond
/// the one on the `F2` record (Line 8 of Form 2, "Other Authorized
/// Committees"). "First instance of Other Authorized Committee must be coded
/// on the F2 record" (FEC format workbook v8.4, sheet `F2S`). Rows follow the
/// cover in every filing seen.
///
/// # Versions
///
/// v6.1–8.5 share the 9-field layout. Paper layouts (P3.2–P3.4) add an
/// `image_number`.
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(module = "libfec.itemizations", frozen, get_all, skip_from_py_object)
)]
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Form2Supplement {
    /// The row type as filed, `F2S`. Column `form_type` (FEC format workbook
    /// v8.4, sheet `F2S`, field 1).
    pub form_type: String,
    /// The filing candidate's FEC ID ("FILER CANDIDATE ID NUMBER"). Column
    /// `candidate_id_number` (field 2).
    pub candidate_id: String,
    /// The authorized committee: "AUTH COMMITTEE ID NUMBER", "AUTH COMMITTEE
    /// NAME" and its address. Columns `authorized_committee_id_number`,
    /// `authorized_committee_name`, `authorized_committee_street_1` …
    /// `authorized_committee_zip_code` (fields 3–9).
    pub authorized_committee: Form2Committee,
    /// The scanned page of a paper filing. Column `image_number` (paper
    /// layouts only).
    pub image_number: Option<String>,
}

impl Form2Supplement {
    pub fn from_data<F: Fields + ?Sized>(data: &F) -> Option<Self> {
        Some(Self {
            form_type: text_or_empty(data, "form_type"),
            candidate_id: text_or_empty(data, "candidate_id_number"),
            authorized_committee: Form2Committee::from_prefixed(data, "authorized_committee_"),
            image_number: text(data, "image_number"),
        })
    }
}
