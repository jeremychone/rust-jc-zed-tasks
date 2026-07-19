use crate::Result;
use crate::cli::cmd::{CliCmd, CliSubCmd};
use crate::cli::{exec_md_to_html, exec_save_clipboard_image, exec_toggle, exec_tmux_run_aip, exec_zed_toggle_ai};
use clap::Parser as _;

// region:    --- Exec Handlers

pub fn execute() -> Result<()> {
	let cli_cmd = CliCmd::parse();

	match cli_cmd.command {
		CliSubCmd::TmuxRunAip(args) => exec_tmux_run_aip::exec_command(args)?,
		CliSubCmd::ZedToggleAi => exec_zed_toggle_ai::exec_command()?,
		CliSubCmd::ToggleProfile(args) => exec_toggle::exec_command(args)?,
		CliSubCmd::SaveClipboardImage(args) => exec_save_clipboard_image::exec_command(args)?,
		CliSubCmd::MdToHtml(args) => exec_md_to_html::exec_command(args)?,
	}

	Ok(())
}

// endregion: --- Exec Handlers
