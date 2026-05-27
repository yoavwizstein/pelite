use std::os::unix::io::RawFd;
use std::{io, mem, ptr, slice};

use crate::util::AlignTo;

/// Memory mapped file.
pub struct FileMap {
	ptr: *mut libc::c_void,
	size: usize,
}
impl FileMap {
	/// Construct a FileMap from a raw file descriptor.
	///
	/// # Safety
	/// Assumes that a valid open file descriptor is provided. The descriptor is
	/// not owned by the returned FileMap.
	pub unsafe fn from_raw_fd(fd: RawFd) -> io::Result<FileMap> {
		let size = {
			let mut stat = mem::MaybeUninit::uninit();
			if libc::fstat(fd, stat.as_mut_ptr()) < 0 {
				return Err(io::Error::last_os_error());
			}
			let stat = stat.assume_init();
			let page_size = libc::sysconf(libc::_SC_PAGE_SIZE) as usize;
			(stat.st_size as usize).align_to(page_size)
		};

		let ptr = libc::mmap(ptr::null_mut(), size as libc::size_t, libc::PROT_READ, libc::MAP_PRIVATE, fd, 0);
		if ptr == libc::MAP_FAILED {
			Err(io::Error::last_os_error())
		}
		else {
			Ok(FileMap { ptr, size })
		}
	}
}
impl Drop for FileMap {
	fn drop(&mut self) {
		unsafe {
			let _result = libc::munmap(self.ptr, self.size as libc::size_t);
			debug_assert_eq!(_result, 0, "unable to munmap: {}", io::Error::last_os_error());
		}
	}
}
impl AsRef<[u8]> for FileMap {
	fn as_ref(&self) -> &[u8] {
		unsafe { slice::from_raw_parts(self.ptr as *const _, self.size) }
	}
}
