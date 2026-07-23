use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
	let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
	println!("cargo:rustc-link-search=native={}/lib", manifest.display());
	println!("cargo:rustc-link-search=native={}/ld", manifest.display());
	// Compile custom startup code (cache enable before irom0)
	let out_dir = env::var("OUT_DIR").unwrap();
	let gcc = env::var("HOME").map(|h| format!("{h}/esp/xtensa-lx106-elf/bin/xtensa-lx106-elf-gcc")).unwrap();
	let src = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("src/start.S");
	let obj = PathBuf::from(&out_dir).join("start.o");
	Command::new(&gcc)
		.args(&["-c", "-mtext-section-literals", "-o"])
		.arg(&obj)
		.arg(&src)
		.status()
		.expect("failed to compile start.S");
	println!("cargo:rustc-link-search=native={}", out_dir);
	println!("cargo:rustc-link-arg={}/start.o", out_dir);
	// SDK libraries with circular deps — pass as raw args for group ordering
	println!("cargo:rustc-link-arg=-Wl,--start-group");
	println!("cargo:rustc-link-arg=-lmain");
	println!("cargo:rustc-link-arg=-lnet80211");
	println!("cargo:rustc-link-arg=-lwpa");
	println!("cargo:rustc-link-arg=-llwip");
	println!("cargo:rustc-link-arg=-lpp");
	println!("cargo:rustc-link-arg=-lphy");
	println!("cargo:rustc-link-arg=-ldriver");
	println!("cargo:rustc-link-arg=-lcrypto");
	println!("cargo:rustc-link-arg=-lgcc");
	println!("cargo:rustc-link-arg=-lc");
	println!("cargo:rustc-link-arg=-Wl,--end-group");
}
