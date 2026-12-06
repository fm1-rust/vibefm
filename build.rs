use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=sdk_layout.h");
    if env::var("TARGET").as_deref() != Ok("wasm32-unknown-unknown") {
        return;
    }
    for var in ["VIBE_SDK_DIR", "ZIG"] {
        println!("cargo::rerun-if-env-changed={var}");
    }
    let sdk = PathBuf::from(
        env::var_os("VIBE_SDK_DIR")
            .expect("set VIBE_SDK_DIR to the VIBE FM SDK checkout (see the vibefm README)"),
    )
    .join("sdk");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let zig = env::var_os("ZIG").unwrap_or_else(|| "zig".into());
    let invoke = |cmd: &mut Command| {
        let status = cmd
            .status()
            .unwrap_or_else(|err| panic!("could not run {cmd:?}: {err}"));
        assert!(status.success(), "{cmd:?} exited with {status}");
    };
    for dir in ["include", "src"] {
        println!("cargo::rerun-if-changed={}", sdk.join(dir).display());
    }
    let mut archive = Command::new(&zig);
    archive.args(["ar", "rcs"]).arg(out.join("libvibefm_sdk.a"));
    for name in ["vibe_sdk", "vibe_font"] {
        let object = out.join(format!("{name}.o"));
        invoke(
            Command::new(&zig)
                .args([
                    "cc",
                    "-target",
                    "wasm32-freestanding",
                    "-O2",
                    "-ffast-math",
                    "-fno-builtin-memset",
                    "-matomics",
                    "-mbulk-memory",
                ])
                .arg("-I")
                .arg(sdk.join("include"))
                .arg("-I")
                .arg(sdk.join("src"))
                .args(["-include", "sdk_layout.h"])
                .arg("-c")
                .arg(sdk.join("src").join(format!("{name}.c")))
                .arg("-o")
                .arg(&object),
        );
        archive.arg(object);
    }
    invoke(&mut archive);
    println!("cargo::rustc-link-search=native={}", out.display());
    // The host discovers exports by name, independent of references from Rust.
    println!("cargo::rustc-link-lib=static:+whole-archive=vibefm_sdk");
}
