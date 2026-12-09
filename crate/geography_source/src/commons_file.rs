use percent_encoding::percent_decode_str;

pub(crate) fn commons_file(url: &str) -> String {
	let encoded = url.rsplit('/').next().unwrap_or(url);
	percent_decode_str(encoded).decode_utf8_lossy().into_owned()
}
