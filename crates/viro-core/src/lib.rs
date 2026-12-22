#![forbid(unsafe_code)]

pub mod apps;
pub mod catalog;
pub mod engine;
pub mod error;
pub mod facts;
pub mod games;
pub mod jobs;
pub mod journal;
pub mod measure;
pub mod memory;
pub mod mode;
pub mod own;
pub mod plan;
pub mod profile_file;
pub mod protocol;
pub mod report;
pub mod resource;
pub mod startup;
pub mod state;
pub mod tweak;

#[cfg(test)]
mod fake;
pub mod usage;
