use std::path::PathBuf;

use crate::model::ScanResult;

pub fn scan(_roots: &[PathBuf]) -> ScanResult {
    ScanResult::default()
}
