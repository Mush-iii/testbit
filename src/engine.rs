//! BitTorrent engine: librqbit session on its own tokio runtime.
//! UI reads `snapshot()`; commands are fire-and-forget.
use librqbit::{
    api::TorrentIdOrHash, AddTorrent, AddTorrentOptions, ManagedTorrent, Session, SessionOptions, SessionPersistenceConfig,
    TorrentStatsState,
};
use std::{path::PathBuf, sync::Arc};

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Checking,
    Downloading,
    Seeding,
    Paused,
    Error(String),
}

#[derive(Clone, Debug)]
pub struct Row {
    pub id: usize,
    pub name: String,
    pub state: State,
    pub progress: f32,
    pub total: u64,
    pub down: u64,
    pub dl_bps: f64,
    pub ul_bps: f64,
    pub eta: Option<String>,
}

#[derive(Clone)]
pub struct Engine {
    rt: Arc<tokio::runtime::Runtime>,
    session: Arc<Session>,
}

impl Engine {
    pub fn start(dir: PathBuf) -> anyhow::Result<Self> {
        let rt = Arc::new(tokio::runtime::Builder::new_multi_thread().enable_all().build()?);
        std::fs::create_dir_all(&dir)?;
        let opts = SessionOptions {
            persistence: Some(SessionPersistenceConfig::Json { folder: None }),
            fastresume: true,
            ..Default::default()
        };
        let session = rt.block_on(Session::new_with_opts(dir, opts))?;
        Ok(Self { rt, session })
    }

    pub fn add(&self, link_or_path: String, paused: bool) {
        let s = self.session.clone();
        self.rt.spawn(async move {
            let add = if link_or_path.starts_with("magnet:")
                || link_or_path.starts_with("http://")
                || link_or_path.starts_with("https://")
            {
                AddTorrent::from_url(link_or_path)
            } else {
                match AddTorrent::from_local_filename(&link_or_path) {
                    Ok(a) => a,
                    Err(e) => return eprintln!("add: {e}"),
                }
            };
            let opts = AddTorrentOptions { paused, overwrite: true, ..Default::default() };
            if let Err(e) = s.add_torrent(add, Some(opts)).await {
                eprintln!("add: {e:#}");
            }
        });
    }

    fn handle(&self, id: usize) -> Option<Arc<ManagedTorrent>> {
        self.session.get(TorrentIdOrHash::Id(id))
    }

    pub fn pause(&self, id: usize) {
        if let Some(h) = self.handle(id) {
            let s = self.session.clone();
            self.rt.spawn(async move {
                let _ = s.pause(&h).await;
            });
        }
    }

    pub fn resume(&self, id: usize) {
        if let Some(h) = self.handle(id) {
            let s = self.session.clone();
            self.rt.spawn(async move {
                let _ = s.unpause(&h).await;
            });
        }
    }

    pub fn remove(&self, id: usize, delete_files: bool) {
        let s = self.session.clone();
        self.rt.spawn(async move {
            let _ = s.delete(TorrentIdOrHash::Id(id), delete_files).await;
        });
    }

    pub fn snapshot(&self) -> Vec<Row> {
        let mut rows: Vec<Row> = self.session.with_torrents(|it| {
            it.map(|(id, h)| {
                let st = h.stats();
                let state = match (&st.state, st.finished) {
                    (TorrentStatsState::Initializing, _) => State::Checking,
                    (TorrentStatsState::Paused, _) => State::Paused,
                    (TorrentStatsState::Error, _) => {
                        State::Error(st.error.clone().unwrap_or_default())
                    }
                    (_, true) => State::Seeding,
                    _ => State::Downloading,
                };
                let (dl, ul, eta) = match &st.live {
                    Some(l) => (
                        l.download_speed.mbps * 1024.0 * 1024.0,
                        l.upload_speed.mbps * 1024.0 * 1024.0,
                        l.time_remaining.as_ref().map(|t| t.to_string()),
                    ),
                    None => (0.0, 0.0, None),
                };
                Row {
                    id,
                    name: h.name().unwrap_or_else(|| "fetching metadata…".into()),
                    state,
                    progress: if st.total_bytes > 0 {
                        st.progress_bytes as f32 / st.total_bytes as f32
                    } else {
                        0.0
                    },
                    total: st.total_bytes,
                    down: st.progress_bytes,
                    dl_bps: dl,
                    ul_bps: ul,
                    eta,
                }
            })
            .collect()
        });
        rows.sort_by_key(|r| r.id);
        rows
    }
}

pub fn bytes(n: u64) -> String {
    const U: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let (mut v, mut i) = (n as f64, 0);
    while v >= 1024.0 && i < 4 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 { format!("{n} B") } else { format!("{v:.1} {}", U[i]) }
}

pub fn rate(bps: f64) -> String {
    if bps < 1.0 { "—".into() } else { format!("{}/s", bytes(bps as u64)) }
}
