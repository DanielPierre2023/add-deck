//! Project links (shown in Help, About, the CLI and MCP).
//!
//! ADD Deck is ADD Individual Solutions Ltd's modified version of DeckCraft. Its links point
//! only at this fork's public GitHub repository and issue tracker; the ArtCraft community,
//! website and sibling-app links of the original are not part of ADD Deck.

pub const GITHUB: &str = "https://github.com/DanielPierre2023/add-deck";
pub const ISSUES: &str = "https://github.com/DanielPierre2023/add-deck/issues";
/// The app's web page: its repository.
pub const APP_PAGE: &str = GITHUB;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_point_at_this_repository() {
        for link in [GITHUB, ISSUES, APP_PAGE] {
            assert!(link.starts_with("https://github.com/DanielPierre2023/add-deck"), "{link}");
        }
    }
}
