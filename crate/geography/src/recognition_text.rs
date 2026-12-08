use crate::status::Recognition;

const UN_MEMBER_TOTAL: u16 = 193;

#[must_use]
pub(crate) fn count_phrase(count: u16) -> String {
	format!("recognized by {count}/{UN_MEMBER_TOTAL} UN members")
}

#[must_use]
pub(crate) fn section(recognition: &Recognition) -> String {
	let count_line = format!(
		"{} ({})",
		count_phrase(recognition.count.value),
		recognition.count.year
	);
	if recognition.not_recognized_by.is_empty() {
		count_line
	} else {
		format!(
			"{count_line}\nnot recognized by: {}",
			recognition.not_recognized_by.join(", ")
		)
	}
}
