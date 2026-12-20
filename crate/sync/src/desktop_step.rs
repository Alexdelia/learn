use anki::{DesktopFile, DesktopRead, DesktopState, DesktopWrite};
use setting::{Merged, Section, SettingMap, merge, repo_first, write_repo};
use store::Store;

use crate::desktop_profile::desktop_profile;
use crate::error::Error;
use crate::report::{DesktopSkip, Report, SkippedSetting};
use crate::setting_record::record_merged;
use crate::skipped_key::{keep_skipped_base, take_skipped, without_skipped};

pub(crate) const DESKTOP_DIR: &str = "desktop/";
pub(crate) const DESKTOP_PATH: &str = "desktop/onigiri";

pub(crate) fn sync_desktop(
	desktop: &dyn DesktopFile,
	store: &Store,
	repo: &SettingMap,
	report: &mut Report,
) -> Result<(), Error> {
	let Some(profile) = desktop_profile(store)? else {
		report.desktop_skip = Some(DesktopSkip::NoProfile);
		return Ok(());
	};
	let read = desktop.desktop_setting(&profile)?;
	if let Some(skip) = skip_of(read.state) {
		report.desktop_skip = Some(skip);
		return Ok(());
	}
	let (merged, skipped) = merge_desktop(repo, read);
	write_repo(store, &merged.to_repo, &merged.conflict)?;
	let write = DesktopWrite {
		base: section_of(&merged.base),
		change: section_of(&merged.to_anki),
	};
	desktop.set_desktop_setting(&profile, &write)?;
	record_merged(report, &merged);
	report.setting_skipped.extend(skipped);
	Ok(())
}

const fn skip_of(state: DesktopState) -> Option<DesktopSkip> {
	match state {
		DesktopState::Running => Some(DesktopSkip::AnkiRunning),
		DesktopState::OnigiriSync => Some(DesktopSkip::OnigiriSync),
		DesktopState::Missing | DesktopState::Ready => None,
	}
}

fn merge_desktop(repo: &SettingMap, read: DesktopRead) -> (Merged, Vec<SkippedSetting>) {
	let mut file = map_of(read.setting);
	let skipped = take_skipped(&mut file);
	let writable_repo = without_skipped(&map_of(section_of(repo)), &skipped);
	let previous = read
		.base
		.filter(|_base| read.state != DesktopState::Missing)
		.map(map_of);
	let mut merged = previous.as_ref().map_or_else(
		|| repo_first(&writable_repo, &file),
		|base| merge(&writable_repo, base, &file),
	);
	keep_skipped_base(&mut merged.base, &previous.unwrap_or_default(), &skipped);
	(merged, skipped)
}

fn map_of(section: Section) -> SettingMap {
	SettingMap::from([(DESKTOP_PATH.to_owned(), section)])
}

fn section_of(map: &SettingMap) -> Section {
	map.get(DESKTOP_PATH).cloned().unwrap_or_default()
}
