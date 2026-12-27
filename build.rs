use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=installer/Hikari.ico");
    fs::copy("installer/Hikari.ico", dir.join("hikari.ico")).unwrap();
    let version = env!("CARGO_PKG_VERSION");
    let numbers = version.split('-').next().unwrap().replace('.', ",");
    fs::write(
        dir.join("hikari.rc"),
        r#"1 ICON "hikari.ico"
1 VERSIONINFO
FILEVERSION @numbers@,0
PRODUCTVERSION @numbers@,0
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
 BLOCK "040904b0"
 BEGIN
 VALUE "FileDescription", "Hikari brightness control"
 VALUE "ProductName", "Hikari"
 VALUE "OriginalFilename", "Hikari.exe"
 VALUE "ProductVersion", "@version@"
 VALUE "FileVersion", "@version@"
 END
 END
 BLOCK "VarFileInfo"
 BEGIN
 VALUE "Translation", 0x409, 1200
 END
END"#
            .replace("@numbers@", &numbers)
            .replace("@version@", version),
    )
    .unwrap();
    let msvc = env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc";
    let mut cmd = if msvc {
        Command::new("rc.exe")
    } else {
        Command::new(env::var("WINDRES").unwrap_or("x86_64-w64-mingw32-windres".into()))
    };
    if msvc {
        cmd.args(["/nologo", "/fohikari.res", "hikari.rc"]);
    } else {
        cmd.args(["-i", "hikari.rc", "-O", "coff", "-o", "hikari.o"]);
    }
    assert!(cmd.current_dir(&dir).status().unwrap().success());
    println!(
        "cargo:rustc-link-arg={}",
        dir.join(if msvc { "hikari.res" } else { "hikari.o" })
            .display()
    );
}
