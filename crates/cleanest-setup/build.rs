//! Puts the files of `CLEANEST_PAYLOAD` in the executable, which makes it the installer. Without
//! them it is the uninstaller.

#[path = "src/files.rs"]
mod files;
#[path = "../resource.rs"]
mod resource;

use std::env;
use std::fmt::Write;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=src/files.rs");
    println!("cargo:rerun-if-env-changed=CLEANEST_PAYLOAD");
    let payload = env::var_os("CLEANEST_PAYLOAD").map(PathBuf::from);
    let mut list = String::from("pub static PAYLOAD: &[(&str, &[u8])] = &[");
    if let Some(folder) = &payload {
        for name in files::FILES {
            let path = folder.join(name);
            println!("cargo:rerun-if-changed={}", path.display());
            write!(list, "({name:?}, include_bytes!({path:?})),").unwrap();
        }
    }
    list += "];";
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    std::fs::write(out.join("payload.rs"), list).unwrap();

    // It runs as administrator from wherever it was downloaded to, so Windows must not look there for
    // the libraries it needs. The value is LOAD_LIBRARY_SEARCH_SYSTEM32.
    let flag = if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        "/DEPENDENTLOADFLAG:0x800"
    } else {
        "-Wl,-Xlink=-dependentloadflag:0x800"
    };
    println!("cargo:rustc-link-arg-bins={flag}");

    let (file, description) = if payload.is_some() {
        ("Cleanest-Setup.exe", "Cleanest Setup")
    } else {
        ("uninstall.exe", "Cleanest Uninstaller")
    };
    resource::embed(&resource::Program {
        file,
        description,
        level: "requireAdministrator",
    });
}
