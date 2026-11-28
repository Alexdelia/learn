limit=300
status=0
test_file='(^|/)[^/]*(_test\.rs|\.test\.tsx?|_test\.py|_test\.bash)$'
cargo_integration_test='^(crate/[^/]+/)?tests/'
for path in "$@"; do
	if [[ ${path} =~ ${test_file} || ${path} =~ ${cargo_integration_test} ]]; then
		continue
	fi
	line_count=$(wc -l <"${path}")
	last_character=$(tail -c 1 -- "${path}")
	if [[ -n ${last_character} ]]; then
		line_count=$((line_count + 1))
	fi
	if ((line_count > limit)); then
		echo "${path}:$((limit + 1)):${line_count} lines, limit ${limit}"
		status=1
	fi
done
exit "${status}"
