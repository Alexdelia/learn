use serde_json::Value;

use crate::test_support::FakeChannel;

pub(crate) fn parse(text: &str) -> Value {
	serde_json::from_str(text).unwrap()
}

pub(crate) fn fake_reply(result: &Value) -> FakeChannel {
	let fake = FakeChannel::new();
	fake.reply(Ok(format!(r#"{{"result":{result},"error":null}}"#)));
	fake
}

pub(crate) fn sent(fake: &FakeChannel) -> Value {
	let request_list = fake.request_list();
	assert_eq!(request_list.len(), 1);
	serde_json::from_str(&request_list[0]).unwrap()
}

pub(crate) fn fake_error(message: &str) -> FakeChannel {
	let fake = FakeChannel::new();
	let body = serde_json::json!({"result": null, "error": message}).to_string();
	fake.reply(Ok(body));
	fake
}
