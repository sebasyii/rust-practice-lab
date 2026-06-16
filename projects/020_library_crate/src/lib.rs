//! A small slug-building library exercise.

/// A URL-friendly lowercase identifier.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Slug(String);

impl Slug {
    /// Builds a validated slug from arbitrary input.
    pub fn new(_input: &str) -> Option<Self> {
        todo!("build and validate a slug")
    }

    /// Returns the slug as a string slice.
    pub fn as_str(&self) -> &str {
        todo!("return the inner slug string")
    }
}

/// Convenience wrapper around [`Slug::new`].
pub fn slugify(_input: &str) -> Option<Slug> {
    todo!("delegate to Slug::new")
}
