/// What the installer puts in the folder of Cleanest. The uninstaller goes last, so that it is still
/// there if it cannot remove the others.
pub const FILES: [&str; 6] = [
    "cleanest.exe",
    "cleanest-cli.exe",
    "LICENSE",
    "NOTICE",
    "THIRD-PARTY.txt",
    "uninstall.exe",
];
