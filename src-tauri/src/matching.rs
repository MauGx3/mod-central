//! Matches installed games to the catalogue and the Nexus Mods list.
#![allow(dead_code)]

use crate::catalogue::Catalogue;
use crate::lists::NexusIndex;
use crate::model::{InstalledGame, ModLink};

pub fn normalise(_name: &str) -> String {
    String::new()
}

/// The normalised name without its edition words, if it had any.
pub fn strip_edition(_normalised: &str) -> Option<String> {
    None
}

pub fn links_for(
    _game: &InstalledGame,
    _catalogue: &Catalogue,
    _nexus: &NexusIndex,
) -> Vec<ModLink> {
    Vec::new()
}
