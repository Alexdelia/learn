const PEW_ALIAS_LIST: [(&str, &str); 16] = [
	("Bahamas", "BHS"),
	("China", "CHN"),
	("Congo, Democratic Republic", "COD"),
	("Congo, Republic", "COG"),
	("Curacao", "CUW"),
	("East Timor", "TLS"),
	("Gambia", "GMB"),
	("Macao", "MAC"),
	("Micronesia, Federated States", "FSM"),
	("Netherlands", "NLD"),
	("Palestinian territories", "PSE"),
	("Reunion", "REU"),
	("Sao Tome and Principe", "STP"),
	("St. Lucia", "LCA"),
	("St. Vincent and the Grenadines", "VCT"),
	("U.S. Virgin Islands", "VIR"),
];

pub(crate) fn pew_alias(pew_name: &str) -> Option<&'static str> {
	PEW_ALIAS_LIST
		.iter()
		.find(|&&(name, _alpha_3)| name == pew_name)
		.map(|&(_name, alpha_3)| alpha_3)
}
