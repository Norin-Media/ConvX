use super::{program, root, RULES};
use reqwest::blocking::Client;
use ring::signature;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
static CANCEL: AtomicBool = AtomicBool::new(false);
#[derive(Deserialize)]
struct Signed {
    data: String,
    signature: String,
}
#[derive(Deserialize)]
struct Catalog {
    platform: String,
    revision: u32,
    packages: Vec<Package>,
}
#[derive(Deserialize, Serialize, Clone)]
struct Package {
    id: String,
    version: String,
    revision: u32,
    size: u64,
    sha: String,
    url: String,
    kind: String,
}
#[derive(Serialize)]
pub struct Status {
    id: String,
    version: String,
    size: u64,
    installed: Option<String>,
    disk: u64,
    cached: bool,
    partial: u64,
    bundled: bool,
    update: bool,
}
#[cfg(all(windows, target_arch = "x86_64"))]
const BUILTIN: &str = include_str!("../catalog/windows-x64.json");
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const BUILTIN: &str = include_str!("../catalog/linux-x64.json");
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
const BUILTIN: &str = include_str!("../catalog/macos-arm64.json");
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
const BUILTIN: &str = include_str!("../catalog/macos-x64.json");
#[cfg(not(any(
    target_os = "macos",
    all(any(windows, target_os = "linux"), target_arch = "x86_64")
)))]
const BUILTIN: &str = "";
fn platform() -> String {
    format!(
        "{}-{}",
        std::env::consts::OS,
        if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "x64"
        }
    )
}
fn valid_id(id: &str) -> bool {
    RULES.iter().any(|r| r.0 == id)
}
fn verify(raw: &str) -> Result<Catalog> {
    let signed: Signed = serde_json::from_str(raw)?;
    if signed.signature.len() != 128 || !signed.signature.is_ascii() {
        return Err("Invalid signature".into());
    }
    let mut bytes = [0u8; 64];
    for (i, b) in bytes.iter_mut().enumerate() {
        *b = u8::from_str_radix(&signed.signature[i * 2..i * 2 + 2], 16)?;
    }
    signature::UnparsedPublicKey::new(&signature::ED25519, include_bytes!("../catalog/public.key"))
        .verify(signed.data.as_bytes(), &bytes)
        .map_err(|_| "Invalid package signature")?;
    let c: Catalog = serde_json::from_str(&signed.data)?;
    if c.platform != platform() {
        return Err("Wrong platform".into());
    }
    let mut ids = std::collections::HashSet::new();
    for p in &c.packages {
        if !valid_id(&p.id)
            || !ids.insert(&p.id)
            || p.sha.len() != 64
            || !p.sha.bytes().all(|b| b.is_ascii_hexdigit())
            || !(if p.id == "inkscape" {
                p.kind == "inkscape"
                    && p.url
                        .starts_with("https://media.inkscape.org/dl/resources/file/")
            } else {
                p.url.starts_with("https://github.com/") && matches!(p.kind.as_str(), "tar" | "zip")
            })
            || p.size == 0
        {
            return Err("Invalid package".into());
        }
    }
    Ok(c)
}
fn catalog(dir: &Path) -> Result<Catalog> {
    let base = if BUILTIN.trim().is_empty() {
        Catalog {
            platform: platform(),
            revision: 0,
            packages: vec![],
        }
    } else {
        verify(BUILTIN)?
    };
    if let Ok(raw) = fs::read_to_string(dir.join("catalog.json")) {
        if let Ok(new) = verify(&raw) {
            if new.revision > base.revision {
                return Ok(new);
            }
        }
    }
    Ok(base)
}
pub fn store(app: &AppHandle) -> Result<PathBuf> {
    let dir = app
        .path()
        .app_local_data_dir()?
        .join("packages")
        .join(platform());
    fs::create_dir_all(&dir)?;
    Ok(dir)
}
fn present(path: &Path, id: &str) -> bool {
    if id == "pdf" {
        return ["pdftotext", "pdftoppm", "pdftops", "pdfinfo", "pdftocairo"]
            .iter()
            .all(|x| program(path, x).is_file());
    }
    program(path, id).is_file()
}
fn active(dir: &Path, id: &str) -> Option<(PathBuf, Package)> {
    if !valid_id(id) {
        return None;
    }
    let p: Package =
        serde_json::from_slice(&fs::read(dir.join(format!("{id}.json"))).ok()?).ok()?;
    if p.id != id {
        return None;
    }
    let path = dir.join(format!("{id}-{}", p.revision));
    present(&path, id).then_some((path, p))
}
fn find(dir: &Path, offline: &Path, id: &str) -> Option<PathBuf> {
    active(dir, id)
        .map(|x| x.0)
        .or_else(|| present(offline, id).then(|| offline.to_owned()))
}
pub fn tool_dir(app: &AppHandle, id: &str) -> Option<PathBuf> {
    find(&store(app).ok()?, &root(app), id)
}
fn disk(path: &Path) -> u64 {
    if let Ok(m) = path.symlink_metadata() {
        if m.is_file() {
            return m.len();
        }
        if m.is_symlink() {
            return 0;
        }
    }
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| disk(&e.path()))
        .sum()
}
fn status(dir: &Path, offline: &Path) -> Result<Vec<Status>> {
    let mut result = Vec::new();
    let c = catalog(dir)?;
    for &(id, _, _) in RULES {
        if result.iter().any(|r: &Status| r.id == id) {
            continue;
        }
        let latest = c.packages.iter().find(|p| p.id == id);
        let local = active(dir, id);
        let bundled = present(offline, id);
        if !bundled && local.is_none() && latest.is_none() {
            continue;
        }
        result.push(Status {
            id: id.into(),
            version: latest.map(|p| p.version.clone()).unwrap_or_default(),
            size: latest.map_or(0, |p| p.size),
            bundled: bundled && local.is_none(),
            installed: local
                .as_ref()
                .map(|(_, p)| p.version.clone())
                .or_else(|| bundled.then(String::new)),
            cached: latest.is_some_and(|p| dir.join(format!("{}.part", p.sha)).is_file()),
            partial: latest
                .and_then(|p| {
                    dir.join(format!("{}.part", p.sha))
                        .metadata()
                        .ok()
                        .map(|m| m.len().min(p.size))
                })
                .unwrap_or(0),
            disk: local.as_ref().map_or(0, |(path, _)| disk(path)),
            update: local
                .as_ref()
                .is_some_and(|(_, old)| latest.is_some_and(|p| p.revision > old.revision)),
        });
    }
    Ok(result)
}
fn client() -> Result<Client> {
    Ok(Client::builder()
        .https_only(true)
        .user_agent("Norin-Media-ConvX")
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(1800))
        .build()?)
}
fn atomic(dir: &Path, name: &str, bytes: &[u8]) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(dir.join(name))?;
    Ok(())
}
fn refresh(dir: &Path) -> Result<()> {
    let old = catalog(dir)?;
    let url = format!(
        "https://raw.githubusercontent.com/Norin-Media/ConvX-Engines/main/catalog/v2/{}.json",
        platform()
    );
    let mut raw = String::new();
    client()?
        .get(url)
        .timeout(Duration::from_secs(30))
        .send()?
        .error_for_status()?
        .take(256 * 1024)
        .read_to_string(&mut raw)?;
    let new = verify(&raw)?;
    if new.revision < old.revision
        || old.packages.iter().any(|p| {
            !new.packages.iter().any(|n| {
                n.id == p.id
                    && (n.revision > p.revision || n.revision == p.revision && n.sha == p.sha)
            })
        })
    {
        return Err("Outdated catalog".into());
    }
    atomic(dir, "catalog.json", raw.as_bytes())
}
fn cancelled() -> Result<()> {
    if CANCEL.load(Ordering::Relaxed) {
        Err("Cancelled".into())
    } else {
        Ok(())
    }
}
fn download(p: &Package, path: &Path, progress: &dyn Fn(u64)) -> Result<()> {
    let mut start = path.metadata().map_or(0, |m| m.len());
    if start > p.size {
        fs::remove_file(path)?;
        start = 0
    }
    if start < p.size {
        let mut req = client()?.get(&p.url);
        if start > 0 {
            req = req.header("Range", format!("bytes={start}-"))
        }
        let mut response = req.send()?.error_for_status()?;
        match response.status().as_u16() {
            200 => start = 0,
            206 if response
                .headers()
                .get("Content-Range")
                .and_then(|v| v.to_str().ok())
                == Some(format!("bytes {start}-{}/{}", p.size - 1, p.size).as_str()) => {}
            _ => return Err("Invalid download range".into()),
        }
        let mut file = File::options()
            .create(true)
            .append(start > 0)
            .write(true)
            .truncate(start == 0)
            .open(path)?;
        let mut buffer = [0; 65536];
        let mut last = 0;
        loop {
            cancelled()?;
            let n = response.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            start += n as u64;
            if start > p.size {
                return Err("Invalid length".into());
            }
            file.write_all(&buffer[..n])?;
            if start - last >= 262144 || start == p.size {
                progress(start);
                last = start
            }
        }
        file.sync_all()?;
    }
    if start != p.size {
        return Err("Interrupted download".into());
    }
    let mut digest = Sha256::new();
    io::copy(&mut File::open(path)?, &mut digest)?;
    if format!("{:x}", digest.finalize()) != p.sha {
        fs::remove_file(path)?;
        return Err("SHA-256 mismatch".into());
    }
    Ok(())
}
fn unpack(p: &Package, path: &Path, tmp: &Path) -> Result<()> {
    if p.id == "inkscape" {
        crate::inkscape::unpack(path, tmp)?;
        if !present(tmp, &p.id) {
            return Err("Missing Inkscape CLI".into());
        }
        return Ok(());
    }
    // The verified LibreOffice.app contains framework symlinks. Preserve
    // the signed app layout with the macOS system archive utility.
    #[cfg(target_os = "macos")]
    if p.id == "office" && p.kind == "tar" {
        let mut cmd = std::process::Command::new("/usr/bin/tar");
        cmd.arg("-xzf").arg(path);
        super::run(cmd, tmp)?;
        if !present(tmp, &p.id) {
            return Err("Missing LibreOffice executable".into());
        }
        return Ok(());
    }
    let file = File::open(path)?;
    if p.kind == "zip" {
        let mut zip = zip::ZipArchive::new(file)?;
        for i in 0..zip.len() {
            cancelled()?;
            let mut item = zip.by_index(i)?;
            let to = tmp
                .join(&p.id)
                .join(item.enclosed_name().ok_or("Invalid ZIP path")?);
            if item.is_symlink() {
                return Err("Unexpected link".into());
            }
            if item.is_dir() {
                fs::create_dir_all(to)?
            } else {
                fs::create_dir_all(to.parent().ok_or("Path")?)?;
                io::copy(&mut item, &mut File::create(to)?)?;
            }
        }
    } else {
        let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(file));
        for item in archive.entries()? {
            cancelled()?;
            let mut item = item?;
            let ty = item.header().entry_type();
            if !(ty.is_file() || ty.is_dir()) || !item.unpack_in(tmp)? {
                return Err("Unsafe archive entry".into());
            }
        }
    }
    if !present(tmp, &p.id) {
        return Err("Missing executable".into());
    }
    Ok(())
}
fn install(dir: &Path, p: &Package, progress: &dyn Fn(u64)) -> Result<()> {
    let dest = dir.join(format!("{}-{}", p.id, p.revision));
    let old = active(dir, &p.id);
    if old.as_ref().is_some_and(|(_, a)| a.revision >= p.revision) {
        return Ok(());
    }
    let part = dir.join(format!("{}.part", p.sha));
    download(p, &part, progress)?;
    let staging = tempfile::tempdir_in(dir)?;
    unpack(p, &part, staging.path())?;
    cancelled()?;
    if dest.exists() {
        remove_tree(&dest)?
    }
    fs::rename(staging.path(), &dest)?;
    atomic(dir, &format!("{}.json", p.id), &serde_json::to_vec(p)?)?;
    if let Some((obsolete, _)) = old {
        let _ = remove_tree(&obsolete);
    }
    let _ = fs::remove_file(part);
    Ok(())
}
fn remove_tree(path: &Path) -> std::io::Result<()> {
    // Windows can briefly keep DLLs locked after a converter exits.
    #[cfg(windows)]
    for _ in 0..20 {
        match fs::remove_dir_all(path) {
            Err(e)
                if e.kind() == std::io::ErrorKind::PermissionDenied
                    || e.raw_os_error() == Some(32) =>
            {
                std::thread::sleep(std::time::Duration::from_millis(250))
            }
            other => return other,
        }
    }
    fs::remove_dir_all(path)
}
fn remove(dir: &Path, id: &str) -> Result<()> {
    let (path, _) = active(dir, id).ok_or("Package not installed")?;
    remove_tree(&path)?;
    fs::remove_file(dir.join(format!("{id}.json")))?;
    Ok(())
}
pub fn lock(dir: &Path) -> Result<File> {
    let f = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("lock"))?;
    fs2::FileExt::try_lock_exclusive(&f).map_err(|_| "ConvX busy")?;
    Ok(f)
}
#[tauri::command]
pub fn cancel_package() {
    CANCEL.store(true, Ordering::Relaxed)
}
#[tauri::command]
pub async fn packages(
    app: AppHandle,
    action: String,
    id: String,
) -> std::result::Result<Vec<Status>, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<Vec<Status>> {
        let dir = store(&app)?;
        let _lock = if action != "list" {
            Some(lock(&dir)?)
        } else {
            None
        };
        match action.as_str() {
            "list" => {}
            "refresh" => refresh(&dir)?,
            "remove" => remove(&dir, &id)?,
            "discard" => {
                let p = catalog(&dir)?
                    .packages
                    .into_iter()
                    .find(|p| p.id == id)
                    .ok_or("Unknown package")?;
                fs::remove_file(dir.join(format!("{}.part", p.sha)))?;
            }
            "install" => {
                CANCEL.store(false, Ordering::Relaxed);
                let p = catalog(&dir)?
                    .packages
                    .into_iter()
                    .find(|p| p.id == id)
                    .ok_or("Unknown package")?;
                install(&dir, &p, &|n| {
                    let _ = app.emit("package-progress", n);
                })?;
            }
            _ => return Err("Invalid action".into()),
        }
        status(&dir, &root(&app))
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}
#[tauri::command]
pub fn requirements(
    app: AppHandle,
    choices: Vec<(String, String)>,
) -> std::result::Result<Vec<String>, String> {
    let dir = store(&app).map_err(|e| e.to_string())?;
    let offline = root(&app);
    let mut missing = vec![];
    for (ext, to) in choices {
        let ids = super::matching(&ext, &to);
        if !ids.iter().any(|id| find(&dir, &offline, id).is_some()) {
            if let Some(id) = ids.first() {
                if !missing.contains(&id.to_string()) {
                    missing.push(id.to_string())
                }
            }
        }
    }
    Ok(missing)
}
pub fn available(app: &AppHandle) -> Vec<String> {
    let mut ids: Vec<String> = store(app)
        .and_then(|dir| catalog(&dir))
        .map(|c| c.packages.into_iter().map(|p| p.id).collect())
        .unwrap_or_default();
    for &(id, _, _) in RULES {
        if !ids.iter().any(|i| i == id) && tool_dir(app, id).is_some() {
            ids.push(id.into())
        }
    }
    ids
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_signatures_and_paths() {
        assert!(!valid_id("../office"));
        if !BUILTIN.trim().is_empty() {
            let valid = verify(BUILTIN).unwrap();
            assert!(!valid.packages.is_empty());
            assert!(verify(&BUILTIN.replace("https:", "http:")).is_err());
        }
    }
    #[test]
    fn failed_upgrade_keeps_previous_version() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let mut p = Package {
            id: "dasel".into(),
            version: "1".into(),
            revision: 1,
            size: 3,
            sha: "0".repeat(64),
            url: String::new(),
            kind: "tar".into(),
        };
        let installed = dir.join("dasel-1");
        fs::create_dir(&installed).unwrap();
        fs::write(program(&installed, "dasel"), "old").unwrap();
        atomic(dir, "dasel.json", &serde_json::to_vec(&p).unwrap()).unwrap();
        p.revision = 2;
        let part = dir.join(format!("{}.part", p.sha));
        fs::write(&part, b"bad").unwrap();
        assert!(install(dir, &p, &|_| {})
            .unwrap_err()
            .to_string()
            .contains("SHA-256"));
        assert!(!part.exists());
        assert_eq!(active(dir, "dasel").unwrap().0, installed);
        let guard = lock(dir).unwrap();
        assert!(lock(dir).is_err());
        drop(guard);
        assert!(lock(dir).is_ok());
        assert!(remove(dir, "../dasel").is_err());
        assert!(installed.is_dir());
    }
    #[test]
    #[ignore = "requires packed release files"]
    fn install_local() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let initial = status(dir, &dir.join("empty")).unwrap();
        assert!(initial
            .iter()
            .all(|p| p.installed.is_none() && !p.bundled && p.size > 0));
        for p in verify(BUILTIN).unwrap().packages {
            let source = if p.id == "inkscape" {
                base.join("release").join(format!(
                    "inkscape-{}",
                    match platform().as_str() {
                        "windows-x64" => "win",
                        "linux-x64" => "linux",
                        "macos-arm64" => "mac",
                        _ => "intel",
                    }
                ))
            } else if p.id == "vtracer" && !cfg!(windows) {
                base.join("release/vtracer.tar.gz")
            } else if p.kind == "zip" {
                base.join("portable").join(format!("{}.zip", p.id))
            } else {
                base.join("release")
                    .join(p.url.split('/').next_back().unwrap())
            };
            let part = dir.join(format!("{}.part", p.sha));
            if !cfg!(target_os = "macos") || source.exists() {
                fs::copy(source, &part).unwrap();
            }
            println!("Installing {}", p.id);
            install(dir, &p, &|_| {}).unwrap();
            let path = active(dir, &p.id).unwrap().0;
            if p.id == "inkscape" {
                let source = base.join("src-tauri/app-icon.svg");
                for ext in [
                    "pdf", "eps", "emf", "wmf", "svgz", "dxf", "ps", "png", "odg",
                ] {
                    println!("Inkscape SVG -> {ext}");
                    let output = super::super::convert_file(&path, &source, ext, dir).unwrap();
                    if matches!(ext, "emf" | "wmf" | "svgz") {
                        let restored =
                            super::super::convert_file(&path, &output[0], "svg", dir).unwrap();
                        assert!(fs::read_to_string(&restored[0]).unwrap().contains("<svg"));
                    }
                }
            }
            let (ext, to, text) = match p.id.as_str() {
                "office" => ("txt", "docx", "Testing"),
                "pandoc" => ("md", "docx", "# Hello"),
                "dasel" => ("json", "yaml", "{\"hello\":true}"),
                "assimp" => ("obj", "glb", "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n"),
                _ => ("", "", ""),
            };
            if !ext.is_empty() {
                let file = dir.join(format!("input.{ext}"));
                fs::write(&file, text).unwrap();
                super::super::convert_file(&path, &file, to, dir).unwrap();
            }
        }
        let packages = verify(BUILTIN).unwrap().packages;
        if packages.len() > 1 {
            let offline = dir.join("empty");
            assert_eq!(packages.len(), 9);
            assert_eq!(initial.len(), 9);
            super::super::tests::smoke_with(|id| find(dir, &offline, id).unwrap());
        }
        for p in packages {
            remove(dir, &p.id).unwrap();
            assert!(active(dir, &p.id).is_none());
        }
    }
}

#[cfg(all(test, any(windows, all(target_os = "linux", target_arch = "x86_64"))))]
mod online_tests {
    use super::*;
    #[test]
    #[ignore = "downloads signed public test package"]
    fn public_resume() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        refresh(dir).unwrap();
        let p = catalog(dir)
            .unwrap()
            .packages
            .into_iter()
            .find(|p| p.id == "dasel")
            .unwrap();
        let part = dir.join(format!("{}.part", p.sha));
        let interrupted = download(&p, &part, &|n| {
            if n > 0 {
                cancel_package()
            }
        })
        .unwrap_err();
        assert_eq!(interrupted.to_string(), "Cancelled");
        CANCEL.store(false, Ordering::Relaxed);
        assert!(part.metadata().unwrap().len() > 0 && part.metadata().unwrap().len() < p.size);
        install(dir, &p, &|_| {}).unwrap();
        let file = dir.join("input.json");
        fs::write(&file, "{\"hello\":true}").unwrap();
        let tool = active(dir, &p.id).unwrap().0;
        let paths = super::super::convert_file(&tool, &file, "yaml", dir).unwrap();
        assert!(fs::read_to_string(&paths[0])
            .unwrap()
            .contains("hello: true"));
        remove(dir, &p.id).unwrap();
    }
}
