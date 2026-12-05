use super::end_of;

pub fn comments(text: &str) -> Vec<usize> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut in_tag = false;
    let mut attribute_quote = None;
    let mut at = 0;
    while at < bytes.len() {
        let rest = &bytes[at..];
        if rest.starts_with(b"{#") {
            found.push(at);
            at = end_of(bytes, at + 2, b"#}");
        } else if rest.starts_with(b"{{") {
            at = end_of_code(bytes, at + 2, b"}}");
        } else if rest.starts_with(b"{%") {
            at = end_of_code(bytes, at + 2, b"%}");
        } else if let Some(quote) = attribute_quote {
            if bytes[at] == quote {
                attribute_quote = None;
            }
            at += 1;
        } else if in_tag {
            match bytes[at] {
                b'"' | b'\'' => attribute_quote = Some(bytes[at]),
                b'>' => in_tag = false,
                _ => {}
            }
            at += 1;
        } else if rest.starts_with(b"<!--") {
            found.push(at);
            at = end_of(bytes, at + 4, b"-->");
        } else {
            in_tag = bytes[at] == b'<' && bytes.get(at + 1).is_some_and(u8::is_ascii_alphabetic);
            at += 1;
        }
    }
    found
}

fn end_of_code(bytes: &[u8], from: usize, closer: &[u8]) -> usize {
    let mut at = from;
    while at < bytes.len() {
        if bytes[at..].starts_with(closer) {
            return at + closer.len();
        }
        match bytes[at] {
            quote @ (b'"' | b'\'') => {
                at += 1;
                while at < bytes.len() && bytes[at] != quote {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
                at += 1;
            }
            _ => at += 1,
        }
    }
    bytes.len()
}

#[cfg(test)]
mod tests {
    use super::comments;

    #[test]
    fn askama_주석을_찾는다() {
        assert_eq!(comments("{# 홈 #}\n<main></main>"), vec![0]);
        assert_eq!(
            comments("{% extends \"layout.html\" %}\n{#- 홈 -#}").len(),
            1
        );
        assert_eq!(comments("<a href=\"{# 아직 #}\">홈</a>").len(), 1);
    }

    #[test]
    fn html_주석을_찾는다() {
        assert_eq!(comments("<main><!-- 글 --></main>"), vec![6]);
        assert_eq!(comments("<!--\n여러 줄\n-->").len(), 1);
    }

    #[test]
    fn 문자열과_주소_속_표시는_주석이_아니다() {
        let source = r##"
            <a href="https://example.com/a//b">링크</a>
            <a title='<!-- 아님 -->' data-x="{{ "{#" }}">링크</a>
            <p>{{ "<!-- 아님 -->" }} {% if a == "{#" %}{% endif %}</p>
            <p>// 그냥 글자 /* 그냥 글자 */</p>
        "##;
        assert_eq!(comments(source), Vec::<usize>::new());
    }
}
