use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn run(name: &str, args: &[&str]) {
let status = Command::new(name).args(args).status().expect("build helper failed to run");
if !status.success() {
panic!("{} failed with status {:?}", name, status);
}
}

fn run_in(dir: &Path, name: &str, args: &[&str]) {
let status = Command::new(name).current_dir(dir).args(args).status().expect("build helper failed to run");
if !status.success() {
panic!("{} failed with status {:?}", name, status);
}
}

fn patch_lib(lib_name: &str, sdk_libs: &Path, out: &Path, renames: &[(&str, &str)], nop_syms: &[&str]) {
let vendor_lib = sdk_libs.join(lib_name);
let out_lib = out.join(lib_name);
let objs_dir = out.join(format!("{}_objs", lib_name.trim_end_matches(".a")));

let _ = std::fs::remove_dir_all(&objs_dir);
std::fs::create_dir_all(&objs_dir).unwrap();
std::fs::copy(&vendor_lib, &out_lib).unwrap();
run_in(&objs_dir, "xtensa-lx106-elf-ar", &["x", out_lib.to_str().unwrap()]);

for entry in std::fs::read_dir(&objs_dir).unwrap() {
let path = entry.unwrap().path();
if path.extension().and_then(|s| s.to_str()) != Some("o") {
continue;
}
let nm_output = String::from_utf8(
Command::new("xtensa-lx106-elf-nm").arg(&path).output().unwrap().stdout,
)
.unwrap();
for (old, new) in renames {
if nm_output.contains(&format!(" T {}\n", old)) || nm_output.contains(&format!(" T {}\r\n", old)) {
run(
"xtensa-lx106-elf-objcopy",
&["--redefine-sym", &format!("{}={}", old, new), path.to_str().unwrap()],
);
}
}
}

// No-op selected symbols at their entrypoints (movi.n a2,1; ret.n).
let nop_list = nop_syms.join(",");
let script = format!(
r#"
import os, re, subprocess
NOP = bytes([0x0c, 0x12, 0x0d, 0xf0])
SYMS = [s for s in "{nop}".split(",") if s]
for f in os.listdir("."):
    if not f.endswith(".o"):
        continue
    t = subprocess.run(["xtensa-lx106-elf-objdump", "-t", f], capture_output=True, text=True).stdout
    h = subprocess.run(["xtensa-lx106-elf-objdump", "-h", f], capture_output=True, text=True).stdout
    secmap = {{}}
    for line in h.splitlines():
        parts = line.split()
        if len(parts) >= 6 and parts[0].isdigit():
            try:
                secmap[parts[1]] = int(parts[5], 16)
            except ValueError:
                pass
    for sym in SYMS:
        pat = r"([0-9a-fA-F]+)\s+\w+\s+\w+\s+(\S+)\s+\w+\s+(?:__real_)?" + re.escape(sym) + r"\b"
        m = re.search(pat, t)
        if not m:
            continue
        off = int(m.group(1), 16)
        sec_name = m.group(2)
        if sec_name not in secmap:
            sec_name = ".text." + sym
        if sec_name not in secmap:
            print("MISS", f, sym, hex(off), "sec", sec_name)
            continue
        abs_off = secmap[sec_name] + off
        with open(f, "r+b") as o:
            o.seek(abs_off)
            o.write(NOP)
        print("patched", f, sym, hex(abs_off))
"#,
nop = nop_list
);
run_in(&objs_dir, "python3", &["-c", &script]);

let _ = std::fs::remove_file(&out_lib);
let mut ar_args: Vec<String> = vec!["rcs".into(), out_lib.to_str().unwrap().into()];
for entry in std::fs::read_dir(&objs_dir).unwrap() {
let path = entry.unwrap().path();
if path.extension().and_then(|s| s.to_str()) == Some("o") {
ar_args.push(path.to_str().unwrap().into());
}
}
run_in(
&objs_dir,
"xtensa-lx106-elf-ar",
&ar_args.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
);
}

fn main() {
let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
let out = PathBuf::from(env::var("OUT_DIR").unwrap());
let sdk_libs = manifest.join("vendor/sdk-libs");

patch_lib(
"libdriver.a",
&sdk_libs,
&out,
&[("call_user_start1", "__real_call_user_start1")],
&[],
);

patch_lib(
"libmain.a",
&sdk_libs,
&out,
&[
("system_partition_table_regist", "__real_system_partition_table_regist"),
("system_param_load", "__real_system_param_load"),
("system_param_save_with_protect", "__real_system_param_save_with_protect"),
("wifi_param_save_protect_with_check", "__real_wifi_param_save_protect_with_check"),
("system_get_flash_size_map", "__real_system_get_flash_size_map"),
],
&[
"wifi_param_save_protect_with_check",
"system_param_save_with_protect",
"system_param_load",
"Cache_Read_Enable_New",
],
);

// fix_cache_bug lives in libphy and disables IROM cache while running from IROM.
patch_lib(
"libphy.a",
&sdk_libs,
&out,
&[],
&["fix_cache_bug"],
);

// Copy all unpatched vendor libs to OUT_DIR so linker only finds our versions.
for entry in std::fs::read_dir(&sdk_libs).unwrap() {
    let path = entry.unwrap().path();
    if path.extension().and_then(|s| s.to_str()) == Some("a") {
        let name = path.file_name().unwrap();
        let dest = out.join(name);
        if !dest.exists() {
            std::fs::copy(&path, &dest).unwrap();
        }
    }
}
println!("cargo:rustc-link-search=native={}", out.display());
println!("cargo:rustc-link-search=native={}/link", manifest.display());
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
