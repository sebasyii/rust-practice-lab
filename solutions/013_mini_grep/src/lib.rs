use std::fs;
use std::io;
use std::path::Path;

pub fn search<'a>(query: &str, contents: &'a str, case_sensitive: bool) -> Vec<&'a str> {
    if case_sensitive {
        contents.lines().filter(|line| line.contains(query)).collect()
    } else {
        let query = query.to_lowercase();
        contents
            .lines()
            .filter(|line| line.to_lowercase().contains(&query))
            .collect()
    }
}

pub fn search_file(
    path: impl AsRef<Path>,
    query: &str,
    case_sensitive: bool,
) -> io::Result<Vec<String>> {
    let contents = fs::read_to_string(path)?;
    Ok(search(query, &contents, case_sensitive)
        .into_iter()
        .map(str::to_string)
        .collect())
}
