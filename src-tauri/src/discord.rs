use discord_rich_presence::{DiscordIpc, DiscordIpcClient, activity};
use std::{
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

const APP_ID: &str = "1475182444490653898";
const RETRY_INTERVAL: Duration = Duration::from_secs(15);
const APP_LABEL: &str = "VNexus - Visual Novel Game Launcher";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscordGame {
    pub game_id: String,
    pub title: String,
    pub started_at: i64,
    pub cover_url: Option<String>,
    pub disabled: bool,
    pub hide_cover: bool,
}

#[derive(Clone)]
pub struct DiscordService {
    inner: Arc<DiscordInner>,
}

struct DiscordInner {
    sender: Sender<Command>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl DiscordService {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        let worker = match thread::Builder::new()
            .name("vnexus-discord".into())
            .spawn(move || run(receiver))
        {
            Ok(worker) => Some(worker),
            Err(error) => {
                log::error!("failed to start the Discord worker: {error}");
                None
            }
        };
        Self {
            inner: Arc::new(DiscordInner {
                sender,
                worker: Mutex::new(worker),
            }),
        }
    }

    pub fn sync(&self, enabled: bool, games: Vec<DiscordGame>) {
        let _ = self.inner.sender.send(Command::Sync { enabled, games });
    }

    pub fn shutdown(&self) {
        let worker = self
            .inner
            .worker
            .lock()
            .expect("Discord worker lock poisoned")
            .take();
        if let Some(worker) = worker {
            let _ = self.inner.sender.send(Command::Shutdown);
            if worker.join().is_err() {
                log::error!("Discord worker stopped unexpectedly");
            }
        }
    }
}

impl Default for DiscordService {
    fn default() -> Self {
        Self::new()
    }
}

enum Command {
    Sync {
        enabled: bool,
        games: Vec<DiscordGame>,
    },
    Shutdown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DesiredPresence {
    game_id: String,
    details: String,
    started_at: i64,
    cover_url: Option<String>,
}

fn run(receiver: Receiver<Command>) {
    let mut client = None;
    let mut desired = None;
    let mut applied = None;

    loop {
        match receiver.recv_timeout(RETRY_INTERVAL) {
            Ok(Command::Sync { enabled, games }) => desired = select_presence(enabled, &games),
            Ok(Command::Shutdown) | Err(RecvTimeoutError::Disconnected) => {
                close_client(&mut client);
                return;
            }
            Err(RecvTimeoutError::Timeout) => {}
        }

        if (desired != applied || (desired.is_some() && client.is_none()))
            && apply(&mut client, desired.as_ref())
        {
            applied.clone_from(&desired);
        }
    }
}

fn select_presence(enabled: bool, games: &[DiscordGame]) -> Option<DesiredPresence> {
    enabled
        .then(|| games.iter().rev().find(|game| !game.disabled))
        .flatten()
        .map(|game| DesiredPresence {
            game_id: game.game_id.clone(),
            details: truncate(&format!("Playing {}", game.title), 128),
            started_at: game.started_at,
            cover_url: (!game.hide_cover)
                .then(|| game.cover_url.as_deref().and_then(https_url))
                .flatten(),
        })
}

fn apply(client: &mut Option<DiscordIpcClient>, desired: Option<&DesiredPresence>) -> bool {
    let Some(desired) = desired else {
        if let Some(active) = client.as_mut()
            && let Err(error) = active.clear_activity()
        {
            log::debug!("Discord RPC clear failed: {error}");
            close_client(client);
            return false;
        }
        return true;
    };

    if client.is_none() {
        let mut connected = DiscordIpcClient::new(APP_ID);
        if let Err(error) = connected.connect() {
            log::debug!("Discord is unavailable: {error}");
            return false;
        }
        *client = Some(connected);
    }

    let mut assets = activity::Assets::new()
        .large_image("base")
        .large_text(APP_LABEL);
    if let Some(cover_url) = &desired.cover_url {
        assets = assets
            .large_image(cover_url.clone())
            .large_text(desired.details.trim_start_matches("Playing ").to_string())
            .small_image("base")
            .small_text(APP_LABEL);
    }
    let activity = activity::Activity::new()
        .details(desired.details.clone())
        .timestamps(activity::Timestamps::new().start(desired.started_at.saturating_mul(1_000)))
        .assets(assets);

    if let Some(active) = client.as_mut()
        && let Err(error) = active.set_activity(activity)
    {
        log::debug!("Discord RPC update failed: {error}");
        close_client(client);
        return false;
    }
    true
}

fn close_client(client: &mut Option<DiscordIpcClient>) {
    if let Some(mut active) = client.take() {
        let _ = active.clear_activity();
        let _ = active.close();
    }
}

fn https_url(value: &str) -> Option<String> {
    let url = reqwest::Url::parse(value).ok()?;
    (url.scheme() == "https").then(|| url.to_string())
}

fn truncate(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(id: &str, started_at: i64) -> DiscordGame {
        DiscordGame {
            game_id: id.into(),
            title: id.into(),
            started_at,
            cover_url: None,
            disabled: false,
            hide_cover: false,
        }
    }

    #[test]
    fn newest_eligible_game_owns_presence() {
        let mut disabled = game("disabled", 30);
        disabled.disabled = true;
        let games = vec![game("older", 10), disabled, game("newer", 20)];
        assert_eq!(select_presence(true, &games).unwrap().game_id, "newer");
        let tied = vec![game("z-first", 20), game("a-second", 20)];
        assert_eq!(select_presence(true, &tied).unwrap().game_id, "a-second");
        assert!(select_presence(false, &games).is_none());
    }

    #[test]
    fn cover_requires_https_and_permission() {
        let mut candidate = game("game", 10);
        candidate.cover_url = Some("http://example.com/cover.jpg".into());
        assert!(
            select_presence(true, &[candidate.clone()])
                .unwrap()
                .cover_url
                .is_none()
        );
        candidate.cover_url = Some("https://example.com/cover.jpg".into());
        assert!(
            select_presence(true, &[candidate.clone()])
                .unwrap()
                .cover_url
                .is_some()
        );
        candidate.hide_cover = true;
        assert!(
            select_presence(true, &[candidate])
                .unwrap()
                .cover_url
                .is_none()
        );
    }
}
