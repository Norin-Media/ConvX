use crate::run;
use std::{io, path::Path, process::Command};

// The caller has verified the catalog signature, archive size and SHA-256.
// Always install into a fresh staging directory, never system-wide.
#[cfg(windows)]
pub fn unpack(archive: &Path, stage: &Path) -> io::Result<()> {
    let windows = std::env::var_os("SystemRoot")
        .ok_or_else(|| io::Error::other("Windows system directory unavailable"))?;
    let mut cmd = Command::new(Path::new(&windows).join("System32/tar.exe"));
    cmd.arg("-xf").arg(archive);
    run(cmd, stage)
}

#[cfg(target_os = "linux")]
pub fn unpack(archive: &Path, stage: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let app = stage.join("Inkscape.AppImage");
    std::fs::copy(archive, &app)?;
    std::fs::set_permissions(&app, std::fs::Permissions::from_mode(0o700))?;
    let mut cmd = Command::new(&app);
    cmd.arg("--appimage-extract")
        .stdout(std::process::Stdio::null());
    run(cmd, stage)?;
    std::fs::remove_file(app)
}

#[cfg(target_os = "macos")]
pub fn unpack(archive: &Path, stage: &Path) -> io::Result<()> {
    let mount = tempfile::tempdir()?;
    let image = stage.join("Inkscape.dmg");
    std::fs::copy(archive, &image)?;
    let mut attach = Command::new("/usr/bin/hdiutil");
    attach
        .args([
            "attach",
            "-readonly",
            "-nobrowse",
            "-noautoopen",
            "-mountpoint",
        ])
        .arg(mount.path())
        .arg(&image);
    run(attach, stage)?;
    let mut copy = Command::new("/usr/bin/ditto");
    copy.arg(mount.path().join("Inkscape.app"))
        .arg(stage.join("Inkscape.app"));
    let result = run(copy, stage);
    let mut detach = Command::new("/usr/bin/hdiutil");
    detach.arg("detach").arg(mount.path());
    run(detach, stage)?;
    result?;
    std::fs::remove_file(image)
}

pub fn export(cmd: &mut Command, dir: &Path, input: &Path, target: &str) {
    // The Linux 1.4.4 AppImage bundles Python 3.8. Its default DXF 12
    // extension requires newer Python syntax. Select the DXF 14 exporter.
    if target == "dxf" && cfg!(target_os = "linux") {
        cmd.arg("--export-extension=org.ekips.output.dxf_outlines");
    }
    cmd.env("INKSCAPE_PROFILE_DIR", dir.join("profile"))
        .arg(input.file_name().unwrap())
        .arg(format!("--export-filename=result.{target}"));
}
