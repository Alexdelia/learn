launcher=${LAUNCHER:?}
manifest=${MANIFEST:?}
onigiri_theme=${ONIGIRI_THEME:?}
deep_dive_preset=${DEEP_DIVE_PRESET:?}
deep_dive_color=${DEEP_DIVE_COLOR:?}
shell_hook=${SHELL_HOOK:?}
scratch=${TMPDIR:?}
zip_epoch=$(date --date=1980-01-01 +%s)

set -o errexit -o nounset -o pipefail
export LC_ALL=C
shopt -s dotglob nullglob

fail() {
	echo "anki-launcher: $1" >&2
	exit 1
}

store_path_of() {
	jq --raw-output --arg name "$1" '.[] | select(.name == $name) | .path' "${manifest}"
}

run_launcher() {
	"${launcher}" --foo "a b"
}

check_folder_list() {
	local folder_list=("${root}/addon"/*)
	local name_text
	name_text=$(printf '%s ' "${folder_list[@]##*/}")
	[[ ${name_text} == "advanced-browser deep-dive-stats fsrs4anki-helper onigiri " ]] ||
		fail "addon holds ${name_text}"
}

check_store_folder() {
	local entry=$1 store_entry=$2 target
	target=$(readlink "${entry}") || fail "${entry} is no link"
	[[ ${target} == "${store_entry}" ]] || fail "${entry} links to ${target}"
}

check_store_file() {
	local entry=$1 store_entry=$2 mtime
	[[ -f ${entry} && ! -L ${entry} ]] || fail "${entry} is no regular file"
	cmp --silent "${entry}" "${store_entry}" || fail "${entry} differs from the store"
	mtime=$(stat --format=%Y "${entry}")
	((mtime >= zip_epoch)) || fail "${entry} keeps a mtime before 1980"
}

check_store_entry() {
	local folder store_path entry store_entry
	for folder in "${root}/addon"/*; do
		store_path=$(store_path_of "${folder##*/}")
		for store_entry in "${store_path}"/*; do
			entry="${folder}/${store_entry##*/}"
			case "${store_entry##*/}" in
			user_files | meta.json) ;;
			*)
				if [[ -d ${store_entry} ]]; then
					check_store_folder "${entry}" "${store_entry}"
				else
					check_store_file "${entry}" "${store_entry}"
				fi
				;;
			esac
		done
	done
}

check_user_file() {
	local folder name target
	for folder in "${root}/addon"/*; do
		name=${folder##*/}
		target=$(readlink "${folder}/user_files")
		[[ ${target} == "${root}/user_files/${name}" ]] || fail "${name} user_files links to ${target}"
		[[ -d "${root}/user_files/${name}" ]] || fail "user_files/${name} missing"
	done
}

check_meta() {
	local declared="${root}/addon/advanced-browser/meta.json" store_path target
	[[ -f ${declared} && ! -L ${declared} ]] || fail "advanced-browser meta.json is no regular file"
	store_path=$(store_path_of advanced-browser)
	cmp --silent "${declared}" "${store_path}/meta.json" ||
		fail "advanced-browser meta.json differs from the store"
	target=$(readlink "${root}/addon/onigiri/meta.json")
	[[ ${target} == "${root}/meta/onigiri.json" ]] || fail "onigiri meta.json links to ${target}"
}

check_stub() {
	local line_list
	mapfile -t line_list <"${ANKI_NIX_STUB_OUT}"
	[[ ${line_list[0]} == "${root}/addon" ]] || fail "ANKI_ADDONS was ${line_list[0]}"
	[[ ${line_list[2]} == --foo && ${line_list[3]} == "a b" ]] || fail "arguments were ${line_list[*]:2}"
	[[ $(<"${root}/anki.pid") == "${line_list[1]}" ]] || fail "pid file holds no stub pid"
}

check_first_run() {
	check_folder_list
	check_store_entry
	check_user_file
	check_meta
	local store_path
	store_path=$(store_path_of onigiri)
	cmp --silent "${root}/meta/onigiri.json" "${store_path}/meta.json" ||
		fail "meta/onigiri.json not seeded from the store"
	cmp --silent "${root}/user_files/onigiri/user_themes/vity.json" "${onigiri_theme}" ||
		fail "onigiri vity theme not installed"
	check_stub
}

check_second_run() {
	echo kept >"${root}/user_files/onigiri/kept.txt"
	echo '{"edited": 1}' >"${root}/meta/onigiri.json"
	echo junk >"${root}/addon/advanced-browser/meta.json"
	mkdir "${root}/addon/junk"
	run_launcher
	[[ $(<"${root}/user_files/onigiri/kept.txt") == kept ]] || fail "user_files lost on restart"
	[[ $(<"${root}/meta/onigiri.json") == '{"edited": 1}' ]] || fail "meta/onigiri.json reset on restart"
	check_meta
	[[ ! -e "${root}/addon/junk" ]] || fail "addon/junk survived a restart"
}

expect_config() {
	jq --exit-status --slurpfile preset "${deep_dive_preset}" --slurpfile color "${deep_dive_color}" \
		"$1" "${deep_dive_config}/main.json" >/dev/null || fail "main.json fails $1"
}

seed_deep_dive_config() {
	mkdir -p "${deep_dive_config}"
	cat >"${deep_dive_config}/main.json" <<-'EOF'
		{"Dash_Show_Time": false, "Color_Time": "#000001", "Theme_Preset": "dark",
		"Theme_Is_Custom": true, "Theme_Custom_Colors": {"accent": "#000002"},
		"Theme_Custom_Presets": {"custom_other": {}}}
	EOF
	touch --date=2020-01-01 "${deep_dive_config}/main.json"
	printf '{' >"${deep_dive_config}/broken.json"
	printf '{' >"${scratch}/broken-copy"
}

check_deep_dive_override() {
	expect_config '.Theme_Preset == "custom_vity" and .Pinned_Theme_Preset == "custom_vity"'
	expect_config ".Theme_Custom_Presets.custom_vity == \$preset[0]"
	expect_config '.Theme_Custom_Presets.custom_other == {}'
	expect_config '.Theme_Is_Custom == false and .Theme_Custom_Colors == {}'
	expect_config 'has("Theme_Custom_Base_Mode") and .Theme_Custom_Base_Mode == null'
	expect_config '.Pinned_Theme_Is_Custom == false and .Pinned_Theme_Custom_Colors == {}'
	expect_config 'has("Pinned_Theme_Custom_Base_Mode") and .Pinned_Theme_Custom_Base_Mode == null'
	expect_config ". as \$file | \$color[0] | to_entries | all(.value == \$file[.key])"
	expect_config '.Dash_Show_Time == false'
}

check_deep_dive_merge() {
	seed_deep_dive_config
	rm "${ANKI_NIX_STUB_OUT}"
	run_launcher 2>"${scratch}/stderr"
	check_deep_dive_override
	local mtime expected_mtime
	mtime=$(stat --format=%Y "${deep_dive_config}/main.json")
	expected_mtime=$(date --date=2020-01-01 +%s)
	[[ ${mtime} == "${expected_mtime}" ]] || fail "main.json mtime changed"
	cmp --silent "${deep_dive_config}/broken.json" "${scratch}/broken-copy" || fail "broken.json was touched"
	rg --quiet --fixed-strings broken.json "${scratch}/stderr" || fail "stderr does not name broken.json"
	[[ -f ${ANKI_NIX_STUB_OUT} ]] || fail "anki did not start after a broken config"
}

check_shell_hook() {
	eval "${shell_hook}"
	local user_file=${ANKI_NIX_ONIGIRI_USER_FILES:?} pid_file=${ANKI_NIX_PID_FILE:?}
	[[ ${user_file} == "${XDG_DATA_HOME}/anki-nix/user_files/onigiri" ]] ||
		fail "ANKI_NIX_ONIGIRI_USER_FILES was ${user_file}"
	[[ ${pid_file} == "${XDG_DATA_HOME}/anki-nix/anki.pid" ]] ||
		fail "ANKI_NIX_PID_FILE was ${pid_file}"
}

export HOME="${scratch}/home"
export XDG_DATA_HOME="${scratch}/data dir"
export ANKI_NIX_STUB_OUT="${scratch}/stub-out"
root="${XDG_DATA_HOME}/anki-nix"
deep_dive_config="${root}/user_files/deep-dive-stats/config"
mkdir -p "${HOME}"

check_shell_hook
run_launcher
check_first_run
[[ ! -e ${deep_dive_config} ]] || fail "launcher created a deep-dive-stats config dir"
check_second_run
check_deep_dive_merge

unset XDG_DATA_HOME
run_launcher
[[ -d "${HOME}/.local/share/anki-nix/addon/onigiri" ]] || fail "no layout under HOME without XDG_DATA_HOME"

if rg --quiet /home/ "${launcher}"; then
	fail "launcher holds /home/"
fi
