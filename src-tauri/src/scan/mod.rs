//! Finds installed games. Each launcher takes its root paths so tests run on any OS.
#![allow(dead_code)]

pub mod epic;
pub mod gog;
pub mod heroic;
pub mod lutris;
pub mod steam;

use crate::model::ScanResult;

pub fn scan_all() -> ScanResult {
    ScanResult::default()
}
