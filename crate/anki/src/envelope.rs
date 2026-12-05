use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::channel::Channel;
use crate::error::Error;

const VERSION: u8 = 6;

#[derive(Deserialize)]
struct Reply {
	#[serde(default)]
	error: Option<String>,
	#[serde(default)]
	result: Option<Box<RawValue>>,
}

pub(crate) fn call<T>(channel: &dyn Channel, action: &str, params: &Value) -> Result<T, Error>
where
	T: DeserializeOwned,
{
	let request = json!({"action": action, "version": VERSION, "params": params});
	let line = channel.exchange(&request.to_string())?;
	let reply: Reply =
		serde_json::from_str(&line).map_err(|error| Error::decode_line(&error, &line))?;
	if let Some(message) = reply.error {
		return Err(Error::Anki(message));
	}
	let text = reply.result.as_deref().map_or("null", RawValue::get);
	serde_json::from_str(text).map_err(|error| Error::decode(&error))
}

pub(crate) fn call_unit(channel: &dyn Channel, action: &str, params: &Value) -> Result<(), Error> {
	call::<Value>(channel, action, params).map(drop)
}
