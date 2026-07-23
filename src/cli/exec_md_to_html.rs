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
	let content = read_to_string(&md_path)?;

	let mut options = pulldown_cmark::Options::empty();
	options.insert(pulldown_cmark::Options::ENABLE_TABLES);
	options.insert(pulldown_cmark::Options::ENABLE_FOOTNOTES);
	options.insert(pulldown_cmark::Options::ENABLE_STRIKETHROUGH);
	options.insert(pulldown_cmark::Options::ENABLE_TASKLISTS);
	options.insert(pulldown_cmark::Options::ENABLE_SMART_PUNCTUATION);

	let parser = pulldown_cmark::Parser::new_ext(&content, options);

	let mut html_output = html_frame_top()?;
	pulldown_cmark::html::push_html(&mut html_output, parser);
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
