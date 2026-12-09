//! Form 1 supplements: the additional-information records (`F1S`) that
//! continue a Statement of Organization.

use crate::covers::fields::{text, text_or_empty, Fields};
use crate::covers::{Form1Affiliated, Form1Bank, Form1Contact};
use crate::itemizations::text_any;

/// One `F1S` record: the parts of a Form 1 "Statement of Organization" that
/// do not fit on the cover record. The `F1` record holds only the first
/// connected organization or affiliate (Line 6), the first designated agent
/// (Line 8) and the first two banks (Line 9); each further one, and every
/// committee taking part in a joint fundraiser (Line 5), goes on an `F1S`
/// (FEC format workbook v8.4, sheet `F1S`: "First instance of Connected Org,
/// Affiliated Cmtte, JFR, or Leadership PAC must be coded on the F1 record",
/// "First two (2) instances of Banks or Other Depositories must be coded on
/// the F1 record").
///
/// A row fills any mix of the four parts, so each is an `Option`: most rows
/// fill one, but every combination occurs in filed reports, and some fill all
/// four (e.g. filing 1916797). Rows follow the cover in every filing seen.
///
/// # Versions
///
/// v6.2–8.4 share the 36-field layout. 8.5 inserts the participant's
/// committee type at field 5 (FEC format workbook v8.5, sheet `F1S`). 6.1
/// has no joint fundraising part but an `affiliated_organization_type`, and
/// its affiliate has no person's name or candidate ID. v3–5.x `F1S` repeats
/// the whole 62–63 column `F1` layout (committee, treasurer, custodian, …);
/// only its affiliate, agent and bank are read, and its agent's name is one
/// combined `agent_name` column, split on the filing's name delimiter. Paper
/// layouts (P1–P3.4) carry a `beginning_image_number`; P1–P2.3 have no joint
/// fundraising part.
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(module = "libfec.itemizations", frozen, get_all, skip_from_py_object)
)]
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Form1Supplement {
    /// The row type as filed, `F1S`. Column `form_type` (FEC format workbook
    /// v8.4, sheet `F1S`, field 1).
    pub form_type: String,
    /// The filing committee's FEC ID. Column `filer_committee_id_number`
    /// (field 2).
    pub filer_committee_id: String,
    /// Line 5: a committee taking part in a joint fundraiser. Columns
    /// `joint_fund_participant_committee_*` (fields 3–4; 8.5 adds the type
    /// at field 5). `None` when the part is blank.
    pub joint_fundraising_participant: Option<Form1JointFundraisingParticipant>,
    /// Line 6: a further connected organization, affiliated committee, joint
    /// fundraising representative or leadership PAC sponsor. Columns
    /// `affiliated_*` (fields 5–18; 6–19 in 8.5). `None` when blank.
    pub affiliated: Option<Form1Affiliated>,
    /// The affiliate's organization type, in the 6.1, v3–5.x and P1–P2.3
    /// layouts only. Column `affiliated_organization_type` (v3–5.x
    /// `organization_type`).
    pub affiliated_organization_type: Option<String>,
    /// Line 8: a further designated agent. Columns `agent_*` (fields 19–30;
    /// 20–31 in 8.5). `None` when blank.
    pub agent: Option<Form1Contact>,
    /// Line 9: a third or later bank or depository. Columns `bank_*` (fields
    /// 31–36; 32–37 in 8.5). `None` when blank.
    pub bank: Option<Form1Bank>,
    /// The scanned page of a paper filing. Column `beginning_image_number`
    /// (paper layouts only).
    pub image_number: Option<String>,
}

/// Line 5 of Form 1: a committee taking part in the joint fundraiser the
/// filer is the representative for. "All instances of JFP's are coded on
/// separate F1S records" (FEC format workbook v8.4, sheet `F1S`, fields 3–4).
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(module = "libfec.itemizations", frozen, get_all, skip_from_py_object)
)]
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Form1JointFundraisingParticipant {
    /// "JOINT FUND PARTICIPANT CMTTE NAME". Column
    /// `joint_fund_participant_committee_name` (field 3).
    pub committee_name: Option<String>,
    /// "JOINT FUND PARTICIPANT CMTTE FEC-ID". Column
    /// `joint_fund_participant_committee_id_number` (field 4).
    pub committee_id: Option<String>,
    /// 8.5 only: `H`, `S`, `P` or `N`; see
    /// [`Form1JointFundraisingParticipant::committee_type_label`]. Column
    /// `joint_fund_participant_committee_type` (FEC format workbook v8.5,
    /// sheet `F1S`, field 5).
    pub committee_type: Option<String>,
}

impl Form1JointFundraisingParticipant {
    fn from_data<F: Fields + ?Sized>(data: &F) -> Option<Self> {
        let p = Self {
            committee_name: text(data, "joint_fund_participant_committee_name"),
            committee_id: text(data, "joint_fund_participant_committee_id_number"),
            committee_type: text(data, "joint_fund_participant_committee_type"),
        };
        (p.committee_name.is_some() || p.committee_id.is_some() || p.committee_type.is_some())
            .then_some(p)
    }

    /// The workbook's description of
    /// [`Form1JointFundraisingParticipant::committee_type`]: `H` "House", `S`
    /// "Senate", `P` "Presidential", `N` "Unauthorized" (FEC format workbook
    /// v8.5, sheet `F1S`, field 5).
    pub fn committee_type_label(&self) -> Option<&'static str> {
        match self
            .committee_type
            .as_deref()?
            .to_ascii_uppercase()
            .as_str()
        {
            "H" => Some("House"),
            "S" => Some("Senate"),
            "P" => Some("Presidential"),
            "N" => Some("Unauthorized"),
            _ => None,
        }
    }
}

impl Form1Supplement {
    pub fn from_data<F: Fields + ?Sized>(data: &F) -> Option<Self> {
        Some(Self {
            form_type: text_or_empty(data, "form_type"),
            filer_committee_id: text_or_empty(data, "filer_committee_id_number"),
            joint_fundraising_participant: Form1JointFundraisingParticipant::from_data(data),
            affiliated: Form1Affiliated::from_data(data),
            affiliated_organization_type: text_any(
                data,
                &["affiliated_organization_type", "organization_type"],
            ),
            agent: Form1Contact::from_prefixed_opt(data, "agent_"),
            bank: Form1Bank::from_prefixed(data, "bank_"),
            image_number: text(data, "beginning_image_number"),
        })
    }
}
