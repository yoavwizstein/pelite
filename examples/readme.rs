/*!
The code from the readme, try me out with `cargo run --example readme`.
 */

use std::fs::File;
use std::io;
use std::path::Path;

use pelite::pe64::{Pe, PeFile};
use pelite::FileMap;

fn main() {
	// Load the desired file into memory; keep the file alive for the mapping
	let (_file, file_map) = open_file_map("demo/Demo64.dll").unwrap();
	// Process the image file
	dll_deps(file_map.as_ref()).unwrap();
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

fn dll_deps(image: &[u8]) -> pelite::Result<()> {
	// Interpret the bytes as a PE32+ executable
	let file = PeFile::from_bytes(image)?;

	// Let's read the DLL dependencies
	let imports = file.imports()?;
	for desc in imports {
		// Get the DLL name being imported from
		let dll_name = desc.dll_name()?;
		// Get the number of imports for this dll
		let iat = desc.iat()?;
		println!("imported {} functions from {}", iat.len(), dll_name);
	}

	Ok(())
}
