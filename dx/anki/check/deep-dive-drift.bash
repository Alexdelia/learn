source_root=${SOURCE:?}
color_default=${COLOR_DEFAULT:?}
read -r -a config_key_list <<<"${CONFIG_KEY:?}"
read -r -a preset_field_list <<<"${PRESET_FIELD:?}"
read -r -a data_color_key_list <<<"${DATA_COLOR_KEY:?}"

set -o nounset -o pipefail

config_file="${source_root}/src/const/config.py"
preset_file="${source_root}/src/details/logic/theme/preset_mutations.py"
status=0

drift() {
	echo "anki-deep-dive-drift: $1" >&2
	status=1
}

for key in "${config_key_list[@]}"; do
	rg --quiet --fixed-strings "'${key}'" "${config_file}" || drift "src/const/config.py lacks '${key}'"
done

for field in "${preset_field_list[@]}"; do
	rg --quiet --fixed-strings "\"${field}\":" "${preset_file}" ||
		drift "preset_mutations.py lacks preset field \"${field}\""
done

for key in "${data_color_key_list[@]}"; do
	jq --exit-status --arg key "${key}" 'has($key)' "${color_default}" >/dev/null ||
		drift "COLOR_DEFAULTS lacks ${key}"
done

exit "${status}"
