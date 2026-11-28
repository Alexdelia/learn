use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use transport::Transport;

use crate::endpoint::URL;
use crate::error::Error;

const VERSION: u8 = 6;

#[derive(Deserialize)]
struct Reply {
	#[serde(default)]
	error: Option<String>,
	#[serde(default)]
	result: Value,
}

pub(crate) fn call<T>(transport: &dyn Transport, action: &str, params: &Value) -> Result<T, Error>
where
	T: DeserializeOwned,
{
	let request = json!({"action": action, "version": VERSION, "params": params});
	let body = transport
		.post_json(URL, &request.to_string())
		.map_err(Error::from_transport)?;
	let reply: Reply = serde_json::from_str(&body).map_err(|error| Error::decode(&error))?;
	if let Some(message) = reply.error {
		return Err(Error::Anki(message));
	}
	serde_json::from_value(reply.result).map_err(|error| Error::decode(&error))
}

pub(crate) fn call_unit(
	transport: &dyn Transport,
	action: &str,
	params: &Value,
) -> Result<(), Error> {
	call::<Value>(transport, action, params).map(drop)
}
