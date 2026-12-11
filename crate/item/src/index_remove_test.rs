use crate::index::parse_index;
use crate::index_remove::remove_index_entry;

const INDEX: &str = "id\tkind\tname\tsymbol\tnumber\twikipedia\n\
	iron\telement\tIron\tFe\t26\tIron\n\
	silver\telement\tSilver\tAg\t47\tSilver\n\
	gold\telement\tGold\tAu\t79\tGold\n";

const REAL_INDEX: &str = include_str!("../../../chemistry/index.tsv");

#[test]
fn remove_index_entry_drops_the_row_of_the_id() {
	let removed = remove_index_entry(INDEX, "silver").unwrap();

	assert_eq!(
		removed,
		"id\tkind\tname\tsymbol\tnumber\twikipedia\n\
		iron\telement\tIron\tFe\t26\tIron\n\
		gold\telement\tGold\tAu\t79\tGold\n"
	);
}

#[test]
fn remove_index_entry_of_absent_id_is_unchanged() {
	assert_eq!(remove_index_entry(INDEX, "zinc").unwrap(), INDEX);
}

#[test]
fn remove_index_entry_of_absent_id_leaves_the_real_index_unchanged() {
	assert_eq!(
		remove_index_entry(REAL_INDEX, "no_such_id").unwrap(),
		REAL_INDEX
	);
}

#[test]
fn remove_index_entry_keeps_an_unterminated_last_row() {
	let unterminated = INDEX.trim_end_matches('\n');

	assert_eq!(
		remove_index_entry(unterminated, "iron").unwrap(),
		"id\tkind\tname\tsymbol\tnumber\twikipedia\n\
		silver\telement\tSilver\tAg\t47\tSilver\n\
		gold\telement\tGold\tAu\t79\tGold"
	);
}

#[test]
fn remove_index_entry_keeps_the_other_rows_parsed() {
	let removed = remove_index_entry(REAL_INDEX, "iron").unwrap();

	let before = parse_index(REAL_INDEX).unwrap();
	let after = parse_index(&removed).unwrap();
	assert_eq!(after.len(), before.len() - 1);
	assert!(after.iter().all(|entry| entry.id != "iron"));
}

#[test]
fn remove_index_entry_of_unparsable_text_is_parse_error() {
	let error = remove_index_entry("wrong\n", "iron").unwrap_err();

	assert!(error.to_string().starts_with("index.tsv: "), "{error}");
}
