use super::{PlaylistView, PreviewView};
use crate::model::{PlaylistInfo, VideoInfo};
use egui::TextureHandle;
use std::{
    collections::VecDeque,
    sync::Arc,
    time::{Duration, Instant},
};

const TTL: Duration = Duration::from_secs(300);
const MAX_RESULTS: usize = 8;
const MAX_ROWS: usize = 2_000;

pub(super) type Key = (String, bool);

// Only cache metadata. A hit must never restore the previous download's
// progress, output paths or the user's old checkboxes.
enum Snapshot {
    Video(VideoInfo, Option<TextureHandle>),
    Playlist(Arc<PlaylistInfo>),
}

impl Snapshot {
    fn rows(&self) -> usize {
        match self {
            Self::Video(..) => 0,
            Self::Playlist(info) => info.entries.len(),
        }
    }
}

#[derive(Default)]
pub(super) struct PreviewCache(VecDeque<(Key, Instant, Snapshot)>);

impl PreviewCache {
    pub fn lookup(&mut self, key: &Key, refresh: bool) -> Option<PreviewView> {
        self.0.retain(|(_, at, _)| at.elapsed() < TTL);
        let i = self.0.iter().position(|(k, _, _)| k == key)?;
        let hit = self.0.remove(i)?;
        if refresh {
            return None;
        }
        let view = match &hit.2 {
            Snapshot::Video(info, image) => PreviewView::Video(info.clone(), image.clone()),
            Snapshot::Playlist(info) => PreviewView::Playlist(PlaylistView::new(info.clone())),
        };
        self.0.push_back(hit);
        Some(view)
    }

    pub fn remember(&mut self, key: Key, view: &PreviewView) {
        let snapshot = match view {
            PreviewView::Video(info, image) => Snapshot::Video(info.clone(), image.clone()),
            PreviewView::Playlist(view) => Snapshot::Playlist(view.info.clone()),
        };
        if snapshot.rows() > MAX_ROWS {
            return;
        }
        let mut rows = snapshot.rows() + self.0.iter().map(|(_, _, s)| s.rows()).sum::<usize>();
        while self.0.len() >= MAX_RESULTS || rows > MAX_ROWS {
            if let Some((_, _, old)) = self.0.pop_front() {
                rows -= old.rows();
            }
        }
        self.0.push_back((key, Instant::now(), snapshot));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_and_separate_modes_with_expiry_and_refresh() {
        let mut cache = PreviewCache::default();
        let view = PreviewView::Playlist(PlaylistView::new(Default::default()));
        for i in 0..=MAX_RESULTS {
            cache.remember((i.to_string(), true), &view);
        }
        assert_eq!(cache.0.len(), MAX_RESULTS);
        assert!(cache.lookup(&("0".into(), true), false).is_none());
        let key = ("1".into(), true);
        assert!(cache.lookup(&("1".into(), false), false).is_none());
        assert!(cache.lookup(&key, false).is_some());
        cache.0.back_mut().unwrap().1 -= TTL;
        assert!(cache.lookup(&key, false).is_none());
        cache.remember(key.clone(), &view);
        assert!(cache.lookup(&key, true).is_none());
        assert!(cache.lookup(&key, false).is_none());
    }
}
