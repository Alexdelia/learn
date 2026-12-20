use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use serde_json::{Value, json};

use crate::error::Error;
use crate::file::{load_repo, write_repo};
use crate::section::{Conflict, SettingMap};
use crate::test_support::{error_text, float, int};

fn store() -> (tempfile::TempDir, store::Store) {
	let directory = tempfile::tempdir().unwrap();
	let store = store::Store::new(directory.path().to_path_buf());
	(directory, store)
}

fn text(store: &store::Store, path: &str) -> String {
	store.read_text(path).unwrap().unwrap()
}

fn setting<const COUNT: usize>(path: &str, entry_list: [(&str, Value); COUNT]) -> SettingMap {
	SettingMap::from([(
		path.to_owned(),
		entry_list
			.into_iter()
			.map(|(key, value)| (key.to_owned(), value))
			.collect(),
	)])
}

#[test]
fn load_without_setting_dir_is_none() {
	let (_directory, store) = store();
	store
		.write("anki/learn.toml", b"optimize_every_days = 30\n")
		.unwrap();
	store.write("anki/synced.toml", b"").unwrap();

	assert_eq!(load_repo(&store).unwrap(), None);
}

#[test]
fn load_reads_every_section_file() {
	let (_directory, store) = store();
	store
		.write("anki/collection/scheduling.toml", b"fsrs = true\n")
		.unwrap();
	store
		.write(
			"anki/deck/chemistry/daily_limit.toml",
			b"new_per_day = 20\nreview_per_day = 200\n",
		)
		.unwrap();
	store
		.write(
			"anki/deck/chemistry/fsrs.toml",
			b"desired_retention = 0.9\nweight = [0.4, 1.2]\n",
		)
		.unwrap();

	let map = load_repo(&store).unwrap().unwrap();

	assert_eq!(
		map,
		SettingMap::from([
			(
				"collection/scheduling".to_owned(),
				[("fsrs".to_owned(), json!(true))].into()
			),
			(
				"deck/chemistry/daily_limit".to_owned(),
				[
					("new_per_day".to_owned(), int(20)),
					("review_per_day".to_owned(), int(200)),
				]
				.into()
			),
			(
				"deck/chemistry/fsrs".to_owned(),
				[
					("desired_retention".to_owned(), float(0.9)),
					("weight".to_owned(), json!([float(0.4), float(1.2)])),
				]
				.into()
			),
		])
	);
}

#[test]
fn load_ignores_files_that_are_not_toml() {
	let (_directory, store) = store();
	store
		.write("anki/deck/chemistry/lapse.toml", b"a = 1\n")
		.unwrap();
	store
		.write("anki/deck/chemistry/notes.txt", b"not toml")
		.unwrap();

	let map = load_repo(&store).unwrap().unwrap();

	assert_eq!(map.keys().collect::<Vec<_>>(), ["deck/chemistry/lapse"]);
}

#[test]
fn load_repo_refuses_markers() {
	let (_directory, store) = store();
	store.write("anki/collection/a.toml", b"x = 1\n").unwrap();
	store
		.write(
			"anki/deck/chemistry/lapse.toml",
			b"<<<<<<< repo\nleech_threshold = 8\n=======\nleech_threshold = 9\n>>>>>>> anki\n",
		)
		.unwrap();

	assert_eq!(
		load_repo(&store),
		Err(Error::Conflict("anki/deck/chemistry/lapse.toml".to_owned()))
	);
}

#[test]
fn load_invalid_toml_is_parse_error() {
	let (_directory, store) = store();
	store
		.write("anki/deck/chemistry/lapse.toml", b"a = ")
		.unwrap();

	assert!(error_text(load_repo(&store)).starts_with("anki/deck/chemistry/lapse.toml: "));
}

#[test]
fn load_undecodable_file_is_store_error() {
	let (_directory, store) = store();
	store
		.write("anki/deck/chemistry/lapse.toml", &[0xff])
		.unwrap();

	assert!(matches!(load_repo(&store), Err(Error::Store(_))));
}

#[test]
fn load_with_setting_path_a_file_is_store_error() {
	let (_directory, store) = store();
	store.write("anki/deck", b"").unwrap();

	assert!(matches!(load_repo(&store), Err(Error::Store(_))));
}

#[test]
fn write_repo_creates_file_with_sorted_keys() {
	let (_directory, store) = store();
	let to_repo = setting(
		"deck/chemistry/daily_limit",
		[("review_per_day", int(200)), ("new_per_day", int(20))],
	);

	write_repo(&store, &to_repo, &[]).unwrap();

	assert_eq!(
		text(&store, "anki/deck/chemistry/daily_limit.toml"),
		"new_per_day = 20\nreview_per_day = 200\n"
	);
}

#[test]
fn write_repo_keeps_layout_and_other_keys() {
	let (_directory, store) = store();
	store
		.write(
			"anki/deck/chemistry/daily_limit.toml",
			b"# mine\nreview_per_day   =   200 # keep\n\nnew_per_day = 20\nuntouched = [1,   2]\n",
		)
		.unwrap();
	let to_repo = setting("deck/chemistry/daily_limit", [("review_per_day", int(150))]);

	write_repo(&store, &to_repo, &[]).unwrap();

	assert_eq!(
		text(&store, "anki/deck/chemistry/daily_limit.toml"),
		"# mine\nreview_per_day   =   150 # keep\n\nnew_per_day = 20\nuntouched = [1,   2]\n"
	);
}

#[test]
fn write_repo_appends_a_new_key() {
	let (_directory, store) = store();
	store
		.write("anki/deck/chemistry/lapse.toml", b"b = 1\n")
		.unwrap();
	let to_repo = setting("deck/chemistry/lapse", [("a", json!("x"))]);

	write_repo(&store, &to_repo, &[]).unwrap();

	assert_eq!(
		text(&store, "anki/deck/chemistry/lapse.toml"),
		"b = 1\na = \"x\"\n"
	);
}

#[test]
fn write_repo_null_removes_the_key() {
	let (_directory, store) = store();
	store
		.write(
			"anki/deck/chemistry/daily_limit.toml",
			b"this_deck_new_per_day = 5\nnew_per_day = 20\n",
		)
		.unwrap();
	let to_repo = setting(
		"deck/chemistry/daily_limit",
		[("this_deck_new_per_day", json!(null))],
	);

	write_repo(&store, &to_repo, &[]).unwrap();

	assert_eq!(
		text(&store, "anki/deck/chemistry/daily_limit.toml"),
		"new_per_day = 20\n"
	);
}

#[test]
fn write_repo_puts_markers_around_conflict_keys() {
	let (_directory, store) = store();
	store
		.write(
			"anki/deck/chemistry/daily_limit.toml",
			b"new_per_day = 30\nreview_per_day = 200\nthis_deck = 1\n",
		)
		.unwrap();
	let to_repo = setting("deck/chemistry/daily_limit", [("review_per_day", int(150))]);
	let conflict = [
		Conflict {
			anki: int(25),
			key: "new_per_day".to_owned(),
			path: "deck/chemistry/daily_limit".to_owned(),
			repo: int(30),
		},
		Conflict {
			anki: json!(null),
			key: "this_deck".to_owned(),
			path: "deck/chemistry/daily_limit".to_owned(),
			repo: int(1),
		},
	];

	write_repo(&store, &to_repo, &conflict).unwrap();

	assert_eq!(
		text(&store, "anki/deck/chemistry/daily_limit.toml"),
		"<<<<<<< repo\nnew_per_day = 30\n=======\nnew_per_day = 25\n>>>>>>> anki\n\
		review_per_day = 150\n\
		<<<<<<< repo\nthis_deck = 1\n=======\n>>>>>>> anki\n"
	);
}

#[test]
fn write_repo_conflict_alone_touches_only_its_file() {
	let (_directory, store) = store();
	store
		.write("anki/deck/chemistry/lapse.toml", b"leech_threshold = 8\n")
		.unwrap();
	let conflict = [Conflict {
		anki: int(9),
		key: "leech_threshold".to_owned(),
		path: "deck/chemistry/lapse".to_owned(),
		repo: int(8),
	}];

	write_repo(&store, &SettingMap::new(), &conflict).unwrap();

	assert_eq!(
		load_repo(&store),
		Err(Error::Conflict("anki/deck/chemistry/lapse.toml".to_owned()))
	);
}

#[test]
fn write_repo_into_file_with_markers_is_parse_error() {
	let (_directory, store) = store();
	store
		.write("anki/deck/chemistry/lapse.toml", b"<<<<<<< repo\n")
		.unwrap();
	let to_repo = setting("deck/chemistry/lapse", [("a", int(1))]);

	assert!(
		error_text(write_repo(&store, &to_repo, &[]))
			.starts_with("anki/deck/chemistry/lapse.toml: ")
	);
}

#[test]
fn write_repo_undecodable_file_is_store_error() {
	let (_directory, store) = store();
	store
		.write("anki/deck/chemistry/lapse.toml", &[0xff])
		.unwrap();
	let to_repo = setting("deck/chemistry/lapse", [("a", int(1))]);

	assert!(matches!(
		write_repo(&store, &to_repo, &[]),
		Err(Error::Store(_))
	));
}

#[test]
fn write_repo_under_a_file_is_store_error() {
	let (_directory, store) = store();
	store.write("anki", b"").unwrap();
	let to_repo = setting("deck/chemistry/lapse", [("a", int(1))]);

	assert!(matches!(
		write_repo(&store, &to_repo, &[]),
		Err(Error::Store(_))
	));
}

#[test]
fn written_files_load_back() {
	let (_directory, store) = store();
	let to_repo = setting(
		"deck/chemistry/fsrs",
		[
			("desired_retention", float(0.9)),
			("weight", json!([float(0.4), float(1.2)])),
		],
	);

	write_repo(&store, &to_repo, &[]).unwrap();

	assert_eq!(load_repo(&store).unwrap(), Some(to_repo));
}

#[test]
fn write_repo_replaces_a_table_with_a_value() {
	let (_directory, store) = store();
	store
		.write("anki/deck/chemistry/lapse.toml", b"[leech]\nx = 1\n")
		.unwrap();
	let to_repo = setting("deck/chemistry/lapse", [("leech", int(5))]);

	write_repo(&store, &to_repo, &[]).unwrap();

	assert_eq!(
		text(&store, "anki/deck/chemistry/lapse.toml"),
		"leech = 5\n"
	);
}

#[test]
fn write_repo_into_unwritable_dir_is_store_error() {
	let (directory, store) = store();
	store.write("anki/deck/chemistry/other.toml", b"").unwrap();
	let dir = directory.path().join("anki/deck/chemistry");
	fs::set_permissions(&dir, Permissions::from_mode(0o555)).unwrap();
	let to_repo = setting("deck/chemistry/lapse", [("a", int(1))]);

	let result = write_repo(&store, &to_repo, &[]);

	fs::set_permissions(&dir, Permissions::from_mode(0o755)).unwrap();
	assert!(matches!(result, Err(Error::Store(_))));
}

#[test]
fn conflict_markers_keep_the_repo_line_as_written() {
	let (_directory, store) = store();
	store
		.write(
			"anki/deck/chemistry/daily_limit.toml",
			b"# note\nnew_per_day   =   30 # why\n",
		)
		.unwrap();
	let conflict = [Conflict {
		anki: int(25),
		key: "new_per_day".to_owned(),
		path: "deck/chemistry/daily_limit".to_owned(),
		repo: int(30),
	}];

	write_repo(&store, &SettingMap::new(), &conflict).unwrap();

	assert_eq!(
		text(&store, "anki/deck/chemistry/daily_limit.toml"),
		"# note\n<<<<<<< repo\nnew_per_day   =   30 # why\n=======\nnew_per_day = 25\n>>>>>>> anki\n"
	);
}

#[test]
fn conflict_with_repo_key_removed_has_empty_repo_side() {
	let (_directory, store) = store();
	store
		.write("anki/deck/chemistry/daily_limit.toml", b"other = 1\n")
		.unwrap();
	let conflict = [Conflict {
		anki: int(25),
		key: "new_per_day".to_owned(),
		path: "deck/chemistry/daily_limit".to_owned(),
		repo: Value::Null,
	}];

	write_repo(&store, &SettingMap::new(), &conflict).unwrap();

	assert_eq!(
		text(&store, "anki/deck/chemistry/daily_limit.toml"),
		"other = 1\n<<<<<<< repo\n=======\nnew_per_day = 25\n>>>>>>> anki\n"
	);
}

#[test]
fn write_repo_rejects_non_bare_key_and_writes_nothing() {
	let (_directory, store) = store();
	let to_repo = SettingMap::from([
		(
			"deck/a/lapse".to_owned(),
			[("fine".to_owned(), int(1))].into(),
		),
		(
			"deck/b/lapse".to_owned(),
			[("a\"b".to_owned(), int(1))].into(),
		),
	]);

	let result = write_repo(&store, &to_repo, &[]);

	assert_eq!(result, Err(Error::BadKey("a\"b".to_owned())));
	assert_eq!(store.read_text("anki/deck/a/lapse.toml").unwrap(), None);
}

#[test]
fn write_repo_rejects_non_bare_conflict_key() {
	let (_directory, store) = store();
	let conflict = [Conflict {
		anki: int(2),
		key: "a b".to_owned(),
		path: "deck/a/lapse".to_owned(),
		repo: int(1),
	}];

	assert_eq!(
		write_repo(&store, &SettingMap::new(), &conflict),
		Err(Error::BadKey("a b".to_owned()))
	);
}

#[test]
fn write_repo_rejects_empty_key() {
	let (_directory, store) = store();
	let to_repo = setting("deck/a/lapse", [("", int(1))]);

	assert_eq!(
		write_repo(&store, &to_repo, &[]),
		Err(Error::BadKey(String::new()))
	);
}

#[test]
fn write_repo_null_inside_a_list_is_error_naming_key() {
	let (_directory, store) = store();
	let to_repo = setting("deck/a/lapse", [("relearning_step", json!(["10m", null]))]);

	assert_eq!(
		write_repo(&store, &to_repo, &[]),
		Err(Error::NullInside("relearning_step".to_owned()))
	);
	assert_eq!(store.read_text("anki/deck/a/lapse.toml").unwrap(), None);
}

#[test]
fn write_repo_accepts_dash_and_digit_keys() {
	let (_directory, store) = store();
	let to_repo = setting("deck/a/lapse", [("step-2_a", int(1))]);

	write_repo(&store, &to_repo, &[]).unwrap();

	assert_eq!(text(&store, "anki/deck/a/lapse.toml"), "step-2_a = 1\n");
}

#[test]
fn load_reads_desktop_section_file() {
	let (_directory, store) = store();
	store
		.write("anki/desktop/onigiri.toml", b"theme = \"vity\"\n")
		.unwrap();

	assert_eq!(
		load_repo(&store).unwrap(),
		Some(setting("desktop/onigiri", [("theme", json!("vity"))]))
	);
}
