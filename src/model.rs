use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn youtube_url(raw: &str) -> Result<String> {
    let raw = raw.trim();
    let decoded;
    let value = if let Some(encoded) = raw
        .get(..7)
        .filter(|s| s.eq_ignore_ascii_case("ytdl://"))
        .map(|_| &raw[7..])
    {
        decoded = percent_encoding::percent_decode_str(encoded).decode_utf8()?;
        decoded.as_ref()
    } else {
        raw
    };
    let url = url::Url::parse(value).context("Hãy dán đường dẫn YouTube đầy đủ.")?;
    ensure!(
        matches!(url.scheme(), "https" | "http")
            && url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none()
            && url.host_str().is_some_and(|host| host == "youtu.be"
                || host == "youtube.com"
                || host.ends_with(".youtube.com")),
        "Liên kết cần thuộc youtube.com hoặc youtu.be."
    );
    ensure!(url.path() != "/", "Hãy chọn một video hoặc danh sách phát.");
    Ok(url.to_string())
}

#[derive(Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub recent_dirs: Vec<PathBuf>,
    #[serde(flatten)]
    extra: serde_json::Map<String, serde_json::Value>,
}
impl Config {
    pub fn load(root: &Path) -> Self {
        fs::read(root.join("config.json"))
            .ok()
            .and_then(|s| serde_json::from_slice(&s).ok())
            .unwrap_or_default()
    }
    pub fn folder(&self) -> PathBuf {
        self.recent_dirs
            .first()
            .filter(|p| p.is_absolute())
            .cloned()
            .unwrap_or_else(|| dirs::download_dir().unwrap_or_default().join("Video"))
    }
    pub fn remember(&mut self, root: &Path, folder: &Path) -> Result<()> {
        self.recent_dirs.retain(|p| p != folder);
        self.recent_dirs.insert(0, folder.to_owned());
        self.recent_dirs.truncate(5);
        let mut tmp = tempfile::NamedTempFile::new_in(root)?;
        serde_json::to_writer(&mut tmp, &self)?;
        tmp.persist(root.join("config.json"))?;
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct Request {
    pub url: String,
    pub folder: PathBuf,
    pub playlist: bool,
    pub audio: bool,
    pub height: Option<u32>,
}
impl Request {
    pub fn args(&self) -> Vec<String> {
        let mut args = vec![
            if self.playlist {
                "--yes-playlist"
            } else {
                "--no-playlist"
            }
            .to_string(),
        ];
        if self.audio {
            args.extend(["-f", "ba/b", "-x", "--audio-format", "mp3"].map(String::from));
        } else {
            let limit = self
                .height
                .map(|h| format!("[height<={h}]"))
                .unwrap_or_default();
            args.extend([
                "-f".into(),
                format!("bv{limit}[ext=mp4]+ba[ext=m4a]/b{limit}[ext=mp4]/bv{limit}+ba/b{limit}"),
                "--merge-output-format".into(),
                "mp4".into(),
                "--remux-video".into(),
                "mp4".into(),
            ]);
        }
        args.extend(
            [
                "--embed-metadata",
                "--windows-filenames",
                "--no-overwrites",
                "--no-simulate",
                "--newline",
                "--progress",
                "--progress-delta",
                "0.3",
                "--progress-template",
                "download:PROGRESS %(progress._percent_str)s",
                "--print",
                "before_dl:TITLE %(title)s",
                "--print",
                "after_move:FILE %(filepath)j",
                "-N",
                "4",
                "-P",
            ]
            .map(String::from),
        );
        args.push(self.folder.to_string_lossy().into_owned());
        args.push("-o".into());
        args.push(if self.playlist{"%(playlist_title,playlist,uploader)s/%(playlist_index)03d - %(title).160B [%(id)s].%(ext)s"}else{"%(title).160B [%(id)s].%(ext)s"}.into());
        args.extend(["--".into(), self.url.clone()]);
        args
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protocol_preserves_playlist() {
        assert_eq!(
            youtube_url("ytdl://https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3Da%26list%3Db").unwrap(),
            "https://www.youtube.com/watch?v=a&list=b"
        );
    }
    #[test]
    fn reject_other_hosts() {
        for url in [
            "file:///a",
            "https://youtube.com.example/watch",
            "https://youtube.com@another.org/a",
            "--version",
        ] {
            assert!(youtube_url(url).is_err());
        }
    }
    #[test]
    fn scoped_resolution_and_destination() {
        let r = Request {
            url: "https://youtu.be/a".into(),
            folder: r"C:\Videos & Music".into(),
            playlist: true,
            audio: false,
            height: Some(720),
        };
        let a = r.args();
        assert!(
            a[a.iter().position(|x| x == "-f").unwrap() + 1]
                .split('/')
                .all(|f| f.contains("[height<=720]"))
        );
        assert!(a.contains(&"--yes-playlist".into()));
        assert_eq!(a.last().unwrap(), &r.url);
    }
    #[test]
    fn migrate_config() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        fs::write(
            p.join("config.json"),
            r#"{"recent_dirs":["C:\\Media"],"ffmpeg_version":"9.1"}"#,
        )
        .unwrap();
        let mut c = Config::load(p);
        assert_eq!(c.folder(), Path::new(r"C:\Media"));
        c.remember(p, p).unwrap();
        assert_eq!(Config::load(p).extra["ffmpeg_version"], "9.1");
    }
}
