pattern='(?<!#\[)\bunsafe\b|#\[unsafe\((?!no_mangle\)\])'
status=0
for file in "$@"; do
	case "${file}" in
	*.rs) ;;
	*) continue ;;
	esac
	rg_status=0
	rg --line-number --with-filename --pcre2 --encoding utf-8 --regexp "${pattern}" -- "${file}" || rg_status=$?
	if ((rg_status != 1)); then
		status=1
	fi
done
exit "${status}"
