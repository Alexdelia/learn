shopt -s dotglob nullglob

anki=${ANKI_NIX_ANKI:?}
manifest=${ANKI_NIX_MANIFEST:?}
onigiri_theme=${ANKI_NIX_ONIGIRI_THEME:?}
onigiri_name=${ANKI_NIX_ONIGIRI_NAME:?}

link_store_entry() {
	local store_path=$1 folder=$2 entry
	for entry in "${store_path}"/*; do
		case "${entry##*/}" in
		user_files | meta.json) ;;
		*) ln -s "${entry}" "${folder}/" ;;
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

launch() {
	addon_dir=$1
	user_file_dir=$2
	meta_dir=$3
	local pid_file=$4
	shift 4
	build_addon_dir
	install_onigiri_theme
	echo "$$" >"${pid_file}"
	ANKI_ADDONS="${addon_dir}" exec "${anki}" "$@"
}
