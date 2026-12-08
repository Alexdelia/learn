extern crate alloc;

use alloc::collections::BTreeMap;
use std::fs;

use store::Store;
use subject::{CardOrder, Error, ItemView};

use crate::note_order::note_order;

const RANK: &str = "id\tkind\tviews\trank\tfirst\tlast\n\
	gold\telement\t10\t1\t2025-11-01\t2026-10-31\n\
	iron\telement\t5\t2\t2025-11-01\t2026-10-31\n\
	brass\talloy\t3\t1\t2025-11-01\t2026-10-31\n";

fn view(id: &str, kind: Option<&str>) -> ItemView {
	ItemView {
		field: kind
			.map(|found| ("kind".to_owned(), found.to_owned()))
			.into_iter()
			.collect(),
		id: id.to_owned(),
		media_list: Vec::new(),
		tag_list: Vec::new(),
		text: String::new(),
	}
}

fn store_with(rank: Option<&str>) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	if let Some(text) = rank {
		fs::write(directory.path().join("rank.tsv"), text).unwrap();
	}
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

#[test]
fn ranked_views_are_placed_by_rank_inside_their_kind() {
	let (_directory, store) = store_with(Some(RANK));
	let view_list = [
		view("iron", Some("element")),
		view("brass", Some("alloy")),
		view("gold", Some("element")),
	];

	assert_eq!(
		note_order(&store, &view_list).unwrap(),
		CardOrder::ByNote(BTreeMap::from([
			("gold".to_owned(), 0),
			("brass".to_owned(), 1),
			("iron".to_owned(), 2),
		]))
	);
}

#[test]
fn missing_rank_file_places_every_view_unranked() {
	let (_directory, store) = store_with(None);
	let view_list = [view("gold", None), view("iron", Some("plasma"))];

	assert_eq!(
		note_order(&store, &view_list).unwrap(),
		CardOrder::ByNote(BTreeMap::from([
			("gold".to_owned(), 1),
			("iron".to_owned(), 0),
		]))
	);
}

#[test]
fn invalid_rank_file_is_load_error() {
	let (_directory, store) = store_with(Some("wrong\n"));

	let error = note_order(&store, &[view("gold", None)]).unwrap_err();

	assert!(matches!(error, Error::Load(message) if message.starts_with("rank.tsv: ")));
}
