//! Phones running TidyTag Companion (docs/phone-protocol.md).

pub mod client;
#[cfg(windows)]
pub mod usb;
#[cfg(test)]
pub mod testserver;
