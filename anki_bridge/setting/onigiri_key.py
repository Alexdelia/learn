OWNED_PREFIX: tuple[str, ...] = ("modern_menu_", "onigiri_")

OWNED_NAME: frozenset[str] = frozenset(
	{
		"heatmapDefaultView",
		"heatmapShowMonths",
		"heatmapShowStreak",
		"heatmapShowWeekHeader",
		"heatmapShowWeekdays",
		"heatmapWeekStart",
		"heatmapParticlesAnimation",
		"ba_tasks",
		"_onigiri_profile_level_color_default_migrated",
	}
)

STUDY_RECORD: frozenset[str] = frozenset(
	{
		"onigiri_pomodoro_sessions",
		"ba_tasks",
		"onigiri_hashi_notes",
		"onigiri_hashi_note_groups",
		"onigiri_prep_station_plans",
		"modern_menu_userName",
	}
)


def is_owned(key: str) -> bool:
	return key.startswith(OWNED_PREFIX) or key in OWNED_NAME


def is_synced(key: str) -> bool:
	return is_owned(key) and key not in STUDY_RECORD
