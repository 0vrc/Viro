#![forbid(unsafe_code)]
#![cfg(windows)]

mod client;
mod server;

pub use client::WorkerClient;
pub use server::run;
