use crate::Result;
use crate::cli::cmd::SaveClipboardImageArgs;
use crate::support::{clipboard, zed};
use lazy_regex::regex;
use simple_fs::{SPath, list_files};

pub fn exec_command(args: SaveClipboardImageArgs) -> Result<()> {
	zed::touch_tasks_json()?;

	let dir = SPath::new(args.dir);
	if !dir.exists() {
		return Err(format!("Directory does not exist: {dir}").into());
	}

	let target_dir = if args.workbench_data
		&& dir
			.std_path()
			.parent()
			.is_some_and(|parent| parent.file_name().is_some_and(|name| name == ".workbench"))
	{
		let data_dir = dir.join("data");
		if data_dir.exists() { data_dir } else { dir }
	} else {
		dir
	};

	let re = regex!(r"^image-(\d+)\.png$");
	let mut max_idx = 0;

	// -- Find max index
	let files = list_files(&target_dir, Some(&["image-*.png"]), None)?;
	for file in files {
		if let Some(caps) = re.captures(file.name())
			&& let Ok(idx) = caps[1].parse::<u32>()
			&& idx > max_idx
		{
			max_idx = idx;
		}
	}

	// -- Save image
	let next_idx = max_idx + 1;
	let file_name = format!("image-{:02}.png", next_idx);
	let dest_path = target_dir.join(&file_name);

	clipboard::save_to_png_image(&dest_path)?;

	if args.copy_md_ref {
		let md_ref = format!("![IMAGE]({file_name})");
		clipboard::set_text(md_ref)?;
		println!("Markdown reference copied to clipboard: {file_name}");
	}

	println!("Image saved to: {dest_path}");

	Ok(())
}
