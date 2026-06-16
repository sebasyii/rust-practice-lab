//! A small slug-building library.

/// A URL-friendly lowercase identifier.
///
/// ```
/// let slug = p020_library_crate::Slug::new("Hello, Rust!").expect("slug");
/// assert_eq!(slug.as_str(), "hello-rust");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Slug(String);

impl Slug {
    /// Builds a validated slug from arbitrary input.
    pub fn new(input: &str) -> Option<Self> {
        let mut output = String::new();
        let mut previous_was_dash = false;

        for character in input.chars().flat_map(char::to_lowercase) {
            if character.is_ascii_alphanumeric() {
                output.push(character);
                previous_was_dash = false;
            } else if !output.is_empty() && !previous_was_dash {
                output.push('-');
                previous_was_dash = true;
            }
        }

        while output.ends_with('-') {
            output.pop();
        }

        if output.is_empty() {
            None
        } else {
            Some(Self(output))
        }
    }

    /// Returns the slug as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Convenience wrapper around [`Slug::new`].
pub fn slugify(input: &str) -> Option<Slug> {
    Slug::new(input)
}
