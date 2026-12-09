use crate::pew_alias::pew_alias;

#[test]
fn pew_name_unlike_wikidata_label_aliased() {
	assert_eq!(pew_alias("East Timor"), Some("TLS"));
	assert_eq!(pew_alias("Micronesia, Federated States"), Some("FSM"));
	assert_eq!(pew_alias("Netherlands"), Some("NLD"));
	assert_eq!(pew_alias("Palestinian territories"), Some("PSE"));
}

#[test]
fn name_without_alias_is_none() {
	assert_eq!(pew_alias("France"), None);
	assert_eq!(pew_alias("Channel Islands"), None);
}
