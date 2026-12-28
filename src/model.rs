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

pub fn is_playlist_link(raw: &str) -> bool {
    url::Url::parse(raw.trim()).is_ok_and(|url| url.path() == "/playlist")
}

pub const MIX_LIMIT: usize = 50;

// Old extensions and manually pasted playlist links may carry just the Mix ID.
// Preserve explicit seeds (including those for RDMM), then try an embedded ID.
pub fn mix_url(raw: &str) -> Option<String> {
    let url = url::Url::parse(raw).ok()?;
    let param = |name: &str| {
        url.query_pairs()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.into_owned())
    };
    let list = param("list")?;
    if !list.starts_with("RD") || !valid_list_id(&list) {
        return None;
    }
    let explicit = param("v").or_else(|| {
        let path = url.path();
        if url.host_str() == Some("youtu.be") {
            Some(path.trim_start_matches('/').to_owned())
        } else {
            path.strip_prefix("/shorts/")
                .or_else(|| path.strip_prefix("/live/"))
                .map(str::to_owned)
        }
    });
    let seed = explicit.as_deref().filter(|v| is_video_id(v)).or_else(|| {
        ["RD", "RDAMVM", "RDMM"]
            .iter()
            .find_map(|prefix| list.strip_prefix(prefix).filter(|id| is_video_id(id)))
    });
    Some(match seed {
        Some(id) => format!("https://www.youtube.com/watch?v={id}&list={list}"),
        None => raw.to_owned(),
    })
}

pub fn valid_list_id(id: &str) -> bool {
    (1..=128).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
}

pub fn is_video_id(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

#[derive(Debug, Deserialize, Clone)]
pub struct VideoInfo {
    pub id: String,
    pub title: Option<String>,
    pub channel: Option<String>,
    pub uploader: Option<String>,
    pub duration: Option<f64>,
    pub upload_date: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct PlaylistEntry {
    pub id: Option<String>,
    pub title: Option<String>,
    pub duration: Option<f64>,
    pub availability: Option<String>,
}

impl PlaylistEntry {
    pub fn unavailable(&self) -> Option<&'static str> {
        match (self.availability.as_deref(), self.title.as_deref()) {
            (Some("private"), _) | (_, Some("[Private video]")) => Some("Riêng tư"),
            (_, Some("[Deleted video]")) => Some("Đã xóa"),
            (Some("premium_only" | "subscriber_only" | "needs_auth"), _) => {
                Some("Cần quyền truy cập")
            }
            _ if !self.id.as_deref().is_some_and(is_video_id) => Some("Không khả dụng"),
            _ => None,
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct PlaylistInfo {
    pub mix: bool,
    pub title: Option<String>,
    pub channel: Option<String>,
    pub uploader: Option<String>,
    pub playlist_count: Option<usize>,
    pub entries: Vec<Option<PlaylistEntry>>,
}

#[derive(Debug)]
pub enum Preview {
    Playlist(PlaylistInfo),
    Video(VideoInfo),
}

#[derive(Debug)]
pub struct SelectedItem {
    pub index: usize,
    pub id: String,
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

#[derive(Debug)]
pub struct Request {
    pub url: String,
    pub folder: PathBuf,
    pub playlist: bool,
    pub items: Vec<SelectedItem>,
    pub audio: bool,
    pub height: Option<u32>,
}
// Limit concurrent fragments, not the number of videos downloaded at once.
fn fragment_workers(cores: usize, audio: bool, playlist: bool) -> usize {
    let limit = if audio {
        2
    } else if playlist {
        3
    } else {
        4
    };
    cores.div_ceil(2).clamp(1, limit)
}

impl Request {
    pub fn mix_url(&self) -> Option<String> {
        if self.playlist {
            mix_url(&self.url)
        } else {
            None
        }
    }

    pub fn args(&self) -> Vec<String> {
        let mix = self.mix_url().is_some();
        let mut args = vec![
            if self.playlist && !mix {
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
                "download:PROGRESS %(info.vcodec)s %(info.acodec)s %(progress._percent_str)s",
                "--print",
                r#"before_dl:ITEM %(.{id,playlist_index,playlist_autonumber,n_entries,title})j"#,
                "--print",
                r#"after_move:FILE %(.{id,playlist_index,filepath})j"#,
                "-N",
            ]
            .map(String::from),
        );
        let cores = std::thread::available_parallelism().map_or(2, usize::from);
        args.push(fragment_workers(cores, self.audio, self.playlist).to_string());
        args.push("-P".into());
        args.push(self.folder.to_string_lossy().into_owned());
        args.push("-o".into());
        args.push(if mix {
            "YouTube Mix/%(title).160B [%(id)s].%(ext)s"
        } else if self.playlist {
            "%(playlist_title,playlist,uploader)s/%(playlist_index)03d - %(title).160B [%(id)s].%(ext)s"
        } else {
            "%(title).160B [%(id)s].%(ext)s"
        }.into());
        args.push("--".into());
        if mix {
            // Mix positions can change on each query. Use the selected snapshot only.
            args.extend(
                self.items
                    .iter()
                    .map(|item| format!("https://www.youtube.com/watch?v={}", item.id)),
            );
        } else {
            args.push(self.url.clone());
        }
        args
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mix_seed_and_snapshot() {
        let original = "https://www.youtube.com/playlist?list=RDCpnlt4psFbg";
        assert_eq!(
            mix_url(original).unwrap(),
            "https://www.youtube.com/watch?v=Cpnlt4psFbg&list=RDCpnlt4psFbg"
        );
        assert_eq!(
            mix_url("https://youtu.be/jNQXAC9IVRw?list=RDMM").unwrap(),
            "https://www.youtube.com/watch?v=jNQXAC9IVRw&list=RDMM"
        );
        assert!(mix_url("https://www.youtube.com/playlist?list=PL123").is_none());
        let mut request = Request {
            url: original.into(),
            playlist: true,
            items: vec![
                SelectedItem {
                    index: 2,
                    id: "jNQXAC9IVRw".into(),
                },
                SelectedItem {
                    index: 4,
                    id: "oIDvyxFjXPw".into(),
                },
            ],
            folder: PathBuf::new(),
            audio: false,
            height: None,
        };
        let args = request.args();
        assert!(args.contains(&"--no-playlist".to_string()));
        let pos = args.iter().position(|s| s == "--").unwrap();
        assert_eq!(
            &args[pos + 1..],
            &[
                "https://www.youtube.com/watch?v=jNQXAC9IVRw",
                "https://www.youtube.com/watch?v=oIDvyxFjXPw"
            ]
        );
        request.url = "https://www.youtube.com/watch?v=jNQXAC9IVRw&list=RDMM".into();
        request.playlist = false;
        request.items.clear();
        assert_eq!(request.args().last(), Some(&request.url));
    }

    #[test]
    fn fragment_limits() {
        assert_eq!(fragment_workers(1, false, false), 1);
        assert_eq!(fragment_workers(4, false, false), 2);
        assert_eq!(fragment_workers(16, false, false), 4);
        assert_eq!(fragment_workers(16, false, true), 3);
        assert_eq!(fragment_workers(16, true, true), 2);
    }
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
            items: vec![],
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
    fn saving_recent_folders_preserves_other_settings() {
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
