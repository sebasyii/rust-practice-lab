use p020_library_crate::{slugify, Slug};

#[test]
fn creates_slug_values() {
    let slug = Slug::new("Hello, Rust!").expect("slug");
    assert_eq!(slug.as_str(), "hello-rust");
    assert_eq!(
        slugify("  multiple   spaces  ").expect("slug").as_str(),
        "multiple-spaces"
    );
}

#[test]
fn rejects_empty_slugs() {
    assert_eq!(Slug::new("!!!"), None);
}
