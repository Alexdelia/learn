use crate::capital::Capital;
use crate::capital_role::CapitalRole;

pub(crate) const CITY_FIELD_LIST: [&str; 3] =
	["capital_city_1", "capital_city_2", "capital_city_3"];

#[must_use]
pub(crate) fn line_list(capital_list: &[Capital]) -> String {
	capital_list
		.iter()
		.map(line)
		.collect::<Vec<String>>()
		.join("\n")
}

#[must_use]
pub(crate) fn typed(capital_list: &[Capital]) -> String {
	capital_list
		.iter()
		.map(|capital| capital.city.as_str())
		.collect::<Vec<&str>>()
		.join(", ")
}

#[must_use]
pub(crate) fn city_field_list(capital_list: &[Capital]) -> [(String, String); 3] {
	let mut city_iter = capital_list.iter().map(|capital| capital.city.clone());
	CITY_FIELD_LIST.map(|name| (name.to_owned(), city_iter.next().unwrap_or_default()))
}

fn line(capital: &Capital) -> String {
	let role = if capital.role == CapitalRole::Official {
		String::new()
	} else {
		format!(" ({})", capital.role)
	};
	let note = capital
		.note
		.as_ref()
		.map_or_default(|text| format!(": {text}"));
	format!("{}{role}{note}", capital.city)
}
