/*!
Team Fortress 2
===============
*/

mod classes;
mod cvars;
mod interfaces;

//----------------------------------------------------------------

use std::fs::File;
use std::path::Path;
use std::{env, io};

use pelite::pe32::PeFile;

fn open(base_path: &Path, dll_file: &str) -> io::Result<(File, pelite::FileMap)> {
	let file = File::open(base_path.join(dll_file))?;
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

#[rustfmt::skip]
fn main() {
	// Get the tf2 folder
	let tf2_path_buffer;
	let tf2_path = {
		let mut args = env::args_os();
		args.next();
		tf2_path_buffer = args.next();
		tf2_path_buffer.as_ref()
			.map(Path::new)
			.unwrap_or(Path::new(r"C:\Program Files (x86)\Steam\steamapps\common\Team Fortress 2"))
	};

	// Start by opening relevant tf2 binaries; keep file handles alive for the mappings' lifetime
	let (_engine_file_h,         engine_dll)         = open(tf2_path, "bin/engine.dll").unwrap();
	let (_inputsystem_file_h,    inputsystem_dll)    = open(tf2_path, "bin/inputsystem.dll").unwrap();
	let (_materialsystem_file_h, materialsystem_dll) = open(tf2_path, "bin/materialsystem.dll").unwrap();
	let (_shaderapidx9_file_h,   shaderapidx9_dll)   = open(tf2_path, "bin/shaderapidx9.dll").unwrap();
	let (_vgui2_file_h,          vgui2_dll)          = open(tf2_path, "bin/vgui2.dll").unwrap();
	let (_vguimatsurface_file_h, vguimatsurface_dll) = open(tf2_path, "bin/vguimatsurface.dll").unwrap();
	let (_vphysics_file_h,       vphysics_dll)       = open(tf2_path, "bin/vphysics.dll").unwrap();
	let (_vstdlib_file_h,        vstdlib_dll)        = open(tf2_path, "bin/vstdlib.dll").unwrap();
	let (_client_file_h,         client_dll)         = open(tf2_path, "tf/bin/client.dll").unwrap();
	let (_server_file_h,         server_dll)         = open(tf2_path, "tf/bin/server.dll").unwrap();

	// Interpret them as 32-bit PeFiles
	let engine_file         = PeFile::from_bytes(&engine_dll).unwrap();
	let inputsystem_file    = PeFile::from_bytes(&inputsystem_dll).unwrap();
	let materialsystem_file = PeFile::from_bytes(&materialsystem_dll).unwrap();
	let shaderapidx9_file   = PeFile::from_bytes(&shaderapidx9_dll).unwrap();
	let vgui2_file          = PeFile::from_bytes(&vgui2_dll).unwrap();
	let vguimatsurface_file = PeFile::from_bytes(&vguimatsurface_dll).unwrap();
	let vphysics_file       = PeFile::from_bytes(&vphysics_dll).unwrap();
	let vstdlib_file        = PeFile::from_bytes(&vstdlib_dll).unwrap();
	let client_file         = PeFile::from_bytes(&client_dll).unwrap();
	let server_file         = PeFile::from_bytes(&server_dll).unwrap();

	interfaces::print(engine_file);
	interfaces::print(inputsystem_file);
	interfaces::print(materialsystem_file);
	interfaces::print(shaderapidx9_file);
	interfaces::print(vgui2_file);
	interfaces::print(vguimatsurface_file);
	interfaces::print(vphysics_file);
	interfaces::print(vstdlib_file);
	interfaces::print(client_file);
	interfaces::print(server_file);

	classes::print(client_file);

	cvars::print(engine_file);
	cvars::print(client_file);
	cvars::print(server_file);
}
