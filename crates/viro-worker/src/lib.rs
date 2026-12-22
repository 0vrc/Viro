#![forbid(unsafe_code)]
#![cfg(windows)]

mod client;
mod memory;
mod server;
mod service;

pub use client::WorkerClient;
pub use memory::{MemoryClient, run_memory};
pub use server::{run, service};
pub use service::Service;
