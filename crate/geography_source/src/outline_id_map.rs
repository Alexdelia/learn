const OUTLINE_ID_LIST: [(&str, &str); 2] = [("northern_cyprus", "CYN"), ("somaliland", "SOL")];

pub(crate) fn outline_code_by_id(id: &str) -> Option<&'static str> {
	OUTLINE_ID_LIST
		.iter()
		.find(|&&(mapped_id, _code)| mapped_id == id)
		.map(|&(_mapped_id, code)| code)
}
