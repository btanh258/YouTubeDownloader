use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    ffi::OsStr,
    fs::{self, File},
    io::{self, Write},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
};
pub const REPO: &str = "btanh258/YouTubeDownloader";
pub fn command(p: impl AsRef<OsStr>) -> Command {
    let mut c = Command::new(p);
    c.creation_flags(0x08000000);
    c
}
fn system(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()))
        .join("System32")
        .join(name)
}
fn curl() -> Command {
    let mut c = command(system("curl.exe"));
    c.args([
        "--fail",
        "--silent",
        "--show-error",
        "--location",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--connect-timeout",
        "15",
        "--retry",
        "2",
        "--max-time",
        "600",
        "-A",
        "YouTubeDownloader",
    ]);
    c
}
fn get(url: &str) -> Result<Vec<u8>> {
    let out = curl().arg(url).output()?;
    ensure!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(out.stdout)
}
#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
}
fn release(repo: &str) -> Result<Release> {
    Ok(serde_json::from_slice(&get(&format!(
        "https://api.github.com/repos/{repo}/releases/latest"
    ))?)?)
}
fn fetch(url: &str, hash: &str, dir: &Path) -> Result<tempfile::NamedTempFile> {
    ensure!(
        hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
        "Thiếu mã xác minh SHA-256."
    );
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    let result = curl().arg("-o").arg(tmp.path()).arg(url).output()?;
    ensure!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let mut h = Sha256::new();
    io::copy(tmp.as_file_mut(), &mut h)?;
    ensure!(
        format!("{:x}", h.finalize()).eq_ignore_ascii_case(hash),
        "SHA-256 không khớp, hãy tải lại."
    );
    Ok(tmp)
}
fn asset(release: &Release, name: &str, dir: &Path) -> Result<tempfile::NamedTempFile> {
    let a = release
        .assets
        .iter()
        .find(|a| a.name == name)
        .context("Release thiếu tệp cần tải.")?;
    fetch(
        &a.browser_download_url,
        a.digest
            .as_deref()
            .and_then(|s| s.strip_prefix("sha256:"))
            .unwrap_or(""),
        dir,
    )
}
fn extract(zip: &Path, name: &str, dir: &Path) -> Result<tempfile::NamedTempFile> {
    let mut archive = zip::ZipArchive::new(File::open(zip)?)?;
    let index = archive
        .file_names()
        .position(|p| p.is_ok_and(|v| v == name || v.ends_with(&format!("/{name}"))))
        .context("Gói tải về thiếu chương trình.")?;
    let mut out = tempfile::NamedTempFile::new_in(dir)?;
    io::copy(&mut archive.by_index(index)?, out.as_file_mut())?;
    out.flush()?;
    Ok(out)
}
pub fn engine(root: &Path, note: &dyn Fn(&str)) -> Result<(PathBuf, PathBuf)> {
    let dir = root.join("_internal");
    fs::create_dir_all(&dir)?;
    let yt = dir.join("yt-dlp.exe");
    if !yt.is_file() {
        note("Đang tải yt-dlp…");
        asset(&release("yt-dlp/yt-dlp")?, "yt-dlp.exe", &dir)?.persist(&yt)?;
    }
    let deno = dir.join("deno.exe");
    if !deno.is_file() {
        note("Đang tải Deno để đọc video YouTube…");
        let zip = asset(
            &release("denoland/deno")?,
            "deno-x86_64-pc-windows-msvc.zip",
            &dir,
        )?;
        extract(zip.path(), "deno.exe", &dir)?.persist(&deno)?;
    }
    Ok((yt, deno))
}
pub fn ffmpeg(root: &Path, force: bool, note: &dyn Fn(&str)) -> Result<()> {
    let tools = ["ffmpeg.exe", "ffprobe.exe"];
    if !force
        && tools.iter().all(|n| {
            root.join(n).is_file()
                && command(root.join(n))
                    .arg("-version")
                    .output()
                    .is_ok_and(|r| r.status.success())
        })
    {
        return Ok(());
    }
    note("Đang tải FFmpeg…");
    let url = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip";
    let hash = String::from_utf8(get(&format!("{url}.sha256"))?)?;
    let zip = fetch(url, hash.split_whitespace().next().unwrap_or(""), root)?;
    let temp = tempfile::tempdir_in(root)?;
    for name in tools {
        let staged = temp.path().join(name);
        extract(zip.path(), &format!("bin/{name}"), temp.path())?.persist(&staged)?;
        ensure!(
            command(&staged).arg("-version").output()?.status.success(),
            "FFmpeg tải về không chạy được."
        );
    }
    for name in tools {
        fs::rename(temp.path().join(name), root.join(name))?;
    }
    Ok(())
}
fn version(v: &str) -> Result<[u64; 3]> {
    let v = v
        .trim_start_matches('v')
        .split('.')
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()?;
    v.try_into()
        .map_err(|_| anyhow::anyhow!("Phiên bản không hợp lệ."))
}
pub fn update(root: &Path) -> Result<bool> {
    let r = release(REPO)?;
    if version(&r.tag_name)? <= version(env!("CARGO_PKG_VERSION"))? {
        return Ok(false);
    }
    let name = format!(
        "YouTubeDownloader-Setup-{}.exe",
        r.tag_name.trim_start_matches('v')
    );
    let dir = tempfile::tempdir()?;
    let setup = dir.path().join(&name);
    asset(&r, &name, dir.path())?.persist(&setup)?;
    let mut c = command(&setup);
    c.arg(format!("/DIR={}", root.display()))
        .args(["/SILENT", "/UPDATE=1", "/NORESTART"]);
    if uninstaller(root).is_none() {
        c.arg("/PORTABLE=1");
    }
    c.spawn()?;
    let _ = dir.keep();
    Ok(true)
}
pub fn uninstaller(root: &Path) -> Option<PathBuf> {
    (0..100)
        .map(|i| root.join(format!("unins{i:03}.exe")))
        .find(|p| p.is_file() && p.with_extension("dat").is_file())
}
pub fn uninstall(root: &Path) -> Result<()> {
    if let Some(p) = uninstaller(root) {
        command(p).spawn()?;
    } else {
        ensure!(
            root.join("package-files.json").is_file(),
            "Hãy dùng trình gỡ từ bản Setup hoặc mở bản portable đã giải nén đầy đủ."
        );
        command(system(r"WindowsPowerShell\v1.0\powershell.exe"))
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(root.join("_internal/uninstall_portable.ps1"))
            .arg("-AppDir")
            .arg(root)
            .arg("-ParentId")
            .arg(std::process::id().to_string())
            .current_dir(std::env::temp_dir())
            .spawn()?;
    }
    Ok(())
}
pub fn register(exe: &Path) -> Result<()> {
    let hk = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    let (key, _) = hk.create_subkey(r"Software\Classes\ytdl")?;
    key.set_value("", &"URL:YouTube Downloader")?;
    key.set_value("URL Protocol", &"")?;
    let (cmd, _) = key.create_subkey(r"shell\open\command")?;
    cmd.set_value("", &format!("\"{}\" \"%1\"", exe.display()))?;
    Ok(())
}
pub fn extension(root: &Path) -> Result<PathBuf> {
    let dir = root.join("extension");
    fs::create_dir_all(&dir)?;
    for (name, bytes) in [
        (
            "manifest.json",
            include_bytes!("../extension/manifest.json").as_slice(),
        ),
        (
            "content.js",
            include_bytes!("../extension/content.js").as_slice(),
        ),
        (
            "icon-16.png",
            include_bytes!("../extension/icon-16.png").as_slice(),
        ),
        (
            "icon-32.png",
            include_bytes!("../extension/icon-32.png").as_slice(),
        ),
        (
            "icon-48.png",
            include_bytes!("../extension/icon-48.png").as_slice(),
        ),
        (
            "icon-128.png",
            include_bytes!("../extension/icon-128.png").as_slice(),
        ),
    ] {
        let p = dir.join(name);
        if fs::read(&p).ok().as_deref() != Some(bytes) {
            let mut tmp = tempfile::NamedTempFile::new_in(&dir)?;
            tmp.write_all(bytes)?;
            tmp.persist(p)?;
        }
    }
    Ok(dir)
}
pub fn open_folder(p: &Path) -> Result<()> {
    ensure!(p.is_dir(), "Thư mục không còn tồn tại.");
    command(system("../explorer.exe")).arg(p).spawn()?;
    Ok(())
}
pub fn open_file(p: &Path) -> Result<()> {
    ensure!(p.is_file(), "Tệp không còn tồn tại.");
    if !["mp4", "mp3", "webm", "mkv", "m4a", "mov"]
        .iter()
        .any(|e| p.extension().is_some_and(|v| v.eq_ignore_ascii_case(e)))
    {
        bail!("Định dạng không thể mở trực tiếp.");
    }
    command(system("../explorer.exe")).arg(p).spawn()?;
    Ok(())
}
