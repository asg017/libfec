//! Form 3 supplements: the post-election summary (`F3S`) and the
//! consolidation records (`F3Z`/`F3ZT` up to format 8.1, `F3Z1`/`F3Z2` from
//! 8.2 to 8.4).

use jiff::civil::Date;

use crate::covers::fields::{amount, date, text, text_or_empty, Fields};
use crate::itemizations::amount_any;

/// One `F3S` record: Column C of the Form 3 Post-Election Detailed Summary
/// Page, the activity from the day after the general election to the end of
/// the reporting period.
///
/// The first report after an election cycle ends (the 30-day Post-General,
/// or the Year-End report for a candidate not in the general) uses a
/// three-column summary in place of pages 3–4: Column A "Total This Period",
/// Column B the cycle-to-date totals through the general election, and
/// Column C, "a subset of Column A but only includes activity that occurred
/// after the date of the general election"
/// ([fecfrm3posti.pdf p1](https://www.fec.gov/resources/cms-content/documents/policy-guidance/fecfrm3posti.pdf#page=1)).
/// The `F3` record carries Columns A and B; this record carries Column C
/// (FEC format workbook v8.4, sheet `F3S`). It follows the cover in every
/// filing seen.
///
/// Amounts read blank as `0.0`, as on the covers.
///
/// # Versions
///
/// v6.1–8.5 share the 35-field layout. v3–5.3 put the two dates at the end
/// (fields 34–35). Paper P2/P3 have no Lines 6(b), 6(c), 7(a) or 7(b) and
/// carry 6(a) and 7(c) at the end; P1 also has no 11(a)(i) or 11(a)(ii).
/// Paper layouts carry a `beginning_image_number`.
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(module = "libfec.itemizations", frozen, get_all, skip_from_py_object)
)]
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Form3ElectionSummary {
    /// The row type as filed, `F3S`. Column `form_type` (FEC format workbook
    /// v8.4, sheet `F3S`, field 1).
    pub form_type: String,
    /// The filing committee's FEC ID. Column `filer_committee_id_number`
    /// (field 2).
    pub filer_committee_id: String,
    /// "Date - General Election". Column `date_general_election` (field 3).
    pub date_general_election: Option<Date>,
    /// "Date - Day after General Election", where Column C starts. Column
    /// `date_day_after_general_election` (field 4).
    pub date_day_after_general_election: Option<Date>,
    /// Line 6(a), total contributions (no loans) = 11(e). Column
    /// `a_total_contributions_no_loans` (field 5).
    pub line6a_total_contributions: f64,
    /// Line 6(b), total contribution refunds = 20(d). Column
    /// `b_total_contribution_refunds` (field 6).
    pub line6b_total_contribution_refunds: f64,
    /// Line 6(c), net contributions = 6(a) − 6(b). Column
    /// `c_net_contributions` (field 7).
    pub line6c_net_contributions: f64,
    /// Line 7(a), total operating expenditures = 17. Column
    /// `a_total_operating_expenditures` (field 8).
    pub line7a_total_operating_expenditures: f64,
    /// Line 7(b), total offsets to operating expenditures = 14. Column
    /// `b_total_offsets_to_operating_expenditures` (field 9).
    pub line7b_total_offsets_to_operating_expenditures: f64,
    /// Line 7(c), net operating expenditures = 7(a) − 7(b). Column
    /// `c_net_operating_expenditures` (field 10).
    pub line7c_net_operating_expenditures: f64,
    /// Line 11(a)(i), individuals, itemized. Column
    /// `a_i_individuals_itemized` (field 11).
    pub line11a_i_contributions_from_individuals_itemized: f64,
    /// Line 11(a)(ii), individuals, unitemized. Column
    /// `a_ii_individuals_unitemized` (field 12).
    pub line11a_ii_contributions_from_individuals_unitemized: f64,
    /// Line 11(a)(iii), individuals, total. Column `a_iii_individuals_total`
    /// (field 13).
    pub line11a_iii_contributions_from_individuals_total: f64,
    /// Line 11(b), political party committees. Column
    /// `b_political_party_committees` (field 14).
    pub line11b_political_party_committees: f64,
    /// Line 11(c), all other political committees (PACs). Column
    /// `c_all_other_political_committees_pacs` (field 15).
    pub line11c_other_political_committees_pacs: f64,
    /// Line 11(d), the candidate. Column `d_the_candidate` (field 16).
    pub line11d_the_candidate: f64,
    /// Line 11(e), total contributions = 11(a)(iii) + 11(b) + 11(c) + 11(d).
    /// Column `e_total_contributions` (field 17).
    pub line11e_total_contributions: f64,
    /// Line 12, transfers from other authorized committees. Column
    /// `transfers_from_other_auth_committees` (field 18).
    pub line12_transfers_from_authorized: f64,
    /// Line 13(a), loans made or guaranteed by the candidate. Column
    /// `a_loans_made_or_guarn_by_the_candidate` (field 19).
    pub line13a_loans_from_candidate: f64,
    /// Line 13(b), all other loans. Column `b_all_other_loans` (field 20).
    pub line13b_other_loans: f64,
    /// Line 13(c), total loans = 13(a) + 13(b). Column `c_total_loans`
    /// (field 21).
    pub line13c_total_loans: f64,
    /// Line 14, offsets to operating expenditures. Column
    /// `offsets_to_operating_expenditures` (field 22).
    pub line14_offset_to_operating_expenditures: f64,
    /// Line 15, other receipts. Column `other_receipts` (field 23).
    pub line15_other_receipts: f64,
    /// Line 16, total receipts = 11(e) + 12 + 13(c) + 14 + 15. Column
    /// `total_receipts` (field 24).
    pub line16_total_receipts: f64,
    /// Line 17, operating expenditures. Column `operating_expenditures`
    /// (field 25).
    pub line17_operating_expenditures: f64,
    /// Line 18, transfers to other authorized committees. Column
    /// `transfers_to_other_auth_committees` (field 26).
    pub line18_transfers_to_authorized: f64,
    /// Line 19(a), loan repayments by the candidate. Column
    /// `a_loan_repayment_by_candidate` (field 27).
    pub line19a_candidate_loan_repayments: f64,
    /// Line 19(b), repayments of all other loans. Column
    /// `b_loan_repayments_all_other_loans` (field 28).
    pub line19b_other_loan_repayments: f64,
    /// Line 19(c), total loan repayments = 19(a) + 19(b). Column
    /// `c_total_loan_repayments` (field 29).
    pub line19c_total_loan_repayments: f64,
    /// Line 20(a), refunds to individuals other than political committees.
    /// Column `a_refund_individuals_other_than_pol_cmtes` (field 30).
    pub line20a_refunds_to_individuals: f64,
    /// Line 20(b), refunds to political party committees. Column
    /// `b_refund_political_party_committees` (field 31).
    pub line20b_refunds_to_party_committees: f64,
    /// Line 20(c), refunds to other political committees. Column
    /// `c_refund_other_political_committees` (field 32).
    pub line20c_refunds_to_other_committees: f64,
    /// Line 20(d), total contribution refunds = 20(a) + 20(b) + 20(c).
    /// Column `d_total_contributions_refunds` (field 33).
    pub line20d_total_refunds: f64,
    /// Line 21, other disbursements. Column `other_disbursements` (field 34).
    pub line21_other_disbursements: f64,
    /// Line 22, total disbursements = 17 + 18 + 19(c) + 20(d) + 21. Column
    /// `total_disbursements` (field 35).
    pub line22_total_disbursements: f64,
    /// The scanned page of a paper filing. Column `beginning_image_number`
    /// (paper layouts only).
    pub image_number: Option<String>,
}

impl Form3ElectionSummary {
    pub fn from_data<F: Fields + ?Sized>(data: &F) -> Option<Self> {
        Some(Self {
            form_type: text_or_empty(data, "form_type"),
            filer_committee_id: text_or_empty(data, "filer_committee_id_number"),
            date_general_election: date(data, "date_general_election"),
            date_day_after_general_election: date(data, "date_day_after_general_election"),
            line6a_total_contributions: amount(data, "a_total_contributions_no_loans"),
            line6b_total_contribution_refunds: amount(data, "b_total_contribution_refunds"),
            line6c_net_contributions: amount(data, "c_net_contributions"),
            line7a_total_operating_expenditures: amount(data, "a_total_operating_expenditures"),
            line7b_total_offsets_to_operating_expenditures: amount(
                data,
                "b_total_offsets_to_operating_expenditures",
            ),
            line7c_net_operating_expenditures: amount(data, "c_net_operating_expenditures"),
            line11a_i_contributions_from_individuals_itemized: amount(
                data,
                "a_i_individuals_itemized",
            ),
            line11a_ii_contributions_from_individuals_unitemized: amount(
                data,
                "a_ii_individuals_unitemized",
            ),
            line11a_iii_contributions_from_individuals_total: amount(
                data,
                "a_iii_individuals_total",
            ),
            line11b_political_party_committees: amount(data, "b_political_party_committees"),
            line11c_other_political_committees_pacs: amount(
                data,
                "c_all_other_political_committees_pacs",
            ),
            line11d_the_candidate: amount(data, "d_the_candidate"),
            line11e_total_contributions: amount(data, "e_total_contributions"),
            line12_transfers_from_authorized: amount(data, "transfers_from_other_auth_committees"),
            line13a_loans_from_candidate: amount(data, "a_loans_made_or_guarn_by_the_candidate"),
            line13b_other_loans: amount(data, "b_all_other_loans"),
            line13c_total_loans: amount(data, "c_total_loans"),
            line14_offset_to_operating_expenditures: amount(
                data,
                "offsets_to_operating_expenditures",
            ),
            line15_other_receipts: amount(data, "other_receipts"),
            line16_total_receipts: amount(data, "total_receipts"),
            line17_operating_expenditures: amount(data, "operating_expenditures"),
            line18_transfers_to_authorized: amount(data, "transfers_to_other_auth_committees"),
            line19a_candidate_loan_repayments: amount(data, "a_loan_repayment_by_candidate"),
            line19b_other_loan_repayments: amount(data, "b_loan_repayments_all_other_loans"),
            line19c_total_loan_repayments: amount(data, "c_total_loan_repayments"),
            line20a_refunds_to_individuals: amount(
                data,
                "a_refund_individuals_other_than_pol_cmtes",
            ),
            line20b_refunds_to_party_committees: amount(
                data,
                "b_refund_political_party_committees",
            ),
            line20c_refunds_to_other_committees: amount(
                data,
                "c_refund_other_political_committees",
            ),
            line20d_total_refunds: amount(data, "d_total_contributions_refunds"),
            line21_other_disbursements: amount(data, "other_disbursements"),
            line22_total_disbursements: amount(data, "total_disbursements"),
            image_number: text(data, "beginning_image_number"),
        })
    }
}

/// One Form 3Z consolidation record: the summary of one authorized committee
/// of a candidate whose principal campaign committee files a consolidated
/// report, or the totals over all of them.
///
/// A valid set is one record for the principal campaign committee, one per
/// other authorized committee, and one totals record whose "amounts = Sum of
/// corresponding amounts on all F3Z1 records" (FEC format workbook v8.4,
/// sheets `F3Z1`, `F3Z2`). Up to format 8.1 the per-committee row type is
/// `F3Z` and the totals row `F3ZT`, which "is a 'totals' record" (FEC format
/// workbook v8.0, sheet `F3Z`, field 1); 8.2 renamed them `F3Z1` (Part 1) and
/// `F3Z2` (Part 2), and 8.5 dropped them ("no longer needed to include F3Z1
/// details in F3", FEC format workbook v8.5, `SUMMARY OF CHANGES`). See
/// [`Form3Consolidation::is_total`].
///
/// **Position.** Filing software puts these records either right after the
/// cover or after every itemization, sometimes with `TEXT` records on either
/// side; they are never between schedule rows. Read the whole filing to find
/// them.
///
/// Amounts read blank as `0.0`, as on the covers. Line numbers are those of
/// Form 3.
///
/// # Versions
///
/// `F3Z1`/`F3Z2` (8.2–8.4) and `F3Z`/`F3ZT` (1–8.1) carry the same amounts in
/// a different order (the debts and net figures moved from the end to fields
/// 8–11). The totals rows have no authorized committee: `F3Z2` drops fields
/// 6–7, and `F3ZT` should leave them blank. Paper P2/P3 `F3Z` has no
/// authorized committee ID; P1 has no authorized committee at all. Paper
/// layouts carry an `image_number`.
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(module = "libfec.itemizations", frozen, get_all, skip_from_py_object)
)]
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Form3Consolidation {
    /// The row type as filed: `F3Z1`, `F3Z2`, `F3Z` or `F3ZT`. Column
    /// `form_type` (FEC format workbook v8.4, sheet `F3Z1`, field 1).
    pub form_type: String,
    /// The principal campaign committee's FEC ID, the same as on the `F3`
    /// record. Column `filer_committee_id_number` (field 2).
    pub filer_committee_id: String,
    /// The principal campaign committee's name. Column
    /// `principal_committee_name` (field 3).
    pub principal_committee_name: Option<String>,
    /// The report's coverage start, the same as on the `F3` record. Column
    /// `coverage_from_date` (field 4).
    pub coverage_from_date: Option<Date>,
    /// The report's coverage end. Column `coverage_through_date` (field 5).
    pub coverage_through_date: Option<Date>,
    /// The authorized committee this row summarizes; the principal campaign
    /// committee's own ID on its row. Blank on totals rows. Column
    /// `authorized_committee_id_number` (field 6).
    pub authorized_committee_id: Option<String>,
    /// The authorized committee's name. Column `authorized_committee_name`
    /// (field 7).
    pub authorized_committee_name: Option<String>,
    /// True for the totals record (`F3Z2`, `F3ZT`), whose amounts are the
    /// sum of the per-committee records; false for a per-committee record
    /// (`F3Z1`, `F3Z`). From the row type.
    pub is_total: bool,
    /// Line 6(c), net contributions. Column `col_a_net_contributions`
    /// (field 8).
    pub line6c_net_contributions: f64,
    /// Line 7(c), net operating expenditures. Column
    /// `col_a_net_operating_expenditures` (field 9).
    pub line7c_net_operating_expenditures: f64,
    /// Line 9, debts and obligations owed to the committee. Column
    /// `col_a_debts_to` (field 10).
    pub line9_debts_owed_to_committee: f64,
    /// Line 10, debts and obligations owed by the committee. Column
    /// `col_a_debts_by` (field 11).
    pub line10_debts_owed_by_committee: f64,
    /// Line 11(a), contributions from individuals/persons other than
    /// political committees (the 11(a)(iii) total). Column
    /// `col_a_individual_contributions` (field 12); up to 8.1
    /// `col_a_individual_contributions_itemized`, which despite its name is
    /// "11(a)iii individuals total" (FEC format workbook v8.0, sheet `F3Z`,
    /// field 8).
    pub line11a_contributions_from_individuals: f64,
    /// Line 11(b), political party committees. Column
    /// `col_a_political_party_contributions` (field 13).
    pub line11b_political_party_committees: f64,
    /// Line 11(c), other political committees. Column
    /// `col_a_pac_contributions` (field 14).
    pub line11c_other_political_committees: f64,
    /// Line 11(d), the candidate. Column `col_a_candidate_contributions`
    /// (field 15).
    pub line11d_the_candidate: f64,
    /// Line 11(e), total contributions. Column `col_a_total_contributions`
    /// (field 16).
    pub line11e_total_contributions: f64,
    /// Line 12, transfers from other authorized committees. Column
    /// `col_a_transfers_from_authorized` (field 17).
    pub line12_transfers_from_authorized: f64,
    /// Line 13(a), loans made or guaranteed by the candidate. Column
    /// `col_a_candidate_loans` (field 18).
    pub line13a_loans_from_candidate: f64,
    /// Line 13(b), all other loans. Column `col_a_other_loans` (field 19).
    pub line13b_other_loans: f64,
    /// Line 13(c), total loans. Column `col_a_total_loans` (field 20).
    pub line13c_total_loans: f64,
    /// Line 14, offsets to operating expenditures. Column
    /// `col_a_offset_to_operating_expenditures` (field 21).
    pub line14_offset_to_operating_expenditures: f64,
    /// Line 15, other receipts. Column `col_a_other_receipts` (field 22).
    pub line15_other_receipts: f64,
    /// Line 16, total receipts. Column `col_a_total_receipts` (field 23).
    pub line16_total_receipts: f64,
    /// Line 17, operating expenditures. Column `col_a_operating_expenditures`
    /// (field 24).
    pub line17_operating_expenditures: f64,
    /// Line 18, transfers to other authorized committees. Column
    /// `col_a_transfers_to_authorized` (field 25).
    pub line18_transfers_to_authorized: f64,
    /// Line 19(a), repayments of loans made or guaranteed by the candidate.
    /// Column `col_a_candidate_loan_repayments` (field 26).
    pub line19a_candidate_loan_repayments: f64,
    /// Line 19(b), other loan repayments. Column
    /// `col_a_other_loan_repayments` (field 27).
    pub line19b_other_loan_repayments: f64,
    /// Line 19(c), total loan repayments. Column
    /// `col_a_total_loan_repayments` (field 28).
    pub line19c_total_loan_repayments: f64,
    /// Line 20(a), refunds to individuals/persons. Column
    /// `col_a_refunds_to_individuals` (field 29).
    pub line20a_refunds_to_individuals: f64,
    /// Line 20(b), refunds to political party committees. Column
    /// `col_a_refunds_to_party_committees` (field 30).
    pub line20b_refunds_to_party_committees: f64,
    /// Line 20(c), refunds to other political committees. Column
    /// `col_a_refunds_to_other_committees` (field 31).
    pub line20c_refunds_to_other_committees: f64,
    /// Line 20(d), total contribution refunds. Column `col_a_total_refunds`
    /// (field 32).
    pub line20d_total_refunds: f64,
    /// Line 21, other disbursements. Column `col_a_other_disbursements`
    /// (field 33).
    pub line21_other_disbursements: f64,
    /// Line 22, total disbursements. Column `col_a_total_disbursements`
    /// (field 34).
    pub line22_total_disbursements: f64,
    /// Line 23, cash on hand at the beginning of the reporting period.
    /// Column `col_a_cash_beginning_reporting_period` (field 35).
    pub line23_cash_on_hand_beginning: f64,
    /// Line 27, cash on hand at the close of the reporting period. Column
    /// `col_a_cash_on_hand_close` (field 36).
    pub line27_cash_on_hand_close: f64,
    /// The scanned page of a paper filing. Column `image_number` (paper
    /// layouts only).
    pub image_number: Option<String>,
}

impl Form3Consolidation {
    pub fn from_data<F: Fields + ?Sized>(data: &F) -> Option<Self> {
        Some(Self {
            form_type: text_or_empty(data, "form_type"),
            filer_committee_id: text_or_empty(data, "filer_committee_id_number"),
            principal_committee_name: text(data, "principal_committee_name"),
            coverage_from_date: date(data, "coverage_from_date"),
            coverage_through_date: date(data, "coverage_through_date"),
            authorized_committee_id: text(data, "authorized_committee_id_number"),
            authorized_committee_name: text(data, "authorized_committee_name"),
            is_total: {
                let t = text_or_empty(data, "form_type");
                t.eq_ignore_ascii_case("F3Z2") || t.eq_ignore_ascii_case("F3ZT")
            },
            line6c_net_contributions: amount(data, "col_a_net_contributions"),
            line7c_net_operating_expenditures: amount(data, "col_a_net_operating_expenditures"),
            line9_debts_owed_to_committee: amount(data, "col_a_debts_to"),
            line10_debts_owed_by_committee: amount(data, "col_a_debts_by"),
            line11a_contributions_from_individuals: amount_any(
                data,
                &[
                    "col_a_individual_contributions",
                    "col_a_individual_contributions_itemized",
                ],
            ),
            line11b_political_party_committees: amount(data, "col_a_political_party_contributions"),
            line11c_other_political_committees: amount(data, "col_a_pac_contributions"),
            line11d_the_candidate: amount(data, "col_a_candidate_contributions"),
            line11e_total_contributions: amount(data, "col_a_total_contributions"),
            line12_transfers_from_authorized: amount(data, "col_a_transfers_from_authorized"),
            line13a_loans_from_candidate: amount(data, "col_a_candidate_loans"),
            line13b_other_loans: amount(data, "col_a_other_loans"),
            line13c_total_loans: amount(data, "col_a_total_loans"),
            line14_offset_to_operating_expenditures: amount(
                data,
                "col_a_offset_to_operating_expenditures",
            ),
            line15_other_receipts: amount(data, "col_a_other_receipts"),
            line16_total_receipts: amount(data, "col_a_total_receipts"),
            line17_operating_expenditures: amount(data, "col_a_operating_expenditures"),
            line18_transfers_to_authorized: amount(data, "col_a_transfers_to_authorized"),
            line19a_candidate_loan_repayments: amount(data, "col_a_candidate_loan_repayments"),
            line19b_other_loan_repayments: amount(data, "col_a_other_loan_repayments"),
            line19c_total_loan_repayments: amount(data, "col_a_total_loan_repayments"),
            line20a_refunds_to_individuals: amount(data, "col_a_refunds_to_individuals"),
            line20b_refunds_to_party_committees: amount(data, "col_a_refunds_to_party_committees"),
            line20c_refunds_to_other_committees: amount(data, "col_a_refunds_to_other_committees"),
            line20d_total_refunds: amount(data, "col_a_total_refunds"),
            line21_other_disbursements: amount(data, "col_a_other_disbursements"),
            line22_total_disbursements: amount(data, "col_a_total_disbursements"),
            line23_cash_on_hand_beginning: amount(data, "col_a_cash_beginning_reporting_period"),
            line27_cash_on_hand_close: amount(data, "col_a_cash_on_hand_close"),
            image_number: text(data, "image_number"),
        })
    }
}
