extern crate alloc;

use alloc::collections::BTreeMap;
use std::fs;

use store::Store;
use subject::Error;

use crate::order_file::{CardKey, ORDER_FILE, OrderFile, parse, read, render};

fn key(id: &str, card: &str) -> CardKey {
	CardKey {
		id: id.to_owned(),
		card: card.to_owned(),
	}
}

fn sample() -> OrderFile {
	OrderFile {
		position_map: BTreeMap::from([
			(key("denmark", "flag_name"), 2048),
			(key("france", "capital"), 1024),
		]),
	}
}

#[test]
fn render_sorts_by_position() {
	assert_eq!(
		render(&sample()).unwrap(),
		"id\tcard\tposition\nfrance\tcapital\t1024\ndenmark\tflag_name\t2048\n"
	);
}

#[test]
fn parse_reads_rendered() {
	assert_eq!(parse(&render(&sample()).unwrap()).unwrap(), sample());
}

#[test]
fn parse_rejects_bad_position() {
	assert_eq!(
		parse("id\tcard\tposition\nfrance\tcapital\tsoon\n"),
		Err(Error::Parse {
			file: ORDER_FILE.to_owned(),
			message: "line 2: position: invalid digit found in string".to_owned(),
		})
	);
}

#[test]
fn parse_rejects_duplicate_card() {
	assert_eq!(
		parse("id\tcard\tposition\nfrance\tcapital\t1\nfrance\tcapital\t2\n"),
		Err(Error::Parse {
			file: ORDER_FILE.to_owned(),
			message: "line 3: duplicate france/capital".to_owned(),
		})
	);
}

#[test]
fn parse_rejects_bad_header() {
	assert!(
		parse("id\tposition\n")
			.unwrap_err()
			.to_string()
			.starts_with("order.tsv: ")
	);
}

#[test]
fn render_rejects_tab_in_id() {
	let file = OrderFile {
		position_map: BTreeMap::from([(key("fr\tance", "capital"), 1)]),
	};

	assert!(
		render(&file)
			.unwrap_err()
			.to_string()
			.starts_with("order.tsv: ")
	);
}

#[test]
fn read_missing_is_empty() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert_eq!(read(&store).unwrap(), OrderFile::default());
}

#[test]
fn read_parses_file() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	store
		.write(ORDER_FILE, render(&sample()).unwrap().as_bytes())
		.unwrap();

	assert_eq!(read(&store).unwrap(), sample());
}

#[test]
fn read_unreadable_is_error() {
	let directory = tempfile::tempdir().unwrap();
	fs::create_dir_all(directory.path().join(ORDER_FILE)).unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert!(matches!(read(&store), Err(Error::Store(_))));
}

#[test]
fn card_key_orders_by_id_then_card() {
	assert!(key("a", "z") < key("b", "a"));
	assert!(key("a", "flag_name") < key("a", "map_name"));
}
