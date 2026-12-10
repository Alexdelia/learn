use crate::entry_match::{ExistingEntry, entry_match};
use crate::error::Error;
use crate::wikidata_row::WikidataRow;

fn row(alpha_2: &str, label: Option<&str>) -> WikidataRow {
	WikidataRow {
		alpha_2: alpha_2.to_owned(),
		label: label.map(str::to_owned),
		..WikidataRow::default()
	}
}

fn existing(id: &str, alpha_2: Option<&str>) -> ExistingEntry {
	ExistingEntry {
		alpha_2: alpha_2.map(str::to_owned),
		id: id.to_owned(),
	}
}

#[test]
fn matched_by_alpha_2_before_id() {
	let existing_list = [existing("france_x", Some("FR")), existing("france", None)];

	let id_list = entry_match(&existing_list, &[row("FR", Some("France"))]).unwrap();

	assert_eq!(id_list, vec!["france_x"]);
}

#[test]
fn matched_by_label_id() {
	let existing_list = [existing("denmark", None), existing("france", Some("DE"))];

	let id_list = entry_match(&existing_list, &[row("FR", Some("France"))]).unwrap();

	assert_eq!(id_list, vec!["france"]);
}

#[test]
fn new_id_from_label() {
	let id_list = entry_match(&[], &[row("CI", Some("C\u{f4}te d'Ivoire"))]).unwrap();

	assert_eq!(id_list, vec!["cote_d_ivoire"]);
}

#[test]
fn new_id_from_alpha_2_without_label() {
	let id_list = entry_match(&[], &[row("XK", None)]).unwrap();

	assert_eq!(id_list, vec!["xk"]);
}

#[test]
fn row_order_kept() {
	let id_list = entry_match(&[], &[row("B", Some("Beta")), row("A", Some("Alpha"))]).unwrap();

	assert_eq!(id_list, vec!["beta", "alpha"]);
}

#[test]
fn two_rows_on_one_entry_is_error() {
	let existing_list = [existing("france", None)];

	let error = entry_match(
		&existing_list,
		&[row("FR", Some("France")), row("FX", Some("France"))],
	)
	.unwrap_err();

	assert_eq!(error, Error::DuplicateEntry("france".to_owned()));
}
