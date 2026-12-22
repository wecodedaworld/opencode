//! Updates for a fork's own builds. A build made with `OPENCODE_RUNE_UPDATE_REPO` (`owner/repo`)
//! and `OPENCODE_RUNE_UPDATE_KEY` (an Ed25519 public key, 64 hex digits) updates from that
//! repository's GitHub releases and never asks the official feed, whose releases would replace
//! the fork (`.github/workflows/release-fork.yml` builds, signs and publishes them).
//!
//! A fork has no publisher certificate, so the key is what makes a download trusted: every
//! release must be signed with it, and an older one is refused. Both values are read while
//! compiling, so a build with a repository but no usable key fails instead of shipping.

use rune_update::feed::{GitHubReleasesFeed, VersionPolicy};

pub(crate) struct Fork {
    owner: &'static str,
    repo: &'static str,
    pub(crate) key: [u8; 32],
}

pub(crate) const FORK: Option<Fork> = match option_env!("OPENCODE_RUNE_UPDATE_REPO") {
    Some(slug) if !slug.is_empty() => Some(Fork::parse(slug, option_env!("OPENCODE_RUNE_UPDATE_KEY"))),
    _ => None,
};

impl Fork {
    const fn parse(slug: &'static str, key: Option<&str>) -> Self {
        let bytes = slug.as_bytes();
        let mut at = 0;
        while at < bytes.len() && bytes[at] != b'/' {
            at += 1;
        }
        assert!(at > 0 && at + 1 < bytes.len(), "OPENCODE_RUNE_UPDATE_REPO must be owner/repo");
        let (owner, rest) = slug.split_at(at);
        let (_, repo) = rest.split_at(1);
        let Some(hex) = key else { panic!("OPENCODE_RUNE_UPDATE_REPO needs OPENCODE_RUNE_UPDATE_KEY") };
        let hex = hex.as_bytes();
        assert!(hex.len() == 64, "OPENCODE_RUNE_UPDATE_KEY must be 64 hex digits");
        let mut key = [0; 32];
        let mut i = 0;
        while i < 32 {
            key[i] = nibble(hex[2 * i]) << 4 | nibble(hex[2 * i + 1]);
            i += 1;
        }
        Self { owner, repo, key }
    }

    pub(crate) fn url(&self) -> String {
        format!("https://github.com/{}/{}", self.owner, self.repo)
    }

    /// The newest release's signed `latest.json`. Fork versions (`0.0.0-dev-<n>`) don't order as
    /// SemVer, so any other version is an update and the signed sequence number refuses older ones.
    pub(crate) fn feed(&self) -> GitHubReleasesFeed {
        GitHubReleasesFeed::latest_download(self.owner, self.repo).with_version_policy(VersionPolicy::Different)
    }
}

const fn nibble(digit: u8) -> u8 {
    match digit {
        b'0'..=b'9' => digit - b'0',
        b'a'..=b'f' => digit - b'a' + 10,
        _ => panic!("OPENCODE_RUNE_UPDATE_KEY must be lowercase hex"),
    }
}
