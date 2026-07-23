use crate::Result;
use crate::cli::cmd::MdToHtmlArgs;
use crate::support::zed;
use simple_fs::{SPath, home_dir, read_to_string};
use std::fs;

const HEAD_TEMPLATE_PATH: &str = ".config/jc-zed-tasks/md/head-tmpl.txt";

const HTML_FRAME_BOTTOM: &str = r#"</body>
</html>
"#;

pub fn exec_command(args: MdToHtmlArgs) -> Result<()> {
	zed::touch_tasks_json()?;

	let md_path = SPath::new(args.file);
	let md_content = read_to_string(&md_path)?;

	let html_content = htmlr::md_to_html(&md_content, None)?;

	let mut html_output = html_frame_top()?;
	html_output.push_str(&html_content);
	html_output.push_str(HTML_FRAME_BOTTOM);

	let html_path = md_path.ensure_extension("html");

	let html_output = htmlr::pretty(
		&html_output,
		htmlr::PrettyOptions {
			ident: 2,
			wrap: Some(80),
		},
	);

	fs::write(html_path.std_path(), html_output)?;

	println!("Converted {md_path} to {html_path}");

	Ok(())
}

// region:    --- Support

fn html_frame_top() -> Result<String> {
	let head_template_path = home_dir()?.join(HEAD_TEMPLATE_PATH);
	let head_template = match fs::read_to_string(head_template_path.std_path()) {
		Ok(content) => content,
		Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
		Err(error) => return Err(error.into()),
	};

	Ok(format!(
		r#"<!DOCTYPE html>
 <html lang="en">
 <head>
 	<meta charset="utf-8">
	<meta content="width=device-width, initial-scale=1" name="viewport">
	{head_template}
 </head>
 <body>
 "#
	))
}

// endregion: --- Support
