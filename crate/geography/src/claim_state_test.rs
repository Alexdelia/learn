use crate::claim_state::ClaimState;

const STATE_LIST: [(&str, ClaimState); 4] = [
	("disputed", ClaimState::Disputed),
	("frozen", ClaimState::Frozen),
	("rejected by referendum", ClaimState::RejectedByReferendum),
	("under UN process", ClaimState::UnderUnProcess),
];

#[derive(Debug, serde::Deserialize)]
struct Holder {
	state: ClaimState,
}

#[test]
fn every_state_parses_and_displays_its_text() {
	for (text, state) in STATE_LIST {
		let holder: Holder = toml::from_str(&format!("state = \"{text}\"")).unwrap();

		assert_eq!(holder.state, state);
		assert_eq!(state.to_string(), text);
	}
}

#[test]
fn unknown_state_is_a_parse_error() {
	let error = toml::from_str::<Holder>("state = \"mostly fine\"").unwrap_err();

	assert!(error.to_string().contains("mostly fine"));
}
