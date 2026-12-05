use anki::Error;

use crate::collection::FakeCollection;

pub(crate) fn bridge_down() -> Error {
	Error::Bridge(FakeCollection::BRIDGE_DOWN.to_owned())
}
