use std::path::Path;

use crate::index::Entry;
use crate::item::{Image, Item, parse_item};
use crate::kind::Kind;
use crate::store::Store;
use crate::validate::{Problem, validate};

fn entry() -> Entry {
	Entry {
		id: "iron".to_owned(),
		kind: Kind::Element,
		name: "Iron".to_owned(),
		symbol: Some("Fe".to_owned()),
		number: Some(26),
		wikipedia: "Iron".to_owned(),
	}
}

fn item() -> Item {
	Item {
		id: "iron".to_owned(),
		kind: Kind::Element,
		name: "Iron".to_owned(),
		hook: "Rusts.".to_owned(),
		image: Image {
			file: "image.jpg".to_owned(),
			caption: "Iron".to_owned(),
			source: "https://s".to_owned(),
			author: "A".to_owned(),
			license: "CC0".to_owned(),
		},
		sources: vec!["https://example.org".to_owned()],
		symbol: Some("Fe".to_owned()),
		number: Some(26),
		composition: None,
		name_origin: None,
		discovery: None,
		found_in: None,
		uses: None,
		radioactive: None,
		known_for: None,
		tags: Vec::new(),
	}
}

fn problem_list(item: &Item, dir_name: &str, image_present: bool) -> Vec<Problem> {
	validate(item, dir_name, &[entry()], image_present)
}

#[test]
fn valid_item_has_no_problem() {
	assert_eq!(problem_list(&item(), "iron", true), []);
}

#[test]
fn minimal_item_without_symbol_or_number_is_valid() {
	let mut minimal = item();
	minimal.symbol = None;
	minimal.number = None;

	assert_eq!(problem_list(&minimal, "iron", true), []);
}

#[test]
fn empty_required_fields_are_missing() {
	let mut empty = item();
	empty.name.clear();
	empty.hook.clear();
	empty.image.file.clear();
	empty.image.caption.clear();
	empty.image.source.clear();
	empty.image.author.clear();
	empty.image.license.clear();

	assert_eq!(
		problem_list(&empty, "iron", true),
		[
			Problem::Missing("name"),
			Problem::Missing("hook"),
			Problem::Missing("image.file"),
			Problem::Missing("image.caption"),
			Problem::Missing("image.source"),
			Problem::Missing("image.author"),
			Problem::Missing("image.license"),
		]
	);
}

#[test]
fn empty_id_is_missing() {
	let mut empty = item();
	empty.id.clear();

	assert!(problem_list(&empty, "iron", true).contains(&Problem::Missing("id")));
}

#[test]
fn id_differing_from_dir_is_reported() {
	assert_eq!(problem_list(&item(), "steel", true), [Problem::IdNotDir]);
}

#[test]
fn id_absent_from_index_is_reported() {
	let validated = validate(&item(), "iron", &[], true);

	assert_eq!(validated, [Problem::NotInIndex]);
}

#[test]
fn kind_mismatch_is_reported() {
	let mut alloy = item();
	alloy.kind = Kind::Alloy;

	assert_eq!(
		problem_list(&alloy, "iron", true),
		[Problem::IndexMismatch("kind")]
	);
}

#[test]
fn symbol_mismatch_is_reported() {
	let mut wrong = item();
	wrong.symbol = Some("Xx".to_owned());

	assert_eq!(
		problem_list(&wrong, "iron", true),
		[Problem::IndexMismatch("symbol")]
	);
}

#[test]
fn number_mismatch_is_reported() {
	let mut wrong = item();
	wrong.number = Some(27);

	assert_eq!(
		problem_list(&wrong, "iron", true),
		[Problem::IndexMismatch("number")]
	);
}

#[test]
fn missing_image_is_reported() {
	assert_eq!(
		problem_list(&item(), "iron", false),
		[Problem::ImageMissing]
	);
}

#[test]
fn no_source_is_reported() {
	let mut bare = item();
	bare.sources.clear();

	assert_eq!(problem_list(&bare, "iron", true), [Problem::NoSource]);
}

#[test]
fn tag_with_space_is_problem() {
	let mut tagged = item();
	tagged.tags = vec![
		"metal".to_owned(),
		"Davy electrolysis".to_owned(),
		String::new(),
	];

	assert_eq!(
		problem_list(&tagged, "iron", true),
		[
			Problem::BadTag("Davy electrolysis".to_owned()),
			Problem::BadTag(String::new())
		]
	);
}

#[test]
fn problem_display_names_the_problem() {
	assert_eq!(Problem::Missing("hook").to_string(), "hook is missing");
	assert_eq!(
		Problem::IdNotDir.to_string(),
		"id differs from its directory name"
	);
	assert_eq!(Problem::NotInIndex.to_string(), "id is not in index.tsv");
	assert_eq!(
		Problem::IndexMismatch("symbol").to_string(),
		"symbol differs from index.tsv"
	);
	assert_eq!(Problem::ImageMissing.to_string(), "image file is missing");
	assert_eq!(Problem::NoSource.to_string(), "no source");
	assert_eq!(
		Problem::BadTag("a b".to_owned()).to_string(),
		"tag \"a b\" is empty or contains whitespace"
	);
}

fn assert_store_content_valid(store: &Store) {
	let index = store.index().unwrap();
	for id in store.item_id_list().unwrap() {
		let item = parse_item(&store.item_text(&id).unwrap()).unwrap();
		let image_present = store
			.read(&format!("{id}/{}", item.image.file))
			.unwrap()
			.is_some();

		assert_eq!(validate(&item, &id, &index, image_present), [], "{id}");
	}
}

#[test]
fn committed_content_is_valid() {
	let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../chemistry");

	assert_store_content_valid(&Store::new(root));
}

#[test]
fn store_content_with_item_is_valid() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	store
		.write(
			"index.tsv",
			b"id\tkind\tname\tsymbol\tnumber\twikipedia\niron\telement\tIron\tFe\t26\tIron\n",
		)
		.unwrap();
	store
		.write_item_text(
			"iron",
			r#"id = "iron"
kind = "element"
name = "Iron"
hook = "Rusts."
sources = ["https://example.org"]

[image]
file = "image.jpg"
caption = "Iron"
source = "https://s"
author = "A"
license = "CC0"
"#,
		)
		.unwrap();
	store.write("iron/image.jpg", b"x").unwrap();

	assert_store_content_valid(&store);
}
