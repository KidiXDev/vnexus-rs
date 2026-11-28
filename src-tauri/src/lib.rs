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
mod models;
mod session;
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
