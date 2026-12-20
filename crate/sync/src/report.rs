use anki::{Flag, MovedBack};
use subject::SubjectName;

use crate::desktop_step::DESKTOP_PATH;
use crate::fsrs_path::fsrs_file;
use crate::run::Synced;

const SETTING_WRITTEN_LINE: &str = "settings written to anki/ from Anki: review and commit\n";
const UPLOAD_LINE: &str =
	"note type changed: one-way upload done; sync Anki desktop and AnkiDroid and choose Download\n";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettingKey {
	pub key: String,
	pub path: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SkippedSetting {
	pub key: String,
	pub path: String,
	pub reason: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Adopted {
	pub hint: &'static str,
	pub id: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NotAdded {
	pub id: String,
	pub reason: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Flagged {
	pub card: String,
	pub flag: Flag,
	pub id: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DesktopSkip {
	AnkiRunning,
	NoProfile,
	OnigiriSync,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FsrsOutcome {
	Conflict,
	Optimized,
	TooFewReviews,
	Unchanged,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Report {
	pub adopted: Vec<Adopted>,
	pub created: Vec<String>,
	pub deleted_in_anki: Vec<String>,
	pub deleted_in_repo: Vec<String>,
	pub desktop_skip: Option<DesktopSkip>,
	pub emptied: Vec<(String, u8)>,
	pub flagged: Vec<Flagged>,
	pub fsrs: Vec<(SubjectName, FsrsOutcome)>,
	pub held: Vec<String>,
	pub leech: Vec<String>,
	pub moved_back: Vec<MovedBack>,
	pub not_added: Vec<NotAdded>,
	pub note_type_uploaded: bool,
	pub pulled: Vec<String>,
	pub pushed: Vec<String>,
	pub setting_conflict: Vec<SettingKey>,
	pub setting_pulled: Vec<SettingKey>,
	pub setting_pushed: Vec<SettingKey>,
	pub setting_skipped: Vec<SkippedSetting>,
	pub setting_written: bool,
}

#[must_use]
pub fn render_report(report: &Report) -> String {
	let text = line_text(report);
	if text.is_empty() {
		"nothing to do\n".to_owned()
	} else {
		text
	}
}

#[must_use]
pub fn render_synced(synced: &Synced) -> String {
	if synced.outcome.is_err() {
		line_text(&Report {
			flagged: Vec::new(),
			..synced.report.clone()
		})
	} else {
		render_report(&synced.report)
	}
}

fn line_text(report: &Report) -> String {
	report
		.note_type_uploaded
		.then(|| UPLOAD_LINE.to_owned())
		.into_iter()
		.chain(group_line_list(report))
		.collect()
}

fn group_line_list(report: &Report) -> impl Iterator<Item = String> {
	[
		("created", &report.created),
		("pushed", &report.pushed),
		("pulled", &report.pulled),
		("deleted in Anki", &report.deleted_in_anki),
		("deleted in repo", &report.deleted_in_repo),
	]
	.into_iter()
	.flat_map(|(label, id_list)| id_list.iter().map(move |id| format!("{label} {id}\n")))
	.chain(
		report
			.adopted
			.iter()
			.map(|adopted| format!("{} added from Anki: {}\n", adopted.id, adopted.hint)),
	)
	.chain(
		report
			.not_added
			.iter()
			.map(|refused| format!("{} not added: {}\n", refused.id, refused.reason)),
	)
	.chain(
		report
			.emptied
			.iter()
			.map(|emptied| emptied_line(&emptied.0, emptied.1)),
	)
	.chain(setting_line_list(report))
	.chain(
		report
			.fsrs
			.iter()
			.map(|&(name, outcome)| fsrs_line(outcome, &name)),
	)
	.chain(
		report
			.leech
			.iter()
			.map(|id| format!("{id} leech: rework its hook, picture or caption\n")),
	)
	.chain(
		report
			.flagged
			.iter()
			.map(|flagged| format!("{} {} flagged {}\n", flagged.id, flagged.card, flagged.flag)),
	)
	.chain(held_line(report))
}

fn held_line(report: &Report) -> Option<String> {
	(!report.held.is_empty())
		.then(|| format!("held back {} items tagged todo\n", report.held.len()))
}

fn fsrs_line(outcome: FsrsOutcome, name: &SubjectName) -> String {
	match outcome {
		FsrsOutcome::Conflict => format!(
			"FSRS optimize skipped: resolve the conflict in {} first\n",
			fsrs_file(name)
		),
		FsrsOutcome::Optimized => "FSRS optimized\n".to_owned(),
		FsrsOutcome::TooFewReviews => "FSRS optimize skipped: too few reviews\n".to_owned(),
		FsrsOutcome::Unchanged => "FSRS optimized: weights unchanged\n".to_owned(),
	}
}

fn setting_line_list(report: &Report) -> impl Iterator<Item = String> {
	let written = report
		.setting_written
		.then(|| SETTING_WRITTEN_LINE.to_owned());
	let moved_back = report.moved_back.iter().map(|moved| {
		format!(
			"{} moved back to its own preset from {}\n",
			moved.deck, moved.preset
		)
	});
	let pushed = report
		.setting_pushed
		.iter()
		.map(|entry| format!("setting pushed {} {}\n", entry.path, entry.key));
	let pulled = report
		.setting_pulled
		.iter()
		.map(|entry| format!("setting pulled {} {}\n", entry.path, entry.key));
	let conflict = report.setting_conflict.iter().map(|entry| {
		format!(
			"anki/{}.toml: conflict on {}, resolve and commit\n",
			entry.path, entry.key
		)
	});
	let skipped = report.setting_skipped.iter().map(|entry| {
		format!(
			"setting skipped {path} {key}: {reason}\n",
			path = entry.path,
			key = entry.key,
			reason = entry.reason
		)
	});
	moved_back
		.chain(written)
		.chain(pushed)
		.chain(pulled)
		.chain(conflict)
		.chain(skipped)
		.chain(report.desktop_skip.map(desktop_skip_line))
}

fn desktop_skip_line(skip: DesktopSkip) -> String {
	let reason = match skip {
		DesktopSkip::AnkiRunning => "close Anki desktop first",
		DesktopSkip::NoProfile => "set desktop_profile in anki/learn.toml",
		DesktopSkip::OnigiriSync => "Onigiri AnkiWeb sync is on",
	};
	format!("anki/{DESKTOP_PATH}.toml skipped: {reason}\n")
}

fn emptied_line(id: &str, slot: u8) -> String {
	format!(
		"{id} picture {slot} removed: in Anki desktop run Tools > Empty Cards before giving slot {slot} a new subject\n"
	)
}
