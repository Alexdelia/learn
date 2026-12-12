extern crate alloc;

use alloc::collections::BTreeMap;

use anki::Flag;

use crate::state_flag::{parse_flag_cell, render_flag_cell};

#[test]
fn empty_cell_is_no_flag() {
	assert_eq!(parse_flag_cell(""), Ok(BTreeMap::new()));
	assert_eq!(render_flag_cell(&BTreeMap::new()), "");
}

#[test]
fn cell_round_trips_sorted_by_card() {
	let flag = BTreeMap::from([
		("outline_name".to_owned(), Flag::Red),
		("map_name".to_owned(), Flag::Turquoise),
	]);

	let cell = render_flag_cell(&flag);

	assert_eq!(cell, "map_name:turquoise,outline_name:red");
	assert_eq!(parse_flag_cell(&cell), Ok(flag));
}

#[test]
fn empty_pair_is_refused() {
	assert_eq!(
		parse_flag_cell("map_name:red,"),
		Err("flag: pair without `:`: ".to_owned())
	);
}
