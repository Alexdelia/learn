extern crate alloc;

use alloc::collections::BTreeSet;

use crate::capital::Capital;
use crate::capital_role::CapitalRole;
use crate::code::Code;
use crate::conflict::Conflict;
use crate::currency::Currency;
use crate::dated::Dated;
use crate::government::Government;
use crate::host_share::HostShare;
use crate::item::Item;
use crate::kind::Kind;
use crate::language::Language;
use crate::name::Name;
use crate::outline::Outline;
use crate::referendum::Referendum;
use crate::religion::Religion;
use crate::religion_group::ReligionGroup;
use crate::share::Share;
use crate::spoken_language::SpokenLanguage;
use crate::status::{Recognition, UnStatus};
use crate::tenth::Tenth;
use crate::validate::{Problem, validate};
use crate::world_rank::WorldRank;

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
		caption: if kind == item::PictureKind::Landmark {
			"Caption".to_owned()
		} else {
			String::new()
		},
		description: String::new(),
		file: format!("picture-{slot}.svg"),
		framing: None,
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
			local_list: Vec::new(),
		},
		un: UnStatus::Member,
		recognition: Some(Recognition {
			count: dated(193),
			not_recognized_by: Vec::new(),
		}),
		controller: None,
		conflict_list: Vec::new(),
		government: None,
		host_list: Vec::new(),
		host_share_list: Vec::new(),
		referendum_list: Vec::new(),
		claim_list: Vec::new(),
		capital_list: vec![Capital {
			city: "Paris".to_owned(),
			role: CapitalRole::Official,
			note: None,
		}],
		population: Some(dated(68_000_000)),
		picture_list: vec![picture()],
		tag_list: Vec::new(),
		source_list: Vec::new(),
		area: Some(dated(Tenth(5_516_950))),
		code: Some(code("https://s")),
		currency_list: Vec::new(),
		demonym: None,
		driving: None,
		independence: None,
		language: Language::default(),
		religion_list: Vec::new(),
		script_list: Vec::new(),
		wikipedia: None,
		world_rank: WorldRank::default(),
		outline: None,
	}
}

fn code(source: &str) -> Code {
	Code {
		alpha_2: Some("FR".to_owned()),
		alpha_3: None,
		ioc: None,
		phone: None,
		source: source.to_owned(),
		tld_list: Vec::new(),
		vehicle: None,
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
fn blank_wikipedia_is_missing() {
	for title in ["", "  "] {
		let mut blank = item();
		blank.wikipedia = Some(title.to_owned());

		assert_eq!(
			problem_list(&blank, "france"),
			[Problem::Missing("wikipedia")]
		);
	}
}

#[test]
fn titled_or_untitled_wikipedia_is_valid() {
	let mut titled = item();
	titled.wikipedia = Some("France".to_owned());

	assert_eq!(problem_list(&titled, "france"), []);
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
fn area_without_source_refused() {
	let mut unsourced = item();
	unsourced.area = Some(Dated {
		value: Tenth(5_516_950),
		year: 2024,
		source: String::new(),
	});

	assert_eq!(
		problem_list(&unsourced, "france"),
		[Problem::NoSource("area")]
	);
}

#[test]
fn code_without_source_refused() {
	let mut unsourced = item();
	unsourced.code = Some(code(""));

	assert_eq!(
		problem_list(&unsourced, "france"),
		[Problem::NoSource("code")]
	);
}

#[test]
fn absent_area_and_code_need_no_source() {
	let mut bare = item();
	bare.area = None;
	bare.code = None;

	assert_eq!(problem_list(&bare, "france"), []);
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

fn currency(name: &str) -> Currency {
	Currency {
		code: None,
		name: name.to_owned(),
		symbol: None,
	}
}

#[test]
fn comma_in_currency_refused() {
	let mut comma = item();
	comma.currency_list = vec![currency("Euro"), currency("Franc, CFP")];

	assert_eq!(problem_list(&comma, "france"), [Problem::CommaInCurrency]);
}

#[test]
fn comma_in_script_refused() {
	let mut comma = item();
	comma.script_list = vec!["Latin".to_owned(), "Arabic, Persian".to_owned()];

	assert_eq!(problem_list(&comma, "france"), [Problem::CommaInScript]);
}

#[test]
fn double_quote_in_currency_refused() {
	let mut quoted = item();
	quoted.currency_list = vec![currency("\"Euro\"")];

	assert_eq!(
		problem_list(&quoted, "france"),
		[Problem::Quote("currency.name")]
	);
}

#[test]
fn double_quote_in_script_refused() {
	let mut quoted = item();
	quoted.script_list = vec!["Latin \"Roman\"".to_owned()];

	assert_eq!(problem_list(&quoted, "france"), [Problem::Quote("script")]);
}

#[test]
fn list_comma_problem_text_names_the_list() {
	assert_eq!(
		Problem::CommaInCurrency.to_string(),
		"currency name contains a comma"
	);
	assert_eq!(
		Problem::CommaInScript.to_string(),
		"script contains a comma"
	);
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

fn with_picture(picture: item::Picture) -> Item {
	let mut changed = item();
	changed.picture_list = vec![picture];
	changed
}

#[test]
fn caption_on_flag_refused() {
	let mut flag = picture();
	flag.caption = "Flag".to_owned();

	assert_eq!(
		problem_list(&with_picture(flag), "france"),
		[Problem::TextOnPlain {
			field: "caption",
			slot: 1
		}]
	);
}

#[test]
fn caption_on_map_refused() {
	let mut map = picture_at(2, item::PictureKind::Map);
	map.caption = "Map".to_owned();
	let mut changed = item();
	changed.picture_list.push(map);

	assert_eq!(
		problem_list(&changed, "france"),
		[Problem::TextOnPlain {
			field: "caption",
			slot: 2
		}]
	);
}

#[test]
fn caption_on_memorable_is_allowed() {
	let mut landmark = picture_at(3, item::PictureKind::Landmark);
	landmark.caption = "Matterhorn".to_owned();
	let mut changed = item();
	changed.picture_list.push(landmark);

	assert_eq!(problem_list(&changed, "france"), []);
}

#[test]
fn framing_on_flag_refused() {
	let mut flag = picture();
	flag.framing = Some(item::Framing::Globe);

	assert_eq!(
		problem_list(&with_picture(flag), "france"),
		[Problem::FramingOnNonMap(1)]
	);
}

#[test]
fn framing_on_map_is_allowed() {
	let mut map = picture_at(2, item::PictureKind::Map);
	map.framing = Some(item::Framing::Region);
	let mut changed = item();
	changed.picture_list.push(map);

	assert_eq!(problem_list(&changed, "france"), []);
}

fn with_map(area_tenth: Option<u64>, framing: item::Framing) -> Item {
	let mut map = picture_at(2, item::PictureKind::Map);
	map.framing = Some(framing);
	let mut changed = item();
	changed.picture_list.push(map);
	changed.area = area_tenth.map(|tenth| dated(Tenth(tenth)));
	changed
}

#[test]
fn small_area_on_globe_refused() {
	assert_eq!(
		problem_list(&with_map(Some(299_999), item::Framing::Globe), "france"),
		[Problem::SmallOnGlobe { area: 29_999 }]
	);
}

#[test]
fn small_area_on_inset_or_region_is_valid() {
	for framing in [item::Framing::Inset, item::Framing::Region] {
		assert_eq!(
			problem_list(&with_map(Some(299_999), framing), "france"),
			[]
		);
	}
}

#[test]
fn large_area_or_unknown_area_on_globe_is_valid() {
	for area_tenth in [Some(300_000), None] {
		assert_eq!(
			problem_list(&with_map(area_tenth, item::Framing::Globe), "france"),
			[]
		);
	}
}

#[test]
fn small_on_globe_text_names_the_fix() {
	assert_eq!(
		Problem::SmallOnGlobe { area: 12 }.to_string(),
		"12 km2 is too small for a globe map, use an inset or region map"
	);
}

#[test]
fn plain_problem_text_names_the_slot() {
	assert_eq!(
		Problem::TextOnPlain {
			field: "caption",
			slot: 1
		}
		.to_string(),
		"picture 1 is a flag, map or outline and takes no caption"
	);
	assert_eq!(
		Problem::FramingOnNonMap(1).to_string(),
		"picture 1 is not a map and takes no framing"
	);
}

#[test]
fn description_on_flag_refused() {
	let mut flag = picture();
	flag.description = "Bands".to_owned();

	assert_eq!(
		problem_list(&with_picture(flag), "france"),
		[Problem::TextOnPlain {
			field: "description",
			slot: 1
		}]
	);
}

fn religion(group: ReligionGroup, tenth: u16, source: &str) -> Religion {
	Religion {
		group,
		share: Share::from_tenth(tenth),
		source: source.to_owned(),
		year: 2020,
	}
}

fn spoken(name: &str, source: &str) -> SpokenLanguage {
	SpokenLanguage {
		name: name.to_owned(),
		share: Share::from_tenth(875),
		source: source.to_owned(),
		year: 2021,
	}
}

fn with_religion(religion_list: Vec<Religion>) -> Item {
	Item {
		religion_list,
		..item()
	}
}

fn with_language(language: Language) -> Item {
	Item { language, ..item() }
}

#[test]
fn religion_total_over_hundred_refused() {
	let over = with_religion(vec![
		religion(ReligionGroup::Christian, 600, "https://pew"),
		religion(ReligionGroup::Unaffiliated, 401, "https://pew"),
	]);

	assert_eq!(
		problem_list(&over, "france"),
		[Problem::ShareOverHundred("religion")]
	);
}

#[test]
fn religion_total_of_hundred_is_valid() {
	let full = with_religion(vec![
		religion(ReligionGroup::Christian, 600, "https://pew"),
		religion(ReligionGroup::Other, 400, "https://pew"),
	]);

	assert_eq!(problem_list(&full, "france"), []);
}

#[test]
fn religion_without_source_refused_once() {
	let unsourced = with_religion(vec![
		religion(ReligionGroup::Christian, 600, ""),
		religion(ReligionGroup::Other, 100, ""),
	]);

	assert_eq!(
		problem_list(&unsourced, "france"),
		[Problem::NoSource("religion")]
	);
}

#[test]
fn official_language_without_source_refused() {
	let unsourced = with_language(Language {
		official_list: vec!["French".to_owned()],
		..Language::default()
	});

	assert_eq!(
		problem_list(&unsourced, "france"),
		[Problem::NoSource("language")]
	);
}

#[test]
fn minority_language_without_source_refused() {
	let unsourced = with_language(Language {
		minority_list: vec!["Breton".to_owned()],
		..Language::default()
	});

	assert_eq!(
		problem_list(&unsourced, "france"),
		[Problem::NoSource("language")]
	);
}

#[test]
fn spoken_language_without_source_refused_once() {
	let unsourced = with_language(Language {
		spoken_list: vec![spoken("French", ""), spoken("Arabic", "")],
		..Language::default()
	});

	assert_eq!(
		problem_list(&unsourced, "france"),
		[Problem::NoSource("language.spoken")]
	);
}

#[test]
fn sourced_language_is_valid() {
	let sourced = with_language(Language {
		minority_list: vec!["Breton".to_owned()],
		official_list: vec!["French".to_owned()],
		second_list: vec!["English".to_owned()],
		source: "https://law".to_owned(),
		spoken_list: vec![spoken("French", "https://census")],
	});

	assert_eq!(problem_list(&sourced, "france"), []);
}

#[test]
fn comma_in_language_refused() {
	for language in [
		Language {
			official_list: vec!["French, Old".to_owned()],
			source: "https://law".to_owned(),
			..Language::default()
		},
		Language {
			second_list: vec!["French, Old".to_owned()],
			..Language::default()
		},
		Language {
			minority_list: vec!["French, Old".to_owned()],
			source: "https://law".to_owned(),
			..Language::default()
		},
		Language {
			spoken_list: vec![spoken("French, Old", "https://census")],
			..Language::default()
		},
	] {
		assert_eq!(
			problem_list(&with_language(language), "france"),
			[Problem::CommaInLanguage]
		);
	}
}

#[test]
fn double_quote_in_language_refused() {
	let quoted = with_language(Language {
		spoken_list: vec![spoken("\"French\"", "https://census")],
		..Language::default()
	});

	assert_eq!(
		problem_list(&quoted, "france"),
		[Problem::Quote("language")]
	);
}

#[test]
fn share_problem_text_names_the_cause() {
	assert_eq!(
		Problem::ShareOverHundred("religion").to_string(),
		"religion shares add up to over 100%"
	);
	assert_eq!(
		Problem::Duplicate("religion.group").to_string(),
		"religion.group lists the same entry twice"
	);
	assert_eq!(
		Problem::CommaInLanguage.to_string(),
		"language name contains a comma"
	);
}

#[test]
fn duplicate_religion_group_refused() {
	let twice = with_religion(vec![
		religion(ReligionGroup::Christian, 300, "https://pew"),
		religion(ReligionGroup::Muslim, 100, "https://pew"),
		religion(ReligionGroup::Christian, 200, "https://pew"),
	]);

	assert_eq!(
		problem_list(&twice, "france"),
		[Problem::Duplicate("religion.group")]
	);
}

#[test]
fn duplicate_spoken_language_refused() {
	let twice = with_language(Language {
		spoken_list: vec![
			spoken("French", "https://census"),
			spoken("French", "https://census"),
		],
		..Language::default()
	});

	assert_eq!(
		problem_list(&twice, "france"),
		[Problem::Duplicate("language.spoken")]
	);
}

fn movement_of(host_list: &[&str]) -> Item {
	Item {
		kind: Kind::Movement,
		host_list: host_list.iter().map(|&host| host.to_owned()).collect(),
		..item()
	}
}

fn host_share(host: &str, source: &str) -> HostShare {
	HostShare {
		area: Share::from_tenth(63),
		host: host.to_owned(),
		population: Share::from_tenth(164),
		source: source.to_owned(),
		year: 2024,
	}
}

fn referendum(source: &str) -> Referendum {
	Referendum {
		date: "2017-10-01".to_owned(),
		question: "Independence?".to_owned(),
		recognized: false,
		source: source.to_owned(),
		turnout: Share::from_tenth(430),
		yes: Share::from_tenth(920),
	}
}

fn conflict(source: &str) -> Conflict {
	Conflict {
		end: None,
		outcome: "insurgency".to_owned(),
		side_list: vec!["PKK".to_owned(), "Turkey".to_owned()],
		source: source.to_owned(),
		start: "1984".to_owned(),
	}
}

fn government(source: &str) -> Government {
	Government {
		control_list: vec!["Erbil".to_owned()],
		name: "Kurdistan Regional Government".to_owned(),
		since: "1992".to_owned(),
		source: source.to_owned(),
	}
}

fn sourced_movement(source: &str) -> Item {
	Item {
		host_share_list: vec![host_share("Spain", source)],
		referendum_list: vec![referendum(source)],
		conflict_list: vec![conflict(source)],
		government: Some(government(source)),
		..movement_of(&["Spain"])
	}
}

#[test]
fn sourced_movement_data_is_valid() {
	assert_eq!(problem_list(&sourced_movement("https://s"), "france"), []);
}

#[test]
fn host_share_of_unknown_host_refused() {
	let unknown = Item {
		host_share_list: vec![
			host_share("Spain", "https://s"),
			host_share("France", "https://s"),
		],
		..movement_of(&["Spain"])
	};

	assert_eq!(
		problem_list(&unknown, "france"),
		[Problem::HostShareUnknownHost("France".to_owned())]
	);
}

#[test]
fn movement_data_without_source_refused() {
	assert_eq!(
		problem_list(&sourced_movement(""), "france"),
		[
			Problem::NoSource("host_share"),
			Problem::NoSource("referendum"),
			Problem::NoSource("conflict"),
			Problem::NoSource("government"),
		]
	);
}

#[test]
fn comma_in_host_refused() {
	assert_eq!(
		problem_list(&movement_of(&["Spain", "Korea, Republic of"]), "france"),
		[Problem::CommaInHost]
	);
}

#[test]
fn double_quote_in_host_refused() {
	assert_eq!(
		problem_list(&movement_of(&["Spain \"ES\""]), "france"),
		[Problem::Quote("host")]
	);
}

#[test]
fn movement_problem_text_names_the_host() {
	assert_eq!(
		Problem::HostShareUnknownHost("France".to_owned()).to_string(),
		"host_share names France, which is not a host"
	);
	assert_eq!(Problem::CommaInHost.to_string(), "host contains a comma");
}

#[test]
fn conflict_without_side_refused() {
	let mut movement = sourced_movement("https://s");
	movement.conflict_list[0].side_list = Vec::new();

	assert_eq!(
		problem_list(&movement, "france"),
		[Problem::Missing("conflict.side")]
	);
}

#[test]
fn empty_movement_label_refused() {
	let mut movement = sourced_movement("https://s");
	movement.referendum_list[0].date = String::new();
	movement.referendum_list[0].question = String::new();
	movement.conflict_list[0].start = String::new();
	movement.conflict_list[0].outcome = String::new();
	movement.conflict_list[0].side_list[1] = String::new();
	movement.conflict_list.push(conflict("https://s"));
	movement.conflict_list[1].outcome = String::new();
	let government = movement.government.as_mut().unwrap();
	government.name = String::new();
	government.since = String::new();
	government.control_list.push(String::new());

	assert_eq!(
		problem_list(&movement, "france"),
		[
			Problem::Missing("referendum.date"),
			Problem::Missing("referendum.question"),
			Problem::Missing("conflict.start"),
			Problem::Missing("conflict.outcome"),
			Problem::Missing("conflict.side"),
			Problem::Missing("government.name"),
			Problem::Missing("government.since"),
			Problem::Missing("government.control"),
		]
	);
}

fn with_outline(source: &str) -> Item {
	Item {
		outline: Some(Outline {
			file: "outline.svg".to_owned(),
			source: source.to_owned(),
		}),
		..item()
	}
}

fn outline_file_set() -> BTreeSet<String> {
	file_set_with("outline.svg")
}

#[test]
fn outline_file_missing_refused() {
	assert_eq!(
		problem_list(&with_outline("https://s"), "france"),
		[Problem::OutlineFileMissing("outline.svg".to_owned())]
	);
}

#[test]
fn outline_file_present_is_valid() {
	assert_eq!(
		validate(&with_outline("https://s"), "france", &outline_file_set()),
		[]
	);
}

#[test]
fn outline_without_source_refused() {
	assert_eq!(
		validate(&with_outline(""), "france", &outline_file_set()),
		[Problem::NoSource("outline")]
	);
}

fn outline_named(file: &str) -> Item {
	Item {
		outline: Some(Outline {
			file: file.to_owned(),
			source: "https://s".to_owned(),
		}),
		..item()
	}
}

fn file_set_with(file: &str) -> BTreeSet<String> {
	file_set().into_iter().chain([file.to_owned()]).collect()
}

#[test]
fn outline_file_without_picture_extension_refused() {
	for file in ["outline.jpeg", "outline.SVG", "outline"] {
		assert_eq!(
			validate(&outline_named(file), "france", &file_set_with(file)),
			[Problem::OutlineFileNotPicture(file.to_owned())],
			"{file}"
		);
	}
}

#[test]
fn outline_png_is_valid() {
	assert_eq!(
		validate(
			&outline_named("outline.png"),
			"france",
			&file_set_with("outline.png")
		),
		[]
	);
}

#[test]
fn outline_problem_text_names_the_file() {
	assert_eq!(
		Problem::OutlineFileNotPicture("outline.jpeg".to_owned()).to_string(),
		"outline file outline.jpeg must end in .<ext>, ext lowercase, jpg for JPEG"
	);
	assert_eq!(
		Problem::OutlineFileMissing("outline.svg".to_owned()).to_string(),
		"outline file outline.svg is missing"
	);
}
