use super::end_of;

pub fn comments(text: &str) -> Vec<usize> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at..].starts_with(b"/*") {
            found.push(at);
            at = end_of(bytes, at + 2, b"*/");
        } else if matches!(bytes[at], b'"' | b'\'') {
            at = end_of_string(bytes, at);
        } else if starts_unquoted_url(bytes, at) {
            at = end_of(bytes, at, b")");
        } else {
            at += 1;
        }
    }
    found
}

fn end_of_string(bytes: &[u8], open: usize) -> usize {
    let quote = bytes[open];
    let mut at = open + 1;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 2,
            b'\n' => return at + 1,
            byte if byte == quote => return at + 1,
            _ => at += 1,
        }
    }
    bytes.len()
}

fn starts_unquoted_url(bytes: &[u8], at: usize) -> bool {
    let Some(rest) = bytes.get(at..at + 4) else {
        return false;
    };
    if !rest.eq_ignore_ascii_case(b"url(") {
        return false;
    }
    let argument = bytes[at + 4..]
        .iter()
        .find(|byte| !byte.is_ascii_whitespace());
    !matches!(argument, Some(b'"' | b'\''))
}

#[cfg(test)]
mod tests {
    use super::comments;

    #[test]
    fn 블록_주석을_찾는다() {
        assert_eq!(comments("/* 색 */\na { color: red; }"), vec![0]);
        assert_eq!(comments("a { color: red; /* 빨강 */ }"), vec![16]);
        assert_eq!(comments("a { color: red; } /* 닫지 않음").len(), 1);
    }

    #[test]
    fn 문자열과_주소_속_빗금은_주석이_아니다() {
        let source = r#"
            @import url(https://example.com/a.css);
            @import url( "https://example.com/b.css" );
            a::before { content: "/* 아님 */"; }
            a::after { content: '\'/* 아님 */'; }
            b { background: url(data:image/svg+xml;utf8,/*x*/); }
            c { grid-area: 1 / 2 / 3; }
        "#;
        assert_eq!(comments(source), Vec::<usize>::new());
    }

    #[test]
    fn 두_빗금은_css_주석이_아니다() {
        assert!(comments("a { color: red; } // 아님").is_empty());
    }
}
