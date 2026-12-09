//! Form 3P supplements: the post-election summary (`F3PS`), the
//! consolidation records (`F3PZ1`/`F3PZ2`, 8.2–8.4) and the Line 31
//! attachment of items to be liquidated (`F3P31`).

use jiff::civil::Date;

use crate::covers::fields::{amount, date, flag, text, text_or_empty, Fields};
use crate::covers::form3p::STATE_ALLOCATION_COLUMNS;
use crate::covers::Address;
use crate::itemizations::{address_either, amount_any, text_any, CandidateRef, Entity};

/// One `F3PS` record: Column C of the Form 3P Post-Election Detailed Summary
/// Page, the activity from the day after the general election to the end of
/// the reporting period.
///
/// The report whose coverage includes general election day uses a
/// three-column summary in place of the Detailed Summary Page: Column A
/// "Total This Period", Column B the cycle-to-date totals, and Column C,
/// which "only includes activity that occurred after the date of the general
/// election through the end of the reporting period"
/// ([fecfrm3pposti.pdf p1](https://www.fec.gov/resources/cms-content/documents/policy-guidance/fecfrm3pposti.pdf#page=1)).
/// The `F3P` record carries Columns A and B; this record carries Column C
/// (FEC format workbook v8.4, sheet `F3PS`), then one amount per state and
/// their total. It follows the cover in every filing seen.
///
/// Amounts read blank as `0.0`, as on the covers. Line numbers are those of
/// Form 3P.
///
/// # Versions
///
/// v7.0–8.5 share the 92-field layout. v6.1–6.4 have no 17(a)(i) or
/// 17(a)(ii), only the 17(a) total. v3–5.3 have the same columns as 6.x but
/// put the two dates at the end.
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(module = "libfec.itemizations", frozen, get_all, skip_from_py_object)
)]
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Form3PElectionSummary {
    /// The row type as filed, `F3PS`. Column `form_type` (FEC format
    /// workbook v8.4, sheet `F3PS`, field 1).
    pub form_type: String,
    /// The filing committee's FEC ID. Column `filer_committee_id_number`
    /// (field 2).
    pub filer_committee_id: String,
    /// "Date - General Election". Column `date_general_election` (field 3).
    pub date_general_election: Option<Date>,
    /// "Date - Day after General Election", where Column C starts. Column
    /// `date_day_after_general_election` (field 4).
    pub date_day_after_general_election: Option<Date>,
    /// Line 14, net contributions. Column `net_contributions` (field 5).
    pub line14_net_contributions: f64,
    /// Line 15, net expenditures. Column `net_expenditures` (field 6).
    pub line15_net_operating_expenditures: f64,
    /// Line 16, federal funds. Column `federal_funds` (field 7).
    pub line16_federal_funds: f64,
    /// Line 17(a)(i), individuals, itemized; v7.0+ only. Column
    /// `a_i_individuals_itemized` (field 8).
    pub line17a_i_contributions_from_individuals_itemized: f64,
    /// Line 17(a)(ii), individuals, unitemized; v7.0+ only. Column
    /// `a_ii_individuals_unitemized` (field 9).
    pub line17a_ii_contributions_from_individuals_unitemized: f64,
    /// Line 17(a)(iii), individuals, total. Column
    /// `a_iii_individual_contribution_total` (field 10); before v7.0
    /// `a_individuals`.
    pub line17a_iii_contributions_from_individuals_total: f64,
    /// Line 17(b), political party committees. Column
    /// `b_political_party_committees` (field 11).
    pub line17b_political_party_committees: f64,
    /// Line 17(c), other political committees (PACs). Column
    /// `c_other_political_committees_pacs` (field 12).
    pub line17c_other_political_committees: f64,
    /// Line 17(d), the candidate. Column `d_the_candidate` (field 13).
    pub line17d_the_candidate: f64,
    /// Line 17(e), total contributions (other than loans). Column
    /// `e_total_contributions_other_than_loans` (field 14).
    pub line17e_total_contributions: f64,
    /// Line 18, transfers from affiliated/other party committees. Column
    /// `transfers_from_aff_other_party_committees` (field 15).
    pub line18_transfers_from_other_authorized_committee: f64,
    /// Line 19(a), loans received from or guaranteed by the candidate.
    /// Column `a_received_from_or_guaranteed_by_candidate` (field 16).
    pub line19a_loans_received_from_or_guaranteed_by_candidate: f64,
    /// Line 19(b), other loans. Column `b_other_loans` (field 17).
    pub line19b_other_loans: f64,
    /// Line 19(c), total loans. Column `c_total_loans` (field 18).
    pub line19c_total_loans: f64,
    /// Line 20(a), offsets to operating expenditures. Column `a_operating`
    /// (field 19).
    pub line20a_offsets_to_expenditures_operating: f64,
    /// Line 20(b), offsets to fundraising expenditures. Column
    /// `b_fundraising` (field 20).
    pub line20b_offsets_to_expenditures_fundraising: f64,
    /// Line 20(c), offsets to legal and accounting expenditures. Column
    /// `c_legal_and_accounting` (field 21).
    pub line20c_offsets_to_expenditures_legal_and_accounting: f64,
    /// Line 20(d), total offsets to expenditures. Column
    /// `d_total_offsets_to_operating_expenditures` (field 22).
    pub line20d_offsets_to_expenditures_total: f64,
    /// Line 21, other receipts. Column `other_receipts` (field 23).
    pub line21_other_receipts: f64,
    /// Line 22, total receipts. Column `total_receipts` (field 24).
    pub line22_total_receipts: f64,
    /// Line 23, operating expenditures. Column `operating_expenditures`
    /// (field 25).
    pub line23_operating_expenditures: f64,
    /// Line 24, transfers to other authorized committees. Column
    /// `transfers_to_other_authorized_committees` (field 26).
    pub line24_transfers_to_other_authorized_committees: f64,
    /// Line 25, fundraising disbursements. Column
    /// `fundraising_disbursements` (field 27).
    pub line25_fundraising_disbursements: f64,
    /// Line 26, exempt legal and accounting disbursements. Column
    /// `exempt_legal_and_accounting_disbursements` (field 28).
    pub line26_exempt_legal_and_accounting_disbursements: f64,
    /// Line 27(a), loan repayments made or guaranteed by the candidate.
    /// Column `a_made_or_guaranteed_by_the_candidate` (field 29).
    pub line27a_loan_repayments_candidate: f64,
    /// Line 27(b), other loan repayments. Column `b_other_repayments`
    /// (field 30).
    pub line27b_loan_repayments_other: f64,
    /// Line 27(c), total loan repayments made. Column
    /// `c_total_loan_repayments_made` (field 31).
    pub line27c_loan_repayments_total: f64,
    /// Line 28(a), refunds to individuals. Column `a_individuals` (field
    /// 32); before v7.0 `a_individuals_TODO_DUP`.
    pub line28a_refunds_to_individuals: f64,
    /// Line 28(b), refunds to political party committees. Column
    /// `b_political_party_committees_TODO_DUP` (field 33).
    pub line28b_refunds_to_political_party_committees: f64,
    /// Line 28(c), refunds to other political committees. Column
    /// `c_other_political_committees` (field 34).
    pub line28c_refunds_to_other_political_committees: f64,
    /// Line 28(d), total contribution refunds. Column
    /// `d_total_contributions_refunds` (field 35).
    pub line28d_refunds_total: f64,
    /// Line 29, other disbursements. Column `other_disbursements` (field 36).
    pub line29_other_disbursements: f64,
    /// Line 30, total disbursements. Column `total_disbursements` (field 37).
    pub line30_total_disbursements: f64,
    /// One amount per jurisdiction, in the order the workbook lists them
    /// (fields 38–91: 50 states, District of Columbia, Puerto Rico, Guam,
    /// Virgin Islands). The workbook gives only the state names; the list is
    /// the one on the `F3P` cover's allocation of primary expenditures by
    /// state ([`crate::covers::Form3PStateAllocations`]). Columns `alabama` …
    /// `virgin_islands`.
    pub state_allocations: Vec<Form3PElectionSummaryStateAllocation>,
    /// "TOTALS", the sum of the state amounts. Column `totals` (field 92).
    pub state_allocations_total: f64,
}

/// One state's amount on an `F3PS` record.
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(module = "libfec.itemizations", frozen, get_all, skip_from_py_object)
)]
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Form3PElectionSummaryStateAllocation {
    /// The state as printed on Form 3P, e.g. `"District of Columbia"`.
    pub state: &'static str,
    /// The amount allocated to it.
    pub amount: f64,
}

impl Form3PElectionSummary {
    pub fn from_data<F: Fields + ?Sized>(data: &F) -> Option<Self> {
        Some(Self {
            form_type: text_or_empty(data, "form_type"),
            filer_committee_id: text_or_empty(data, "filer_committee_id_number"),
            date_general_election: date(data, "date_general_election"),
            date_day_after_general_election: date(data, "date_day_after_general_election"),
            line14_net_contributions: amount(data, "net_contributions"),
            line15_net_operating_expenditures: amount(data, "net_expenditures"),
            line16_federal_funds: amount(data, "federal_funds"),
            line17a_i_contributions_from_individuals_itemized: amount(
                data,
                "a_i_individuals_itemized",
            ),
            line17a_ii_contributions_from_individuals_unitemized: amount(
                data,
                "a_ii_individuals_unitemized",
            ),
            // v7.0+ name the 17(a) total `a_iii_…` and reuse `a_individuals`
            // for 28(a); earlier layouts name 17(a) `a_individuals`.
            line17a_iii_contributions_from_individuals_total: amount_any(
                data,
                &["a_iii_individual_contribution_total", "a_individuals"],
            ),
            line17b_political_party_committees: amount(data, "b_political_party_committees"),
            line17c_other_political_committees: amount(data, "c_other_political_committees_pacs"),
            line17d_the_candidate: amount(data, "d_the_candidate"),
            line17e_total_contributions: amount(data, "e_total_contributions_other_than_loans"),
            line18_transfers_from_other_authorized_committee: amount(
                data,
                "transfers_from_aff_other_party_committees",
            ),
            line19a_loans_received_from_or_guaranteed_by_candidate: amount(
                data,
                "a_received_from_or_guaranteed_by_candidate",
            ),
            line19b_other_loans: amount(data, "b_other_loans"),
            line19c_total_loans: amount(data, "c_total_loans"),
            line20a_offsets_to_expenditures_operating: amount(data, "a_operating"),
            line20b_offsets_to_expenditures_fundraising: amount(data, "b_fundraising"),
            line20c_offsets_to_expenditures_legal_and_accounting: amount(
                data,
                "c_legal_and_accounting",
            ),
            line20d_offsets_to_expenditures_total: amount(
                data,
                "d_total_offsets_to_operating_expenditures",
            ),
            line21_other_receipts: amount(data, "other_receipts"),
            line22_total_receipts: amount(data, "total_receipts"),
            line23_operating_expenditures: amount(data, "operating_expenditures"),
            line24_transfers_to_other_authorized_committees: amount(
                data,
                "transfers_to_other_authorized_committees",
            ),
            line25_fundraising_disbursements: amount(data, "fundraising_disbursements"),
            line26_exempt_legal_and_accounting_disbursements: amount(
                data,
                "exempt_legal_and_accounting_disbursements",
            ),
            line27a_loan_repayments_candidate: amount(
                data,
                "a_made_or_guaranteed_by_the_candidate",
            ),
            line27b_loan_repayments_other: amount(data, "b_other_repayments"),
            line27c_loan_repayments_total: amount(data, "c_total_loan_repayments_made"),
            line28a_refunds_to_individuals: if data
                .raw("a_iii_individual_contribution_total")
                .is_some()
            {
                amount(data, "a_individuals")
            } else {
                amount(data, "a_individuals_TODO_DUP")
            },
            line28b_refunds_to_political_party_committees: amount(
                data,
                "b_political_party_committees_TODO_DUP",
            ),
            line28c_refunds_to_other_political_committees: amount(
                data,
                "c_other_political_committees",
            ),
            line28d_refunds_total: amount(data, "d_total_contributions_refunds"),
            line29_other_disbursements: amount(data, "other_disbursements"),
            line30_total_disbursements: amount(data, "total_disbursements"),
            state_allocations: STATE_ALLOCATION_COLUMNS
                .iter()
                .map(|(column, state)| Form3PElectionSummaryStateAllocation {
                    state,
                    amount: amount(data, column),
                })
                .collect(),
            state_allocations_total: amount(data, "totals"),
        })
    }
}

/// One Form 3PZ consolidation record: the summary of one authorized committee
/// of a presidential candidate whose principal campaign committee files a
/// consolidated report, or the totals over all of them.
///
/// Part 1 (`F3PZ1`) is one record per committee, the principal campaign
/// committee first; Part 2 (`F3PZ2`) is the totals, whose "amounts = Sum of
/// corresponding amounts on all F3PZ1 records" (FEC format workbook v8.4,
/// sheets `F3PZ1`, `F3PZ2`). Format 8.5 dropped both. Like Form 3's
/// consolidation records ([`super::Form3Consolidation`]), they can come
/// right after the cover or after every itemization.
///
/// Amounts read blank as `0.0`, as on the covers. Line numbers are those of
/// Form 3P.
///
/// # Versions
///
/// 8.2–8.4. Paper P3.4 has `F3PZ1` (with an `image_number`) but no `F3PZ2`:
/// paper filing 1958458 labels its totals row `F3PZ1` but lays it out as
/// `F3PZ2`, two fields short and without fields 6–7. A paper `F3PZ1` row of
/// that length is read with fields 6–7 removed and typed as a totals row
/// (`is_total`), so its amounts land on the right lines.
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(module = "libfec.itemizations", frozen, get_all, skip_from_py_object)
)]
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Form3PConsolidation {
    /// The row type as filed: `F3PZ1` or `F3PZ2`. Column `form_type` (FEC
    /// format workbook v8.4, sheet `F3PZ1`, field 1).
    pub form_type: String,
    /// The principal campaign committee's FEC ID, the same as on the `F3P`
    /// record. Column `filer_committee_id_number` (field 2).
    pub filer_committee_id: String,
    /// The principal campaign committee's name. Column
    /// `principal_committee_name` (field 3).
    pub principal_committee_name: Option<String>,
    /// The report's coverage start. Column `coverage_from_date` (field 4).
    pub coverage_from_date: Option<Date>,
    /// The report's coverage end. Column `coverage_through_date` (field 5).
    pub coverage_through_date: Option<Date>,
    /// The authorized committee this row summarizes; `None` on the totals
    /// row. Column `authorized_committee_id_number` (field 6).
    pub authorized_committee_id: Option<String>,
    /// The authorized committee's name. Column `authorized_committee_name`
    /// (field 7).
    pub authorized_committee_name: Option<String>,
    /// True for the totals record: `F3PZ2`, or a paper `F3PZ1` laid out as
    /// one (see above).
    pub is_total: bool,
    /// Line 6, cash on hand at the beginning of the reporting period. Column
    /// `col_a_cash_beginning_reporting_period` (field 8).
    pub line6_cash_on_hand_beginning_period: f64,
    /// Line 10, cash on hand at the close of the reporting period. Column
    /// `col_a_cash_on_hand_close` (field 9).
    pub line10_cash_on_hand_end_period: f64,
    /// Line 11, debts and obligations owed to the committee. Column
    /// `col_a_debts_to` (field 10).
    pub line11_debts_owed_to_committee: f64,
    /// Line 12, debts and obligations owed by the committee. Column
    /// `col_a_debts_by` (field 11).
    pub line12_debts_owed_by_committee: f64,
    /// Line 13, expenditures subject to limitation. Column
    /// `col_a_expenditures_subject_to_limits` (field 12).
    pub line13_expenditures_subject_to_limits: f64,
    /// Line 14, net contributions. Column `col_a_net_contributions`
    /// (field 13).
    pub line14_net_contributions: f64,
    /// Line 15, net operating expenditures. Column
    /// `col_a_net_operating_expenditures` (field 14).
    pub line15_net_operating_expenditures: f64,
    /// Line 16, federal funds. Column `col_a_federal_funds` (field 15).
    pub line16_federal_funds: f64,
    /// Line 17(a)(iii), contributions from individuals/persons other than
    /// political committees. Column `col_a_individual_contributions`
    /// (field 16).
    pub line17a_iii_contributions_from_individuals_total: f64,
    /// Line 17(b), political party committees. Column
    /// `col_a_political_party_contributions` (field 17).
    pub line17b_political_party_committees: f64,
    /// Line 17(c), other political committees. Column
    /// `col_a_pac_contributions` (field 18).
    pub line17c_other_political_committees: f64,
    /// Line 17(d), the candidate. Column `col_a_candidate_contributions`
    /// (field 19).
    pub line17d_the_candidate: f64,
    /// Line 17(e), total contributions. Column `col_a_total_contributions`
    /// (field 20).
    pub line17e_total_contributions: f64,
    /// Line 18, transfers from other authorized committees. Column
    /// `col_a_transfers_from_authorized` (field 21).
    pub line18_transfers_from_other_authorized_committee: f64,
    /// Line 19(a), loans received from or guaranteed by the candidate.
    /// Column `col_a_candidate_loans` (field 22).
    pub line19a_loans_received_from_or_guaranteed_by_candidate: f64,
    /// Line 19(b), other loans. Column `col_a_other_loans` (field 23).
    pub line19b_other_loans: f64,
    /// Line 19(c), total loans. Column `col_a_total_loans` (field 24).
    pub line19c_total_loans: f64,
    /// Line 20(a), offsets to operating expenditures. Column
    /// `col_a_offset_to_operating_expenditures` (field 25).
    pub line20a_offsets_to_expenditures_operating: f64,
    /// Line 20(b), offsets to fundraising expenditures. Column
    /// `col_a_offset_to_fundraising_expenditures` (field 26).
    pub line20b_offsets_to_expenditures_fundraising: f64,
    /// Line 20(c), offsets to legal and accounting expenditures. Column
    /// `col_a_offset_to_legal_expenditures` (field 27).
    pub line20c_offsets_to_expenditures_legal_and_accounting: f64,
    /// Line 20(d), total offsets to expenditures. Column
    /// `col_a_total_offset` (field 28).
    pub line20d_offsets_to_expenditures_total: f64,
    /// Line 21, other receipts. Column `col_a_other_receipts` (field 29).
    pub line21_other_receipts: f64,
    /// Line 22, total receipts. Column `col_a_total_receipts` (field 30).
    pub line22_total_receipts: f64,
    /// Line 23, operating expenditures. Column `col_a_operating_expenditures`
    /// (field 31).
    pub line23_operating_expenditures: f64,
    /// Line 24, transfers to other authorized committees. Column
    /// `col_a_transfers_to_authorized` (field 32).
    pub line24_transfers_to_other_authorized_committees: f64,
    /// Line 25, fundraising disbursements. Column
    /// `col_a_fundraising_disbursements` (field 33).
    pub line25_fundraising_disbursements: f64,
    /// Line 26, exempt legal and accounting disbursements. Column
    /// `col_a_exempt_legal_disbursements` (field 34).
    pub line26_exempt_legal_and_accounting_disbursements: f64,
    /// Line 27(a), repayments of loans made or guaranteed by the candidate.
    /// Column `col_a_loan_repayments_by_candidate` (field 35).
    pub line27a_loan_repayments_candidate: f64,
    /// Line 27(b), other loan repayments. Column
    /// `col_a_loan_repayments_other` (field 36).
    pub line27b_loan_repayments_other: f64,
    /// Line 27(c), total loan repayments made. Column
    /// `col_a_loan_repayments_total` (field 37).
    pub line27c_loan_repayments_total: f64,
    /// Line 28(a), refunds to individuals/persons. Column
    /// `col_a_refunds_individuals` (field 38).
    pub line28a_refunds_to_individuals: f64,
    /// Line 28(b), refunds to political party committees. Column
    /// `col_a_refunds_parties` (field 39).
    pub line28b_refunds_to_political_party_committees: f64,
    /// Line 28(c), refunds to other political committees. Column
    /// `col_a_refunds_pacs` (field 40).
    pub line28c_refunds_to_other_political_committees: f64,
    /// Line 28(d), total contribution refunds. Column `col_a_refunds_total`
    /// (field 41).
    pub line28d_refunds_total: f64,
    /// Line 29, other disbursements. Column `col_a_other_disbursements`
    /// (field 42).
    pub line29_other_disbursements: f64,
    /// Line 30, total disbursements. Column `col_a_total_disbursements`
    /// (field 43).
    pub line30_total_disbursements: f64,
    /// Line 31, items on hand to be liquidated. Column
    /// `col_a_items_on_hand_to_be_liquidated` (field 44).
    pub line31_items_on_hand_to_be_liquidated: f64,
    /// The scanned page of a paper filing. Column `image_number` (paper
    /// layouts only).
    pub image_number: Option<String>,
}

impl Form3PConsolidation {
    pub fn from_data<F: Fields + ?Sized>(data: &F) -> Option<Self> {
        Some(Self {
            form_type: text_or_empty(data, "form_type"),
            filer_committee_id: text_or_empty(data, "filer_committee_id_number"),
            principal_committee_name: text(data, "principal_committee_name"),
            coverage_from_date: date(data, "coverage_from_date"),
            coverage_through_date: date(data, "coverage_through_date"),
            authorized_committee_id: text(data, "authorized_committee_id_number"),
            authorized_committee_name: text(data, "authorized_committee_name"),
            // `F3PZ2` has no authorized-committee columns; neither has the
            // layout a mislabelled paper totals row is read with.
            is_total: text_or_empty(data, "form_type").eq_ignore_ascii_case("F3PZ2")
                || data.raw("authorized_committee_id_number").is_none(),
            line6_cash_on_hand_beginning_period: amount(
                data,
                "col_a_cash_beginning_reporting_period",
            ),
            line10_cash_on_hand_end_period: amount(data, "col_a_cash_on_hand_close"),
            line11_debts_owed_to_committee: amount(data, "col_a_debts_to"),
            line12_debts_owed_by_committee: amount(data, "col_a_debts_by"),
            line13_expenditures_subject_to_limits: amount(
                data,
                "col_a_expenditures_subject_to_limits",
            ),
            line14_net_contributions: amount(data, "col_a_net_contributions"),
            line15_net_operating_expenditures: amount(data, "col_a_net_operating_expenditures"),
            line16_federal_funds: amount(data, "col_a_federal_funds"),
            line17a_iii_contributions_from_individuals_total: amount(
                data,
                "col_a_individual_contributions",
            ),
            line17b_political_party_committees: amount(data, "col_a_political_party_contributions"),
            line17c_other_political_committees: amount(data, "col_a_pac_contributions"),
            line17d_the_candidate: amount(data, "col_a_candidate_contributions"),
            line17e_total_contributions: amount(data, "col_a_total_contributions"),
            line18_transfers_from_other_authorized_committee: amount(
                data,
                "col_a_transfers_from_authorized",
            ),
            line19a_loans_received_from_or_guaranteed_by_candidate: amount(
                data,
                "col_a_candidate_loans",
            ),
            line19b_other_loans: amount(data, "col_a_other_loans"),
            line19c_total_loans: amount(data, "col_a_total_loans"),
            line20a_offsets_to_expenditures_operating: amount(
                data,
                "col_a_offset_to_operating_expenditures",
            ),
            line20b_offsets_to_expenditures_fundraising: amount(
                data,
                "col_a_offset_to_fundraising_expenditures",
            ),
            line20c_offsets_to_expenditures_legal_and_accounting: amount(
                data,
                "col_a_offset_to_legal_expenditures",
            ),
            line20d_offsets_to_expenditures_total: amount(data, "col_a_total_offset"),
            line21_other_receipts: amount(data, "col_a_other_receipts"),
            line22_total_receipts: amount(data, "col_a_total_receipts"),
            line23_operating_expenditures: amount(data, "col_a_operating_expenditures"),
            line24_transfers_to_other_authorized_committees: amount(
                data,
                "col_a_transfers_to_authorized",
            ),
            line25_fundraising_disbursements: amount(data, "col_a_fundraising_disbursements"),
            line26_exempt_legal_and_accounting_disbursements: amount(
                data,
                "col_a_exempt_legal_disbursements",
            ),
            line27a_loan_repayments_candidate: amount(data, "col_a_loan_repayments_by_candidate"),
            line27b_loan_repayments_other: amount(data, "col_a_loan_repayments_other"),
            line27c_loan_repayments_total: amount(data, "col_a_loan_repayments_total"),
            line28a_refunds_to_individuals: amount(data, "col_a_refunds_individuals"),
            line28b_refunds_to_political_party_committees: amount(data, "col_a_refunds_parties"),
            line28c_refunds_to_other_political_committees: amount(data, "col_a_refunds_pacs"),
            line28d_refunds_total: amount(data, "col_a_refunds_total"),
            line29_other_disbursements: amount(data, "col_a_other_disbursements"),
            line30_total_disbursements: amount(data, "col_a_total_disbursements"),
            line31_items_on_hand_to_be_liquidated: amount(
                data,
                "col_a_items_on_hand_to_be_liquidated",
            ),
            image_number: text(data, "image_number"),
        })
    }
}

/// One item on the Form 3P Line 31 attachment, "Schedule of Items to be
/// Liquidated" (FEC format workbook v8.4, sheet `F3P31`). Line 31 is the
/// value of "contributions received by the committee in the form of stocks,
/// bonds, art objects and other similar items to be liquidated"
/// ([fecfrm3pposti.pdf p3](https://www.fec.gov/resources/cms-content/documents/policy-guidance/fecfrm3pposti.pdf#page=3));
/// each record names one item, its contributor and its fair market value.
///
/// The row type is filed with a suffix, `F3P31AL`. Unlike the other
/// supplements these records have transaction IDs and sit among the
/// itemizations (between Schedules A and B in the filings seen).
///
/// # Versions
///
/// v6.1–8.5 share the 23-field layout. v3–5.3 (32 fields) have one combined
/// `contributor_name`, a transaction code, a contributing committee and
/// candidate, a conduit, and the transaction ID at the end; v2 adds
/// original and superseded transaction IDs (not read). v1 has no entity type
/// or transaction ID, and a committee address that is not read.
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(module = "libfec.itemizations", frozen, get_all, skip_from_py_object)
)]
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Form3PItemToLiquidate {
    /// The row type as filed, `F3P31AL`. Column `form_type` (FEC format
    /// workbook v8.4, sheet `F3P31`, field 1).
    pub form_type: String,
    /// The filing committee's FEC ID. Column `filer_committee_id_number`
    /// (field 2).
    pub filer_committee_id: String,
    /// The filer's ID for this item, "unique for the life of the report".
    /// Column `transaction_id_number` (field 3).
    pub transaction_id: Option<String>,
    /// Who contributed the item: entity type, organization or person, and
    /// address. Columns `entity_type`, `contributor_organization_name`,
    /// `contributor_last_name` … `contributor_zip_code` (fields 4–15);
    /// v1–5.x `contributor_name`.
    pub contributor: Entity,
    /// The election, `P` or `G` and a year (`G2028`). Column
    /// `election_code` (field 16).
    pub election_code: Option<String>,
    /// "ITEM DESCRIPTION" (`Computer`). Column `item_description`
    /// (field 17); v1–5.x `transaction_description`.
    pub item_description: Option<String>,
    /// "ITEM CONTRIBUTION/AQUIRED DATE". Column
    /// `item_contribution_aquired_date` (field 18).
    pub item_acquired_date: Option<Date>,
    /// "ITEM FAIR MARKET VALUE". Column `item_fair_market_value` (field 19).
    pub item_fair_market_value: f64,
    /// Column `contributor_employer` (field 20).
    pub contributor_employer: Option<String>,
    /// Column `contributor_occupation` (field 21).
    pub contributor_occupation: Option<String>,
    /// True when the memo code is set (`X`). Column `memo_code` (field 22).
    pub memo: bool,
    /// Column `memo_text_description` (field 23).
    pub memo_text: Option<String>,
    /// v1–5.x only. Column `transaction_code`.
    pub transaction_code: Option<String>,
    /// v1–5.x only: a contributing committee's FEC ID. Column
    /// `fec_committee_id_number`.
    pub contributor_committee_fec_id: Option<String>,
    /// v1–5.x only. Columns `fec_candidate_id_number`, `candidate_name`,
    /// `candidate_office`, `candidate_state`, `candidate_district`.
    pub candidate: CandidateRef,
    /// v2–5.x only. Column `conduit_name`.
    pub conduit_name: Option<String>,
    /// v2–5.x only. Columns `conduit_street_1` … `conduit_zip_code`.
    pub conduit_address: Address,
}

impl Form3PItemToLiquidate {
    pub fn from_data<F: Fields + ?Sized>(data: &F) -> Option<Self> {
        Some(Self {
            form_type: text_or_empty(data, "form_type"),
            filer_committee_id: text_or_empty(data, "filer_committee_id_number"),
            transaction_id: text(data, "transaction_id_number"),
            contributor: Entity::from_prefixed(data, "contributor_", "contributor_name"),
            election_code: text(data, "election_code"),
            item_description: text_any(data, &["item_description", "transaction_description"]),
            item_acquired_date: date(data, "item_contribution_aquired_date"),
            item_fair_market_value: amount(data, "item_fair_market_value"),
            contributor_employer: text(data, "contributor_employer"),
            contributor_occupation: text(data, "contributor_occupation"),
            memo: flag(data, "memo_code"),
            memo_text: text(data, "memo_text_description"),
            transaction_code: text(data, "transaction_code"),
            contributor_committee_fec_id: text(data, "fec_committee_id_number"),
            candidate: CandidateRef::from_prefixed(data, "fec_candidate_id_number", "candidate_"),
            conduit_name: text(data, "conduit_name"),
            conduit_address: address_either(data, "conduit_"),
        })
    }

    /// See [`crate::covers::election_code_label`].
    pub fn election_code_label(&self) -> Option<&'static str> {
        crate::covers::election_code_label(self.election_code.as_deref()?)
    }
}
