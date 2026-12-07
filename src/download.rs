use crate::{model::Request, tools};
use anyhow::{Context, Result, bail, ensure};
use std::{
    fs,
    io::{BufRead, BufReader},
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};
use windows_sys::Win32::System::JobObjects::*;

#[cfg(test)]
mod integration {
    use super::*;
    /// Downloads missing tools into the test directory and exercises an explicit video URL.
    #[test]
    #[ignore = "requires network access and a fixture URL"]
    fn media_pipeline() -> Result<()> {
        let root = PathBuf::from(std::env::var("YTDL_TEST_TOOLS")?);
        let out = tempfile::tempdir()?;
        for audio in [false, true] {
            let (tx, rx) = mpsc::channel();
            let req = Request {
                url: std::env::var("YTDL_TEST_URL")?,
                folder: out.path().into(),
                audio,
                playlist: false,
                height: Some(360),
            };
            run(
                &root,
                req,
                false,
                Default::default(),
                Arc::new(move |e| {
                    let _ = tx.send(e);
                }),
            )?;
            let file = rx
                .into_iter()
                .find_map(|e| match e {
                    Event::File(p) => Some(p),
                    _ => None,
                })
                .context("missing completed file")?;
            assert_eq!(
                file.extension().and_then(|s| s.to_str()),
                Some(if audio { "mp3" } else { "mp4" })
            );
            let check = tools::command(root.join("ffprobe.exe"))
                .args([
                    "-v",
                    "error",
                    "-show_entries",
                    "stream=codec_type",
                    "-of",
                    "csv=p=0",
                ])
                .arg(file)
                .output()?;
            assert!(check.status.success());
            let streams = String::from_utf8(check.stdout)?;
            assert!(streams.contains("audio"));
            assert_eq!(streams.contains("video"), !audio);
        }
        Ok(())
    }
}

#[derive(Debug)]
pub enum Event {
    Note(String),
    Percent(f32),
    Title(String),
    File(PathBuf),
    Done(String),
    Error(String),
    Updated,
    UpdateAvailable(tools::Update),
    Cancelled,
}
pub type Notify = Arc<dyn Fn(Event) + Send + Sync>;
pub fn send_note(notify: &Notify, v: &str) {
    notify(Event::Note(v.to_owned()));
}

fn process_tree(child: &Child) -> Result<OwnedHandle> {
    // The handle owns the job. Closing it also stops ffmpeg or Deno spawned by yt-dlp.
    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        ensure!(!job.is_null(), "Không tạo được nhóm tiến trình.");
        let owner = OwnedHandle::from_raw_handle(job);
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            std::ptr::from_ref(&limits).cast(),
            std::mem::size_of_val(&limits) as u32,
        ) == 0
            || AssignProcessToJobObject(job, child.as_raw_handle()) == 0
        {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(owner)
    }
}
pub fn run(
    root: &Path,
    r: Request,
    preview: bool,
    stop: Arc<AtomicBool>,
    notify: Notify,
) -> Result<()> {
    if !preview {
        fs::create_dir_all(&r.folder)
            .with_context(|| format!("Không thể tạo thư mục {}.", r.folder.display()))?;
    }
    let note = |s: &str| send_note(&notify, s);
    let job = tools::Transfer {
        stop: &stop,
        note: &note,
    };
    let (yt, deno) = tools::engine(root, &job)?;
    if stop.load(Ordering::Relaxed) {
        notify(Event::Cancelled);
        return Ok(());
    }
    if !preview {
        tools::ffmpeg(root, &job)?;
    }
    if stop.load(Ordering::Relaxed) {
        notify(Event::Cancelled);
        return Ok(());
    }
    note(if preview {
        "Đang lấy thông tin…"
    } else {
        "Đang kết nối YouTube…"
    });
    let mut cmd = tools::command(yt);
    cmd.args([
        "--ignore-config",
        "--no-color",
        "--encoding",
        "utf-8",
        "--socket-timeout",
        "25",
        "--js-runtimes",
    ])
    .arg(format!("deno:{}", deno.display()));
    if preview {
        cmd.args([
            "--simulate",
            "--flat-playlist",
            "--playlist-end",
            "1",
            if r.playlist {
                "--yes-playlist"
            } else {
                "--no-playlist"
            },
            "--print",
            if r.playlist {
                "TITLE %(playlist_title,title)s"
            } else {
                "TITLE %(title)s"
            },
            "--",
        ])
        .arg(&r.url);
    } else {
        cmd.arg("--ffmpeg-location").arg(root).args(r.args());
    }
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Không mở được yt-dlp.")?;
    let tree = match process_tree(&child) {
        Ok(job) => job,
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }
    };
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let (tx, rx) = mpsc::channel();
    let stdout_tx = tx.clone();
    let reader = thread::spawn(move || {
        for s in BufReader::new(stdout).lines().map_while(Result::ok) {
            if stdout_tx.send((false, s)).is_err() {
                break;
            }
        }
    });
    let errors = thread::spawn(move || {
        for s in BufReader::new(stderr).lines().map_while(Result::ok) {
            if tx.send((true, s)).is_err() {
                break;
            }
        }
    });
    let mut files = 0;
    let mut last_error = String::new();
    let mut got_title = false;
    loop {
        if stop.load(Ordering::Relaxed) {
            drop(tree);
            let _ = child.wait();
            notify(Event::Cancelled);
            return Ok(());
        }
        match rx.recv_timeout(Duration::from_millis(150)) {
            Ok((true, s)) => {
                if !s.is_empty() {
                    last_error = s;
                }
            }
            Ok((false, s)) => {
                if let Some(s) = s.strip_prefix("TITLE ") {
                    got_title = true;
                    notify(Event::Title(s.to_owned()));
                } else if let Some(p) = s
                    .strip_prefix("PROGRESS ")
                    .and_then(|p| p.trim().trim_end_matches('%').parse::<f32>().ok())
                {
                    notify(Event::Percent((p / 100.).clamp(0., 1.)));
                } else if let Some(s) = s.strip_prefix("FILE ") {
                    let p: PathBuf = serde_json::from_str(s)?;
                    if p.is_file() {
                        files += 1;
                        notify(Event::File(p));
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    let status = child.wait()?;
    let _ = reader.join();
    let _ = errors.join();
    if !status.success() {
        bail!(
            "{}{}",
            if files > 0 {
                format!("Đã lưu {files} tệp. ")
            } else {
                String::new()
            },
            if last_error.is_empty() {
                format!("yt-dlp dừng với mã {status}")
            } else {
                last_error
            }
        );
    }
    if preview {
        ensure!(got_title, "Không tìm thấy thông tin video.");
        notify(Event::Done("Đã lấy thông tin.".into()));
    } else {
        ensure!(files > 0, "Không tìm thấy tệp đầu ra.");
        notify(Event::Done(format!("Đã lưu {files} tệp.")));
    }
    Ok(())
}
