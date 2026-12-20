import pytest

from anki_bridge.setting.onigiri_key import STUDY_RECORD, is_owned, is_synced


@pytest.mark.parametrize(
	"key",
	[
		"onigiri_theme_accent",
		"modern_menu_sidebar_width",
		"heatmapWeekStart",
		"_onigiri_profile_level_color_default_migrated",
	],
)
def test_owned_key_is_synced(key: str) -> None:
	assert is_synced(key)


@pytest.mark.parametrize(
	"key",
	[
		"onigiri_pomodoro_sessions",
		"ba_tasks",
		"onigiri_hashi_notes",
		"onigiri_hashi_note_groups",
		"onigiri_prep_station_plans",
		"modern_menu_userName",
	],
)
def test_study_record_is_not_synced(key: str) -> None:
	assert key in STUDY_RECORD
	assert not is_synced(key)


def test_study_record_stays_owned() -> None:
	assert is_owned("ba_tasks")


def test_anki_key_is_not_owned() -> None:
	assert not is_owned("fsrs")
	assert not is_synced("fsrs")
