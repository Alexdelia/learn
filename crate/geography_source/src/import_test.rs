extern crate alloc;

use alloc::collections::BTreeSet;

use geography::{Driving, Item, ReligionGroup, Tenth, parse_item, validate};
use test_support::FakeTransport;

use crate::error::Error;
use crate::pew::PEW_URL;
use crate::test_support::{
	ImportFixture, flag_transport, pew_row, row, square_feature, world_bank_row,
};
use crate::wikidata_row::{Currency, WikidataRow};

const FRANCE: &str = "id = \"france\"\nkind = \"country\"\nun = \"member\"\nwikipedia = \"France\"\n\n[name]\nofficial = \"France\"\n\n[[capital]]\ncity = \"Paris\"\nrole = \"official\"\n";
const STALE_POPULATION: &str = "\n[population]\nvalue = 60000000\nyear = 2023\nsource = \"https://api.worldbank.org/v2/country/FRA/indicator/SP.POP.TOTL?format=json&date=2023\"\n";
const HAND_SEEDED: &str = "id = \"france\"\nkind = \"country\"\ndriving = \"left\"\nwikipedia = \"Handia\"\n\n[name]\nofficial = \"France\"\n\n[code]\nalpha_3 = \"FRX\"\nsource = \"hand\"\n\n[[currency]]\nname = \"Hand franc\"\n";
const CAPITAL: &str = "[[capital]]\ncity = \"Paris\"\nrole = \"official\"\n";

fn parsed(fixture: &ImportFixture, id: &str) -> Item {
	parse_item(&fixture.text(id)).unwrap()
}

fn france_row() -> WikidataRow {
	row("FR", "FRA", "France")
}

#[test]
fn rerun_keeps_agent_field() {
	let fixture = ImportFixture::new();
	fixture.item("france", &format!("{FRANCE}{STALE_POPULATION}"));
	fixture.wikidata(vec![france_row()]);
	fixture.world_bank(vec![{
		let mut bank = world_bank_row("FRA");
		bank.population = Some(68_551_653);
		bank.population_year = Some(2024);
		bank
	}]);

	let report = fixture.run(&[], &FakeTransport::new()).unwrap();

	let text = fixture.text("france");
	assert!(text.contains(CAPITAL));
	assert!(text.starts_with(FRANCE));
	let population = parsed(&fixture, "france").population.unwrap();
	assert_eq!(population.value, 68_551_653);
	assert_eq!(population.year, 2024);
	assert_eq!(
		population.source,
		"https://api.worldbank.org/v2/country/FRA/indicator/SP.POP.TOTL?format=json&date=2024"
	);
	assert_eq!(report.refreshed, vec!["france"]);
	assert_eq!(report.created, Vec::<String>::new());
}

#[test]
fn existing_matched_by_alpha_2() {
	let fixture = ImportFixture::new();
	fixture.item(
		"france_x",
		"id = \"france_x\"\nkind = \"country\"\n\n[name]\nofficial = \"France\"\n\n[code]\nalpha_2 = \"FR\"\nsource = \"hand\"\n",
	);
	fixture.wikidata(vec![france_row()]);

	let report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert_eq!(fixture.store().item_id_list().unwrap(), vec!["france_x"]);
	assert_eq!(report.created, Vec::<String>::new());
}

#[test]
fn existing_matched_by_id() {
	let fixture = ImportFixture::new();
	fixture.item("france", FRANCE);
	fixture.wikidata(vec![france_row()]);

	let report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert_eq!(fixture.store().item_id_list().unwrap(), vec!["france"]);
	assert_eq!(report.created, Vec::<String>::new());
	assert_eq!(report.refreshed, vec!["france"]);
}

#[test]
fn new_entry_seeded_with_todo_tag() {
	let fixture = ImportFixture::new();
	fixture.wikidata(vec![row("CI", "CIV", "C\u{f4}te d'Ivoire")]);

	let report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert_eq!(report.created, vec!["cote_d_ivoire"]);
	assert_eq!(report.refreshed, Vec::<String>::new());
	let item = parsed(&fixture, "cote_d_ivoire");
	assert_eq!(item.tag_list, vec!["todo"]);
	assert_eq!(item.name.official, "C\u{f4}te d'Ivoire");
	assert_eq!(
		validate(&item, "cote_d_ivoire", &BTreeSet::new()),
		Vec::<geography::Problem>::new()
	);
}

#[test]
fn code_currency_driving_wikipedia_seeded() {
	let fixture = ImportFixture::new();
	fixture.item(
		"france",
		FRANCE.replace("wikipedia = \"France\"\n", "").as_str(),
	);
	fixture.wikidata(vec![WikidataRow {
		currency: vec![Currency {
			code: Some("EUR".to_owned()),
			name: "euro".to_owned(),
			symbol: Some("\u{20ac}".to_owned()),
		}],
		driving: Some(Driving::Right),
		ioc: Some("FRA".to_owned()),
		phone: Some("+33".to_owned()),
		tld: vec![".fr".to_owned()],
		vehicle: Some("F".to_owned()),
		wikipedia: Some("France (country)".to_owned()),
		..france_row()
	}]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	let item = parsed(&fixture, "france");
	let code = item.code.unwrap();
	assert_eq!(code.alpha_2.as_deref(), Some("FR"));
	assert_eq!(code.alpha_3.as_deref(), Some("FRA"));
	assert_eq!(code.ioc.as_deref(), Some("FRA"));
	assert_eq!(code.phone.as_deref(), Some("+33"));
	assert_eq!(code.tld_list, vec![".fr"]);
	assert_eq!(code.vehicle.as_deref(), Some("F"));
	assert_eq!(code.source, "https://www.wikidata.org/wiki/QFRA");
	assert_eq!(item.currency_list.len(), 1);
	assert_eq!(item.currency_list[0].name, "euro");
	assert_eq!(item.currency_list[0].code.as_deref(), Some("EUR"));
	assert_eq!(item.currency_list[0].symbol.as_deref(), Some("\u{20ac}"));
	assert_eq!(item.driving.unwrap().to_string(), "right");
	assert_eq!(item.wikipedia.as_deref(), Some("France (country)"));
}

#[test]
fn code_without_optional_field_written_without_them() {
	let fixture = ImportFixture::new();
	fixture.item("france", FRANCE);
	fixture.wikidata(vec![france_row()]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	let item = parsed(&fixture, "france");
	let code = item.code.unwrap();
	assert_eq!(code.ioc, None);
	assert_eq!(code.tld_list, Vec::<String>::new());
	assert_eq!(item.currency_list, Vec::<geography::Currency>::new());
	assert_eq!(item.driving, None);
}

#[test]
fn seed_once_fields_not_overwritten() {
	let fixture = ImportFixture::new();
	fixture.item("france", HAND_SEEDED);
	fixture.wikidata(vec![WikidataRow {
		currency: vec![Currency {
			code: None,
			name: "euro".to_owned(),
			symbol: None,
		}],
		driving: Some(Driving::Right),
		wikipedia: Some("France (country)".to_owned()),
		..france_row()
	}]);

	let report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert_eq!(fixture.text("france"), HAND_SEEDED);
	assert_eq!(report.refreshed, Vec::<String>::new());
}

#[test]
fn pew_religion_replaced_agent_religion_kept() {
	let agent = "\n[[religion]]\ngroup = \"christian\"\nshare = 50.0\nyear = 2019\nsource = \"https://agent\"\n";
	let stale_pew = format!(
		"\n[[religion]]\ngroup = \"christian\"\nshare = 10.0\nyear = 2010\nsource = \"{PEW_URL}\"\n"
	);
	let fixture = ImportFixture::new();
	fixture.item("france", &format!("{FRANCE}{stale_pew}"));
	fixture.item(
		"denmark",
		&format!(
			"{}{agent}",
			FRANCE
				.replace("France", "Denmark")
				.replace("id = \"france\"", "id = \"denmark\"")
		),
	);
	fixture.wikidata(vec![france_row(), row("DK", "DNK", "Denmark")]);
	let mut pew = Vec::new();
	for alpha_3 in ["FRA", "DNK"] {
		pew.push(pew_row(alpha_3, ReligionGroup::Christian, 700, 2010));
		pew.push(pew_row(alpha_3, ReligionGroup::Christian, 630, 2020));
		pew.push(pew_row(alpha_3, ReligionGroup::Muslim, 80, 2020));
		pew.push(pew_row(alpha_3, ReligionGroup::Hindu, 0, 2020));
		pew.push(pew_row(alpha_3, ReligionGroup::Unaffiliated, 290, 2020));
	}
	fixture.pew(pew);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	let religion_list = parsed(&fixture, "france").religion_list;
	let shown: Vec<String> = religion_list
		.iter()
		.map(|religion| {
			format!(
				"{} {} {} {}",
				religion.group, religion.share, religion.year, religion.source
			)
		})
		.collect();
	assert_eq!(
		shown,
		vec![
			format!("Christian 63.0% 2020 {PEW_URL}"),
			format!("Muslim 8.0% 2020 {PEW_URL}"),
			format!("Unaffiliated 29.0% 2020 {PEW_URL}"),
		]
	);
	assert!(fixture.text("denmark").contains(agent));
	assert_eq!(parsed(&fixture, "denmark").religion_list.len(), 1);
}

#[test]
fn no_pew_row_keeps_pew_religion() {
	let pew_text = format!(
		"{FRANCE}\n[[religion]]\ngroup = \"christian\"\nshare = 10.0\nyear = 2010\nsource = \"{PEW_URL}\"\n"
	);
	let fixture = ImportFixture::new();
	fixture.item("france", &pew_text);
	fixture.wikidata(vec![france_row()]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert!(fixture.text("france").contains("share = 10.0"));
	assert_eq!(parsed(&fixture, "france").religion_list.len(), 1);
}

#[test]
fn area_falls_back_to_wikidata_with_its_year() {
	let fixture = ImportFixture::new();
	fixture.item("france", FRANCE);
	fixture.wikidata(vec![WikidataRow {
		area_tenth: Some(5_516_950),
		area_year: Some(2020),
		..france_row()
	}]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	let area = parsed(&fixture, "france").area.unwrap();
	assert_eq!(area.value, Tenth(5_516_950));
	assert_eq!(area.year, 2020);
	assert_eq!(area.source, "https://www.wikidata.org/wiki/QFRA");
	assert!(fixture.text("france").contains("value = 551695.0"));
}

#[test]
fn wikidata_area_without_year_not_written() {
	let kept_area = "\n[area]\nvalue = 551695.0\nyear = 2019\nsource = \"https://www.wikidata.org/wiki/QFRA\"\n";
	let fixture = ImportFixture::new();
	fixture.item("france", &format!("{FRANCE}{kept_area}"));
	fixture.item("denmark", &FRANCE.replace("france", "denmark"));
	fixture.wikidata(vec![
		WikidataRow {
			area_tenth: Some(1),
			..france_row()
		},
		WikidataRow {
			area_tenth: Some(1),
			..row("DK", "DNK", "Denmark")
		},
	]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert!(fixture.text("france").contains(kept_area));
	assert_eq!(parsed(&fixture, "denmark").area, None);
}

#[test]
fn world_bank_area_preferred_and_sourced() {
	let fixture = ImportFixture::new();
	fixture.item("france", FRANCE);
	fixture.wikidata(vec![WikidataRow {
		area_tenth: Some(1),
		..france_row()
	}]);
	fixture.world_bank(vec![{
		let mut bank = world_bank_row("FRA");
		bank.area_tenth = Some(4);
		bank.area_year = Some(2022);
		bank
	}]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	let area = parsed(&fixture, "france").area.unwrap();
	assert_eq!(area.value, Tenth(4));
	assert_eq!(area.year, 2022);
	assert_eq!(
		area.source,
		"https://api.worldbank.org/v2/country/FRA/indicator/AG.SRF.TOTL.K2?format=json&date=2022"
	);
	assert!(fixture.text("france").contains("value = 0.4"));
}

#[test]
fn population_falls_back_to_wikidata_with_its_year() {
	let fixture = ImportFixture::new();
	fixture.item("france", FRANCE);
	fixture.wikidata(vec![WikidataRow {
		population: Some(67_000_000),
		population_year: Some(2021),
		..france_row()
	}]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	let population = parsed(&fixture, "france").population.unwrap();
	assert_eq!(population.value, 67_000_000);
	assert_eq!(population.year, 2021);
	assert_eq!(population.source, "https://www.wikidata.org/wiki/QFRA");
}

#[test]
fn no_import_figure_keeps_existing() {
	let fixture = ImportFixture::new();
	fixture.item("france", &format!("{FRANCE}{STALE_POPULATION}"));
	fixture.wikidata(vec![WikidataRow {
		population: Some(1),
		..france_row()
	}]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	let population = parsed(&fixture, "france").population.unwrap();
	assert_eq!(population.value, 60_000_000);
	assert_eq!(population.year, 2023);
	assert_eq!(parsed(&fixture, "france").area, None);
}

#[test]
fn entry_without_row_untouched() {
	let fixture = ImportFixture::new();
	fixture.item(
		"kurdistan",
		"id = \"kurdistan\"\nkind = \"movement\"\n\n[name]\nofficial = \"Kurdistan\"\n",
	);
	let before = fixture.text("kurdistan");

	let report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert_eq!(fixture.text("kurdistan"), before);
	assert_eq!(report.refreshed, Vec::<String>::new());
	assert_eq!(report.outline_missing, Vec::<String>::new());
	assert_eq!(report.flag_missing, Vec::<String>::new());
}

#[test]
fn import_twice_is_stable() {
	let fixture = ImportFixture::new();
	fixture.item("france", &format!("{FRANCE}{STALE_POPULATION}"));
	fixture.wikidata(vec![
		WikidataRow {
			area_tenth: Some(5_516_950),
			area_year: Some(2020),
			flag: Some("Flag of France.svg".to_owned()),
			population: Some(68_000_000),
			population_year: Some(2024),
			..france_row()
		},
		WikidataRow {
			ambiguous: vec!["phone".to_owned()],
			currency: vec![Currency {
				code: Some("DKK".to_owned()),
				name: "krone".to_owned(),
				symbol: None,
			}],
			..row("DK", "DNK", "Denmark")
		},
	]);
	fixture.pew(vec![pew_row("FRA", ReligionGroup::Christian, 630, 2020)]);
	let feature_list = [square_feature("FRA")];
	let transport = flag_transport("Flag of France.svg");
	let first = fixture.run(&feature_list, &transport).unwrap();
	let first_text = [fixture.text("france"), fixture.text("denmark")];
	let request_count = transport.request_list().len();

	let second = fixture.run(&feature_list, &transport).unwrap();

	assert_eq!(first.created, vec!["denmark"]);
	assert_eq!(first.refreshed, vec!["france"]);
	assert_eq!(second.created, Vec::<String>::new());
	assert_eq!(second.refreshed, Vec::<String>::new());
	assert_eq!(
		[fixture.text("france"), fixture.text("denmark")],
		first_text
	);
	assert_eq!(transport.request_list().len(), request_count);
}

#[test]
fn two_rows_on_one_entry_is_error() {
	let fixture = ImportFixture::new();
	fixture.wikidata(vec![france_row(), row("FX", "FXX", "France")]);

	let error = fixture.run(&[], &FakeTransport::new()).unwrap_err();

	assert_eq!(error, Error::DuplicateEntry("france".to_owned()));
}

#[test]
fn unparsable_item_is_error_naming_entry() {
	let fixture = ImportFixture::new();
	fixture.item("france", "id = [");

	let error = fixture.run(&[], &FakeTransport::new()).unwrap_err();

	assert!(error.to_string().starts_with("france: "));
}

#[test]
fn table_field_of_wrong_type_is_error_naming_entry() {
	let fixture = ImportFixture::new();
	fixture.item("france", &format!("population = 5\n{FRANCE}"));
	fixture.wikidata(vec![WikidataRow {
		population: Some(1),
		population_year: Some(2024),
		..france_row()
	}]);

	let error = fixture.run(&[], &FakeTransport::new()).unwrap_err();

	assert_eq!(error.to_string(), "france: population: not a table");
}

#[test]
fn item_missing_kind_is_error_naming_entry() {
	let fixture = ImportFixture::new();
	fixture.item("odd", "id = \"odd\"\n");

	let error = fixture.run(&[], &FakeTransport::new()).unwrap_err();

	assert!(error.to_string().starts_with("odd: "));
}

#[test]
fn zero_population_not_written() {
	let fixture = ImportFixture::new();
	fixture.item("france", &format!("{FRANCE}{STALE_POPULATION}"));
	fixture.item(
		"bouvet",
		"id = \"bouvet\"\nkind = \"territory\"\n\n[name]\nofficial = \"Bouvet\"\n",
	);
	fixture.wikidata(vec![
		WikidataRow {
			population: Some(0),
			population_year: Some(2024),
			..france_row()
		},
		WikidataRow {
			population: Some(0),
			population_year: Some(2024),
			..row("BV", "BVT", "Bouvet")
		},
	]);
	fixture.world_bank(vec![{
		let mut bank = world_bank_row("FRA");
		bank.population = Some(0);
		bank.population_year = Some(2024);
		bank
	}]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert_eq!(
		parsed(&fixture, "france").population.unwrap().value,
		60_000_000
	);
	assert_eq!(parsed(&fixture, "bouvet").population, None);
}

#[test]
fn zero_world_bank_population_falls_back_to_wikidata() {
	let fixture = ImportFixture::new();
	fixture.item("france", FRANCE);
	fixture.wikidata(vec![WikidataRow {
		population: Some(67_000_000),
		population_year: Some(2021),
		..france_row()
	}]);
	fixture.world_bank(vec![{
		let mut bank = world_bank_row("FRA");
		bank.population = Some(0);
		bank.population_year = Some(2024);
		bank
	}]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert_eq!(parsed(&fixture, "france").population.unwrap().year, 2021);
}

#[test]
fn kosovo_gets_world_bank_figures_and_outline() {
	let fixture = ImportFixture::new();
	fixture.wikidata(vec![row("XK", "XKS", "Kosovo")]);
	fixture.world_bank(vec![{
		let mut bank = world_bank_row("XKX");
		bank.population = Some(1_756_374);
		bank.population_year = Some(2024);
		bank.area_tenth = Some(108_870);
		bank.area_year = Some(2022);
		bank
	}]);

	let report = fixture
		.run(&[square_feature("KOS")], &FakeTransport::new())
		.unwrap();

	let item = parsed(&fixture, "kosovo");
	assert_eq!(item.code.unwrap().alpha_3.as_deref(), Some("XKS"));
	let population = item.population.unwrap();
	assert_eq!(population.value, 1_756_374);
	assert_eq!(
		population.source,
		"https://api.worldbank.org/v2/country/XKX/indicator/SP.POP.TOTL?format=json&date=2024"
	);
	assert_eq!(
		item.area.unwrap().source,
		"https://api.worldbank.org/v2/country/XKX/indicator/AG.SRF.TOTL.K2?format=json&date=2022"
	);
	assert_eq!(item.outline.unwrap().file, "outline.svg");
	assert!(fixture.exists("kosovo/outline.svg"));
	assert_eq!(report.outline_missing, Vec::<String>::new());
}

#[test]
fn figure_with_other_source_kept() {
	let insee = "\n[population]\nvalue = 68000000\nyear = 2025\nsource = \"https://www.insee.fr/\"\n\n[area]\nvalue = 543940.0\nyear = 2024\nsource = \"https://www.insee.fr/\"\n";
	let wikidata_area =
		"\n[area]\nvalue = 43000.0\nyear = 2010\nsource = \"https://www.wikidata.org/wiki/QDNK\"\n";
	let fixture = ImportFixture::new();
	fixture.item("france", &format!("{FRANCE}{insee}"));
	fixture.item(
		"denmark",
		&format!("{}{wikidata_area}", FRANCE.replace("france", "denmark")),
	);
	fixture.wikidata(vec![france_row(), row("DK", "DNK", "Denmark")]);
	fixture.world_bank(vec![
		{
			let mut bank = world_bank_row("FRA");
			bank.population = Some(68_551_653);
			bank.population_year = Some(2024);
			bank.area_tenth = Some(6_064_100);
			bank.area_year = Some(2022);
			bank
		},
		{
			let mut bank = world_bank_row("DNK");
			bank.area_tenth = Some(429_240);
			bank.area_year = Some(2022);
			bank
		},
	]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert!(fixture.text("france").contains(insee));
	assert_eq!(parsed(&fixture, "denmark").area.unwrap().year, 2022);
}
