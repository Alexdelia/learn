use crate::entry::{SOURCE_USER_AGENT, USER_AGENT, main};

#[test]
fn main_fails_on_test_harness_arguments() {
	assert!(main().is_err());
}

#[test]
fn user_agent_has_contact_url() {
	assert!(USER_AGENT.contains("https://github.com/Alexdelia/learn"));
}

#[test]
fn source_user_agent_is_generic() {
	assert_eq!(SOURCE_USER_AGENT, "learn-geography/0.1");
}
