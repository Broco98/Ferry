use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, strip_shebang, tokenize};

pub fn comments(text: &str) -> Vec<usize> {
    let mut offset = strip_shebang(text).unwrap_or(0);
    let mut found = Vec::new();
    for token in tokenize(&text[offset..], FrontmatterAllowed::No) {
        if matches!(
            token.kind,
            TokenKind::LineComment { .. } | TokenKind::BlockComment { .. }
        ) {
            found.push(offset);
        }
        offset += token.len as usize;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::comments;

    #[test]
    fn 줄_주석을_찾는다() {
        assert_eq!(comments("let a = 1; // 하나\n"), vec![11]);
        assert_eq!(comments("// 맨 앞\nfn a() {}"), vec![0]);
    }

    #[test]
    fn 문서_주석을_찾는다() {
        assert_eq!(comments("/// 함수\nfn a() {}").len(), 1);
        assert_eq!(comments("//! 모듈\n").len(), 1);
        assert_eq!(comments("/** 함수 */\nfn a() {}").len(), 1);
        assert_eq!(comments("/*! 모듈 */\n").len(), 1);
    }

    #[test]
    fn 블록_주석을_찾는다() {
        assert_eq!(comments("fn a(/* 없음 */) {}"), vec![5]);
        assert_eq!(comments("/* 바깥 /* 안 */ 바깥 */ fn a() {}"), vec![0]);
        assert_eq!(comments("fn a() {} /* 닫지 않음").len(), 1);
    }

    #[test]
    fn 줄마다_하나씩_센다() {
        assert_eq!(comments("/// 하나\n/// 둘\nfn a() {}").len(), 2);
    }

    #[test]
    fn 문자열_속_빗금은_주석이_아니다() {
        let source = r####"
            let url = "https://example.com/a//b";
            let block = "/* 아님 */";
            let raw = r#"// 아님 "/* 아님 */""#;
            let bytes = b"//";
            let slash = '/';
            let division = 4 / 2 / 1;
            let nested = format!("{}//{}", "a", "b");
        "####;
        assert_eq!(comments(source), Vec::<usize>::new());
    }

    #[test]
    fn 셸_첫_줄은_주석이_아니다() {
        assert!(comments("#!/usr/bin/env run-cargo-script\nfn main() {}").is_empty());
    }

    #[test]
    fn 속성은_셸_첫_줄이_아니다() {
        assert!(comments("#![allow(dead_code)]\nfn main() {}").is_empty());
        assert_eq!(comments("#![allow(dead_code)] // 이유\n").len(), 1);
    }
}
