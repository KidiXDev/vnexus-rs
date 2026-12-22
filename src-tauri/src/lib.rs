mod app;
mod assets;
mod commands;
mod config;
mod db;
mod discord;
mod error;
mod game_window;
mod installer;
mod library;
mod magpie;
mod models;
mod remote_play;
mod screenshot;
mod session;
mod steam;
mod transfers;
mod translator;
mod validation;
mod vndb;
mod walkthrough;
#[cfg(windows)]
mod windows_file;

pub use app::run;

pub(crate) const APP_VERSION: &str = match option_env!("VNEXUS_VERSION") {
    Some(version) => version,
    None => "dev",
};

pub(crate) fn user_agent() -> String {
    format!("VNexus/{APP_VERSION}")
}

pub(crate) fn metadata_client() -> Result<reqwest::Client, reqwest::Error> {
    use std::time::Duration;

    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(15))
        .user_agent(user_agent())
        .build()
}

pub(crate) async fn run_blocking<T: Send + 'static>(
    task: impl FnOnce() -> error::AppResult<T> + Send + 'static,
    on_join_error: impl FnOnce(tokio::task::JoinError) -> error::AppError,
) -> error::AppResult<T> {
    tokio::task::spawn_blocking(task)
        .await
        .map_err(on_join_error)?
}
