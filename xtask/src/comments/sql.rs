use super::end_of;

pub fn comments(text: &str) -> Vec<usize> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let rest = &bytes[at..];
        if rest.starts_with(b"--") {
            found.push(at);
            at = end_of(bytes, at + 2, b"\n");
        } else if rest.starts_with(b"/*") {
            found.push(at);
            at = end_of_block_comment(bytes, at);
        } else if bytes[at] == b'\'' {
            at = end_of_quoted(bytes, at, escape_string_starts(bytes, at));
        } else if bytes[at] == b'"' {
            at = end_of_quoted(bytes, at, false);
        } else if let Some(tag) = dollar_quote_tag(text, at) {
            let body = at + tag.len();
            at = text[body..]
                .find(tag)
                .map_or(bytes.len(), |close| body + close + tag.len());
        } else {
            at += 1;
        }
    }
    found
}

fn end_of_block_comment(bytes: &[u8], open: usize) -> usize {
    let mut depth = 0;
    let mut at = open;
    while at < bytes.len() {
        if bytes[at..].starts_with(b"/*") {
            depth += 1;
            at += 2;
        } else if bytes[at..].starts_with(b"*/") {
            depth -= 1;
            at += 2;
            if depth == 0 {
                return at;
            }
        } else {
            at += 1;
        }
    }
    bytes.len()
}

fn end_of_quoted(bytes: &[u8], open: usize, backslash_escapes: bool) -> usize {
    let quote = bytes[open];
    let mut at = open + 1;
    while at < bytes.len() {
        if backslash_escapes && bytes[at] == b'\\' {
            at += 2;
        } else if bytes[at] == quote {
            return at + 1;
        } else {
            at += 1;
        }
    }
    bytes.len()
}

fn escape_string_starts(bytes: &[u8], quote: usize) -> bool {
    let Some(prefix) = quote.checked_sub(1).map(|at| bytes[at]) else {
        return false;
    };
    let before_prefix = quote.checked_sub(2).map(|at| bytes[at]);
    matches!(prefix, b'E' | b'e') && !before_prefix.is_some_and(is_identifier_byte)
}

fn dollar_quote_tag(text: &str, at: usize) -> Option<&str> {
    let bytes = text.as_bytes();
    if bytes[at] != b'$'
        || at
            .checked_sub(1)
            .is_some_and(|before| is_identifier_byte(bytes[before]))
    {
        return None;
    }
    let name_length = bytes[at + 1..]
        .iter()
        .take_while(|byte| is_identifier_byte(**byte))
        .count();
    let close = at + 1 + name_length;
    let starts_with_digit = bytes.get(at + 1).is_some_and(u8::is_ascii_digit);
    (bytes.get(close) == Some(&b'$') && !starts_with_digit).then(|| &text[at..=close])
}

fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}

#[cfg(test)]
mod tests {
    use super::comments;

    #[test]
    fn 두_줄표_주석을_찾는다() {
        assert_eq!(comments("-- 표\nCREATE TABLE a (id int);"), vec![0]);
        assert_eq!(comments("CREATE TABLE a (id int); -- 표").len(), 1);
    }

    #[test]
    fn 블록_주석을_찾는다() {
        assert_eq!(comments("SELECT /* 하나 */ 1;"), vec![7]);
        assert_eq!(comments("SELECT /* 바깥 /* 안 */ 바깥 */ 1;"), vec![7]);
    }

    #[test]
    fn 문자열_속_표시는_주석이_아니다() {
        let source = r#"
            INSERT INTO a (url, note) VALUES ('https://example.com/a//b', 'it''s -- 아님');
            SELECT E'\' -- 아님', "열 -- 이름", 10 - -1;
            CREATE FUNCTION f() RETURNS int AS $$ SELECT 1 -- 아님
            $$ LANGUAGE sql;
            CREATE FUNCTION g() RETURNS int AS $body$ /* 아님 */ SELECT $1 $body$ LANGUAGE sql;
        "#;
        assert_eq!(comments(source), Vec::<usize>::new());
    }

    #[test]
    fn 자리표시자_뒤의_두_줄표는_주석이다() {
        assert_eq!(comments("SELECT $1 -- 값\n").len(), 1);
    }
}
