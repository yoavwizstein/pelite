/*!
Gets the hash of the import library.

References:

* https://github.com/erocarrera/pefile/blob/4c57c1443bb504281dcc00e1ddec9d62c5e39b35/pefile.py#L3824
* https://www.fireeye.com/blog/threat-research/2014/01/tracking-malware-import-hashing.html
*/

use std::collections::hash_map::DefaultHasher;
use std::env;
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::io;
use std::path::Path;

fn main() {
	let mut args = env::args_os();
	if let (Some(_), Some(path), None) = (args.next(), args.next(), args.next()) {
		match open_file_map(&path) {
			Ok((_file, file_map)) => {
				let result = imphash(file_map.as_ref());
				match result {
					Ok(hash) => {
						println!("Import hash is {:016X} for {:?}.", hash, path);
					},
					Err(err) => {
						eprintln!("Error reading {:?} with {}.", path, err);
					},
				}
			},
			Err(err) => eprintln!("Error reading {:?} with {}.", path, err),
		};
	}
	else {
		println!("imphash <path.dll>\nGiven a path to a dll calculates a hash of the import table.");
	}
}

fn open_file_map<P: AsRef<Path>>(path: P) -> io::Result<(File, pelite::FileMap)> {
	let file = File::open(path)?;
	#[cfg(windows)]
	let map = {
		use std::os::windows::io::AsRawHandle;
		unsafe { pelite::FileMap::from_handle(file.as_raw_handle() as _, false)? }
	};
	#[cfg(unix)]
	let map = {
		use std::os::unix::io::AsRawFd;
		unsafe { pelite::FileMap::from_raw_fd(file.as_raw_fd())? }
	};
	Ok((file, map))
}

fn imphash(image: &[u8]) -> pelite::Result<u64> {
	let file = pelite::PeFile::from_bytes(image)?;
	let imports = match file.imports() {
		Ok(imports) => imports,
		Err(err) if err.is_null() => return Ok(0),
		Err(err) => return Err(err),
	};

	let mut h = DefaultHasher::new();

	for desc in imports {
		let dll_name = desc.dll_name()?;
		dll_name.hash(&mut h);
		for imp in desc.int()? {
			match imp {
				Ok(pelite::Import::ByName { hint: _, name }) => {
					name.hash(&mut h);
				},
				Ok(pelite::Import::ByOrdinal { ord }) => {
					ord.hash(&mut h);
				},
				Err(err) => {
					eprintln!("Error parsing import: {}", err);
				},
			}
		}
	}

	Ok(h.finish())
}
