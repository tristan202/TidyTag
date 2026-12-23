//! TidyTag's engine without any UI: tag readers, folder scan and settings.

pub mod batch;
pub mod cover;
pub mod decode;
pub mod dirs;
pub mod dump;
pub mod export;
pub mod filename_tags;
pub mod fileops;
pub mod fsl;
pub mod fileio;
pub mod id3sync;
pub mod loudness;
pub mod model;
pub mod mp3gain;
pub mod musicanalysis;
pub mod phone;
pub mod playlist;
pub mod read;
pub mod replaygain;
pub mod rename;
pub mod scan;
pub mod scenario;
pub mod settings;
pub mod tagremove;
pub mod web;
pub mod tags;
pub mod text;
pub mod workbatch;
pub mod write;

#[cfg(test)]
mod phone_tests;
