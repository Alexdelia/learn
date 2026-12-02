use crate::entry::{USER_AGENT, main};

#[test]
fn main_fails_on_test_harness_arguments() {
	assert!(main().is_err());
}

#[test]
fn user_agent_has_contact_url() {
	assert!(USER_AGENT.contains("https://github.com/Alexdelia/learn"));
}
