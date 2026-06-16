use std::io;
use std::path::Path;

pub fn search<'a>(_query: &str, _contents: &'a str, _case_sensitive: bool) -> Vec<&'a str> {
    todo!("search borrowed lines")
}

pub fn search_file(
    _path: impl AsRef<Path>,
    _query: &str,
    _case_sensitive: bool,
) -> io::Result<Vec<String>> {
    todo!("read a file and return matching lines")
}
