shopt -s dotglob nullglob

anki=${ANKI_NIX_ANKI:?}
manifest=${ANKI_NIX_MANIFEST:?}
onigiri_theme=${ANKI_NIX_ONIGIRI_THEME:?}
onigiri_name=${ANKI_NIX_ONIGIRI_NAME:?}
deep_dive_name=${ANKI_NIX_DEEP_DIVE_NAME:?}
deep_dive_preset=${ANKI_NIX_DEEP_DIVE_PRESET:?}
deep_dive_color=${ANKI_NIX_DEEP_DIVE_COLOR:?}
deep_dive_key=${ANKI_NIX_DEEP_DIVE_KEY:?}
deep_dive_filter=${ANKI_NIX_DEEP_DIVE_FILTER:?}

link_store_entry() {
	local store_path=$1 folder=$2 entry
	for entry in "${store_path}"/*; do
		case "${entry##*/}" in
		user_files | meta.json) ;;
		*)
			if [[ -d ${entry} ]]; then
				ln -s "${entry}" "${folder}/"
			else
				install -m 0644 "${entry}" "${folder}/"
			fi
			;;
		esac
	done
}

link_user_file() {
	local name=$1 folder=$2
	mkdir -p "${user_file_dir}/${name}"
	ln -s "${user_file_dir}/${name}" "${folder}/user_files"
}

seed_persistent_meta() {
	local store_meta=$1 persistent=$2
	if [[ -e ${persistent} ]]; then
		return
	fi
	if [[ -e ${store_meta} ]]; then
		install -m 0644 "${store_meta}" "${persistent}"
	else
		echo '{}' >"${persistent}"
	fi
}

place_meta() {
	local name=$1 store_path=$2 meta=$3 folder=$4
	if [[ ${meta} == declared ]]; then
		install -m 0644 "${store_path}/meta.json" "${folder}/meta.json"
		return
	fi
	seed_persistent_meta "${store_path}/meta.json" "${meta_dir}/${name}.json"
	ln -s "${meta_dir}/${name}.json" "${folder}/meta.json"
}

build_addon() {
	local name=$1 store_path=$2 meta=$3
	local folder="${addon_dir}/${name}"
	mkdir "${folder}"
	link_store_entry "${store_path}" "${folder}"
	link_user_file "${name}" "${folder}"
	place_meta "${name}" "${store_path}" "${meta}" "${folder}"
}

build_addon_dir() {
	local entry_text name store_path meta
	entry_text=$(jq --raw-output '.[] | [.name, .path, .meta] | @tsv' "${manifest}")
	rm -rf "${addon_dir}"
	mkdir -p "${addon_dir}" "${meta_dir}"
	while IFS=$'\t' read -r name store_path meta; do
		build_addon "${name}" "${store_path}" "${meta}"
	done <<<"${entry_text}"
}

install_onigiri_theme() {
	local theme_dir="${user_file_dir}/${onigiri_name}/user_themes"
	mkdir -p "${theme_dir}"
	install -m 0644 "${onigiri_theme}" "${theme_dir}/vity.json"
}

merge_deep_dive_file() {
	local file=$1 temp
	temp=$(mktemp "${file}.XXXXXX")
	if jq --slurpfile preset "${deep_dive_preset}" --slurpfile color "${deep_dive_color}" \
		--slurpfile key "${deep_dive_key}" --from-file "${deep_dive_filter}" "${file}" >"${temp}"; then
		chmod --reference="${file}" "${temp}"
		touch --reference="${file}" "${temp}"
		mv "${temp}" "${file}"
	else
		rm -f "${temp}"
		echo "anki: ${file} is no valid JSON, vity not merged, file left as is" >&2
	fi
}

merge_deep_dive_config() {
	local file
	for file in "${user_file_dir}/${deep_dive_name}/config"/*.json; do
		merge_deep_dive_file "${file}"
	done
}

launch() {
	addon_dir=$1
	user_file_dir=$2
	meta_dir=$3
	local pid_file=$4
	shift 4
	build_addon_dir
	install_onigiri_theme
	merge_deep_dive_config
	echo "$$" >"${pid_file}"
	ANKI_ADDONS="${addon_dir}" exec "${anki}" "$@"
}
