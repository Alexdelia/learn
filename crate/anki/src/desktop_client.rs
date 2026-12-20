use serde_json::json;

use crate::client::Client;
use crate::desktop_file::{DesktopFile, DesktopRead, DesktopWrite};
use crate::envelope::{call, call_unit};
use crate::error::Error;

impl DesktopFile for Client<'_> {
	fn desktop_setting(&self, profile: &str) -> Result<DesktopRead, Error> {
		call(
			self.channel(),
			"getDesktopSetting",
			&json!({"profile": profile}),
		)
	}

	fn set_desktop_setting(&self, profile: &str, write: &DesktopWrite) -> Result<(), Error> {
		let params = json!({"profile": profile, "change": write.change, "base": write.base});
		call_unit(self.channel(), "setDesktopSetting", &params)
	}
}
