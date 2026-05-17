//! Split delimited text into fields, honouring quoted fields and escapes.
//!
//! The parser is a small state machine so that the same rules apply to the
//! library entry points and to the `fsplit` binary.

use std::fmt;

/// Everything that can go wrong while splitting a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplitError {
    /// The caller passed an empty delimiter string.
    EmptyDelimiter,
    /// A quoted field was opened but never closed.
    UnclosedQuote { line: usize },
    /// A backslash was the last character inside a quoted field.
    DanglingEscape { line: usize },
}

impl fmt::Display for SplitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SplitError::EmptyDelimiter => f.write_str("delimiter must be one character"),
            SplitError::UnclosedQuote { line } => write!(f, "unclosed quote on line {line}"),
            SplitError::DanglingEscape { line } => write!(f, "dangling escape on line {line}"),
        }
    }
}

impl std::error::Error for SplitError {}

/// Split one record. `line_no` is only used to build error messages.
pub fn split_record(record: &str, delim: char, line_no: usize) -> Result<Vec<String>, SplitError> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = record.chars().peekable();
    let mut quoted = false;
    let mut field_open = false;

    while let Some(ch) = chars.next() {
        if quoted {
            match ch {
                '\\' => match chars.next() {
                    Some(escaped) => current.push(escaped),
                    None => return Err(SplitError::DanglingEscape { line: line_no }),
                },
                '"' => {
                    if chars.peek() == Some(&'"') {
                        chars.next();
                        current.push('"');
                    } else {
                        quoted = false;
                    }
                }
                other => current.push(other),
            }
            continue;
        }

        if ch == '"' && !field_open {
            quoted = true;
            field_open = true;
        } else if ch == delim {
            fields.push(std::mem::take(&mut current));
            field_open = false;
        } else {
            current.push(ch);
            field_open = true;
        }
    }

    if quoted {
        return Err(SplitError::UnclosedQuote { line: line_no });
    }

    fields.push(current);
    Ok(fields)
}

/// Split every non-blank line of `text`, keeping one-based line numbers.
pub fn split_records(text: &str, delim: char) -> Result<Vec<Vec<String>>, SplitError> {
    let mut rows = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        rows.push(split_record(line, delim, idx + 1)?);
    }
    Ok(rows)
}

/// Render a field so that delimiters and quotes inside it stay readable.
pub fn quote_field(field: &str, delim: char) -> String {
    let needs_quotes = field.contains(delim)
        || field.contains('"')
        || field.contains('\\')
        || field.starts_with(' ')
        || field.ends_with(' ');

    if !needs_quotes {
        return field.to_string();
    }

    let mut out = String::with_capacity(field.len() + 2);
    out.push('"');
    for ch in field.chars() {
        match ch {
            '"' => out.push_str("\"\""),
            '\\' => out.push_str("\\\\"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_plain_row() {
        let row = split_record("a,b,c", ',', 1).unwrap();
        assert_eq!(row, vec!["a", "b", "c"]);
    }

    #[test]
    fn keeps_delimiter_inside_quotes() {
        let row = split_record("1,\"two,three\",4", ',', 1).unwrap();
        assert_eq!(row, vec!["1", "two,three", "4"]);
    }

    #[test]
    fn doubles_quote_escapes() {
        let row = split_record("\"say \"\"hi\"\"\",x", ',', 2).unwrap();
        assert_eq!(row, vec!["say \"hi\"", "x"]);
    }

    #[test]
    fn reports_unclosed_quote() {
        let err = split_record("\"open", ',', 7).unwrap_err();
        assert_eq!(err, SplitError::UnclosedQuote { line: 7 });
    }
}
