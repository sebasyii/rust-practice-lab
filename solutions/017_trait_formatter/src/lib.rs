pub trait Formatter {
    fn format(&self, value: &str) -> String;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct UppercaseFormatter;

impl Formatter for UppercaseFormatter {
    fn format(&self, value: &str) -> String {
        value.to_uppercase()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefixFormatter {
    prefix: String,
}

impl PrefixFormatter {
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
        }
    }
}

impl Formatter for PrefixFormatter {
    fn format(&self, value: &str) -> String {
        format!("{}{}", self.prefix, value)
    }
}

pub fn format_all<F: Formatter>(formatter: &F, values: &[&str]) -> Vec<String> {
    values.iter().map(|value| formatter.format(value)).collect()
}
