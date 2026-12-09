use std::sync::LazyLock;

use syntect::{
    parsing::{ParseState, Scope, ScopeStack, SyntaxReference, SyntaxSet},
    util::LinesWithEndings,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Keyword,
    String,
    Comment,
    Function,
    Type,
    Variable,
    Number,
    Constant,
    Property,
    Tag,
    Meta,
    Heading,
    Inserted,
    Deleted,
}

impl TokenKind {
    pub fn class(self) -> &'static str {
        match self {
            Self::Keyword => "hl-keyword",
            Self::String => "hl-string",
            Self::Comment => "hl-comment",
            Self::Function => "hl-function",
            Self::Type => "hl-type",
            Self::Variable => "hl-variable",
            Self::Number => "hl-number",
            Self::Constant => "hl-constant",
            Self::Property => "hl-property",
            Self::Tag => "hl-tag",
            Self::Meta => "hl-meta",
            Self::Heading => "hl-heading",
            Self::Inserted => "hl-inserted",
            Self::Deleted => "hl-deleted",
        }
    }
}

pub struct Token<'a> {
    pub kind: Option<TokenKind>,
    pub text: &'a str,
}

const SYNTAX_NAME_BY_LANGUAGE: [(&str, &str); 21] = [
    ("bash", "Bourne Again Shell (bash)"),
    ("c", "C"),
    ("cpp", "C++"),
    ("csharp", "C#"),
    ("css", "CSS"),
    ("diff", "Diff"),
    ("go", "Go"),
    ("html", "HTML"),
    ("java", "Java"),
    ("javascript", "JavaScript"),
    ("json", "JSON"),
    ("kotlin", "Kotlin"),
    ("markdown", "Markdown"),
    ("python", "Python"),
    ("ruby", "Ruby"),
    ("rust", "Rust"),
    ("sql", "SQL"),
    ("swift", "Swift"),
    ("toml", "TOML"),
    ("typescript", "TypeScript"),
    ("yaml", "YAML"),
];

#[derive(Clone, Copy)]
enum Rule {
    Kind(TokenKind),
    KeywordIfWord,
    Plain,
}

const RULE_BY_SCOPE: &[(&str, Rule)] = &[
    ("comment", Rule::Kind(TokenKind::Comment)),
    ("source", Rule::Plain),
    ("meta.interpolation", Rule::Plain),
    ("meta.template.expression", Rule::Plain),
    ("meta.embedded", Rule::Plain),
    ("string", Rule::Kind(TokenKind::String)),
    ("constant.numeric", Rule::Kind(TokenKind::Number)),
    ("constant.character.escape", Rule::Kind(TokenKind::String)),
    ("constant.character.entity", Rule::Kind(TokenKind::Constant)),
    ("constant.character", Rule::Kind(TokenKind::String)),
    (
        "constant.other.placeholder",
        Rule::Kind(TokenKind::Variable),
    ),
    ("constant.other.database-name", Rule::Plain),
    ("constant.other.table-name", Rule::Plain),
    ("constant", Rule::Kind(TokenKind::Constant)),
    ("keyword.operator", Rule::KeywordIfWord),
    ("keyword.other.unit", Rule::Kind(TokenKind::Number)),
    ("keyword", Rule::Kind(TokenKind::Keyword)),
    ("storage.type.primitive", Rule::Kind(TokenKind::Type)),
    ("storage", Rule::Kind(TokenKind::Keyword)),
    ("support.function", Rule::Kind(TokenKind::Function)),
    ("support.macro", Rule::Kind(TokenKind::Function)),
    ("support.class", Rule::Kind(TokenKind::Type)),
    (
        "support.type.property-name",
        Rule::Kind(TokenKind::Property),
    ),
    (
        "support.type.custom-property",
        Rule::Kind(TokenKind::Variable),
    ),
    ("support.type.package", Rule::Plain),
    ("support.type.module", Rule::Plain),
    ("support.type", Rule::Kind(TokenKind::Type)),
    ("support.constant", Rule::Kind(TokenKind::Constant)),
    ("entity.name.function", Rule::Kind(TokenKind::Function)),
    ("entity.type.function", Rule::Kind(TokenKind::Function)),
    ("entity.name.tag.yaml", Rule::Kind(TokenKind::Property)),
    ("entity.name.tag.toml", Rule::Kind(TokenKind::Property)),
    ("entity.name.tag", Rule::Kind(TokenKind::Tag)),
    ("entity.name.constant", Rule::Kind(TokenKind::Constant)),
    ("entity.name.section.diff", Rule::Kind(TokenKind::Meta)),
    ("entity.name.section", Rule::Kind(TokenKind::Heading)),
    ("entity.name.table.toml", Rule::Kind(TokenKind::Heading)),
    ("entity.name", Rule::Kind(TokenKind::Type)),
    ("entity.other.inherited-class", Rule::Kind(TokenKind::Type)),
    (
        "entity.other.attribute-name",
        Rule::Kind(TokenKind::Property),
    ),
    ("entity.other.pseudo-class", Rule::Kind(TokenKind::Property)),
    ("variable.function", Rule::Kind(TokenKind::Function)),
    ("variable.language", Rule::Kind(TokenKind::Keyword)),
    ("variable.annotation", Rule::Kind(TokenKind::Meta)),
    (
        "variable.other.readwrite.instance",
        Rule::Kind(TokenKind::Variable),
    ),
    (
        "variable.other.readwrite.global",
        Rule::Kind(TokenKind::Variable),
    ),
    ("markup.heading", Rule::Kind(TokenKind::Heading)),
    ("markup.inserted", Rule::Kind(TokenKind::Inserted)),
    ("markup.deleted", Rule::Kind(TokenKind::Deleted)),
    ("markup.raw", Rule::Kind(TokenKind::String)),
    ("meta.annotation", Rule::Kind(TokenKind::Meta)),
    ("meta.preprocessor", Rule::Kind(TokenKind::Meta)),
    ("meta.diff", Rule::Kind(TokenKind::Meta)),
    (
        "meta.group.expansion.parameter",
        Rule::Kind(TokenKind::Variable),
    ),
];

const OBJECT_KEY_SCOPE: &str = "meta.mapping.key";

struct Rules {
    by_scope: Vec<(Scope, Rule)>,
    object_key: Scope,
}

static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);

static RULES: LazyLock<Rules> = LazyLock::new(|| Rules {
    by_scope: RULE_BY_SCOPE
        .iter()
        .map(|(scope, rule)| (Scope::new(scope).expect("규칙의 스코프"), *rule))
        .collect(),
    object_key: Scope::new(OBJECT_KEY_SCOPE).expect("규칙의 스코프"),
});

pub fn tokens<'a>(language: Option<&str>, text: &'a str) -> Vec<Token<'a>> {
    let spans = language
        .and_then(syntax_for)
        .and_then(|syntax| kind_spans(syntax, text))
        .unwrap_or_default();
    if spans.is_empty() {
        return vec![Token { kind: None, text }];
    }
    spans
        .into_iter()
        .map(|span| Token {
            kind: span.kind,
            text: &text[span.start..span.end],
        })
        .collect()
}

fn syntax_for(language: &str) -> Option<&'static SyntaxReference> {
    SYNTAX_NAME_BY_LANGUAGE
        .iter()
        .find(|(name, _)| *name == language)
        .and_then(|(_, syntax)| SYNTAXES.find_syntax_by_name(syntax))
}

struct KindSpan {
    kind: Option<TokenKind>,
    start: usize,
    end: usize,
}

fn kind_spans(syntax: &SyntaxReference, text: &str) -> Option<Vec<KindSpan>> {
    let mut state = ParseState::new(syntax);
    let mut stack = ScopeStack::new();
    let mut spans = Vec::new();
    let mut line_start = 0;
    for line in LinesWithEndings::from(text) {
        let ops = state.parse_line(line, &SYNTAXES).ok()?;
        let mut start = 0;
        for (at, op) in &ops {
            push_span(&mut spans, &stack, line, start, *at, line_start);
            start = *at;
            stack.apply(op).ok()?;
        }
        push_span(&mut spans, &stack, line, start, line.len(), line_start);
        line_start += line.len();
    }
    Some(spans)
}

fn push_span(
    spans: &mut Vec<KindSpan>,
    stack: &ScopeStack,
    line: &str,
    start: usize,
    end: usize,
    line_start: usize,
) {
    if start >= end {
        return;
    }
    let kind = kind_of(stack.as_slice(), &line[start..end]);
    let (start, end) = (line_start + start, line_start + end);
    match spans.last_mut() {
        Some(last) if last.kind == kind && last.end == start => last.end = end,
        _ => spans.push(KindSpan { kind, start, end }),
    }
}

fn kind_of(scopes: &[Scope], text: &str) -> Option<TokenKind> {
    for (depth, scope) in scopes.iter().enumerate().rev() {
        match rule_for(*scope) {
            Some(Rule::Plain) => return None,
            Some(Rule::KeywordIfWord) => {
                return text
                    .chars()
                    .any(char::is_alphabetic)
                    .then_some(TokenKind::Keyword);
            }
            Some(Rule::Kind(TokenKind::String)) if inside_object_key(&scopes[..depth]) => {
                return Some(TokenKind::Property);
            }
            Some(Rule::Kind(kind)) => return Some(kind),
            None => {}
        }
    }
    None
}

fn rule_for(scope: Scope) -> Option<Rule> {
    RULES
        .by_scope
        .iter()
        .find(|(prefix, _)| prefix.is_prefix_of(scope))
        .map(|(_, rule)| *rule)
}

fn inside_object_key(outer: &[Scope]) -> bool {
    outer
        .iter()
        .any(|scope| RULES.object_key.is_prefix_of(*scope))
}
