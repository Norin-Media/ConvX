#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod inkscape;
mod packages;
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
use tauri::Manager;
use tauri_plugin_opener::OpenerExt;

type Routes = BTreeMap<String, Vec<String>>;
const VIDEO: &str =
    "mp4 mkv webm mov avi m4v mpg mpeg flv ts m2ts mts wmv ogv 3gp vob asf mxf rm dv f4v";
const AUDIO: &str =
    "mp3 wav flac ogg opus m4a aac aiff wma ac3 alac amr au oga ape caf dts mka mp2 ra wv";
const IMAGES:&str="jpg jpeg png gif webp tiff tif avif heic heif bmp ico svg svgz psd jxl jp2 tga exr hdr dds ppm pgm pbm pnm pcx xbm xpm miff mng qoi farbfeld fits fax otb ras cur dib jfif jpe j2k jpc jpf jpm jpx pam pfm psb rle rgb rgba sgi sun vda vicar vst wbmp wpg xcf xwd";
const TEXT:&str="docx odt epub md markdown html htm rst latex tex org textile mediawiki dokuwiki opml ipynb fb2 typst bib ris csv tsv";
const RULES:&[(&str,&str,&str)]=&[
("office","doc docx docm dot dotx dotm odt ott rtf txt wps fodt sxw stw abw hwp","odt docx pdf rtf txt doc epub fodt"),
("office","xls xlsx xlsm ods ots csv xlsb fods dif xlt xltx xltm sxc slk","ods xlsx pdf xls csv fods"),
("office","ppt pptx pptm pps ppsx odp otp fodp ppsm pot potx potm sxi","odp pptx pdf ppt fodp"),
("office","odg fodg vsd vsdx pub otg sxd","pdf odg"),
("assimp","3d 3ds 3mf ac ac3d acc amf ase ask assbin b3d blend bvh cob csm dae dxf enff fbx glb gltf hmp ifc ifczip iqm irr irrmesh lwo lws lxo m3d md2 md3 md5anim md5mesh md5camera mdc mdl mesh mesh.xml mot ms3d ndo nff obj off ogex pk3 ply pmx prj q3o q3s raw scn sib smd stl stp ter uc vta x x3d x3db xgl zgl","glb stl ply obj dae fbx x3d 3ds assbin"),
("dasel","json yaml yml toml xml csv","json yaml toml xml csv"),
("vtracer","png jpg jpeg bmp gif webp tif tiff","svg"),
("inkscape","svg svgz emf wmf","pdf svg eps emf wmf svgz dxf ps png odg"),
("pdf","pdf","txt png jpg ps svg eps"),
("office","pdf","docx odt odg"),
("image",IMAGES,"png jpg webp avif tiff gif bmp ico pdf jxl jp2 tga ppm pgm pbm pam psd exr hdr dds pcx xbm xpm miff qoi wbmp"),
("pandoc",TEXT,"docx odt html md epub rst latex org textile mediawiki dokuwiki opml ipynb fb2 typst plain rtf pptx asciidoc jira man json"),
("ffmpeg",VIDEO,"mp4 mkv webm mov avi mpg flv ts ogv gif mp3 wav flac ogg opus m4a aac aiff"),
("ffmpeg",AUDIO,"mp3 wav flac ogg opus m4a aac aiff ac3 wma au"),
("ffmpeg","srt ass ssa vtt","srt ass vtt")
];
fn program(root: &Path, tool: &str) -> PathBuf {
    let name = match tool {
        "inkscape" if cfg!(windows) => "inkscape/bin/inkscape.com",
        "inkscape" if cfg!(target_os = "macos") => "Inkscape.app/Contents/MacOS/inkscape",
        "inkscape" => "squashfs-root/AppRun",
        "vtracer" if cfg!(windows) => "vector/vtracer.exe",
        "assimp" if cfg!(windows) => "model/Release/assimp.exe",
        "dasel" if cfg!(windows) => "dasel.exe",
        "office" if cfg!(windows) => "office/program/soffice.com",
        "office" if cfg!(target_os = "macos") => "LibreOffice.app/Contents/MacOS/soffice",
        "office" => "office/program/soffice",
        "image" if cfg!(windows) => "image/magick.exe",
        "image" => "magick",
        "pandoc" if cfg!(windows) => "pandoc/pandoc-3.15/pandoc.exe",
        _ => tool,
    };
    if cfg!(windows) && tool.starts_with("pdf") {
        return root
            .join("pdf/poppler-26.09.0/Library/bin")
            .join(format!("{tool}.exe"));
    }
    if cfg!(windows) && tool == "ffmpeg" {
        return root.join("ffmpeg.exe");
    }
    root.join(name)
}
fn matching(ext: &str, target: &str) -> Vec<&'static str> {
    RULES
        .iter()
        .filter(|(tool, i, o)| {
            // Avoid silently rasterizing vector PDFs when only ImageMagick is installed.
            !(*tool == "image" && matches!(ext, "svg" | "svgz") && target == "pdf")
                && ext != target
                && i.split_whitespace().any(|x| x == ext)
                && o.split_whitespace().any(|x| x == target)
        })
        .map(|r| r.0)
        .collect()
}
fn routes(available: &[String]) -> Routes {
    let mut map = Routes::new();
    for &(tool, inputs, outputs) in RULES {
        if !available.iter().any(|id| id == tool) {
            continue;
        }
        for input in inputs.split_whitespace() {
            let list = map.entry(input.into()).or_default();
            for out in outputs.split_whitespace() {
                if input != out && !list.iter().any(|s| s == out) {
                    list.push(out.into())
                }
            }
        }
    }
    map
}
fn root(app: &tauri::AppHandle) -> PathBuf {
    #[cfg(target_os = "linux")]
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let adjacent = parent.join("engines");
            if adjacent.is_dir() {
                return adjacent;
            }
        }
    }
    if cfg!(debug_assertions) {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../portable/engines")
    } else {
        app.path().resource_dir().unwrap().join("engines")
    }
}
#[tauri::command]
fn formats(app: tauri::AppHandle) -> Routes {
    routes(&packages::available(&app))
}
fn run(mut cmd: Command, dir: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let log = dir.join("errors.log");
    let mut child = cmd
        .current_dir(dir)
        .stderr(fs::File::create(&log)?)
        .spawn()?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            if status.success() {
                return Ok(());
            }
            let msg = fs::read_to_string(log).unwrap_or_default();
            return Err(io::Error::other(format!(
                "{status} {}",
                msg.chars().take(350).collect::<String>()
            )));
        }
        if start.elapsed() > Duration::from_secs(3600) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::other("Timeout"));
        }
        std::thread::sleep(Duration::from_millis(80));
    }
}
// Preserve each page as a separate vector file. Poppler otherwise exports
// a single page or a non-portable multi-page SVG.
fn pdf_vectors(root: &Path, dir: &Path, input: &Path, target: &str) -> io::Result<Vec<PathBuf>> {
    let metadata = dir.join("info.txt");
    let mut info = Command::new(program(root, "pdfinfo"));
    info.arg(input).stdout(fs::File::create(&metadata)?);
    run(info, dir)?;
    let pages = fs::read_to_string(metadata)?
        .lines()
        .find_map(|line| line.strip_prefix("Pages:")?.trim().parse::<u32>().ok())
        .ok_or_else(|| io::Error::other("PDF page count"))?;
    let mut files = Vec::new();
    for n in 1..=pages {
        let name = dir.join(format!("page-{n}.{target}"));
        let (binary, option) = if target == "svg" {
            ("pdftocairo", "-svg")
        } else {
            ("pdftops", "-eps")
        };
        let mut export = Command::new(program(root, binary));
        let page = n.to_string();
        export
            .args([option, "-f", &page, "-l", &page])
            .arg(input)
            .arg(&name);
        run(export, dir)?;
        files.push(name);
    }
    Ok(files)
}
fn convert_file(root: &Path, path: &Path, target: &str, dest: &Path) -> io::Result<Vec<PathBuf>> {
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    let tool = matching(&ext, target)
        .into_iter()
        .find(|t| program(root, if *t == "pdf" { "pdftotext" } else { t }).is_file())
        .ok_or_else(|| io::Error::other("Unsupported format"))?;
    if !path.is_absolute() || !dest.is_absolute() || !path.is_file() || path.metadata()?.len() == 0
    {
        return Err(io::Error::other("Invalid or empty file"));
    }
    let tmp = tempfile::tempdir()?;
    let dir = tmp.path();
    let input = dir.join(format!("source.{ext}"));
    fs::copy(path, &input)?;
    // Office versions differ in whether they reinterpret a broken DOCX as text.
    if ext == "docx" {
        let mut archive = zip::ZipArchive::new(fs::File::open(&input)?)?;
        if archive.by_name("[Content_Types].xml").is_err()
            || archive.by_name("_rels/.rels").is_err()
        {
            return Err(io::Error::other("Invalid DOCX package"));
        }
    }
    let suffix = if target == "plain" { "txt" } else { target };
    let output = dir.join(format!("result.{suffix}"));
    let mut cmd = Command::new(program(root, tool));
    let mut files = vec![output.clone()];
    cmd.stdin(Stdio::null()).stdout(Stdio::null());
    match tool {
        "inkscape" => inkscape::export(&mut cmd, dir, &input, target),
        "assimp" => {
            let format = match target {
                "glb" => "glb2",
                "obj" => "objnomtl",
                "dae" => "collada",
                _ => target,
            };
            cmd.arg("export")
                .arg(input.file_name().unwrap())
                .arg(output.file_name().unwrap())
                .arg(format!("-f{format}"));
        }
        "vtracer" => {
            cmd.arg("--input").arg(&input).arg("--output").arg(&output);
        }
        "dasel" => {
            cmd.args([
                "query",
                "--config",
                "./none.yaml",
                "-i",
                if ext == "yml" { "yaml" } else { &ext },
                "-o",
                target,
            ])
            .stdin(fs::File::open(&input)?)
            .stdout(fs::File::create(&output)?);
        }
        "office" => {
            let profile = tauri::Url::from_directory_path(dir.join("profile"))
                .map_err(|_| io::Error::other("Profile path"))?;
            if ext == "pdf" && target != "odg" {
                cmd.arg("--infilter=writer_pdf_import");
            }
            cmd.arg(format!("-env:UserInstallation={profile}"))
                .args([
                    "--headless",
                    "--norestore",
                    "--convert-to",
                    target,
                    "--outdir",
                ])
                .arg(dir)
                .arg(&input);
            files[0] = input.with_extension(target);
        }
        "pdf" => {
            let images = matches!(target, "jpg" | "png");
            cmd = Command::new(program(
                root,
                if images {
                    "pdftoppm"
                } else if target == "txt" {
                    "pdftotext"
                } else {
                    "pdftops"
                },
            ));
            if images {
                cmd.arg(if target == "jpg" { "-jpeg" } else { "-png" })
                    .arg(&input)
                    .arg(dir.join("page"));
            } else {
                cmd.arg(&input).arg(&output);
            }
        }
        "image" => {
            cmd.arg(&input).arg(&output);
        }
        "pandoc" => {
            cmd.args([
                "--sandbox",
                "-t",
                if target == "md" { "markdown" } else { target },
            ])
            .arg(&input)
            .arg("-o")
            .arg(&output);
        }
        _ => {
            cmd.args([
                "-nostdin",
                "-loglevel",
                "error",
                "-protocol_whitelist",
                "file,pipe",
                "-i",
            ])
            .arg(&input)
            .arg(&output);
        }
    }
    if tool == "pdf" && matches!(target, "svg" | "eps") {
        files = pdf_vectors(root, dir, &input, target)?
    } else {
        run(cmd, dir)?;
    }
    if (tool == "pdf" && matches!(target, "jpg" | "png")) || (tool == "image" && !output.exists()) {
        files = fs::read_dir(dir)?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| {
                p.extension().is_some_and(|x| x == suffix)
                    && p.file_stem()
                        .unwrap()
                        .to_string_lossy()
                        .starts_with(if tool == "pdf" { "page-" } else { "result-" })
            })
            .collect();
        files.sort_by_key(|p| {
            p.file_stem()
                .unwrap()
                .to_string_lossy()
                .rsplit('-')
                .next()
                .unwrap()
                .parse::<usize>()
                .unwrap_or_default()
        });
    }
    if files.is_empty()
        || files
            .iter()
            .any(|p| !p.is_file() || p.metadata().map_or(true, |m| m.len() == 0))
    {
        return Err(io::Error::other("No output"));
    }
    let mut saved = Vec::new();
    for (i, file) in files.iter().enumerate() {
        let mut stem = path.file_stem().unwrap().to_os_string();
        if files.len() > 1 {
            stem.push(format!("-{:03}", i + 1))
        }
        let mut stage = tempfile::NamedTempFile::new_in(dest)?;
        io::copy(&mut fs::File::open(file)?, stage.as_file_mut())?;
        for n in 1.. {
            let mut name = stem.clone();
            if n > 1 {
                name.push(format!(" ({n})"))
            }
            name.push(format!(".{suffix}"));
            let to = dest.join(name);
            match stage.persist_noclobber(&to) {
                Ok(_) => {
                    saved.push(to);
                    break;
                }
                Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => stage = e.file,
                Err(e) => return Err(e.error),
            }
        }
    }
    Ok(saved)
}
#[tauri::command]
async fn convert(
    app: tauri::AppHandle,
    path: PathBuf,
    target: String,
    folder: Option<PathBuf>,
) -> Result<Vec<PathBuf>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let dest = folder
            .as_deref()
            .or_else(|| path.parent())
            .ok_or("Destination")?;
        let dir = packages::store(&app).map_err(|e| e.to_string())?;
        let _guard = packages::lock(&dir).map_err(|e| e.to_string())?;
        let ext = path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        let base = matching(&ext, &target)
            .iter()
            .find_map(|id| packages::tool_dir(&app, id))
            .ok_or("Missing package")?;
        convert_file(&base, &path, &target, dest).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn reveal(app: tauri::AppHandle, path: PathBuf) -> Result<(), String> {
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn has_appendix(app: tauri::AppHandle) -> bool {
    packages::tool_dir(&app, "ffmpeg")
        .is_some_and(|p| p.join("notices/THIRD_PARTY_NOTICES.txt").is_file())
}

#[tauri::command]
fn open_license(app: tauri::AppHandle, appendix: bool) -> Result<(), String> {
    let file = if appendix {
        "notices/THIRD_PARTY_NOTICES.txt"
    } else {
        "license.txt"
    };
    let path = if appendix {
        packages::tool_dir(&app, "ffmpeg").ok_or("Missing FFmpeg")?
    } else {
        root(&app)
    }
    .join(file);
    if !path.is_file() {
        return Err("Missing license file".into());
    }
    app.opener()
        .open_path(path.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|err| err.to_string())
}

#[tauri::command]
fn visit(app: tauri::AppHandle, url: String) -> Result<(), String> {
    if !matches!(
        url.as_str(),
        "https://github.com/C4illin/ConvertX"
            | "https://norin.media/"
            | "https://jpro.studio/"
            | "https://webbproffs.se/"
    ) {
        return Err("URL".into());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            packages::packages,
            packages::requirements,
            packages::cancel_package,
            formats,
            convert,
            reveal,
            visit,
            open_license,
            has_appendix
        ])
        .run(tauri::generate_context!())
        .expect("ConvX")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vector_pdf_preserves_paths() {
        for ext in ["svg", "svgz", "wmf", "emf"] {
            assert_eq!(matching(ext, "pdf"), ["inkscape"]);
        }
        assert_eq!(matching("png", "pdf"), ["image"]);
    }
    #[test]
    #[ignore = "requires staged engines"]
    fn smoke() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../portable/engines");
        smoke_with(|_| root.clone());
    }
    pub(super) fn smoke_with(engine: impl Fn(&str) -> PathBuf) {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let file = |name: &str, data: &str| {
            let p = dir.join(name);
            fs::write(&p, data).unwrap();
            p
        };
        let cv = |p: &Path, t: &str| {
            println!("{p:?} -> {t}");
            let ext = p.extension().unwrap().to_str().unwrap();
            let root = engine(matching(ext, t)[0]);
            convert_file(&root, p, t, dir).unwrap()[0].clone()
        };
        cv(&file("test.json", "{\"name\":\"ConvX\"}"), "yaml");
        cv(
            &file("model.obj", "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n"),
            "glb",
        );
        if program(&engine("vtracer"), "vtracer").exists() {
            cv(
                &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("icons/32x32.png"),
                "svg",
            );
        }
        let txt = file("Räksmörgås 1.txt", "ConvX test");
        for bad in [
            file("empty.docx", ""),
            file("corrupt.docx", "PK\0\0\0garbage"),
        ] {
            assert!(convert_file(&engine("office"), &bad, "odt", dir).is_err());
        }
        let doc = cv(&txt, "docx");
        let odt = cv(&doc, "odt");
        assert_ne!(odt, cv(&doc, "odt"));
        assert_eq!(fs::read_to_string(&txt).unwrap(), "ConvX test");
        let pdf = cv(&odt, "pdf");
        assert!(fs::read_to_string(cv(&pdf, "txt"))
            .unwrap()
            .contains("ConvX test"));
        cv(&cv(&pdf, "png"), "webp");
        let svg = cv(&pdf, "svg");
        assert!(fs::read_to_string(svg).unwrap().contains("<svg"));
        let eps = cv(&pdf, "eps");
        assert!(fs::read(eps).unwrap().starts_with(b"%!PS-Adobe"));
        let converted = cv(&pdf, "docx");
        let mut docx = zip::ZipArchive::new(fs::File::open(converted).unwrap()).unwrap();
        let mut xml = String::new();
        std::io::Read::read_to_string(&mut docx.by_name("word/document.xml").unwrap(), &mut xml)
            .unwrap();
        assert!(xml.contains("ConvX"));
        cv(&pdf, "odt");
        cv(&pdf, "odg");
        cv(&cv(&file("book.csv", "a,b\n1,2"), "xlsx"), "ods");
        cv(&file("test.md", "# Hello"), "docx");
        let mut cmd = Command::new(program(&engine("ffmpeg"), "ffmpeg"));
        cmd.args(["-f", "lavfi", "-i", "sine=duration=1", "audio.wav"]);
        run(cmd, dir).unwrap();
        cv(&dir.join("audio.wav"), "mp3");
    }
}
