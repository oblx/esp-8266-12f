use std::env;
use std::path::PathBuf;

fn main() {
	let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
	println!("cargo:rustc-link-search=native={}/vendor/sdk-libs", manifest.display());
	println!("cargo:rustc-link-search=native={}/link", manifest.display());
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
