use crate::Result;
use crate::cli::cmd::MdToHtmlArgs;
use crate::support::zed;
use simple_fs::{SPath, read_to_string};
use std::fs;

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

	let mut html_output = String::new();
	pulldown_cmark::html::push_html(&mut html_output, parser);

	let html_path = md_path.ensure_extension("html");
	fs::write(html_path.std_path(), html_output)?;

	println!("Converted {md_path} to {html_path}");

	Ok(())
}
