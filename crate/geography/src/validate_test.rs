extern crate alloc;

use alloc::collections::BTreeSet;

use crate::capital::Capital;
use crate::dated::Dated;
use crate::item::Item;
use crate::kind::Kind;
use crate::name::Name;
use crate::status::{Recognition, UnStatus};
use crate::validate::{Problem, validate};

fn dated<T>(value: T) -> Dated<T> {
	Dated {
		value,
		year: 2024,
		source: "https://s".to_owned(),
	}
}

fn picture() -> item::Picture {
	item::Picture {
		author: "A".to_owned(),
		caption: "Flag".to_owned(),
		file: "picture-1.svg".to_owned(),
		kind: item::PictureKind::Flag,
		license: "CC0".to_owned(),
		slot: 1,
		source: "https://s".to_owned(),
	}
}

fn item() -> Item {
	Item {
		id: "france".to_owned(),
		kind: Kind::Country,
		name: Name {
			official: "France".to_owned(),
			long: None,
			variant_list: Vec::new(),
			former_list: Vec::new(),
		},
		un: UnStatus::Member,
		recognition: Some(Recognition {
			count: dated(193),
			not_recognized_by: Vec::new(),
		}),
		controller: None,
		host_list: Vec::new(),
		claim_list: Vec::new(),
		capital_list: vec![Capital {
			city: "Paris".to_owned(),
			role: "official".to_owned(),
			note: None,
		}],
		population: Some(dated(68_000_000)),
		picture_list: vec![picture()],
		hook: None,
		tag_list: Vec::new(),
		source_list: Vec::new(),
	}
}

fn file_set() -> BTreeSet<String> {
	["item.toml", "picture-1.svg"]
		.into_iter()
		.map(str::to_owned)
		.collect()
}

fn problem_list(item: &Item, dir_id: &str) -> Vec<Problem> {
	validate(item, dir_id, &file_set())
}

#[test]
fn valid_item_has_no_problem() {
	assert_eq!(problem_list(&item(), "france"), []);
}

#[test]
fn missing_official_name_is_reported() {
	let mut nameless = item();
	nameless.name.official.clear();

	assert_eq!(
		problem_list(&nameless, "france"),
		[Problem::Missing("name.official")]
	);
}

#[test]
fn empty_id_is_missing() {
	let mut empty = item();
	empty.id.clear();

	assert!(problem_list(&empty, "france").contains(&Problem::Missing("id")));
}

#[test]
fn population_without_source_is_reported() {
	let mut unsourced = item();
	unsourced.population = Some(Dated {
		value: 1,
		year: 2024,
		source: String::new(),
	});

	assert_eq!(
		problem_list(&unsourced, "france"),
		[Problem::NoSource("population")]
	);
}

#[test]
fn recognition_count_without_source_is_reported() {
	let mut unsourced = item();
	unsourced.recognition = Some(Recognition {
		count: Dated {
			value: 113,
			year: 2024,
			source: String::new(),
		},
		not_recognized_by: Vec::new(),
	});

	assert_eq!(
		problem_list(&unsourced, "france"),
		[Problem::NoSource("recognition.count")]
	);
}

#[test]
fn movement_without_host_is_reported() {
	let mut movement = item();
	movement.kind = Kind::Movement;

	assert_eq!(
		problem_list(&movement, "france"),
		[Problem::MovementWithoutHost]
	);
}

#[test]
fn movement_with_host_is_valid() {
	let mut movement = item();
	movement.kind = Kind::Movement;
	movement.host_list = vec!["Spain".to_owned()];

	assert_eq!(problem_list(&movement, "france"), []);
}

#[test]
fn missing_picture_file_is_reported() {
	let validated = validate(&item(), "france", &BTreeSet::new());

	assert_eq!(
		validated,
		[Problem::Picture(item::Problem::PictureMissing(1))]
	);
}

#[test]
fn id_differing_from_dir_is_reported() {
	assert_eq!(problem_list(&item(), "paris"), [Problem::IdNotDir]);
}

#[test]
fn problem_text_names_the_field() {
	assert_eq!(
		Problem::Missing("name.official").to_string(),
		"name.official is missing"
	);
	assert_eq!(
		Problem::NoSource("population").to_string(),
		"population has no source"
	);
	assert_eq!(
		Problem::MovementWithoutHost.to_string(),
		"movement has no host"
	);
	assert_eq!(
		Problem::IdNotDir.to_string(),
		"id differs from its directory name"
	);
	assert_eq!(
		Problem::Picture(item::Problem::PictureMissing(2)).to_string(),
		"picture 2 file is missing"
	);
}
