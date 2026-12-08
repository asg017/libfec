//! Snapshot tests for the typed supplements in `fec_parser::itemizations`:
//! `F1S`, `F2S`, `F3S`, `F3Z`/`F3ZT`, `F3Z1`/`F3Z2`, `F3PS`, `F3PZ1`/`F3PZ2`
//! and `F3P31`.
//!
//! Each fixture in `tests/fixtures/supplements/` is a whole real filing (four
//! large `F3Z1` ones cut down with the row order kept), named
//! `{ROW TYPE}_{FILING ID}_{VERSION}[_{note}].fec`. Where a supplement sits
//! is part of what they test, so the snapshot has the filing's row types in
//! order (runs collapsed, `SA11AI x12`) and then the typed supplement rows.
//! Every supplement row must type, wherever it is.
//!
//! The last tests type rows built from the format workbooks, for layouts no
//! real filing in the local corpora has.

use csv::StringRecord;
use fec_parser::itemizations::{record_family, Itemization};
use fec_parser::Filing;
use serde::Serialize;
use std::path::Path;

const SUPPLEMENT_FAMILIES: &[&str] = &["F1S", "F2S", "F3S", "F3Z", "F3PS", "F3PZ", "F3P31"];

fn is_supplement(row_type: &str) -> bool {
    record_family(row_type).is_some_and(|f| SUPPLEMENT_FAMILIES.contains(&f))
}

#[derive(Serialize)]
struct Snapshot {
    /// The cover's form type, then every row type in order, runs collapsed.
    rows: Vec<String>,
    /// Every supplement row, typed.
    supplements: Vec<Itemization>,
}

fn supplements(fixture: &str) -> Snapshot {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/supplements")
        .join(fixture);
    let mut filing = Filing::<std::fs::File>::from_path(&path)
        .unwrap_or_else(|e| panic!("parsing {fixture}: {e}"));
    let version = filing.header.fec_version.clone();
    let delimiter = filing.header.name_delimiter.clone();
    let mut row_types = vec![filing.cover.form_type.clone()];
    let mut supplements = vec![];
    while let Some(row) = filing.next_row() {
        let row = row.unwrap_or_else(|e| panic!("{fixture}: {e}"));
        row_types.push(row.row_type.clone());
        if !is_supplement(&row.row_type) {
            continue;
        }
        let typed = Itemization::from_record(&row.record, &version, delimiter.as_deref())
            .unwrap_or_else(|| {
                panic!(
                    "{fixture}: {} row on line {} did not type",
                    row.row_type, row.line
                )
            });
        assert!(
            typed.form_type().eq_ignore_ascii_case(row.row_type.trim()),
            "{fixture}: form_type {:?} for a {} row",
            typed.form_type(),
            row.row_type
        );
        supplements.push(typed);
    }
    assert!(!supplements.is_empty(), "{fixture}: no supplement rows");
    Snapshot {
        rows: collapse(&row_types),
        supplements,
    }
}

/// `[A, A, A, B]` → `["A x3", "B"]`.
fn collapse(row_types: &[String]) -> Vec<String> {
    let mut out: Vec<(String, usize)> = vec![];
    for t in row_types {
        match out.last_mut() {
            Some((last, n)) if last == t => *n += 1,
            _ => out.push((t.clone(), 1)),
        }
    }
    out.into_iter()
        .map(|(t, n)| if n == 1 { t } else { format!("{t} x{n}") })
        .collect()
}

macro_rules! supplement_snapshot {
    ($name:ident, $fixture:literal) => {
        #[test]
        fn $name() {
            insta::assert_json_snapshot!(supplements($fixture));
        }
    };
}

// F1S: every layout with a real row.
supplement_snapshot!(f1s_1914840_v8_5_jfp, "F1S_1914840_v8.5_jfp.fec");
supplement_snapshot!(
    f1s_1916797_v8_5_all_groups,
    "F1S_1916797_v8.5_all-groups.fec"
);
supplement_snapshot!(f1s_1958437_v8_5_x13, "F1S_1958437_v8.5_x13.fec");
supplement_snapshot!(f1s_1911934_v8_4, "F1S_1911934_v8.4.fec");
supplement_snapshot!(f1s_1541084_v8_3, "F1S_1541084_v8.3.fec");
supplement_snapshot!(f1s_337808_v6_1, "F1S_337808_v6.1.fec");
supplement_snapshot!(f1s_180582_v5_2, "F1S_180582_v5.2.fec");
supplement_snapshot!(f1s_19454_v3, "F1S_19454_v3.fec");
supplement_snapshot!(f1s_1180629_p3_4, "F1S_1180629_P3.4.fec");

// F2S
supplement_snapshot!(f2s_1921931_v8_5, "F2S_1921931_v8.5.fec");
supplement_snapshot!(f2s_1910645_v8_4_then_text, "F2S_1910645_v8.4_then-text.fec");
supplement_snapshot!(f2s_1093482_p3_2, "F2S_1093482_P3.2.fec");

// F3S
supplement_snapshot!(f3s_1911399_v8_4, "F3S_1911399_v8.4.fec");
supplement_snapshot!(f3s_267786_v5_3, "F3S_267786_v5.3.fec");
supplement_snapshot!(f3s_1314076_p3_4, "F3S_1314076_P3.4.fec");
supplement_snapshot!(f3s_219600_p1_0, "F3S_219600_P1.0.fec");

// F3Z1/F3Z2 (8.2–8.4): head, tail, after F3S, after TEXT, then TEXT.
supplement_snapshot!(f3z1_1900677_v8_4_head, "F3Z1_1900677_v8.4_head.fec");
supplement_snapshot!(f3z1_1897579_v8_4_tail, "F3Z1_1897579_v8.4_tail.fec");
supplement_snapshot!(
    f3z1_1678943_v8_4_after_f3s,
    "F3Z1_1678943_v8.4_after-F3S.fec"
);
supplement_snapshot!(
    f3z1_1676575_v8_4_after_text,
    "F3Z1_1676575_v8.4_after-text.fec"
);
supplement_snapshot!(
    f3z1_1887192_v8_4_head_then_text,
    "F3Z1_1887192_v8.4_head-then-text.fec"
);
supplement_snapshot!(
    f3z1_1525819_v8_3_tail_then_text,
    "F3Z1_1525819_v8.3_tail-then-text.fec"
);
supplement_snapshot!(f3z1_1596550_p3_4, "F3Z1_1596550_P3.4.fec");

// F3Z/F3ZT (≤ 8.1)
supplement_snapshot!(f3z_401579_v6_2_head, "F3Z_401579_v6.2_head.fec");
supplement_snapshot!(f3z_344037_v6_1_tail, "F3Z_344037_v6.1_tail.fec");
supplement_snapshot!(f3z_521851_v6_4_after_f3s, "F3Z_521851_v6.4_after-F3S.fec");
supplement_snapshot!(f3z_1147671_p3_3, "F3Z_1147671_P3.3.fec");
supplement_snapshot!(f3z_203602_p1_0, "F3Z_203602_P1.0.fec");

// F3PS
supplement_snapshot!(f3ps_1915417_v8_5, "F3PS_1915417_v8.5.fec");
supplement_snapshot!(f3ps_401598_v6_2, "F3PS_401598_v6.2.fec");
supplement_snapshot!(f3ps_180573_v5_2, "F3PS_180573_v5.2.fec");

// F3PZ1: the only real one, a paper filing whose totals row is labelled
// F3PZ1 but laid out as F3PZ2.
supplement_snapshot!(
    f3pz1_1958458_p3_4_mislabelled_total,
    "F3PZ1_1958458_P3.4_mislabelled-total.fec"
);

// F3P31: among the schedules.
supplement_snapshot!(f3p31_1921983_v8_5, "F3P31_1921983_v8.5.fec");
supplement_snapshot!(
    f3p31_1921987_v8_5_amendment,
    "F3P31_1921987_v8.5_amendment.fec"
);

#[test]
fn consolidation_rows_type_at_head_and_tail() {
    // The position cases: the consolidation rows come right after the cover
    // in some filings and after every schedule in others.
    for (fixture, at_head) in [
        ("F3Z1_1900677_v8.4_head.fec", true),
        ("F3Z1_1887192_v8.4_head-then-text.fec", true),
        ("F3Z_401579_v6.2_head.fec", true),
        ("F3Z1_1897579_v8.4_tail.fec", false),
        ("F3Z1_1525819_v8.3_tail-then-text.fec", false),
        ("F3Z1_1676575_v8.4_after-text.fec", false),
        ("F3Z_344037_v6.1_tail.fec", false),
    ] {
        let rows = supplements(fixture).rows;
        let first_z = rows.iter().position(|r| r.starts_with("F3Z")).unwrap();
        let first_schedule = rows.iter().position(|r| r.starts_with('S'));
        match (at_head, first_schedule) {
            (true, Some(s)) => assert!(first_z < s, "{fixture}: {rows:?}"),
            (false, Some(s)) => assert!(first_z > s, "{fixture}: {rows:?}"),
            (_, None) => panic!("{fixture}: no schedule rows: {rows:?}"),
        }
    }
}

/// Type one row built from the format workbooks.
fn synthetic(fields: &[&str], fec_version: &str) -> Itemization {
    let record = StringRecord::from(fields.to_vec());
    Itemization::from_record(&record, fec_version, None)
        .unwrap_or_else(|| panic!("{} {fec_version} did not type", fields[0]))
}

// Synthetic rows, built from the FEC format workbooks: no filing in the local
// corpora has a row in these layouts.

#[test]
fn synthetic_f3pz1_f3pz2_v8_4() {
    // FEC format workbook v8.4, sheets F3PZ1 (44 fields) and F3PZ2 (42).
    let amounts: Vec<String> = (1..=37).map(|i| format!("{i}.00")).collect();
    let amounts: Vec<&str> = amounts.iter().map(String::as_str).collect();
    let mut part1 = vec![
        "F3PZ1",
        "C00123456",
        "PRINCIPAL COMMITTEE",
        "20240101",
        "20240131",
        "C00654321",
        "OTHER AUTHORIZED COMMITTEE",
    ];
    part1.extend(&amounts);
    let mut part2 = vec![
        "F3PZ2",
        "C00123456",
        "PRINCIPAL COMMITTEE",
        "20240101",
        "20240131",
    ];
    part2.extend(&amounts);
    insta::assert_json_snapshot!([synthetic(&part1, "8.4"), synthetic(&part2, "8.4")]);
}

#[test]
fn synthetic_f3p31_v5_3() {
    // FEC format workbook v5.3, sheet F3P31: combined name, ID at the end.
    let row = [
        "F3P31",
        "C00123456",
        "IND",
        "Smith^Jane^^Ms.^",
        "1 Main St",
        "",
        "Springfield",
        "IL",
        "62701",
        "P2008",
        "Acme",
        "Painter",
        "20080115",
        "1500.00",
        "",
        "Painting",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "AL001",
    ];
    insta::assert_json_snapshot!(synthetic(&row, "5.3"));
}

#[test]
fn synthetic_f1s_p2_4_and_p1() {
    // Paper F1S layouts: P2.4 has a JFR participant, P1 has an organization
    // type and no JFR participant.
    let mut p2_4 = vec![
        "F1S",
        "C00123456",
        "JFR PARTICIPANT",
        "C00654321",
        "AFFILIATE",
        "1 Main St",
        "",
        "Springfield",
        "IL",
        "62701",
        "AFF",
    ];
    p2_4.extend([
        "Agent",
        "Ann",
        "",
        "",
        "",
        "2 Main St",
        "",
        "Springfield",
        "IL",
        "62701",
        "Agent",
        "5555555555",
    ]);
    p2_4.extend([
        "BANK",
        "3 Main St",
        "",
        "Springfield",
        "IL",
        "62701",
        "200801010300000001",
    ]);
    let mut p1 = vec![
        "F1S",
        "C00123456",
        "AFFILIATE",
        "1 Main St",
        "",
        "Springfield",
        "IL",
        "62701",
        "ORG",
        "C",
    ];
    p1.extend(["", "", "", "", "", "", "", "", "", "", "", ""]);
    p1.extend([
        "BANK",
        "3 Main St",
        "",
        "Springfield",
        "IL",
        "62701",
        "200101010300000001",
    ]);
    insta::assert_json_snapshot!([synthetic(&p2_4, "P2.4"), synthetic(&p1, "P1.0")]);
}
