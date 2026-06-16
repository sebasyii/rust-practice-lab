pub fn byte_lengths(words: &[&str]) -> Vec<usize> {
    words.iter().map(|word| word.len()).collect()
}

pub fn longest<'a>(words: &'a [&'a str]) -> Option<&'a str> {
    words.iter().max_by_key(|word| word.len()).copied()
}

pub fn is_blank(input: &str) -> bool {
    input.trim().is_empty()
}
