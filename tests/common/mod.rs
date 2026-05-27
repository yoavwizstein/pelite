//! Shared helpers for the integration tests.
//!
//! The library exposes only `FileMap::from_handle` / `from_raw_fd`, so tests
//! must open the file themselves and keep it alive for the mapping's lifetime.

#![allow(dead_code)]

use std::fs::File;
use std::io;
use std::path::Path;

use pelite::FileMap;

/// Opens `path` and maps it into memory.
///
/// The returned `File` must outlive the `FileMap`: on Unix the mapping does
/// not own the fd, and keeping the handle around on Windows is harmless.
pub fn open_file_map<P: AsRef<Path>>(path: P) -> io::Result<(File, FileMap)> {
	let file = File::open(path)?;
	let map = unsafe { map_file(&file)? };
	Ok((file, map))
}

#[cfg(windows)]
unsafe fn map_file(file: &File) -> io::Result<FileMap> {
	use std::os::windows::io::AsRawHandle;
	FileMap::from_handle(file.as_raw_handle() as _, false)
}

#[cfg(unix)]
unsafe fn map_file(file: &File) -> io::Result<FileMap> {
	use std::os::unix::io::AsRawFd;
	FileMap::from_raw_fd(file.as_raw_fd())
}
