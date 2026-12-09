use std::fs;

use store::Store;

use crate::rank_entry::rank_entry_list;

#[test]
fn index_entry_becomes_rank_entry() {
	let directory = tempfile::tempdir().unwrap();
	fs::write(
		directory.path().join("index.tsv"),
		"id\tkind\tname\tsymbol\tnumber\twikipedia\nbronze\talloy\tBronze\t\t\tBronze (alloy)\n",
	)
	.unwrap();

	let list = rank_entry_list(&Store::new(directory.path().to_path_buf())).unwrap();

	assert_eq!(
		list,
		[rank::Entry {
			id: "bronze".to_owned(),
			kind: "alloy".to_owned(),
			wikipedia: "Bronze (alloy)".to_owned(),
		}]
	);
}

#[test]
fn missing_index_is_error() {
	let directory = tempfile::tempdir().unwrap();

	let error = rank_entry_list(&Store::new(directory.path().to_path_buf())).unwrap_err();

	assert!(matches!(error, item::Error::Store(_)));
}
