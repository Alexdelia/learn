extern crate alloc;

use alloc::collections::BTreeSet;

use crate::index::Entry;
use crate::item::Item;
use crate::kind::Kind;
use crate::picture::Picture;
use crate::picture_kind::PictureKind;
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

fn picture(slot: u8) -> Picture {
	Picture {
		author: "A".to_owned(),
		caption: "Red ore".to_owned(),
		description: String::new(),
		file: format!("picture-{slot}.jpg"),
		framing: None,
		kind: PictureKind::Nature,
		license: "CC0".to_owned(),
		slot,
		source: "https://s".to_owned(),
	}
}

fn file_set(name_list: &[&str]) -> BTreeSet<String> {
	name_list.iter().map(|name| (*name).to_owned()).collect()
}

fn item() -> Item {
	Item {
		id: "iron".to_owned(),
		kind: Kind::Element,
		name: "Iron".to_owned(),
		hook: "Rusts.".to_owned(),
		picture_list: vec![picture(1)],
		sources: vec!["https://example.org".to_owned()],
		symbol: Some("Fe".to_owned()),
		number: Some(26),
		composition: None,
		name_origin: None,
		name_variant: None,
		discovery: None,
		found_in: None,
		uses: None,
		radioactive: None,
		known_for: None,
		tags: Vec::new(),
	}
}

fn problem_list(item: &Item, dir_name: &str) -> Vec<Problem> {
	validate(
		item,
		dir_name,
		&[entry()],
		&file_set(&["item.toml", "picture-1.jpg", "picture-2.jpg"]),
	)
}

#[test]
fn valid_item_has_no_problem() {
	assert_eq!(problem_list(&item(), "iron"), []);
}

#[test]
fn minimal_item_without_symbol_or_number_is_valid() {
	let mut minimal = item();
	minimal.symbol = None;
	minimal.number = None;

	assert_eq!(problem_list(&minimal, "iron"), []);
}

#[test]
fn empty_required_fields_are_missing() {
	let mut empty = item();
	empty.name.clear();
	empty.hook.clear();

	assert_eq!(
		problem_list(&empty, "iron"),
		[Problem::Missing("name"), Problem::Missing("hook")]
	);
}

#[test]
fn empty_id_is_missing() {
	let mut empty = item();
	empty.id.clear();

	assert!(problem_list(&empty, "iron").contains(&Problem::Missing("id")));
}

#[test]
fn id_differing_from_dir_is_reported() {
	assert_eq!(problem_list(&item(), "steel"), [Problem::IdNotDir]);
}

#[test]
fn id_absent_from_index_is_reported() {
	let validated = validate(&item(), "iron", &[], &file_set(&["picture-1.jpg"]));

	assert_eq!(validated, [Problem::NotInIndex]);
}

#[test]
fn kind_mismatch_is_reported() {
	let mut alloy = item();
	alloy.kind = Kind::Alloy;

	assert_eq!(
		problem_list(&alloy, "iron"),
		[Problem::IndexMismatch("kind")]
	);
}

#[test]
fn symbol_mismatch_is_reported() {
	let mut wrong = item();
	wrong.symbol = Some("Xx".to_owned());

	assert_eq!(
		problem_list(&wrong, "iron"),
		[Problem::IndexMismatch("symbol")]
	);
}

#[test]
fn number_mismatch_is_reported() {
	let mut wrong = item();
	wrong.number = Some(27);

	assert_eq!(
		problem_list(&wrong, "iron"),
		[Problem::IndexMismatch("number")]
	);
}

#[test]
fn zero_pictures_is_valid() {
	let mut bare = item();
	bare.picture_list.clear();

	assert_eq!(validate(&bare, "iron", &[entry()], &file_set(&[])), []);
}

#[test]
fn slot_out_of_range() {
	let mut wrong = item();
	wrong.picture_list = vec![picture(0), picture(7)];

	assert_eq!(
		validate(
			&wrong,
			"iron",
			&[entry()],
			&file_set(&["picture-0.jpg", "picture-7.jpg"])
		),
		[Problem::SlotOutOfRange(0), Problem::SlotOutOfRange(7)]
	);
}

#[test]
fn duplicate_slot() {
	let mut twice = item();
	twice.picture_list.push(picture(1));

	assert_eq!(problem_list(&twice, "iron"), [Problem::DuplicateSlot(1)]);
}

#[test]
fn file_not_named_by_slot() {
	let mut misnamed = item();
	let mut second = picture(2);
	second.file = "picture-1.jpg".to_owned();
	misnamed.picture_list.push(second);

	assert_eq!(problem_list(&misnamed, "iron"), [Problem::FileNotSlot(2)]);
}

#[test]
fn file_without_extension_is_not_named_by_slot() {
	for file in ["picture-1.", "picture-1.."] {
		let mut misnamed = item();
		misnamed.picture_list[0].file = file.to_owned();

		assert_eq!(
			validate(&misnamed, "iron", &[entry()], &file_set(&[file])),
			[Problem::FileNotSlot(1)],
			"{file}"
		);
	}
}

#[test]
fn jpeg_file_is_not_named_by_slot() {
	let mut misnamed = item();
	let file = "picture-1.jpeg";
	misnamed.picture_list[0].file = file.to_owned();

	assert_eq!(
		validate(&misnamed, "iron", &[entry()], &file_set(&[file])),
		[Problem::FileNotSlot(1)]
	);
}

#[test]
fn uppercase_extension_is_not_named_by_slot() {
	let mut misnamed = item();
	let file = "picture-1.JPG";
	misnamed.picture_list[0].file = file.to_owned();

	assert_eq!(
		validate(&misnamed, "iron", &[entry()], &file_set(&[file])),
		[Problem::FileNotSlot(1)]
	);
}

#[test]
fn picture_file_missing() {
	let mut third = item();
	third.picture_list.push(picture(3));

	assert_eq!(problem_list(&third, "iron"), [Problem::PictureMissing(3)]);
}

#[test]
fn picture_field_missing() {
	let mut bare = item();
	bare.picture_list.push(picture(2));
	bare.picture_list[1].license = "CC BY-SA 4.0".to_owned();
	bare.picture_list[1].author.clear();

	assert_eq!(
		problem_list(&bare, "iron"),
		[Problem::PictureFieldMissing {
			field: "author",
			slot: 2
		}]
	);
}

#[test]
fn public_domain_picture_without_author_is_valid() {
	let mut bare = item();
	bare.picture_list[0].license = "Public domain".to_owned();
	bare.picture_list[0].author.clear();

	assert_eq!(problem_list(&bare, "iron"), []);
}

#[test]
fn cc0_picture_without_author_is_valid() {
	let mut bare = item();
	bare.picture_list[0].license = "CC0".to_owned();
	bare.picture_list[0].author.clear();

	assert_eq!(problem_list(&bare, "iron"), []);
}

#[test]
fn public_domain_picture_still_needs_source() {
	let mut bare = item();
	bare.picture_list[0].license = "Public domain".to_owned();
	bare.picture_list[0].author.clear();
	bare.picture_list[0].source.clear();

	assert_eq!(
		problem_list(&bare, "iron"),
		[Problem::PictureFieldMissing {
			field: "source",
			slot: 1
		}]
	);
}

#[test]
fn other_license_without_author_is_missing() {
	let mut bare = item();
	bare.picture_list[0].license = "CC BY-SA 4.0".to_owned();
	bare.picture_list[0].author.clear();

	assert_eq!(
		problem_list(&bare, "iron"),
		[Problem::PictureFieldMissing {
			field: "author",
			slot: 1
		}]
	);
}

#[test]
fn every_empty_picture_field_is_missing() {
	let mut bare = item();
	let first = &mut bare.picture_list[0];
	first.caption.clear();
	first.source.clear();
	first.author.clear();
	first.license.clear();

	assert_eq!(
		problem_list(&bare, "iron"),
		["caption", "source", "author", "license"]
			.map(|field| Problem::PictureFieldMissing { field, slot: 1 })
	);
}

#[test]
fn name_in_hook() {
	let mut giveaway = item();
	giveaway.hook = "Iron rusts.".to_owned();

	assert_eq!(
		problem_list(&giveaway, "iron"),
		[Problem::NameGiven("hook".to_owned())]
	);
}

#[test]
fn name_in_caption() {
	let mut giveaway = item();
	giveaway.picture_list.push(picture(2));
	giveaway.picture_list[1].caption = "An iron rail".to_owned();

	assert_eq!(
		problem_list(&giveaway, "iron"),
		[Problem::NameGiven("picture 2 caption".to_owned())]
	);
}

#[test]
fn name_variant_in_hook_or_caption() {
	let mut giveaway = item();
	giveaway.name_variant = Some("steel, stainless metal".to_owned());
	giveaway.hook = "Stainless Metal resists rust.".to_owned();
	giveaway.picture_list[0].caption = "A STEEL beam".to_owned();

	assert_eq!(
		problem_list(&giveaway, "iron"),
		[
			Problem::NameGiven("hook".to_owned()),
			Problem::NameGiven("picture 1 caption".to_owned())
		]
	);
}

#[test]
fn name_variant_is_whole_word_and_reported_once_per_place() {
	let mut fine = item();
	fine.name_variant = Some("steel, ".to_owned());
	fine.hook = "Steelmaking turns it into steel steel.".to_owned();
	fine.picture_list[0].caption = "Steelworks".to_owned();

	assert_eq!(
		problem_list(&fine, "iron"),
		[Problem::NameGiven("hook".to_owned())]
	);
}

#[test]
fn no_source_is_reported() {
	let mut bare = item();
	bare.sources.clear();

	assert_eq!(problem_list(&bare, "iron"), [Problem::NoSource]);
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
		problem_list(&tagged, "iron"),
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
	assert_eq!(
		Problem::SlotOutOfRange(7).to_string(),
		"picture slot 7 is not in 1..6"
	);
	assert_eq!(
		Problem::DuplicateSlot(2).to_string(),
		"picture slot 2 is used twice"
	);
	assert_eq!(
		Problem::FileNotSlot(2).to_string(),
		"picture 2 file must be named picture-2.<ext>, ext lowercase, jpg for JPEG"
	);
	assert_eq!(
		Problem::NameGiven("picture 2 caption".to_owned()).to_string(),
		"picture 2 caption contains the item name"
	);
	assert_eq!(
		Problem::PictureFieldMissing {
			field: "license",
			slot: 3
		}
		.to_string(),
		"picture 3 license is missing"
	);
	assert_eq!(
		Problem::InlinePictureArray.to_string(),
		"picture must be written as [[picture]] tables"
	);
	assert_eq!(
		Problem::PictureMissing(4).to_string(),
		"picture 4 file is missing"
	);
	assert_eq!(Problem::NoSource.to_string(), "no source");
	assert_eq!(
		Problem::BadTag("a b".to_owned()).to_string(),
		"tag \"a b\" is empty or contains whitespace"
	);
}
