//! Small HTML helpers: escaping, a sliver of inline Markdown, and syntax highlighting for the
//! Rust, TOML and shell snippets the crate pages show.

use std::fmt::Write;

/// Escapes text for HTML element content and attribute values.
pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Inline Markdown: `code`, **bold** and [text](url), read left to right so each may hold the
/// others. Everything else is escaped.
pub fn md(s: &str) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        if let Some(body) = rest.strip_prefix('`')
            && let Some(end) = body.find('`')
        {
            write!(out, "<code>{}</code>", esc(&body[..end])).unwrap();
            i += end + 2;
            continue;
        }
        if let Some(body) = rest.strip_prefix("**")
            && let Some(end) = body.find("**")
        {
            write!(out, "<strong>{}</strong>", md(&body[..end])).unwrap();
            i += end + 4;
            continue;
        }
        if rest.starts_with('[')
            && let Some(close) = rest.find("](")
            && let Some(paren) = rest[close..].find(')')
        {
            let (text, url) = (&rest[1..close], &rest[close + 2..close + paren]);
            write!(out, "<a href=\"{}\">{}</a>", esc(url), md(text)).unwrap();
            i += close + paren + 1;
            continue;
        }
        let c = rest.chars().next().unwrap();
        out.push_str(&esc(c.encode_utf8(&mut [0; 4])));
        i += c.len_utf8();
    }
    out
}

/// Wraps a slug-like heading into an id.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while", "Some", "None", "Ok", "Err",
];

/// Highlights Rust source as HTML.
pub fn rust(src: &str) -> String {
    let chars: Vec<char> = src.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let span = |out: &mut String, class: &str, text: &str| {
        write!(out, "<span class=\"tok-{class}\">{}</span>", esc(text)).unwrap();
    };
    while i < chars.len() {
        let c = chars[i];
        let rest: String = chars[i..chars.len().min(i + 4)].iter().collect();
        // Comments, to the end of the line.
        if rest.starts_with("//") {
            let end = chars[i..].iter().position(|&c| c == '\n').map_or(chars.len(), |p| i + p);
            span(&mut out, "com", &chars[i..end].iter().collect::<String>());
            i = end;
            continue;
        }
        // Raw strings: r"..", r#".."#, br#".."#.
        let raw_start = if rest.starts_with("br") { Some(2) } else if c == 'r' { Some(1) } else { None };
        if let Some(skip) = raw_start {
            let mut j = i + skip;
            let mut hashes = 0;
            while j < chars.len() && chars[j] == '#' {
                hashes += 1;
                j += 1;
            }
            let ident_before = i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_');
            if !ident_before && j < chars.len() && chars[j] == '"' && (hashes > 0 || skip >= 1) {
                let close: String = std::iter::once('"').chain(std::iter::repeat_n('#', hashes)).collect();
                let body: String = chars[j + 1..].iter().collect();
                if let Some(p) = body.find(&close) {
                    let len = body[..p].chars().count() + close.chars().count();
                    span(&mut out, "str", &chars[i..j + 1 + len].iter().collect::<String>());
                    i = j + 1 + len;
                    continue;
                }
            }
        }
        // Strings and byte strings.
        if c == '"' || (c == 'b' && chars.get(i + 1) == Some(&'"')) {
            let mut j = if c == 'b' { i + 2 } else { i + 1 };
            while j < chars.len() && chars[j] != '"' {
                if chars[j] == '\\' {
                    j += 1;
                }
                j += 1;
            }
            let end = (j + 1).min(chars.len());
            span(&mut out, "str", &chars[i..end].iter().collect::<String>());
            i = end;
            continue;
        }
        // Character literals ('a', '\n'); lifetimes are left alone.
        if c == '\'' {
            let lit = if chars.get(i + 1) == Some(&'\\') {
                chars[i + 2..].iter().position(|&c| c == '\'').map(|p| i + 3 + p)
            } else if chars.get(i + 2) == Some(&'\'') {
                Some(i + 3)
            } else {
                None
            };
            if let Some(end) = lit {
                span(&mut out, "str", &chars[i..end].iter().collect::<String>());
                i = end;
                continue;
            }
        }
        // Numbers, stopping before a range's "..".
        if c.is_ascii_digit() {
            let mut j = i;
            while j < chars.len()
                && (chars[j].is_ascii_alphanumeric() || chars[j] == '_' || (chars[j] == '.' && chars.get(j + 1).is_some_and(|d| d.is_ascii_digit())))
            {
                j += 1;
            }
            span(&mut out, "num", &chars[i..j].iter().collect::<String>());
            i = j;
            continue;
        }
        // Identifiers: keywords, macros, types and function calls.
        if c.is_alphabetic() || c == '_' {
            let mut j = i;
            while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_') {
                j += 1;
            }
            let word: String = chars[i..j].iter().collect();
            let next = chars.get(j).copied();
            if KEYWORDS.contains(&word.as_str()) {
                span(&mut out, "kw", &word);
            } else if next == Some('!') {
                span(&mut out, "mac", &format!("{word}!"));
                j += 1;
            } else if word.chars().next().is_some_and(char::is_uppercase) {
                span(&mut out, "ty", &word);
            } else if next == Some('(') {
                span(&mut out, "fn", &word);
            } else {
                out.push_str(&esc(&word));
            }
            i = j;
            continue;
        }
        if c == '#' && chars.get(i + 1).is_some_and(|&n| n == '[' || n == '!') {
            let end = chars[i..].iter().position(|&c| c == ']').map_or(chars.len(), |p| i + p + 1);
            span(&mut out, "mac", &chars[i..end].iter().collect::<String>());
            i = end;
            continue;
        }
        out.push_str(&esc(&c.to_string()));
        i += 1;
    }
    out
}

/// Highlights TOML: tables, keys, strings and comments.
pub fn toml(src: &str) -> String {
    let mut out = String::new();
    for (n, line) in src.lines().enumerate() {
        if n > 0 {
            out.push('\n');
        }
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            write!(out, "<span class=\"tok-com\">{}</span>", esc(line)).unwrap();
        } else if trimmed.starts_with('[') {
            write!(out, "<span class=\"tok-kw\">{}</span>", esc(line)).unwrap();
        } else if let Some(eq) = line.find(" = ") {
            write!(out, "<span class=\"tok-ty\">{}</span> = ", esc(&line[..eq])).unwrap();
            let value = &line[eq + 3..];
            let mut in_str = false;
            for c in value.chars() {
                if c == '"' {
                    if in_str {
                        out.push_str("&quot;</span>");
                    } else {
                        out.push_str("<span class=\"tok-str\">&quot;");
                    }
                    in_str = !in_str;
                } else {
                    out.push_str(&esc(&c.to_string()));
                }
            }
        } else {
            out.push_str(&esc(line));
        }
    }
    out
}

/// Highlights shell commands: comments only.
pub fn shell(src: &str) -> String {
    let mut out = String::new();
    for (n, line) in src.lines().enumerate() {
        if n > 0 {
            out.push('\n');
        }
        match line.find(" #") {
            Some(p) => write!(out, "{}<span class=\"tok-com\">{}</span>", esc(&line[..p]), esc(&line[p..])).unwrap(),
            None => out.push_str(&esc(line)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_markdown() {
        assert_eq!(md("a `b<c>` **d** [e](f)"), "a <code>b&lt;c&gt;</code> <strong>d</strong> <a href=\"f\">e</a>");
        assert_eq!(md("[`x`](y)"), "<a href=\"y\"><code>x</code></a>");
    }

    #[test]
    fn rust_tokens() {
        let h = rust("let x = r#\"a\"#; // hi");
        assert!(h.contains("tok-kw\">let") && h.contains("tok-str\">r#&quot;a&quot;#") && h.contains("tok-com\">// hi"));
        assert!(rust("0..10").contains("tok-num\">0</span>.."));
        assert!(rust("fn f<'a>(x: &'a str)").contains("&#39;a"));
    }
}
