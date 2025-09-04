#[derive(Debug, PartialEq)]
pub enum AstNode {
    Sequence(Vec<AstNode>),
    Alternation(Vec<AstNode>),
    Group(Box<AstNode>),
    Quantifier {
        kind: QuantifierKind,
        node: Box<AstNode>,
    },
    Literal(char),
    Wildcard,
    AnchorStart,
    AnchorEnd,
    CharGroup(Vec<char>),
    NegativeCharGroup(Vec<char>),
    Digit,
    Word,
}

#[derive(Debug, PartialEq)]
pub enum QuantifierKind {
    Star,
    Plus,
    Optional,
}
