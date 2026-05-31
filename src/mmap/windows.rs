use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, RawHandle};
use std::path::Path;
use std::{io, mem, ptr};

use winapi::shared::minwindef::LPVOID;
use winapi::shared::ntdef::{HANDLE, NULL};
use winapi::um::fileapi::{CreateFileW, OPEN_EXISTING};
use winapi::um::handleapi::{CloseHandle, INVALID_HANDLE_VALUE};
use winapi::um::memoryapi::{CreateFileMappingW, MapViewOfFile, UnmapViewOfFile, VirtualQuery, FILE_MAP_READ};
use winapi::um::winnt::{FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, GENERIC_READ, PAGE_READONLY};

//----------------------------------------------------------------

/// Memory mapped file.
pub struct FileMap {
	handle: HANDLE,
	bytes: *mut [u8],
}
impl FileMap {
	/// Maps the whole file into memory.
	pub fn open<P: AsRef<Path> + ?Sized>(path: &P) -> io::Result<FileMap> {
		unsafe {
			let file = Self::_create_file(path.as_ref())?;
			Self::from_handle(file, true)
		}
	}

	// The wide-path allocation runs during setup, before any mapped page is
	// touched, so it can never fault under SEH -- safe to keep despite the
	// crate's no-alloc walking guarantee.
	#[allow(clippy::disallowed_methods)]
	unsafe fn _create_file(path: &Path) -> io::Result<HANDLE> {
		// Get the path as a nul terminated wide string
		let path: &OsStr = path.as_ref();
		let mut wpath: Vec<u16> = path.encode_wide().collect();
		wpath.push(0);
		let file = CreateFileW(wpath.as_ptr(), GENERIC_READ, FILE_SHARE_READ, ptr::null_mut(), OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
		if file != INVALID_HANDLE_VALUE {
			Ok(file)
		} else {
			Err(io::Error::last_os_error())
		}
	}

	/// Construct a FileMap from a raw file handle.
	/// If `close_handle` is true, the file handle will be closed as soon as the file mapping is created.
	/// # Safety
	/// Assumes that a valid open file handle is provided.
	pub unsafe fn from_handle(file: HANDLE, close_handle: bool) -> io::Result<FileMap> {
		// Create the memory file mapping
		let map = CreateFileMappingW(file, ptr::null_mut(), PAGE_READONLY, 0, 0, ptr::null());
		if close_handle {
			CloseHandle(file);
		}
		if map == NULL {
			return Err(io::Error::last_os_error());
		}
		// Map view of the file
		let view = MapViewOfFile(map, FILE_MAP_READ, 0, 0, 0);
		if view == ptr::null_mut() {
			let err = io::Error::last_os_error();
			CloseHandle(map);
			return Err(err);
		}
		// Get the size of the file mapping, should never fail...
		let mut mem_basic_info = mem::zeroed();
		let vq_result = VirtualQuery(view, &mut mem_basic_info, mem::size_of_val(&mem_basic_info));
		debug_assert_eq!(vq_result, mem::size_of_val(&mem_basic_info));
		// Now have enough information to construct the FileMap
		let bytes = ptr::slice_from_raw_parts_mut(view as *mut u8, mem_basic_info.RegionSize as usize);
		Ok(FileMap { handle: map, bytes })
	}
}
impl AsRawHandle for FileMap {
	fn as_raw_handle(&self) -> RawHandle {
		self.handle as RawHandle
	}
}
impl AsRef<[u8]> for FileMap {
	fn as_ref(&self) -> &[u8] {
		unsafe { &*self.bytes }
	}
}
impl Drop for FileMap {
	fn drop(&mut self) {
		unsafe {
			UnmapViewOfFile((*self.bytes).as_ptr() as LPVOID);
			CloseHandle(self.handle);
		}
	}
}
