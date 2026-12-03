//! A single lint result.

use serde::Serialize;

/// How serious a [`Finding`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The skill violates the spec. Makes `skillcheck` exit with 1.
    Error,
    /// The skill is valid but could be better. Only fails with `--strict`.
    Warning,
}

/// One problem a rule found in one skill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// Id of the rule that produced this finding, for example `"name"`.
    pub rule: &'static str,
    /// Error or warning.
    pub severity: Severity,
    /// Human readable explanation.
    pub message: String,
    /// 1-based line in the file, when we know it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
}

impl Finding {
    /// Build an error finding without a line number.
    ///
    /// ```
    /// use skillcheck::{Finding, Severity};
    ///
    /// let f = Finding::error("name", "name is required");
    /// assert_eq!(f.severity, Severity::Error);
    /// assert_eq!(f.line, None);
    /// ```
    pub fn error(rule: &'static str, message: impl Into<String>) -> Self {
        Self {
            rule,
            severity: Severity::Error,
            message: message.into(),
            line: None,
        }
    }

    /// Build a warning finding without a line number.
    pub fn warning(rule: &'static str, message: impl Into<String>) -> Self {
        Self {
            rule,
            severity: Severity::Warning,
            message: message.into(),
            line: None,
        }
    }

    /// Attach a 1-based line number.
    #[must_use]
    pub fn at_line(mut self, line: usize) -> Self {
        self.line = Some(line);
        self
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn serializes_to_the_documented_shape() {
        let f = Finding::warning("length", "too long").at_line(501);
        let json = serde_json::to_value(&f).unwrap();
        assert_eq!(json["rule"], "length");
        assert_eq!(json["severity"], "warning");
        assert_eq!(json["message"], "too long");
        assert_eq!(json["line"], 501);
    }

    #[test]
    fn omits_line_when_unknown() {
        let json = serde_json::to_value(Finding::error("name", "x")).unwrap();
        assert!(json.get("line").is_none());
    }
}
