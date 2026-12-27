use crate::tools::{Transfer, command, system};
use anyhow::{Context, Result, bail, ensure};
use std::{
    fs::{self, File},
    io::{self, Read},
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

const EXE: &str = "YouTubeDownloader.exe";
const FILES: &[&str] = &[
    "extension/content.js",
    "extension/manifest.json",
    "extension/icon-16.png",
    "extension/icon-32.png",
    "extension/icon-48.png",
    "extension/icon-128.png",
    "_internal/uninstall_portable.ps1",
    "package-files.json",
    EXE,
];
const SHELL: &str = r"WindowsPowerShell\v1.0\powershell.exe";

fn reject_link(p: &Path) -> Result<()> {
    match fs::symlink_metadata(p) {
        Ok(meta) => ensure!(
            meta.file_attributes() & 0x400 == 0,
            "Không thể cập nhật qua liên kết thư mục hoặc tệp."
        ),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

pub fn check_root(root: &Path) -> Result<()> {
    ensure!(
        root.join(EXE).is_file()
            && root.join("package-files.json").is_file()
            && root.join("_internal/uninstall_portable.ps1").is_file(),
        "Hãy giải nén đầy đủ bản portable vào thư mục riêng."
    );
    ensure!(
        !root.join("unins000.dat").exists() && !root.join("unins000.exe").exists(),
        "Đây là thư mục bản cài cũ. Hãy giải nén bản portable vào thư mục riêng."
    );
    for name in ["_internal", "extension"].iter().chain(FILES) {
        reject_link(&root.join(name))?;
    }
    Ok(())
}

// Creating the work directory exclusively also locks a second updater out.
// The helper takes ownership only after validating the staged application.
pub struct Stage {
    pub path: PathBuf,
    handed_off: bool,
}

impl Drop for Stage {
    fn drop(&mut self) {
        if !self.handed_off {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

impl Stage {
    pub fn new(root: &Path) -> Result<Self> {
        check_root(root)?;
        let path = root.join(".ytdl-update");
        fs::create_dir(&path).context(
            "Không tạo được thư mục cập nhật. Kiểm tra quyền ghi hoặc lần cập nhật trước.",
        )?;
        Ok(Self {
            path,
            handed_off: false,
        })
    }

    pub fn unpack(&self, zip: &Path) -> Result<()> {
        let mut archive = zip::ZipArchive::new(File::open(zip)?)?;
        let new = self.path.join("new");
        fs::create_dir(&new)?;
        fs::create_dir(new.join("_internal"))?;
        fs::create_dir(new.join("extension"))?;
        for i in 0..archive.len() {
            let entry = archive.by_index(i)?;
            if entry.is_dir() {
                continue;
            }
            let name = entry.name()?.replace('\\', "/");
            let name = name
                .strip_prefix("YouTubeDownloader/")
                .context("Sai cấu trúc ZIP.")?;
            ensure!(
                FILES.contains(&name) && !entry.is_symlink(),
                "Tệp ngoài danh sách cập nhật."
            );
            let mut dest = File::create_new(new.join(name))?;
            let limit = if name == EXE { 64 << 20 } else { 2 << 20 };
            let size = io::copy(&mut entry.take(limit + 1), &mut dest)?;
            ensure!(
                size > 0 && size <= limit,
                "Kích thước tệp cập nhật không hợp lệ."
            );
        }
        ensure!(
            FILES.iter().all(|n| new.join(n).is_file()),
            "Gói cập nhật thiếu tệp."
        );
        fs::write(self.path.join("files.txt"), FILES.join("\n"))?;
        fs::write(
            self.path.join("apply.ps1"),
            include_bytes!("../app/update_portable.ps1"),
        )?;
        Ok(())
    }

    pub fn start(mut self, version: &str, job: &Transfer<'_>) -> Result<()> {
        let mut helper = command(system(SHELL))
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(self.path.join("apply.ps1"))
            .arg(std::process::id().to_string())
            .arg(env!("CARGO_PKG_VERSION"))
            .arg(version)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .current_dir(self.path.parent().unwrap())
            .spawn()?;
        let start = Instant::now();
        loop {
            if helper.try_wait()?.is_some() {
                let reason = fs::read_to_string(self.path.join("error.txt")).unwrap_or_default();
                bail!("Không thể bắt đầu cập nhật. {reason}");
            }
            if job.check().is_err() || start.elapsed() > Duration::from_secs(30) {
                let _ = helper.kill();
                let _ = helper.wait();
                job.check()?;
                bail!("Quá thời gian chuẩn bị cập nhật.");
            }
            if self.path.join("ready").is_file() {
                fs::write(self.path.join("commit"), [])?;
                self.handed_off = true;
                return Ok(());
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
}

pub fn old_install(root: &Path) -> Option<PathBuf> {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall\YouTubeDownloader-btanh258_is1",
        )
        .ok()?;
    let from = PathBuf::from(key.get_value::<String, _>("InstallLocation").ok()?);
    (from.is_absolute()
        && from.join(EXE).is_file()
        && from.join("unins000.dat").is_file()
        && from.canonicalize().ok()? != root.canonicalize().ok()?)
    .then_some(from)
}

pub fn import(from: &Path, root: &Path, job: &Transfer<'_>) -> Result<usize> {
    ensure!(
        from.join("package-files.json").is_file()
            && from.join(EXE).is_file()
            && from.canonicalize()? != root.canonicalize()?,
        "Hãy chọn thư mục chứa bản YouTube Downloader cũ."
    );
    let mut count = 0;
    for name in [
        "config.json",
        "_internal/yt-dlp.exe",
        "_internal/deno.exe",
        "ffmpeg.exe",
        "ffprobe.exe",
    ] {
        job.check()?;
        let src = from.join(name);
        let dest = root.join(name);
        if !src.is_file() || dest.try_exists()? {
            continue;
        }
        for p in [src.parent().unwrap(), dest.parent().unwrap(), &src] {
            reject_link(p)?
        }
        fs::create_dir_all(dest.parent().unwrap())?;
        let mut temp = tempfile::NamedTempFile::new_in(dest.parent().unwrap())?;
        io::copy(&mut File::open(src)?, &mut temp)?;
        job.check()?;
        temp.persist_noclobber(dest)?;
        count += 1;
    }
    Ok(count)
}

pub fn shortcut() -> Result<()> {
    let exe = std::env::current_exe()?;
    let status = command(system(SHELL))
        .env("YTDL_EXE", exe)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            r#"
$ErrorActionPreference='Stop'
$link=Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'YouTube Downloader.lnk'
$shortcut=(New-Object -ComObject WScript.Shell).CreateShortcut($link)
if ((Test-Path -LiteralPath $link) -and $shortcut.TargetPath -ne $env:YTDL_EXE) {
    if ([IO.Path]::GetFileName($shortcut.TargetPath) -ne 'YouTubeDownloader.exe' -or [IO.File]::Exists($shortcut.TargetPath)) {exit 2}
}
$shortcut.TargetPath=$env:YTDL_EXE
$shortcut.WorkingDirectory=[IO.Path]::GetDirectoryName($env:YTDL_EXE)
$shortcut.Save()
"#,
        ])
        .status()?;
    ensure!(
        status.code() != Some(2),
        "Lối tắt đang trỏ đến bản khác. Hãy đổi tên hoặc gỡ lối tắt cũ trước."
    );
    ensure!(status.success(), "Không thể tạo lối tắt trên Desktop.");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    #[test]
    fn migration_is_opt_in_and_never_overwrites_files() -> Result<()> {
        let src = tempfile::tempdir()?;
        let dst = tempfile::tempdir()?;
        File::create(src.path().join(EXE))?;
        File::create(src.path().join("package-files.json"))?;
        fs::create_dir(src.path().join("_internal"))?;
        fs::write(src.path().join("_internal/deno.exe"), "tool")?;
        fs::write(src.path().join("config.json"), "old")?;
        fs::write(src.path().join("personal.mp4"), "private")?;
        fs::write(dst.path().join("config.json"), "new")?;
        let job = Transfer {
            stop: &AtomicBool::new(false),
            note: &|_| {},
        };
        assert_eq!(import(src.path(), dst.path(), &job)?, 1);
        assert_eq!(import(src.path(), dst.path(), &job)?, 0);
        assert_eq!(fs::read(dst.path().join("config.json"))?, b"new");
        assert_eq!(fs::read(dst.path().join("_internal/deno.exe"))?, b"tool");
        assert_eq!(fs::read(src.path().join("_internal/deno.exe"))?, b"tool");
        assert!(!dst.path().join("personal.mp4").exists());
        Ok(())
    }

    #[test]
    fn lock_excludes_other_updates_and_rejects_legacy_installs() -> Result<()> {
        let root = tempfile::tempdir()?;
        let root = root.path();
        assert!(Stage::new(root).is_err());
        fs::create_dir(root.join("_internal"))?;
        for n in [
            EXE,
            "package-files.json",
            "_internal/uninstall_portable.ps1",
        ] {
            File::create(root.join(n))?;
        }
        let stage = Stage::new(root)?;
        assert!(Stage::new(root).is_err());
        assert!(stage.unpack(&root.join(EXE)).is_err());
        drop(stage);
        assert!(!root.join(".ytdl-update").exists());
        File::create(root.join("unins000.dat"))?;
        assert!(Stage::new(root).is_err());
        Ok(())
    }

    #[test]
    #[ignore = "runs in an isolated copy of the built ZIP via tests/portable.ps1"]
    fn prepare_portable_test() -> Result<()> {
        let root = PathBuf::from(std::env::var_os("YTDL_TEST_PORTABLE").unwrap());
        ensure!(root.join("test-fixture").is_file(), "Not a test directory");
        let stage = Stage::new(&root)?;
        stage.unpack(Path::new(&std::env::var_os("YTDL_TEST_ZIP").unwrap()))?;
        let job = Transfer {
            stop: &AtomicBool::new(false),
            note: &|_| {},
        };
        stage.start(env!("CARGO_PKG_VERSION"), &job)
    }
}
