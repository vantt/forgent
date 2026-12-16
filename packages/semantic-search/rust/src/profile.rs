//! A profile text as the index reads it, for an owner that renders its profile and wants to prove (in a test, or
//! before it opens the space) that the text reads and places documents the way the owner means.

use pkm_core::structure::placement::{place_one, Facts};
use pkm_core::structure::Profile;

use crate::error::SearchError;

/// A profile text, read the way the index reads it.
#[derive(Debug)]
pub struct ProfileView {
    profile: Profile,
}

impl ProfileView {
    /// Reads `text`. A text the index would refuse is [`SearchError::Invalid`] with the index's reason.
    pub fn read(text: &str) -> Result<ProfileView, SearchError> {
        Profile::parse(text)
            .map(|profile| ProfileView { profile })
            .map_err(|e| SearchError::Invalid(e.to_string()))
    }

    /// Whether the profile declares the corpus read-only to the index (no write lands in it, not even a
    /// proposal).
    pub fn read_only(&self) -> bool {
        self.profile.read_only()
    }

    /// The names of the facets, in profile order.
    pub fn facets(&self) -> Vec<&str> {
        self.profile
            .facets
            .iter()
            .map(|f| f.name.as_str())
            .collect()
    }

    /// The values of `facet`, in profile order; `None` for a facet the profile does not declare.
    pub fn facet_values(&self, facet: &str) -> Option<Vec<&str>> {
        self.profile
            .facet(facet)
            .map(|f| f.values.keys().map(String::as_str).collect())
    }

    /// Whether `value` of `facet` is a place new content may go. False for a value declared as no target, and for
    /// a facet or value the profile does not declare.
    pub fn is_target(&self, facet: &str, value: &str) -> bool {
        self.profile
            .facet(facet)
            .is_some_and(|f| f.values.contains_key(value) && f.is_target(value))
    }

    /// The value of `facet` for the document at `path` (relative to the corpus), judged from the path alone: a
    /// source that reads the document's properties or header lines has nothing to read here and is skipped.
    /// `None` when no source of the facet gives a value.
    pub fn place(&self, facet: &str, path: &str) -> Option<String> {
        place_one(self.profile.facet(facet)?, path, &Facts::default()).map(|placed| placed.value)
    }
}
