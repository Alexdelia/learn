const ENTITY_ROOT: &str = "https://www.wikidata.org/wiki/";

pub(crate) fn wikidata_entity_url(qid: &str) -> String {
	format!("{ENTITY_ROOT}{qid}")
}

pub(crate) fn is_wikidata_entity_url(url: &str) -> bool {
	url.starts_with(ENTITY_ROOT)
}
