use crate::error::Error;

#[test]
fn display_names_each_case() {
	let mismatch = Error::FieldMismatch {
		expected: vec!["a".to_owned(), "b".to_owned()],
		found: vec!["a".to_owned()],
	};

	assert_eq!(
		mismatch.to_string(),
		"note type fields differ: expected [a, b], found [a]; see learn sync --help, \"Note type changed\""
	);
	assert_eq!(
		Error::Subject(subject::Error::MissingFile("card/x".to_owned())).to_string(),
		"card/x: file is missing"
	);
	assert_eq!(
		Error::from(anki::Error::Anki("boom".to_owned())).to_string(),
		"Anki: boom"
	);
	assert_eq!(
		Error::Parse {
			file: "sync.tsv".to_owned(),
			message: "bad".to_owned(),
		}
		.to_string(),
		"sync.tsv: bad"
	);
	assert_eq!(
		Error::DuplicateNote {
			count: 2,
			id: "gold".to_owned(),
		}
		.to_string(),
		"2 Anki notes have id gold: delete one in Anki"
	);
}

#[test]
fn every_note_missing_names_the_subject_dir() {
	assert_eq!(
		Error::EveryNoteMissing("geography".to_owned()).to_string(),
		"every geography note is missing in Anki: wrong collection or deleted note type; nothing changed; see learn sync --help, \"Note type changed\""
	);
}

#[test]
fn edited_note_id_names_the_note_and_the_item() {
	assert_eq!(
		Error::EditedNoteId {
			dir: "chemistry".to_owned(),
			id: "Zinc".to_owned(),
			item: "zinc".to_owned(),
		}
		.to_string(),
		"chemistry: note id \"Zinc\" looks like item zinc: fix its id field in Anki; nothing changed"
	);
}

#[test]
fn store_shows_source() {
	assert_eq!(
		Error::Store(store::Error::NoItem("iron".to_owned())).to_string(),
		"iron: no such item"
	);
}

#[test]
fn subject_error_converts_and_shows_source() {
	let source = subject::Error::Item {
		id: "iron".to_owned(),
		message: "bad".to_owned(),
	};

	assert_eq!(Error::from(source.clone()), Error::Subject(source));
	assert_eq!(
		Error::Subject(subject::Error::Load("rank broke".to_owned())).to_string(),
		"rank broke"
	);
}

#[test]
fn dirty_lists_each_path_and_asks_for_commit() {
	let message = Error::Dirty {
		dir_list: vec!["chemistry".to_owned(), "anki".to_owned()],
		line_list: vec![
			" M chemistry/iron/item.toml".to_owned(),
			"?? chemistry/gold/".to_owned(),
		],
	}
	.to_string();

	assert_eq!(
		message,
		"chemistry/ or anki/ has uncommitted changes, commit it first:\n M chemistry/iron/item.toml\n?? chemistry/gold/"
	);
}

#[test]
fn git_names_its_source() {
	assert_eq!(Error::Git("boom".to_owned()).to_string(), "git: boom");
}

#[test]
fn mismatch_points_to_help() {
	let hint = "; see learn sync --help, \"Note type changed\"";
	let template = Error::TemplateMismatch {
		expected: vec!["fact".to_owned()],
		found: vec!["image".to_owned()],
	};

	assert_eq!(
		template.to_string(),
		format!("note type card templates differ: expected [fact], found [image]{hint}")
	);
	assert!(
		Error::FieldMismatch {
			expected: Vec::new(),
			found: Vec::new(),
		}
		.to_string()
		.ends_with(hint)
	);
}

#[test]
fn parent_limit_names_values_subjects_and_hint() {
	assert_eq!(
		Error::ParentLimit {
			key: "new_per_day".to_owned(),
			value: 20,
			subject_list: vec![
				("learn::chemistry".to_owned(), 20),
				("learn::geography".to_owned(), 30),
			],
			minimum: 50,
		}
		.to_string(),
		"learn: new_per_day 20 is below the sum of subject limits 50 (learn::chemistry 20 + learn::geography 30): raise new_per_day to at least 50; see learn sync --help, \"Parent deck limits\""
	);
	assert_eq!(
		Error::ParentLimit {
			key: "this_deck_review_per_day".to_owned(),
			value: 100,
			subject_list: vec![("learn::chemistry".to_owned(), 200)],
			minimum: 200,
		}
		.to_string(),
		"learn: this_deck_review_per_day 100 is below the sum of subject limits 200 (learn::chemistry 200): raise this_deck_review_per_day to at least 200; see learn sync --help, \"Parent deck limits\""
	);
}

#[test]
fn setting_names_its_source() {
	assert_eq!(
		Error::Setting(setting::Error::Conflict("anki/x.toml".to_owned())).to_string(),
		"resolve the conflict in anki/x.toml"
	);
}

#[test]
fn dirty_names_every_gated_dir() {
	let message = Error::Dirty {
		dir_list: vec![
			"chemistry".to_owned(),
			"geography".to_owned(),
			"anki".to_owned(),
		],
		line_list: vec![" M anki/synced.toml".to_owned()],
	}
	.to_string();

	assert_eq!(
		message,
		"chemistry/, geography/ or anki/ has uncommitted changes, commit it first:\n M anki/synced.toml"
	);
}

#[test]
fn dirty_names_a_single_gated_dir() {
	let message = Error::Dirty {
		dir_list: vec!["anki".to_owned()],
		line_list: vec![" M anki/synced.toml".to_owned()],
	}
	.to_string();

	assert_eq!(
		message,
		"anki/ has uncommitted changes, commit it first:\n M anki/synced.toml"
	);
}
