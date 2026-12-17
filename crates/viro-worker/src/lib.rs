#![forbid(unsafe_code)]
#![cfg(windows)]

mod client;
mod server;
mod service;

pub use client::WorkerClient;
pub use server::{run, service};
pub use service::Service;
