extern crate alloc;

use alloc::collections::BTreeSet;

use crate::capital::Capital;
use crate::capital_role::CapitalRole;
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

fn picture_at(slot: u8, kind: item::PictureKind) -> item::Picture {
	item::Picture {
		author: "A".to_owned(),
		caption: "Caption".to_owned(),
		file: format!("picture-{slot}.svg"),
		kind,
		license: "CC0".to_owned(),
		slot,
		source: "https://s".to_owned(),
	}
}

fn picture() -> item::Picture {
	picture_at(1, item::PictureKind::Flag)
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
			role: CapitalRole::Official,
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
	[
		"item.toml",
		"picture-1.svg",
		"picture-2.svg",
		"picture-3.svg",
	]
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
fn territory_without_controller_is_reported() {
	let mut territory = item();
	territory.kind = Kind::Territory;

	assert_eq!(
		problem_list(&territory, "france"),
		[Problem::TerritoryWithoutController]
	);
}

#[test]
fn territory_with_controller_is_valid() {
	let mut territory = item();
	territory.kind = Kind::Territory;
	territory.controller = Some("Morocco".to_owned());

	assert_eq!(problem_list(&territory, "france"), []);
}

#[test]
fn zero_population_is_reported() {
	let mut empty = item();
	empty.population = Some(dated(0));

	assert_eq!(problem_list(&empty, "france"), [Problem::ZeroPopulation]);
}

#[test]
fn problem_text_names_the_gap() {
	assert_eq!(
		Problem::TerritoryWithoutController.to_string(),
		"territory has no controller"
	);
	assert_eq!(Problem::ZeroPopulation.to_string(), "population is zero");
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

#[test]
fn slot_one_must_be_a_flag() {
	let mut wrong = item();
	wrong.picture_list = vec![picture_at(1, item::PictureKind::Landmark)];

	assert_eq!(
		problem_list(&wrong, "france"),
		[Problem::WrongPictureKind {
			slot: 1,
			expected: item::PictureKind::Flag
		}]
	);
}

#[test]
fn slot_two_must_be_a_map() {
	let mut wrong = item();
	wrong
		.picture_list
		.push(picture_at(2, item::PictureKind::Flag));

	assert_eq!(
		problem_list(&wrong, "france"),
		[Problem::WrongPictureKind {
			slot: 2,
			expected: item::PictureKind::Map
		}]
	);
}

#[test]
fn flag_then_map_is_valid() {
	let mut right = item();
	right
		.picture_list
		.push(picture_at(2, item::PictureKind::Map));

	assert_eq!(problem_list(&right, "france"), []);
}

#[test]
fn other_slot_takes_any_kind() {
	let mut free = item();
	free.picture_list
		.push(picture_at(3, item::PictureKind::Landmark));

	assert_eq!(problem_list(&free, "france"), []);
}

#[test]
fn double_quote_in_official_name_is_reported() {
	let mut quoted = item();
	quoted.name.official = "France \"Republic\"".to_owned();

	assert_eq!(
		problem_list(&quoted, "france"),
		[Problem::Quote("name.official")]
	);
}

#[test]
fn double_quote_in_long_name_is_reported() {
	let mut quoted = item();
	quoted.name.long = Some("The \"Republic\"".to_owned());

	assert_eq!(
		problem_list(&quoted, "france"),
		[Problem::Quote("name.long")]
	);
}

#[test]
fn double_quote_in_former_is_reported() {
	let mut quoted = item();
	quoted.name.former_list = vec!["Fine".to_owned(), "Bad\"".to_owned()];

	assert_eq!(
		problem_list(&quoted, "france"),
		[Problem::Quote("name.former")]
	);
}

#[test]
fn double_quote_in_variant_is_reported() {
	let mut quoted = item();
	quoted.name.variant_list = vec!["Fine".to_owned(), "Bad\"".to_owned()];

	assert_eq!(
		problem_list(&quoted, "france"),
		[Problem::Quote("name.variant")]
	);
}

#[test]
fn double_quote_in_capital_city_is_reported() {
	let mut quoted = item();
	quoted.capital_list[0].city = "Paris \"Centre\"".to_owned();

	assert_eq!(
		problem_list(&quoted, "france"),
		[Problem::Quote("capital.city")]
	);
}

#[test]
fn comma_in_capital_city_is_reported() {
	let mut comma = item();
	comma.capital_list[0].city = "Washington, D.C.".to_owned();

	assert_eq!(problem_list(&comma, "france"), [Problem::CommaInCapital]);
}

#[test]
fn comma_in_name_is_allowed() {
	let mut comma = item();
	comma.name.long = Some("Republic of Korea, South".to_owned());

	assert_eq!(problem_list(&comma, "france"), []);
}

#[test]
fn new_problem_text_names_the_cause() {
	assert_eq!(
		Problem::WrongPictureKind {
			slot: 1,
			expected: item::PictureKind::Flag
		}
		.to_string(),
		"picture 1 must be kind flag"
	);
	assert_eq!(
		Problem::Quote("name.long").to_string(),
		"name.long contains a double quote"
	);
	assert_eq!(
		Problem::CommaInCapital.to_string(),
		"capital city contains a comma"
	);
}
