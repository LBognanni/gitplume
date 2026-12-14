//! Gherkin (`.feature`) highlighting, line by line: the language has no
//! tree-sitter grammar on crates.io and is simple enough not to need one.

use std::ops::Range;

use ratatui::style::Color;

use crate::highlight::capture_color;

const KEYWORDS: [&str; 15] = [
    "Feature:",
    "Rule:",
    "Background:",
    "Scenario Outline:",
    "Scenario Template:",
    "Scenario:",
    "Examples:",
    "Example:",
    "Scenarios:",
    "Given ",
    "When ",
    "Then ",
    "And ",
    "But ",
    "* ",
];

/// Lines that belong to a `"""` or ``` doc string, delimiters included.
pub(crate) fn doc_strings(lines: &[&str]) -> Vec<bool> {
    let mut inside = false;
    lines
        .iter()
        .map(|line| {
            let trimmed = line.trim_start();
            let delimiter = trimmed.starts_with("\"\"\"") || trimmed.starts_with("```");
            let flagged = inside || delimiter;
            inside ^= delimiter;
            flagged
        })
        .collect()
}

/// Colored byte ranges of one Gherkin line: comments, tags, keywords, doc
/// strings, quoted strings, `<placeholders>`, and table pipes.
pub(crate) fn line(line: &str, doc_string: bool) -> Vec<(Range<usize>, Color)> {
    let start = line.len() - line.trim_start().len();
    let rest = &line[start..];
    if doc_string || rest.starts_with('#') {
        let name = if doc_string { "string" } else { "comment" };
        return vec![(start..line.len(), capture_color(name))];
    }
    let mut runs = Vec::new();
    if rest.starts_with('@') {
        let mut offset = start;
        for word in rest.split(' ') {
            if word.starts_with('@') {
                runs.push((offset..offset + word.len(), capture_color("attribute")));
            }
            offset += word.len() + 1;
        }
        return runs;
    }
    let mut i = start;
    if let Some(keyword) = KEYWORDS.iter().find(|k| rest.starts_with(*k)) {
        runs.push((
            start..start + keyword.trim_end().len(),
            capture_color("keyword"),
        ));
        i += keyword.len();
    }
    while i < line.len() {
        let close = match line.as_bytes()[i] {
            b'"' => Some(('"', "string")),
            b'<' => Some(('>', "variable.parameter")),
            b'|' => {
                runs.push((i..i + 1, capture_color("operator")));
                None
            }
            _ => None,
        };
        if let Some((close, name)) = close
            && let Some(len) = line[i + 1..].find(close)
        {
            runs.push((i..i + len + 2, capture_color(name)));
            i += len + 2;
        } else {
            i += 1;
        }
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gherkin_colors_keywords_tags_comments_strings_placeholders_and_doc_strings() {
        let lines = [
            "@smoke @login",
            "Feature: Login",
            "  # a comment",
            "  Scenario Outline: sign in",
            "    Given a user named \"<name>\"",
            "    And the note:",
            "      \"\"\"",
            "      Then plain text",
            "      \"\"\"",
            "    Then they see <page>",
            "    | name | page |",
        ];
        let doc_strings = doc_strings(&lines);
        let color_at = |line: usize, token: &str| {
            let offset = lines[line].find(token).unwrap();
            super::line(lines[line], doc_strings[line])
                .into_iter()
                .find(|(r, _)| r.contains(&offset))
                .map(|(_, c)| c)
        };

        let keyword = color_at(1, "Feature");
        assert!(keyword.is_some());
        assert_eq!(color_at(3, "Scenario Outline"), keyword);
        assert_eq!(color_at(4, "Given"), keyword);
        assert_eq!(color_at(9, "Then"), keyword);
        assert_eq!(color_at(1, "Login"), None);
        assert_eq!(color_at(4, "a user"), None);
        assert_eq!(color_at(0, "@login"), color_at(0, "@smoke"));
        let doc_string = color_at(7, "Then");
        let tag = color_at(0, "@smoke");
        let comment = color_at(2, "comment");
        let string = color_at(4, "\"");
        let placeholder = color_at(9, "<page>");
        let pipe = color_at(10, "|");
        let colors = [keyword, tag, comment, string, placeholder, pipe];
        assert!(colors.iter().all(Option::is_some));
        for (i, a) in colors.iter().enumerate() {
            for b in &colors[i + 1..] {
                assert_ne!(a, b);
            }
        }
        assert_eq!(doc_string, string);
        assert_eq!(color_at(6, "\"\"\""), string);
        assert_eq!(color_at(10, "name"), None);
    }
}
