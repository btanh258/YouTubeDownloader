use crate::tools::{Transfer, command};
use anyhow::{Context, Result, bail, ensure};
use std::{
    fs, io,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

pub const EXE: &str = "YouTubeDownloader.exe";

pub fn data_dir() -> Result<PathBuf> {
    let base = std::env::var_os("YTDL_DATA_HOME")
        .map(PathBuf::from)
        .or_else(dirs::data_local_dir)
        .context("Không xác định được thư mục dữ liệu Windows.")?;
    ensure!(
        base.is_absolute(),
        "YTDL_DATA_HOME phải là đường dẫn tuyệt đối."
    );
    let app = base.join("YouTubeDownloader");
    let data = app.join("Data");
    for path in [&app, &data, &data.join("Tools"), &data.join("extension")] {
        reject_link(path)?;
    }
    fs::create_dir_all(data.join("Tools")).context("Không tạo được thư mục dữ liệu.")?;
    Ok(data)
}

fn reject_link(p: &Path) -> Result<()> {
    match fs::symlink_metadata(p) {
        Ok(meta) => ensure!(
            meta.file_attributes() & 0x400 == 0,
            "Không thể thao tác qua liên kết thư mục hoặc tệp."
        ),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

fn staging(exe: &Path) -> PathBuf {
    let mut name = exe.as_os_str().to_owned();
    name.push(".ytdl-update");
    PathBuf::from(name)
}

// Renaming a running Windows executable is possible on a writable local
// volume. Keep it alive and able to roll back until the new window is ready.
pub struct Stage {
    pub path: PathBuf,
    exe: PathBuf,
}
impl Drop for Stage {
    fn drop(&mut self) {
        // A nonempty directory may contain the only backup. Never recurse.
        let _ = fs::remove_dir(&self.path);
    }
}
impl Stage {
    pub fn new(exe: PathBuf) -> Result<Self> {
        reject_link(&exe)?;
        ensure!(exe.is_file(), "Không tìm thấy tệp ứng dụng.");
        let path = staging(&exe);
        fs::create_dir(&path).context("Kiểm tra quyền ghi cạnh EXE hoặc lần cập nhật trước.")?;
        Ok(Self { path, exe })
    }

    pub fn install(
        self,
        next: tempfile::NamedTempFile,
        version: &str,
        job: &Transfer<'_>,
    ) -> Result<std::process::Child> {
        use std::process::Stdio;
        let previous = self.path.join("previous.exe");
        job.check()?;
        fs::rename(&self.exe, &previous)
            .context("Không thể thay tệp EXE. Hãy đóng các cửa sổ khác.")?;
        if let Err(e) = next.persist_noclobber(&self.exe) {
            fs::rename(&previous, &self.exe).context("Không thể khôi phục previous.exe.")?;
            return Err(e.error.into());
        }
        let mut launch = command(&self.exe);
        #[cfg(test)]
        launch.env(
            "YTDL_DATA_HOME",
            self.exe.parent().unwrap().join("test-data"),
        );
        let start = launch
            .arg("--after-update")
            .current_dir(self.exe.parent().unwrap())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn();
        let result = match start {
            Ok(mut child) => {
                let ready = wait_ready(&mut child, version, job).and_then(|()| {
                    fs::write(self.path.join("complete"), b"ok")?;
                    Ok(())
                });
                if ready.is_err() {
                    let _ = child.kill();
                    child.wait()?;
                }
                ready.map(|()| child)
            }
            Err(e) => Err(e.into()),
        };
        result.map_err(|e| match fs::rename(&previous, &self.exe) {
            Ok(()) => e.context("Không mở được bản mới. Đã khôi phục bản cũ."),
            Err(error) => e.context(format!(
                "Không thể tự khôi phục ({error}). Bản cũ ở {}",
                previous.display()
            )),
        })
    }
}

fn wait_ready(child: &mut std::process::Child, version: &str, job: &Transfer<'_>) -> Result<()> {
    use std::io::{BufRead, BufReader};
    let pipe = child.stdout.take().context("Thiếu tín hiệu khởi động.")?;
    let (tx, rx) = std::sync::mpsc::channel();
    thread::spawn(move || {
        let line = BufReader::new(pipe).lines().next();
        let _ = tx.send(line);
    });
    let started = Instant::now();
    loop {
        job.check()?;
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(Some(Ok(line))) if line == format!("READY {version}") => return Ok(()),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                if started.elapsed() < Duration::from_secs(30) =>
            {
                continue;
            }
            _ => bail!("Bản mới không xác nhận đúng phiên bản."),
        }
    }
}

pub fn finish_update(exe: &Path) {
    let dir = staging(exe);
    if !dir.is_dir() || reject_link(&dir).is_err() {
        return;
    }
    // The old process holds its image open until it receives READY.
    thread::spawn(move || {
        let ok = dir.join("complete");
        for _ in 0..300 {
            if !dir.is_dir() {
                break;
            }
            if ok.is_file() {
                let old = dir.join("previous.exe");
                if !old.exists() || fs::remove_file(old).is_ok() {
                    let _ = fs::remove_file(ok);
                    let _ = fs::remove_dir(&dir);
                    break;
                }
            }
            thread::sleep(Duration::from_millis(100));
        }
    });
}

pub fn uninstall(data: &Path) -> Result<()> {
    let exe = std::env::current_exe()?;
    ensure!(
        data == data_dir()? && !staging(&exe).exists(),
        "Không thể gỡ trong khi đang cập nhật."
    );
    if crate::tools::is_registered() {
        crate::tools::unregister()?
    }
    manage_shortcut(&exe, true)?;
    for name in [
        "Tools/yt-dlp.exe",
        "Tools/deno.exe",
        "Tools/ffmpeg.exe",
        "Tools/ffprobe.exe",
        "extension/manifest.json",
        "extension/content.js",
        "extension/icon-16.png",
        "extension/icon-32.png",
        "extension/icon-48.png",
        "extension/icon-128.png",
        "config.json",
    ] {
        let file = data.join(name);
        if file.is_file() {
            fs::remove_file(file)?
        }
    }
    for dir in [
        data.join("Tools"),
        data.join("extension"),
        data.to_owned(),
        data.parent().unwrap().to_owned(),
    ] {
        let _ = fs::remove_dir(dir);
    }
    self_replace::self_delete()?;
    Ok(())
}

pub fn shortcut() -> Result<()> {
    manage_shortcut(&std::env::current_exe()?, false)
}
fn manage_shortcut(exe: &Path, remove: bool) -> Result<()> {
    let path = dirs::desktop_dir()
        .context("Không tìm thấy Desktop.")?
        .join("YouTube Downloader.lnk");
    if remove && !path.is_file() {
        return Ok(());
    }
    shell_link(exe, &path, remove)
}

fn shell_link(exe: &Path, path: &Path, remove: bool) -> Result<()> {
    use std::os::windows::ffi::OsStringExt;
    use windows::{
        Win32::{
            System::Com::*,
            UI::Shell::{IShellLinkW, ShellLink},
        },
        core::{HSTRING, Interface},
    };
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { CoUninitialize() }
        }
    }
    // SAFETY: COM stays initialized on this thread until the interfaces drop.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let _guard = Apartment;
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let file: IPersistFile = link.cast()?;
        if path.exists() {
            file.Load(&HSTRING::from(path), STGM_READ)?;
            let mut buf = [0u16; 32768];
            link.GetPath(&mut buf, std::ptr::null_mut(), 0)?;
            let len = buf.iter().position(|v| *v == 0).unwrap_or(buf.len());
            let target = PathBuf::from(std::ffi::OsString::from_wide(&buf[..len]));
            if remove {
                if target == exe {
                    fs::remove_file(path)?
                }
                return Ok(());
            }
            ensure!(
                target == exe
                    || (!target.exists()
                        && target
                            .file_name()
                            .is_some_and(|v| v.eq_ignore_ascii_case(EXE))),
                "Lối tắt đang trỏ đến bản khác. Hãy đổi tên lối tắt cũ trước."
            );
        }
        if !remove {
            link.SetPath(&HSTRING::from(exe))?;
            link.SetArguments(windows::core::w!(""))?;
            link.SetWorkingDirectory(&HSTRING::from(exe.parent().unwrap()))?;
            file.Save(&HSTRING::from(path), true)?;
        }
    }
    Ok(())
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
        let dest = if name == "config.json" {
            root.join(name)
        } else {
            root.join("Tools")
                .join(Path::new(name).file_name().unwrap())
        };
        if !src.is_file() || dest.try_exists()? {
            continue;
        }
        for p in [src.parent().unwrap(), dest.parent().unwrap(), &src] {
            reject_link(p)?
        }
        fs::create_dir_all(dest.parent().unwrap())?;
        let mut temp = tempfile::NamedTempFile::new_in(dest.parent().unwrap())?;
        io::copy(&mut fs::File::open(src)?, &mut temp)?;
        job.check()?;
        temp.persist_noclobber(dest)?;
        count += 1;
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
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
        assert_eq!(fs::read(dst.path().join("Tools/deno.exe"))?, b"tool");
        assert_eq!(fs::read(src.path().join("_internal/deno.exe"))?, b"tool");
        assert!(!dst.path().join("personal.mp4").exists());
        Ok(())
    }

    #[test]
    fn stage_does_not_touch_neighbors() -> Result<()> {
        let root = tempfile::tempdir()?;
        let exe = root.path().join("đổi tên.exe");
        fs::write(&exe, b"old")?;
        let stage = Stage::new(exe.clone())?;
        assert!(Stage::new(exe.clone()).is_err());
        let mut next = tempfile::NamedTempFile::new_in(&stage.path)?;
        std::io::Write::write_all(&mut next, b"invalid")?;
        let job = Transfer {
            stop: &AtomicBool::new(false),
            note: &|_| {},
        };
        assert!(stage.install(next, "3.4.0", &job).is_err());
        assert_eq!(fs::read(&exe)?, b"old");
        assert!(!staging(&exe).exists());
        Ok(())
    }
    #[test]
    fn shortcut_is_scoped_to_owner() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let link = dir.path().join("test.lnk");
        let exe = std::env::current_exe()?;
        shell_link(&exe, &link, false)?;
        shell_link(&dir.path().join("other.exe"), &link, true)?;
        assert!(link.is_file());
        shell_link(&exe, &link, true)?;
        assert!(!link.exists());
        Ok(())
    }

    #[test]
    #[ignore = "Requires a built EXE in YTDL_TEST_APP"]
    fn single_exe_update() -> Result<()> {
        let source = PathBuf::from(std::env::var_os("YTDL_TEST_APP").context("YTDL_TEST_APP")?);
        let directory = tempfile::tempdir()?;
        let exe = directory.path().join("Tải video 1.exe");
        fs::write(&exe, b"previous")?;
        let data = directory.path().join("test-data/YouTubeDownloader/Data");
        fs::create_dir_all(data.join("Tools"))?;
        fs::write(data.join("config.json"), b"{}")?;
        fs::write(data.join("Tools/ffmpeg.exe"), b"keep")?;
        fs::write(directory.path().join("keep.mp4"), b"media")?;
        let job = Transfer {
            stop: &AtomicBool::new(false),
            note: &|_| {},
        };
        for target in ["0.0.0", env!("CARGO_PKG_VERSION")] {
            let stage = Stage::new(exe.clone())?;
            let mut next = tempfile::NamedTempFile::new_in(&stage.path)?;
            io::copy(&mut File::open(&source)?, &mut next)?;
            let result = stage.install(next, target, &job);
            if target == "0.0.0" {
                assert!(result.is_err());
                assert_eq!(fs::read(&exe)?, b"previous");
            } else {
                let mut app = result?;
                for _ in 0..100 {
                    if !staging(&exe).exists() {
                        break;
                    }
                    thread::sleep(Duration::from_millis(100));
                }
                app.kill()?;
                app.wait()?;
                assert!(fs::read(&exe)? == fs::read(&source)?);
            }
            assert!(!staging(&exe).exists());
            assert_eq!(fs::read(data.join("config.json"))?, b"{}");
            assert_eq!(fs::read(data.join("Tools/ffmpeg.exe"))?, b"keep");
            assert_eq!(fs::read(directory.path().join("keep.mp4"))?, b"media");
            assert_eq!(fs::read_dir(directory.path())?.count(), 3);
        }
        Ok(())
    }
}
