pub trait Formatter {
    fn format(&self, value: &str) -> String;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct UppercaseFormatter;

impl Formatter for UppercaseFormatter {
    fn format(&self, _value: &str) -> String {
        todo!("format the value in uppercase")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefixFormatter {
    _prefix: String,
}

impl PrefixFormatter {
    pub fn new(_prefix: impl Into<String>) -> Self {
        todo!("store the prefix")
    }
}

impl Formatter for PrefixFormatter {
    fn format(&self, _value: &str) -> String {
        todo!("format the value with the configured prefix")
    }
}

pub fn format_all<F: Formatter>(_formatter: &F, _values: &[&str]) -> Vec<String> {
    todo!("format every value")
}
