use std::ffi::OsString;
use std::fs;
use std::path::Path;

use test_support::FakeTransport;

use crate::command::run;
use crate::test_support::{ClosedWriter, Idle};

const NATURAL_EARTH: &str = ".cache/natural-earth/ne_10m_admin_0_map_units.geojson";
const SQUARE: &str = r#"{"type": "FeatureCollection", "features": [{
	"type": "Feature",
	"properties": {"ADM0_A3": "FRA", "ISO_A3": "FRA", "NAME": "France"},
	"geometry": {"type": "Polygon", "coordinates": [[[0, 0], [1, 0], [1, 1], [0, 1], [0, 0]]]}
}]}"#;

fn snapshot(row_list: &str) -> String {
	format!(r#"{{"fetched": "2026-12-09", "row_list": {row_list}, "source": "test"}}"#)
}

fn write_source(root: &Path, wikidata_row_list: &str) {
	let source = root.join("geography/source");
	fs::create_dir_all(&source).unwrap();
	fs::write(source.join("wikidata.json"), snapshot(wikidata_row_list)).unwrap();
	fs::write(source.join("world_bank.json"), snapshot("[]")).unwrap();
	fs::write(source.join("pew.json"), snapshot("[]")).unwrap();
}

fn write_natural_earth(root: &Path, text: &str) {
	let path = root.join(NATURAL_EARTH);
	fs::create_dir_all(path.parent().unwrap()).unwrap();
	fs::write(path, text).unwrap();
}

fn import(root: &Path, user_transport_setup: impl FnOnce(&Idle)) -> Result<String, String> {
	let idle = Idle::new();
	user_transport_setup(&idle);
	let source_transport = FakeTransport::new();
	let argument_list: Vec<OsString> = ["learn", "import"].iter().map(OsString::from).collect();
	let mut out = Vec::new();
	run(
		argument_list,
		&idle.world(root, &source_transport),
		&mut out,
	)
	.map(|()| String::from_utf8(out).unwrap())
	.map_err(|error| error.to_string())
}

#[test]
fn prints_counts_then_each_list() {
	let directory = tempfile::tempdir().unwrap();
	write_source(
		directory.path(),
		r#"[
			{"alpha_2": "FR", "alpha_3": "FRA", "label": "France", "qid": "Q142", "ambiguous": ["phone"]},
			{"alpha_2": "KI", "alpha_3": "KIR", "label": "Kiribati", "qid": "Q710", "flag": "Flag.jpg"}
		]"#,
	);
	write_natural_earth(directory.path(), SQUARE);

	let out = import(directory.path(), |_idle| ()).unwrap();

	assert_eq!(
		out,
		"created 2\nrefreshed 0\noutline missing 1\nflag missing 2\nflag failed 1\nambiguous 1\ncreated: france, kiribati\noutline missing: kiribati\nflag missing: france, kiribati\nflag failed: kiribati (https://commons.wikimedia.org/w/api.php?action=query&format=json&formatversion=2&prop=imageinfo&iiprop=url%7Csize%7Cmime%7Cextmetadata&iiurlwidth=500&titles=File%3AFlag.jpg: unreachable: connection refused)\nambiguous: france.phone\n"
	);
	assert!(
		directory
			.path()
			.join("geography/france/outline.svg")
			.exists()
	);
}

#[test]
fn quiet_run_prints_counts_only() {
	let directory = tempfile::tempdir().unwrap();
	write_source(directory.path(), "[]");
	write_natural_earth(directory.path(), SQUARE);

	let out = import(directory.path(), |_idle| ()).unwrap();

	assert_eq!(
		out,
		"created 0\nrefreshed 0\noutline missing 0\nflag missing 0\nflag failed 0\nambiguous 0\n"
	);
}

#[test]
fn flag_fetched_through_user_transport() {
	let directory = tempfile::tempdir().unwrap();
	write_source(
		directory.path(),
		r#"[{"alpha_2": "FR", "alpha_3": "FRA", "label": "France", "qid": "Q142", "flag": "Flag.jpg"}]"#,
	);
	write_natural_earth(directory.path(), SQUARE);
	let thumb = "https://upload.wikimedia.org/Flag.jpg";

	let out = import(directory.path(), |idle| {
		idle.user_transport().respond(
			&picture::info_url("Flag.jpg"),
			Ok(format!(r#"{{"query":{{"pages":[{{"imageinfo":[{{"url":"u","mime":"image/jpeg","width":500,"height":500,"thumbwidth":500,"thumburl":"{thumb}","descriptionurl":"https://d","extmetadata":{{"Artist":{{"value":"A"}},"LicenseShortName":{{"value":"CC0"}}}}}}]}}]}}}}"#).into_bytes()),
		);
		idle.user_transport().respond(thumb, Ok(vec![7]));
	})
	.unwrap();

	assert!(out.starts_with("created 1\n"));
	assert!(out.contains("flag missing 0\nflag failed 0\n"));
	assert_eq!(
		fs::read(directory.path().join("geography/france/picture-1.jpg")).unwrap(),
		vec![7]
	);
}

#[test]
fn missing_natural_earth_file_is_error_naming_the_command() {
	let directory = tempfile::tempdir().unwrap();
	write_source(directory.path(), "[]");

	let error = import(directory.path(), |_idle| ()).unwrap_err();

	assert!(error.contains(NATURAL_EARTH));
	assert!(error.contains("learn source natural-earth"));
}

#[test]
fn undecodable_natural_earth_file_is_error() {
	let directory = tempfile::tempdir().unwrap();
	write_source(directory.path(), "[]");
	write_natural_earth(directory.path(), "{");

	let error = import(directory.path(), |_idle| ()).unwrap_err();

	assert!(error.starts_with("geojson"));
}

#[test]
fn missing_snapshot_is_error() {
	let directory = tempfile::tempdir().unwrap();
	write_natural_earth(directory.path(), SQUARE);

	let error = import(directory.path(), |_idle| ()).unwrap_err();

	assert!(error.contains("wikidata.json"));
}

#[test]
fn closed_output_is_error() {
	let directory = tempfile::tempdir().unwrap();
	write_source(directory.path(), "[]");
	write_natural_earth(directory.path(), SQUARE);
	let idle = Idle::new();
	let transport = FakeTransport::new();
	let argument_list: Vec<OsString> = ["learn", "import"].iter().map(OsString::from).collect();

	let error = run(
		argument_list,
		&idle.world(directory.path(), &transport),
		&mut ClosedWriter,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "closed");
}

#[test]
fn undecodable_natural_earth_text_is_error() {
	let directory = tempfile::tempdir().unwrap();
	write_source(directory.path(), "[]");
	let path = directory.path().join(NATURAL_EARTH);
	fs::create_dir_all(path.parent().unwrap()).unwrap();
	fs::write(path, [0xff, 0xfe]).unwrap();

	let error = import(directory.path(), |_idle| ()).unwrap_err();

	assert!(error.contains("natural-earth"));
}
