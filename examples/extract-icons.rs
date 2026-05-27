use std::env;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use pelite::{FileMap, PeFile};

const HELP_TEXT: &str = "\
EXTRACT-ICONS <BINARY> <DEST>

  BINARY -- Path to the binary to extract icons from.
  DEST   -- Destination folder to write the icons to.
";

fn main() {
	let mut args = env::args_os();
	let _ = args.next();

	match (args.next(), args.next(), args.next()) {
		(Some(bin), Some(dest), None) => {
			let (_file_handle, map) = open_file_map(&bin).expect("Error opening the binary");
			let file = PeFile::from_bytes(&map).expect("Error parsing the binary");
			let dest = PathBuf::from(dest);
			let resources = file.resources().expect("Error binary does not have resources");
			for (name, group) in resources.icons().filter_map(Result::ok) {
				// Write the ICO file
				let mut contents = Vec::new();
				group.write(&mut contents).unwrap();
				let path = dest.join(&format!("{}.ico", name));
				println!("{}", path.display());
				let _ = std::fs::write(&path, &contents);
			}
		},
		(None, _, _) => {
			eprintln!("{}", HELP_TEXT);
		},
		_ => {
			eprintln!("Expecting arguments `binary.dll` `destination`");
		},
	}
}

fn open_file_map<P: AsRef<Path>>(path: P) -> io::Result<(File, FileMap)> {
	let file = File::open(path)?;
	#[cfg(windows)]
	let map = {
		use std::os::windows::io::AsRawHandle;
		unsafe { FileMap::from_handle(file.as_raw_handle() as _, false)? }
	};
	#[cfg(unix)]
	let map = {
		use std::os::unix::io::AsRawFd;
		unsafe { FileMap::from_raw_fd(file.as_raw_fd())? }
	};
	Ok((file, map))
}
