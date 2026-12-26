//! Embeds the icon, the version and the manifest in an executable. The build scripts share it.

use std::path::PathBuf;
use std::process::Command;
use std::{env, fs};

/// The name and description of a program, and the rights it asks for.
pub struct Program {
    pub file: &'static str,
    pub description: &'static str,
    /// `asInvoker` or `requireAdministrator`.
    pub level: &'static str,
}

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly manifestVersion="1.0" xmlns="urn:schemas-microsoft-com:asm.v1" xmlns:asmv3="urn:schemas-microsoft-com:asm.v3">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="{level}" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <maxversiontested Id="10.0.26100.0"/>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <asmv3:application>
    <asmv3:windowsSettings>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
      <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
    </asmv3:windowsSettings>
  </asmv3:application>
</assembly>
"#;

pub fn embed(program: &Program) {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../resource.rs");
    println!("cargo:rerun-if-changed=../../assets/cleanest.ico");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let icon = root.join("../../assets/cleanest.ico");
    fs::copy(icon, out.join("cleanest.ico")).unwrap();
    let manifest = MANIFEST.replace("{level}", program.level);
    fs::write(out.join("cleanest.manifest"), manifest).unwrap();
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let numbers = version.replace('.', ",");
    let Program { file, description, .. } = program;
    let script = format!(
        r#"1 ICON "cleanest.ico"
1 24 "cleanest.manifest"
1 VERSIONINFO
FILEVERSION {numbers},0
PRODUCTVERSION {numbers},0
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "CompanyName", "MEGACOSMOS"
      VALUE "FileDescription", "{description}"
      VALUE "FileVersion", "{version}"
      VALUE "ProductName", "Cleanest"
      VALUE "ProductVersion", "{version}"
      VALUE "LegalCopyright", "Apache License 2.0"
      VALUE "OriginalFilename", "{file}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    );
    fs::write(out.join("cleanest.rc"), script).unwrap();

    // Relative paths keep both compilers happy with accents in the project folder.
    let (tool, args, output) = if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        (
            "rc.exe",
            ["/nologo", "/fo", "cleanest.res", "cleanest.rc"],
            "cleanest.res",
        )
    } else {
        (
            "windres",
            ["-O", "coff", "cleanest.rc", "cleanest.o"],
            "cleanest.o",
        )
    };
    match Command::new(tool).args(args).current_dir(&out).status() {
        Ok(status) if status.success() => {
            println!("cargo:rustc-link-arg-bins={}", out.join(output).display());
        }
        // Everything still works without it, just with a generic icon.
        result => println!("cargo:warning={tool} could not embed the icon: {result:?}"),
    }
}
