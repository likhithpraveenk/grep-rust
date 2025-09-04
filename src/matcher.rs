use crate::{
    ast::{AstNode, QuantifierKind},
    match_helpers::{match_plus, match_sequence, match_star},
};

pub fn is_match(input: &str, ast: &AstNode) -> bool {
    let chars: Vec<char> = input.chars().collect();
    for start in 0..=chars.len() {
        if match_from(&chars[start..], ast, start).is_some() {
            return true;
        }
    }
    false
}

pub fn match_from(input: &[char], node: &AstNode, offset: usize) -> Option<usize> {
    match node {
        AstNode::Literal(c) => {
            if input.get(0) == Some(c) {
                Some(1)
            } else {
                None
            }
        }
        AstNode::Wildcard => {
            if !input.is_empty() {
                Some(1)
            } else {
                None
            }
        }
        AstNode::Digit => {
            if input.get(0).map_or(false, |c| c.is_ascii_digit()) {
                Some(1)
            } else {
                None
            }
        }
        AstNode::Word => {
            if input
                .get(0)
                .map_or(false, |c| c.is_ascii_alphanumeric() || *c == '_')
            {
                Some(1)
            } else {
                None
            }
        }
        AstNode::CharGroup(group) => {
            if input.get(0).map_or(false, |c| group.contains(c)) {
                Some(1)
            } else {
                None
            }
        }
        AstNode::NegativeCharGroup(group) => {
            if input.get(0).map_or(false, |c| !group.contains(c)) {
                Some(1)
            } else {
                None
            }
        }
        AstNode::AnchorStart => {
            if offset == 0 {
                Some(0)
            } else {
                None
            }
        }
        AstNode::AnchorEnd => {
            if input.is_empty() {
                Some(0)
            } else {
                None
            }
        }
        AstNode::Sequence(nodes) => match_sequence(input, nodes, 0, offset),
        AstNode::Alternation(branches) => {
            for branch in branches {
                if let Some(consumed) = match_from(input, branch, offset) {
                    return Some(consumed);
                }
            }
            None
        }
        AstNode::Group(inner) => match_from(input, inner, offset),
        AstNode::Quantifier { kind, node } => match kind {
            QuantifierKind::Star => match_star(input, node, offset),
            QuantifierKind::Plus => match_plus(input, node, offset),
            QuantifierKind::Optional => {
                if let Some(consumed) = match_from(input, node, offset) {
                    Some(consumed)
                } else {
                    Some(0)
                }
            }
        },
    }
}
