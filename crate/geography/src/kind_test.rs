use toml::de::Error;

use crate::kind::Kind;

#[derive(serde::Deserialize)]
struct Holder {
	kind: Kind,
}

fn parsed(text: &str) -> Result<Kind, Error> {
	toml::from_str::<Holder>(&format!("kind = \"{text}\"")).map(|holder| holder.kind)
}

#[test]
fn kind_parses_lowercase() {
	assert_eq!(parsed("country"), Ok(Kind::Country));
	assert_eq!(parsed("territory"), Ok(Kind::Territory));
	assert_eq!(parsed("movement"), Ok(Kind::Movement));
}

#[test]
fn unknown_kind_is_error() {
	assert!(parsed("planet").unwrap_err().to_string().contains("planet"));
}

#[test]
fn kind_displays_lowercase() {
	assert_eq!(Kind::Country.to_string(), "country");
	assert_eq!(Kind::Territory.to_string(), "territory");
	assert_eq!(Kind::Movement.to_string(), "movement");
}
