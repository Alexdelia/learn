use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use store::Store;

use crate::check::{CheckReport, check_all};

const GOOD: &str = "id = \"france\"\nkind = \"country\"\nun = \"member\"\n\n[name]\nofficial = \"France\"\n\n[[capital]]\ncity = \"Paris\"\nrole = \"official\"\n\n[recognition.count]\nvalue = 193\nyear = 2024\nsource = \"https://s\"\n\n[[picture]]\nslot = 1\nkind = \"flag\"\nfile = \"picture-1.svg\"\nsource = \"https://s\"\nauthor = \"A\"\nlicense = \"CC0\"\n";

fn repo(entry_list: &[(&str, &str)]) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	for &(id, text) in entry_list {
		fs::create_dir_all(directory.path().join(id)).unwrap();
		fs::write(directory.path().join(id).join("item.toml"), text).unwrap();
		fs::write(directory.path().join(id).join("picture-1.svg"), "x").unwrap();
	}
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

#[test]
fn valid_entry_has_nothing_to_report() {
	let (_directory, store) = repo(&[("france", GOOD)]);

	assert_eq!(
		check_all(&store).unwrap(),
		[("france".to_owned(), Vec::new(), Vec::new())]
	);
}

#[test]
fn every_bad_entry_is_reported() {
	let (_directory, store) = repo(&[
		(
			"france",
			&GOOD.replace("official = \"France\"", "official = \"\""),
		),
		("spain", "not toml ["),
	]);

	let report = check_all(&store).unwrap();

	assert_eq!(report.len(), 2);
	assert!(report[0].1[0].contains("name.official"));
	assert_eq!(report[1].0, "spain");
	assert_eq!(report[1].1.len(), 1);
}

#[test]
fn unreadable_entry_is_a_problem() {
	let (directory, store) = repo(&[("france", GOOD)]);
	let item_file = directory.path().join("france/item.toml");
	fs::set_permissions(&item_file, Permissions::from_mode(0o000)).unwrap();

	let report = check_all(&store).unwrap();

	assert_eq!(report.len(), 1);
	assert_eq!(report[0].1.len(), 1);
}

#[test]
fn map_without_framing_is_a_warning_not_a_problem() {
	let text = format!(
		"{GOOD}\n[[picture]]\nslot = 2\nkind = \"map\"\nfile = \"picture-2.svg\"\nsource = \"https://s\"\nauthor = \"A\"\nlicense = \"CC0\"\n"
	);
	let (directory, store) = repo(&[("france", &text)]);
	fs::write(directory.path().join("france/picture-2.svg"), "x").unwrap();

	let report = check_all(&store).unwrap();

	assert!(report[0].1.is_empty(), "{:?}", report[0].1);
	assert_eq!(report[0].2, ["map has no framing"]);
}

#[test]
fn missing_root_has_no_entry() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().join("absent"));

	assert_eq!(check_all(&store).unwrap(), CheckReport::new());
}

#[test]
fn unreadable_root_is_an_error() {
	let (directory, store) = repo(&[("france", GOOD)]);
	fs::set_permissions(directory.path(), Permissions::from_mode(0o000)).unwrap();

	let result = check_all(&store);

	fs::set_permissions(directory.path(), Permissions::from_mode(0o755)).unwrap();
	let message = result.unwrap_err().to_string();
	assert!(
		message.contains(directory.path().to_str().unwrap()),
		"{message}"
	);
}

#[test]
fn unlistable_directory_is_a_problem() {
	let (directory, store) = repo(&[("france", GOOD)]);
	let entry_dir = directory.path().join("france");
	fs::set_permissions(&entry_dir, Permissions::from_mode(0o100)).unwrap();

	let report = check_all(&store).unwrap();

	fs::set_permissions(&entry_dir, Permissions::from_mode(0o755)).unwrap();
	assert_eq!(report[0].1.len(), 1);
}

#[test]
fn inline_picture_array_is_a_problem() {
	let text = format!(
		"picture = []\n{}",
		GOOD.split("[[picture]]").next().unwrap()
	);
	let (_directory, store) = repo(&[("france", &text)]);

	let report = check_all(&store).unwrap();

	assert!(
		report[0]
			.1
			.iter()
			.any(|problem| problem.contains("picture"))
	);
}

#[test]
fn shared_capital_warns_both() {
	let jamaica = GOOD
		.replace("france", "jamaica")
		.replace("France", "Jamaica")
		.replace("Paris", "Kingston");
	let norfolk_island = GOOD
		.replace("france", "norfolk_island")
		.replace("France", "Norfolk Island")
		.replace("Paris", "Kingston");
	let (_directory, store) = repo(&[
		("france", GOOD),
		("jamaica", &jamaica),
		("norfolk_island", &norfolk_island),
	]);

	let report = check_all(&store).unwrap();

	assert_eq!(report[0].2, Vec::<String>::new());
	assert_eq!(
		report[1].2,
		["capital Kingston also capital of norfolk_island"]
	);
	assert_eq!(report[2].2, ["capital Kingston also capital of jamaica"]);
	assert!(report.iter().all(|entry| entry.1.is_empty()));
}

#[test]
fn distinct_capital_quiet() {
	let spain = GOOD
		.replace("france", "spain")
		.replace("France", "Spain")
		.replace("Paris", "Madrid");
	let (_directory, store) = repo(&[("france", GOOD), ("spain", &spain)]);

	let report = check_all(&store).unwrap();

	assert!(report.iter().all(|entry| entry.2.is_empty()));
}

#[test]
fn city_twice_in_one_entry_counted_once() {
	let france = GOOD.replace(
		"role = \"official\"\n",
		"role = \"official\"\n\n[[capital]]\ncity = \"Paris\"\nrole = \"seat of government\"\n",
	);
	let monaco = GOOD.replace("france", "monaco").replace("France", "Monaco");
	let (_directory, store) = repo(&[("france", &france), ("monaco", &monaco)]);

	let report = check_all(&store).unwrap();

	assert_eq!(report[0].2, ["capital Paris also capital of monaco"]);
	assert_eq!(report[1].2, ["capital Paris also capital of france"]);
}
