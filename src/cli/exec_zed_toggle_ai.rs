use crate::Result;
use crate::support::jsons;
use simple_fs::SPath;
use std::fs;

pub fn exec_command() -> Result<()> {
	let home = home::home_dir().ok_or("Could not find home directory")?;
	let settings_path = SPath::from_std_path(home)?.join(".config/zed/settings.json");

	if !settings_path.exists() {
		return Err(crate::Error::custom(format!(
			"Zed settings file not found at: {settings_path}"
		)));
	}

	let content = simple_fs::read_to_string(&settings_path)?;
	let new_content = jsons::toggle_bool_text_mode(&content, &["disable_ai"])?;

	fs::write(settings_path.std_path(), new_content)?;

	println!("Zed AI toggled.");

	Ok(())
}
