use crate::code::Code;

#[must_use]
pub(crate) fn field_list(code: Option<&Code>) -> [(&'static str, String); 7] {
	let part = |pick: fn(&Code) -> Option<&str>| code.and_then(pick).map_or_default(str::to_owned);
	[
		("alpha_2", part(|found| found.alpha_2.as_deref())),
		("alpha_3", part(|found| found.alpha_3.as_deref())),
		(
			"tld",
			code.map_or_default(|found| found.tld_list.join(", ")),
		),
		("ioc", part(|found| found.ioc.as_deref())),
		("phone", part(|found| found.phone.as_deref())),
		("vehicle", part(|found| found.vehicle.as_deref())),
		("code_source", part(|found| Some(found.source.as_str()))),
	]
}
