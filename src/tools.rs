mod github;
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
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::SystemTime,
};
pub const REPO: &str = "btanh258/YouTubeDownloader";
pub fn command(p: impl AsRef<OsStr>) -> Command {
    let mut c = Command::new(p);
    c.creation_flags(0x08000000);
    c
}
pub(crate) fn system(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()))
        .join("System32")
        .join(name)
}
#[derive(Debug)]
pub struct Cancelled;

impl std::fmt::Display for Cancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Đã hủy.")
    }
}

impl std::error::Error for Cancelled {}

pub struct Transfer<'a> {
    pub stop: &'a AtomicBool,
    pub note: &'a dyn Fn(&str),
}

impl Transfer<'_> {
    pub fn check(&self) -> Result<()> {
        if self.stop.load(Ordering::Relaxed) {
            return Err(Cancelled.into());
        }
        Ok(())
    }

    pub fn thumbnail(&self, video_id: &str) -> Option<image::RgbaImage> {
        let bytes = self
            .get(&format!("https://i.ytimg.com/vi/{video_id}/default.jpg"))
            .ok()?;
        if bytes.len() > 512 * 1024 {
            return None;
        }
        let mut reader =
            image::ImageReader::with_format(io::Cursor::new(bytes), image::ImageFormat::Jpeg);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(320);
        limits.max_image_height = Some(240);
        reader.limits(limits);
        Some(reader.decode().ok()?.into_rgba8())
    }

    fn get(&self, url: &str) -> Result<Vec<u8>> {
        let mut bytes = vec![];
        crate::http::download(self, url, &mut bytes, None)?;
        Ok(bytes)
    }
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}
#[derive(Debug, Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
}
fn release(job: &Transfer<'_>, repo: &str) -> Result<Release> {
    Ok(serde_json::from_slice(&job.get(&format!(
        "https://api.github.com/repos/{repo}/releases/latest"
    ))?)?)
}
pub(crate) fn download_temp(dir: &Path) -> io::Result<tempfile::NamedTempFile> {
    tempfile::Builder::new()
        .prefix(".ytdl-")
        .rand_bytes(12)
        .suffix(".part")
        .tempfile_in(dir)
}
fn fetch(
    job: &Transfer<'_>,
    label: &str,
    url: &str,
    hash: &str,
    dir: &Path,
) -> Result<tempfile::NamedTempFile> {
    ensure!(
        hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
        "Thiếu mã xác minh SHA-256."
    );
    let mut tmp = download_temp(dir)?;
    (job.note)(&format!("Đang tải {label}…"));
    crate::http::download(job, url, tmp.as_file_mut(), Some(label))?;
    std::io::Seek::rewind(tmp.as_file_mut())?;
    (job.note)(&format!("Đang xác minh {label}…"));
    let mut h = Sha256::new();
    io::copy(tmp.as_file_mut(), &mut h)?;
    ensure!(
        format!("{:x}", h.finalize()).eq_ignore_ascii_case(hash),
        "SHA-256 không khớp, hãy tải lại."
    );
    job.check()?;
    Ok(tmp)
}
fn asset(
    job: &Transfer<'_>,
    label: &str,
    release: &Release,
    name: &str,
    dir: &Path,
) -> Result<tempfile::NamedTempFile> {
    let package = release
        .assets
        .iter()
        .find(|asset| asset.name == name)
        .context("Release thiếu tệp cần tải.")?;
    fetch_asset(job, label, package, dir)
}

fn fetch_asset(
    job: &Transfer<'_>,
    label: &str,
    package: &Asset,
    dir: &Path,
) -> Result<tempfile::NamedTempFile> {
    fetch(
        job,
        label,
        &package.browser_download_url,
        package
            .digest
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
pub fn engine(root: &Path, job: &Transfer<'_>) -> Result<(PathBuf, PathBuf)> {
    Ok((downloader(root, job)?, deno(root, job)?))
}

pub fn downloader(root: &Path, job: &Transfer<'_>) -> Result<PathBuf> {
    let dir = root.join("Tools");
    fs::create_dir_all(&dir)?;
    let yt = dir.join("yt-dlp.exe");
    if !yt.is_file() {
        (job.note)("Đang tìm bản yt-dlp…");
        asset(
            job,
            "yt-dlp",
            &github::latest(job, "yt-dlp/yt-dlp", "yt-dlp.exe")?,
            "yt-dlp.exe",
            &dir,
        )?
        .persist(&yt)?;
    }
    Ok(yt)
}

pub fn deno(root: &Path, job: &Transfer<'_>) -> Result<PathBuf> {
    job.check()?;
    let dir = root.join("Tools");
    fs::create_dir_all(&dir)?;
    let deno = dir.join("deno.exe");
    if !deno.is_file() {
        (job.note)("Đang tìm bản Deno…");
        let zip = asset(
            job,
            "Deno",
            &github::latest(job, "denoland/deno", "deno-x86_64-pc-windows-msvc.zip")?,
            "deno-x86_64-pc-windows-msvc.zip",
            &dir,
        )?;
        let staged = extract(zip.path(), "deno.exe", &dir)?;
        job.check()?;
        staged.persist(&deno)?;
    }
    Ok(deno)
}
const FFMPEG_TOOLS: [&str; 2] = ["ffmpeg.exe", "ffprobe.exe"];
const FFMPEG_FALLBACK: &str = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip";

#[derive(Clone, Copy, Debug)]
pub enum UpdateKind {
    App,
    Ffmpeg,
}

impl UpdateKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::App => "YouTube Downloader",
            Self::Ffmpeg => "FFmpeg",
        }
    }
}

#[derive(Debug)]
pub struct Update {
    pub kind: UpdateKind,
    pub version: String,
    package: Asset,
}

fn release_update(release: Release, kind: UpdateKind, name: &str) -> Result<Update> {
    let package = release
        .assets
        .into_iter()
        .find(|asset| asset.name == name)
        .context("Bản phát hành chưa có gói cập nhật.")?;
    Ok(Update {
        kind,
        version: release.tag_name.trim_start_matches('v').into(),
        package,
    })
}

fn ffmpeg_release(job: &Transfer<'_>) -> Result<Update> {
    (job.note)("Đang kiểm tra bản FFmpeg…");
    let github = release(job, "GyanD/codexffmpeg").and_then(|release| {
        let name = format!("ffmpeg-{}-essentials_build.zip", release.tag_name);
        release_update(release, UpdateKind::Ffmpeg, &name)
    });
    match github {
        Ok(update) => Ok(update),
        Err(e) if e.is::<Cancelled>() => Err(e),
        Err(_) => {
            (job.note)("Đang kiểm tra nguồn FFmpeg dự phòng…");
            let version = String::from_utf8(job.get(&format!("{FFMPEG_FALLBACK}.ver"))?)?;
            let hash = String::from_utf8(job.get(&format!("{FFMPEG_FALLBACK}.sha256"))?)?;
            Ok(Update {
                kind: UpdateKind::Ffmpeg,
                version: version.trim().into(),
                package: Asset {
                    name: "ffmpeg-release-essentials.zip".into(),
                    browser_download_url: FFMPEG_FALLBACK.into(),
                    digest: Some(format!(
                        "sha256:{}",
                        hash.split_whitespace().next().unwrap_or("")
                    )),
                },
            })
        }
    }
}

fn tool_version(root: &Path, name: &str) -> Option<String> {
    let output = command(root.join(name)).arg("-version").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let token = stdout
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(2));
    Some(token.unwrap_or_default().into())
}

fn version(value: &str) -> Result<[u64; 3]> {
    let value = value.trim().trim_start_matches(['v', 'n']);
    let numbers = value.split_once('-').map_or(value, |(numbers, _)| numbers);
    let mut parts = numbers.split('.');
    let mut next = || -> Result<u64> {
        parts
            .next()
            .context("Phiên bản không hợp lệ.")?
            .parse()
            .context("Phiên bản không hợp lệ.")
    };
    let major = next()?;
    let minor = next()?;
    let patch = parts.next().map(str::parse).transpose()?.unwrap_or(0);
    ensure!(parts.next().is_none(), "Phiên bản không hợp lệ.");
    Ok([major, minor, patch])
}

fn ffmpeg_needs_update(root: &Path, latest: [u64; 3]) -> Result<bool> {
    let mut needs_update = false;
    let mut has_newer = false;
    for name in FFMPEG_TOOLS {
        if let Some(installed) = tool_version(root, name) {
            let installed_version = version(&installed)
                .with_context(|| format!("Không xác định được phiên bản của {name}."))?;
            needs_update |= installed_version < latest;
            has_newer |= installed_version > latest;
        } else {
            needs_update = true;
        }
    }
    ensure!(
        !needs_update || !has_newer,
        "Bộ FFmpeg đang có chứa tệp mới hơn bản phát hành. Cần dùng hai tệp cùng phiên bản."
    );
    Ok(needs_update)
}

pub fn check_update(root: &Path, kind: UpdateKind, job: &Transfer<'_>) -> Result<Option<Update>> {
    let update = match kind {
        UpdateKind::App => {
            let r = github::latest(job, REPO, crate::portable::EXE)?;
            if version(&r.tag_name)? <= version(env!("CARGO_PKG_VERSION"))? {
                return Ok(None);
            }
            release_update(r, kind, crate::portable::EXE)?
        }
        UpdateKind::Ffmpeg => {
            let update = ffmpeg_release(job)?;
            if !ffmpeg_needs_update(&root.join("Tools"), version(&update.version)?)? {
                return Ok(None);
            }
            update
        }
    };
    job.check()?;
    Ok(Some(update))
}

// Cache only successful preflight checks. Manual update checks still read
// the actual versions, and changed or missing files invalidate this entry.
#[derive(PartialEq)]
struct ToolPair {
    dir: PathBuf,
    stamps: [(u64, SystemTime, SystemTime); 2],
}

impl ToolPair {
    fn read(dir: &Path) -> Option<Self> {
        let stamp = |name: &str| {
            let m = fs::metadata(dir.join(name)).ok()?;
            Some((m.len(), m.created().ok()?, m.modified().ok()?))
        };
        Some(Self {
            dir: dir.to_owned(),
            stamps: [stamp(FFMPEG_TOOLS[0])?, stamp(FFMPEG_TOOLS[1])?],
        })
    }
}

fn tools_ready(
    dir: &Path,
    cache: &Mutex<Option<ToolPair>>,
    mut probe: impl FnMut(&Path, &str) -> bool,
) -> bool {
    let current = ToolPair::read(dir);
    {
        let mut last = cache.lock().unwrap();
        if current.is_some() && *last == current {
            return true;
        }
        *last = None;
    }
    if !FFMPEG_TOOLS.iter().all(|name| probe(dir, name)) {
        return false;
    }
    if current.is_some() && current == ToolPair::read(dir) {
        *cache.lock().unwrap() = current;
    }
    true
}

pub fn ffmpeg(root: &Path, job: &Transfer<'_>) -> Result<()> {
    static READY: Mutex<Option<ToolPair>> = Mutex::new(None);
    if tools_ready(&root.join("Tools"), &READY, |dir, name| {
        tool_version(dir, name).is_some()
    }) {
        return Ok(());
    }
    if let Some(update) = check_update(root, UpdateKind::Ffmpeg, job)? {
        update.install(root, job)?;
    }
    Ok(())
}

impl Update {
    pub fn install(self, root: &Path, job: &Transfer<'_>) -> Result<bool> {
        match self.kind {
            UpdateKind::App => self.install_app(root, job).map(|()| true),
            UpdateKind::Ffmpeg => self.install_ffmpeg(&root.join("Tools"), job),
        }
    }

    fn install_ffmpeg(self, root: &Path, job: &Transfer<'_>) -> Result<bool> {
        fs::create_dir_all(root)?;
        let target = version(&self.version)?;
        if !ffmpeg_needs_update(root, target)? {
            return Ok(false);
        }
        let zip = match fetch_asset(job, "FFmpeg", &self.package, root) {
            Err(e)
                if !e.is::<Cancelled>() && self.package.browser_download_url != FFMPEG_FALLBACK =>
            {
                (job.note)("Đang thử nguồn FFmpeg dự phòng…");
                let mut fallback = self.package;
                // The digest pins the selected release even if the mirror's latest changes.
                fallback.browser_download_url = FFMPEG_FALLBACK.into();
                fetch_asset(job, "FFmpeg", &fallback, root)
                    .with_context(|| format!("Tải FFmpeg qua GitHub thất bại: {e:#}"))?
            }
            result => result?,
        };
        (job.note)("Đang giải nén và kiểm tra FFmpeg…");
        let temp = tempfile::tempdir_in(root)?;
        for name in FFMPEG_TOOLS {
            job.check()?;
            let staged = temp.path().join(name);
            extract(zip.path(), &format!("bin/{name}"), temp.path())?.persist(&staged)?;
            let installed = tool_version(temp.path(), name)
                .with_context(|| format!("{name} tải về không chạy được."))?;
            ensure!(
                version(&installed)? == target,
                "{name} tải về khác phiên bản đã chọn."
            );
        }
        job.check()?;
        if !ffmpeg_needs_update(root, target)? {
            return Ok(false);
        }
        for name in FFMPEG_TOOLS {
            fs::rename(temp.path().join(name), root.join(name))?;
        }
        Ok(true)
    }

    fn install_app(self, root: &Path, job: &Transfer<'_>) -> Result<()> {
        ensure!(
            version(&self.version)? > version(env!("CARGO_PKG_VERSION"))?,
            "Phiên bản không mới hơn."
        );
        let stage = crate::portable::Stage::new(std::env::current_exe()?, root)?;
        let next = fetch_asset(job, "phiên bản mới", &self.package, &stage.path)?;
        (job.note)("Đang mở phiên bản mới…");
        stage.install(next, &self.version, job).map(|_| ())
    }
}

pub fn is_registered() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(r"Software\Classes\ytdl\shell\open\command")
        .and_then(|k| k.get_value::<String, _>(""))
        .is_ok_and(|cmd| cmd.eq_ignore_ascii_case(&format!("\"{}\" \"%1\"", exe.display())))
}
pub fn unregister() -> Result<()> {
    ensure!(is_registered(), "Liên kết hiện thuộc về bản khác.");
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .delete_subkey_all(r"Software\Classes\ytdl")?;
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
macro_rules! assets {
    ($($name:literal),*) => { &[$(($name, include_bytes!(concat!("../extension/", $name)).as_slice())),*] };
}
pub const EXTENSION: &[(&str, &[u8])] = assets!(
    "manifest.json",
    "common.js",
    "content.js",
    "worker.js",
    "popup.html",
    "popup.css",
    "popup.js",
    "icon-16.png",
    "icon-32.png",
    "icon-48.png",
    "icon-128.png"
);

pub fn extension(root: &Path) -> Result<PathBuf> {
    let dir = root.join("extension");
    fs::create_dir_all(&dir)?;
    // Keep a local pairing value out of the source tree and public download links.
    let key = dir.join("pair.js");
    if !key.try_exists()? {
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut tmp = tempfile::NamedTempFile::new_in(&dir)?;
        write!(
            tmp,
            "const YTDL_PAIR = '{:032x}';",
            u128::from_le_bytes(bytes)
        )?;
        if let Err(e) = tmp.persist_noclobber(&key)
            && e.error.kind() != std::io::ErrorKind::AlreadyExists
        {
            return Err(e.into());
        }
    }
    for &(name, bytes) in EXTENSION {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preflight_invalidates_on_change_missing_file_and_failure() -> Result<()> {
        let root = tempfile::tempdir()?;
        let dir = root.path();
        let cache = Mutex::new(None);
        for name in FFMPEG_TOOLS {
            fs::write(dir.join(name), "one")?;
        }
        assert!(tools_ready(dir, &cache, |_, _| true));
        assert!(tools_ready(dir, &cache, |_, _| panic!("redundant process")));
        fs::write(dir.join(FFMPEG_TOOLS[0]), "changed")?;
        assert!(!tools_ready(dir, &cache, |_, _| false));
        assert!(tools_ready(dir, &cache, |_, _| true));
        fs::remove_file(dir.join(FFMPEG_TOOLS[1]))?;
        assert!(!tools_ready(dir, &cache, |d, n| d.join(n).is_file()));
        Ok(())
    }

    #[test]
    #[ignore = "requires FFmpeg and ffprobe in YTDL_TEST_TOOLS/Tools"]
    fn measure_preflight() -> Result<()> {
        use std::time::Instant;
        let dir = PathBuf::from(std::env::var("YTDL_TEST_TOOLS")?).join("Tools");
        let cache = Mutex::new(None);
        let probe = |d: &Path, n: &str| tool_version(d, n).is_some();
        assert!(tools_ready(&dir, &cache, probe));
        let mut before = Vec::new();
        let mut after = Vec::new();
        for _ in 0..15 {
            let t = Instant::now();
            assert!(FFMPEG_TOOLS.iter().all(|n| probe(&dir, n)));
            before.push(t.elapsed());
            let t = Instant::now();
            assert!(tools_ready(&dir, &cache, probe));
            after.push(t.elapsed());
        }
        before.sort();
        after.sort();
        println!(
            "Median warm preflight (15 samples): {:?} -> {:?}",
            before[7], after[7]
        );
        Ok(())
    }

    #[test]
    fn matches_installed_ffmpeg_version_with_release_tag() {
        assert_eq!(
            version("9.1-essentials_build-www.gyan.dev").unwrap(),
            version("9.1").unwrap()
        );
        assert_eq!(version("n9.1.0").unwrap(), version("v9.1").unwrap());
    }

    #[test]
    fn compares_version_components_numerically() {
        assert!(version("9.10").unwrap() > version("9.2.1").unwrap());
        assert!(version("v3.0.5").unwrap() > version("3.0.4").unwrap());
        assert!(version("N-123-gabc").is_err());
    }
}
