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

mod update;

fn legacy_stage(exe: &Path) -> PathBuf {
    let mut name = exe.as_os_str().to_owned();
    name.push(".ytdl-update");
    PathBuf::from(name)
}

fn staging(exe: &Path, root: &Path) -> PathBuf {
    // The running image must be renamed on the same volume. Keep staging
    // outside synced folders when the data drive and EXE drive match.
    if exe.components().next() == root.components().next() {
        root.join(format!(".update-{:016x}", update::key(exe)))
    } else {
        legacy_stage(exe)
    }
}

fn remove_empty(dir: &Path) -> Result<()> {
    update::check_path(dir)?;
    ensure!(
        fs::read_dir(dir)?.next().is_none(),
        "Thư mục cập nhật còn tệp chưa xác định."
    );
    let mut permissions = fs::metadata(dir)?.permissions();
    if permissions.readonly() {
        // Windows only: clear FILE_ATTRIBUTE_READONLY on this empty folder.
        #[cfg(windows)]
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        fs::set_permissions(dir, permissions)?;
    }
    fs::remove_dir(dir)?;
    Ok(())
}

// Only consume known, committed transactions. Never delete an unconfirmed
// backup or unrelated files, even when a sync client recreates the folder.
fn cleanup(dir: &Path) -> Result<()> {
    update::check_path(dir)?;
    if !dir.try_exists()? {
        return Ok(());
    }
    let ok = dir.join("complete");
    let previous = dir.join("previous.exe");
    update::check_path(&ok)?;
    update::check_path(&previous)?;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if let Some(id) = name
            .strip_prefix(".ytdl-")
            .and_then(|n| n.strip_suffix(".part"))
            && id.len() == 12
            && id.bytes().all(|c| c.is_ascii_alphanumeric())
        {
            update::check_path(&entry.path())?;
            fs::remove_file(entry.path())?;
        }
    }
    if ok.try_exists()? {
        ensure!(
            fs::metadata(&ok)?.len() == 2 && fs::read(&ok)? == b"ok",
            "Dấu xác nhận cập nhật không hợp lệ."
        );
        if previous.try_exists()? {
            fs::remove_file(previous)?;
        }
        fs::remove_file(ok)?;
    }
    remove_empty(dir)
}

pub struct Stage {
    pub path: PathBuf,
    exe: PathBuf,
    _guard: std::os::windows::io::OwnedHandle,
}
impl Drop for Stage {
    fn drop(&mut self) {
        // A nonempty directory may contain the only backup. Never recurse.
        let _ = remove_empty(&self.path);
    }
}
impl Stage {
    pub fn new(exe: PathBuf, root: &Path) -> Result<Self> {
        let guard = update::lock(&exe)?;
        update::check_path(&exe)?;
        let path = staging(&exe, root);
        update::check_path(&path)?;
        let previous = path.join("previous.exe");
        if !exe.try_exists()? {
            update::check_path(&previous)?;
            ensure!(
                previous.is_file(),
                "Không tìm thấy tệp ứng dụng hoặc bản sao lưu."
            );
            update::move_new(&previous, &exe).context("Không thể khôi phục bản cũ.")?;
        }
        ensure!(exe.is_file(), "Không tìm thấy tệp ứng dụng.");
        let legacy = legacy_stage(&exe);
        if legacy != path {
            let _ = cleanup(&legacy);
        }
        cleanup(&path).map_err(|_| {
            anyhow::anyhow!(
                "Thư mục cập nhật còn dữ liệu. Hãy kiểm tra và giữ lại bản sao lưu tại {}",
                path.display()
            )
        })?;
        fs::create_dir(&path).map_err(|_| {
            anyhow::anyhow!(
                "Không thể tạo thư mục cập nhật. Kiểm tra quyền ghi và trạng thái đồng bộ."
            )
        })?;
        Ok(Self {
            path,
            exe,
            _guard: guard,
        })
    }

    pub fn install(
        self,
        next: tempfile::NamedTempFile,
        version: &str,
        job: &Transfer<'_>,
    ) -> Result<std::process::Child> {
        use std::process::Stdio;
        let previous = self.path.join("previous.exe");
        if let Err(e) = job.check() {
            drop(next);
            return Err(e);
        }
        if let Err(e) = update::move_new(&self.exe, &previous) {
            drop(next);
            return Err(e)
                .context("Không thể thay EXE. Kiểm tra quyền ghi hoặc đóng cửa sổ ứng dụng khác.");
        }
        if let Err(error) = next.persist_noclobber(&self.exe) {
            drop(error);
            update::move_new(&previous, &self.exe)
                .with_context(|| format!("Không thể khôi phục bản cũ ở {}", previous.display()))?;
            return Err(anyhow::anyhow!(
                "Không thể ghi EXE mới. Đã khôi phục bản cũ."
            ));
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
                    use std::io::Write;
                    let mut marker = crate::tools::download_temp(&self.path)?;
                    marker.write_all(b"ok")?;
                    marker.as_file().sync_all()?;
                    marker.persist_noclobber(self.path.join("complete"))?;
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
            Err(_) => e.context(format!(
                "Không thể tự khôi phục. Bản cũ ở {}",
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

pub fn finish_update(exe: &Path, root: &Path) {
    let current = staging(exe, root);
    let legacy = legacy_stage(exe);
    if !current.is_dir() && !legacy.is_dir() {
        return;
    }
    let exe = exe.to_owned();
    // The old process holds its image open until it receives READY. The
    // legacy client also writes its completion flag beside the EXE.
    thread::spawn(move || {
        for _ in 0..300 {
            if let Ok(_guard) = update::lock(&exe) {
                let done = cleanup(&current).is_ok();
                if (current == legacy || cleanup(&legacy).is_ok()) && done {
                    break;
                }
            }
            thread::sleep(Duration::from_millis(100));
        }
    });
}

pub fn uninstall(data: &Path) -> Result<()> {
    let exe = std::env::current_exe()?;
    let _guard = update::lock(&exe)?;
    ensure!(
        data == data_dir()?
            && cleanup(&staging(&exe, data)).is_ok()
            && cleanup(&legacy_stage(&exe)).is_ok(),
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
        "extension/pair.js",
        ".launch",
        "config.json",
    ] {
        let file = data.join(name);
        if file.is_file() {
            fs::remove_file(file)?
        }
    }
    for &(name, _) in crate::tools::EXTENSION {
        let file = data.join("extension").join(name);
        if file.is_file() {
            fs::remove_file(file)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::sync::atomic::AtomicBool;

    #[test]
    fn readonly_synced_folder_and_finished_legacy_update() -> Result<()> {
        let root = tempfile::tempdir()?;
        let exe = root.path().join("old.exe");
        fs::write(&exe, b"old")?;
        let dir = legacy_stage(&exe);
        for committed in [false, true] {
            fs::create_dir(&dir)?;
            if committed {
                fs::write(dir.join("complete"), b"ok")?;
                fs::write(dir.join("previous.exe"), b"earlier")?;
            }
            let mut p = fs::metadata(&dir)?.permissions();
            p.set_readonly(true);
            fs::set_permissions(&dir, p)?;
            let abandoned = staging(&exe, root.path());
            fs::create_dir(&abandoned)?;
            fs::write(abandoned.join(".ytdl-aBcDeFgHi123.part"), b"partial")?;
            let stage = Stage::new(exe.clone(), root.path())?;
            assert!(!dir.exists());
            assert_ne!(stage.path, dir);
            assert!(Stage::new(exe.clone(), root.path()).is_err());
            drop(stage);
            assert_eq!(fs::read_dir(root.path())?.count(), 1);
        }
        Ok(())
    }
    #[test]
    fn recover_only_backup_and_protect_unknown_files() -> Result<()> {
        let root = tempfile::tempdir()?;
        let exe = root.path().join("app.exe");
        let dir = staging(&exe, root.path());
        fs::create_dir(&dir)?;
        fs::write(dir.join("previous.exe"), b"backup")?;
        drop(Stage::new(exe.clone(), root.path())?);
        assert_eq!(fs::read(&exe)?, b"backup");
        assert!(!dir.exists());
        fs::create_dir(&dir)?;
        fs::write(dir.join("previous.exe"), b"unconfirmed")?;
        fs::write(dir.join("complete"), b"bad")?;
        fs::write(dir.join("keep.mp4"), b"media")?;
        assert!(Stage::new(exe.clone(), root.path()).is_err());
        assert_eq!(fs::read(dir.join("keep.mp4"))?, b"media");
        assert_eq!(fs::read(dir.join("previous.exe"))?, b"unconfirmed");
        assert_eq!(fs::read(&exe)?, b"backup");
        Ok(())
    }
    #[test]
    fn cancel_update_releases_lock_and_cleans_stage() -> Result<()> {
        let root = tempfile::tempdir()?;
        let exe = root.path().join("app.exe");
        fs::write(&exe, b"untouched")?;
        let stage = Stage::new(exe.clone(), root.path())?;
        let next = tempfile::NamedTempFile::new_in(&stage.path)?;
        let job = Transfer {
            stop: &AtomicBool::new(true),
            note: &|_| {},
        };
        assert!(
            stage
                .install(next, "0.0.0", &job)
                .unwrap_err()
                .is::<crate::tools::Cancelled>()
        );
        assert!(!staging(&exe, root.path()).exists());
        assert_eq!(fs::read(&exe)?, b"untouched");
        drop(Stage::new(exe, root.path())?);
        Ok(())
    }
    #[test]
    fn stage_does_not_touch_neighbors() -> Result<()> {
        let root = tempfile::tempdir()?;
        let exe = root.path().join("đổi tên.exe");
        fs::write(&exe, b"old")?;
        let stage = Stage::new(exe.clone(), root.path())?;
        assert!(Stage::new(exe.clone(), root.path()).is_err());
        let mut next = tempfile::NamedTempFile::new_in(&stage.path)?;
        std::io::Write::write_all(&mut next, b"invalid")?;
        let job = Transfer {
            stop: &AtomicBool::new(false),
            note: &|_| {},
        };
        assert!(
            stage
                .install(next, env!("CARGO_PKG_VERSION"), &job)
                .is_err()
        );
        assert_eq!(fs::read(&exe)?, b"old");
        assert!(!staging(&exe, root.path()).exists());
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
            let stage = Stage::new(exe.clone(), &data)?;
            let mut next = tempfile::NamedTempFile::new_in(&stage.path)?;
            io::copy(&mut File::open(&source)?, &mut next)?;
            let result = stage.install(next, target, &job);
            if target == "0.0.0" {
                assert!(result.is_err());
                assert_eq!(fs::read(&exe)?, b"previous");
            } else {
                let mut app = result?;
                for _ in 0..100 {
                    if !staging(&exe, &data).exists() {
                        break;
                    }
                    thread::sleep(Duration::from_millis(100));
                }
                app.kill()?;
                app.wait()?;
                assert!(fs::read(&exe)? == fs::read(&source)?);
            }
            assert!(!staging(&exe, &data).exists());
            assert_eq!(fs::read(data.join("config.json"))?, b"{}");
            assert_eq!(fs::read(data.join("Tools/ffmpeg.exe"))?, b"keep");
            assert_eq!(fs::read(directory.path().join("keep.mp4"))?, b"media");
            assert_eq!(fs::read_dir(directory.path())?.count(), 3);
        }
        Ok(())
    }
}
