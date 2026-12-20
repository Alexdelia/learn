extern crate alloc;

use alloc::collections::BTreeMap;

use serde_json::{Value, json};

use crate::client::Client;
use crate::desktop_file::{DesktopFile as _, DesktopRead, DesktopState, DesktopWrite};
use crate::error::Error;
use crate::test_support::{FakeChannel, fake_reply, parse, sent};

const PROFILE: &str = "Main \u{e9}";

fn map(value: Value) -> BTreeMap<String, Value> {
	serde_json::from_value(value).unwrap()
}

#[test]
fn desktop_setting_sends_profile_and_parses_reply() {
	let fake = fake_reply(&json!({
		"state": "onigiriSync",
		"setting": {"theme": "vity"},
		"base": null,
	}));

	let read = Client::new(&fake).desktop_setting(PROFILE).unwrap();

	assert_eq!(
		read,
		DesktopRead {
			base: None,
			setting: map(json!({"theme": "vity"})),
			state: DesktopState::OnigiriSync,
		}
	);
	assert_eq!(
		sent(&fake),
		json!({"action": "getDesktopSetting", "version": 6_i32, "params": {"profile": PROFILE}})
	);
}

#[test]
fn desktop_setting_parses_every_state_and_base() {
	for (wire, state) in [
		("missing", DesktopState::Missing),
		("ready", DesktopState::Ready),
		("running", DesktopState::Running),
	] {
		let fake = fake_reply(&json!({"state": wire, "setting": {}, "base": {"a": 1_i32}}));
		let read = Client::new(&fake).desktop_setting(PROFILE).unwrap();
		assert_eq!(read.state, state);
		assert_eq!(read.base, Some(map(json!({"a": 1_i32}))));
	}
}

#[test]
fn set_desktop_setting_sends_profile_change_and_base() {
	let fake = fake_reply(&Value::Null);
	let write = DesktopWrite {
		base: map(json!({"theme": "vity"})),
		change: map(json!({"theme": "vity", "old": null})),
	};

	Client::new(&fake)
		.set_desktop_setting("Main", &write)
		.unwrap();

	assert_eq!(
		sent(&fake),
		parse(
			r#"{"action": "setDesktopSetting", "version": 6,
				"params": {"profile": "Main",
					"change": {"theme": "vity", "old": null},
					"base": {"theme": "vity"}}}"#
		)
	);
}

#[test]
fn bridge_error_passes_through() {
	let fake = FakeChannel::new();
	fake.reply(Err(Error::Bridge("boom".to_owned())));
	assert_eq!(
		Client::new(&fake).desktop_setting(PROFILE).unwrap_err(),
		Error::Bridge("boom".to_owned())
	);
}
