use anki::{Flag, MovedBack};
use setting::NULL_INSIDE;
use subject::Subject as _;
use test_support::FakeSubject;

use crate::error::Error;
use crate::report::{
	Adopted, DesktopSkip, Flagged, FsrsOutcome, NotAdded, Report, SettingKey, SkippedSetting,
	render_report, render_synced,
};
use crate::run::Synced;

fn id_list(list: &[&str]) -> Vec<String> {
	list.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn renders_each_group() {
	let report = Report {
		created: id_list(&["iron"]),
		deleted_in_anki: id_list(&["lead"]),
		pulled: id_list(&["gold", "neon"]),
		pushed: id_list(&["argon"]),
		deleted_in_repo: id_list(&["tin"]),
		setting_conflict: Vec::new(),
		setting_pulled: Vec::new(),
		setting_pushed: Vec::new(),
		setting_skipped: Vec::new(),
		desktop_skip: None,
		setting_written: false,
		adopted: vec![Adopted {
			id: "zinc".to_owned(),
			hint: "add the sources",
		}],
		not_added: vec![NotAdded {
			id: "Tin".to_owned(),
			reason: "no id".to_owned(),
		}],
		emptied: Vec::new(),
		flagged: Vec::new(),
		fsrs: Vec::new(),
		held: Vec::new(),
		leech: Vec::new(),
		moved_back: Vec::new(),
		note_type_uploaded: false,
	};

	assert_eq!(
		render_report(&report),
		"created iron\npushed argon\npulled gold\npulled neon\ndeleted in Anki lead\ndeleted in repo tin\n\
		zinc added from Anki: add the sources\n\
		Tin not added: no id\n"
	);
}

#[test]
fn empty_report_says_nothing_to_do() {
	assert_eq!(render_report(&Report::default()), "nothing to do\n");
}

#[test]
fn emptied_picture_line() {
	let report = Report {
		emptied: vec![("iron".to_owned(), 2), ("gold".to_owned(), 6)],
		..Report::default()
	};

	assert_eq!(
		render_report(&report),
		"iron picture 2 removed: in Anki desktop run Tools > Empty Cards before giving slot 2 a new subject\n\
		gold picture 6 removed: in Anki desktop run Tools > Empty Cards before giving slot 6 a new subject\n"
	);
}

#[test]
fn render_report_names_upload() {
	let report = Report {
		created: id_list(&["iron"]),
		note_type_uploaded: true,
		..Report::default()
	};

	assert_eq!(
		render_report(&report),
		"note type changed: one-way upload done; sync Anki desktop and AnkiDroid and choose Download\ncreated iron\n"
	);
}

#[test]
fn failed_run_without_change_is_not_nothing_to_do() {
	let synced = Synced {
		outcome: Err(Error::Git("boom".to_owned())),
		report: Report::default(),
	};

	assert_eq!(render_synced(&synced), "");
}

#[test]
fn failed_run_still_renders_its_lines() {
	let synced = Synced {
		outcome: Err(Error::Git("boom".to_owned())),
		report: Report {
			deleted_in_repo: id_list(&["iron"]),
			..Report::default()
		},
	};

	assert_eq!(render_synced(&synced), "deleted in repo iron\n");
}

#[test]
fn failed_run_drops_flagged_lines() {
	let synced = Synced {
		outcome: Err(Error::Git("boom".to_owned())),
		report: Report {
			deleted_in_repo: id_list(&["iron"]),
			flagged: vec![flagged("iceland", "outline_name", Flag::Red)],
			..Report::default()
		},
	};

	assert_eq!(render_synced(&synced), "deleted in repo iron\n");
}

#[test]
fn finished_run_without_change_is_nothing_to_do() {
	let synced = Synced {
		outcome: Ok(()),
		report: Report::default(),
	};

	assert_eq!(render_synced(&synced), "nothing to do\n");
}

#[test]
fn upload_alone_is_not_nothing_to_do() {
	let report = Report {
		note_type_uploaded: true,
		..Report::default()
	};

	assert_eq!(
		render_report(&report),
		"note type changed: one-way upload done; sync Anki desktop and AnkiDroid and choose Download\n"
	);
}

fn setting_key(path: &str, key: &str) -> SettingKey {
	SettingKey {
		key: key.to_owned(),
		path: path.to_owned(),
	}
}

#[test]
fn setting_lines() {
	let report = Report {
		setting_conflict: vec![setting_key("deck/chemistry/lapse", "leech_threshold")],
		setting_pulled: vec![setting_key("collection/review", "learn_ahead")],
		setting_pushed: vec![setting_key("collection/scheduling", "fsrs")],
		..Report::default()
	};

	assert_eq!(
		render_report(&report),
		"setting pushed collection/scheduling fsrs\nsetting pulled collection/review learn_ahead\nanki/deck/chemistry/lapse.toml: conflict on leech_threshold, resolve and commit\n"
	);
}

#[test]
fn moved_back_line_comes_before_setting_lines() {
	let report = Report {
		moved_back: vec![MovedBack {
			deck: "learn::chemistry".to_owned(),
			preset: "Default".to_owned(),
		}],
		setting_pushed: vec![setting_key("collection/scheduling", "fsrs")],
		..Report::default()
	};

	assert_eq!(
		render_report(&report),
		"learn::chemistry moved back to its own preset from Default\nsetting pushed collection/scheduling fsrs\n"
	);
}

#[test]
fn fsrs_line_is_rendered_for_each_deck() {
	let report = Report {
		fsrs: vec![
			(FakeSubject::alpha().name(), FsrsOutcome::Optimized),
			(FakeSubject::beta().name(), FsrsOutcome::Conflict),
		],
		..Report::default()
	};

	assert_eq!(
		render_report(&report),
		"FSRS optimized\n\
		FSRS optimize skipped: resolve the conflict in anki/deck/beta/fsrs.toml first\n"
	);
}

#[test]
fn held_line_counts_items() {
	let report = Report {
		held: id_list(&["iron", "tin"]),
		leech: id_list(&["gold"]),
		..Report::default()
	};

	assert_eq!(
		render_report(&report),
		"gold leech: rework its hook, picture or caption\nheld back 2 items tagged todo\n"
	);
}

#[test]
fn held_alone_is_not_nothing_to_do() {
	let report = Report {
		held: id_list(&["iron"]),
		..Report::default()
	};

	assert_eq!(render_report(&report), "held back 1 items tagged todo\n");
}

fn flagged(id: &str, card: &str, flag: Flag) -> Flagged {
	Flagged {
		id: id.to_owned(),
		card: card.to_owned(),
		flag,
	}
}

#[test]
fn flagged_line_after_leech() {
	let report = Report {
		flagged: vec![
			flagged("iceland", "outline_name", Flag::Red),
			flagged("iceland", "flag", Flag::Turquoise),
		],
		held: id_list(&["iron"]),
		leech: id_list(&["gold"]),
		..Report::default()
	};

	assert_eq!(
		render_report(&report),
		"gold leech: rework its hook, picture or caption\n\
		iceland outline_name flagged red\n\
		iceland flag flagged turquoise\n\
		held back 1 items tagged todo\n"
	);
}

#[test]
fn flagged_card_means_something_to_do() {
	let report = Report {
		flagged: vec![flagged("iceland", "outline_name", Flag::Red)],
		..Report::default()
	};

	assert_eq!(render_report(&report), "iceland outline_name flagged red\n");
}

#[test]
fn skipped_setting_line() {
	let report = Report {
		setting_skipped: vec![SkippedSetting {
			key: "onigiri_x".to_owned(),
			path: "collection/onigiri".to_owned(),
			reason: NULL_INSIDE,
		}],
		..Report::default()
	};

	assert_eq!(
		render_report(&report),
		"setting skipped collection/onigiri onigiri_x: null inside a list or object\n"
	);
}

#[test]
fn desktop_skip_line_names_file_and_reason() {
	for (skip, line) in [
		(
			DesktopSkip::NoProfile,
			"anki/desktop/onigiri.toml skipped: set desktop_profile in anki/learn.toml\n",
		),
		(
			DesktopSkip::AnkiRunning,
			"anki/desktop/onigiri.toml skipped: close Anki desktop first\n",
		),
		(
			DesktopSkip::OnigiriSync,
			"anki/desktop/onigiri.toml skipped: Onigiri AnkiWeb sync is on\n",
		),
	] {
		let report = Report {
			desktop_skip: Some(skip),
			..Report::default()
		};
		assert_eq!(render_report(&report), line);
	}
}
