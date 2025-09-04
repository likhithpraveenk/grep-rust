use crate::{
    ast::{AstNode, QuantifierKind},
    matcher::match_from,
};

pub fn match_sequence(
    input: &[char],
    nodes: &[AstNode],
    node_index: usize,
    offset: usize,
) -> Option<usize> {
    if node_index >= nodes.len() {
        return Some(0);
    }

    let current_node = &nodes[node_index];

    match current_node {
        AstNode::Quantifier {
            kind: QuantifierKind::Star,
            node,
        } => {
            let possible_lengths = get_all_star_match_lengths(input, node, offset);
            for &consumed in &possible_lengths {
                if let Some(rest_consumed) =
                    match_sequence(&input[consumed..], nodes, node_index + 1, offset + consumed)
                {
                    return Some(consumed + rest_consumed);
                }
            }
            None
        }
        AstNode::Quantifier {
            kind: QuantifierKind::Plus,
            node,
        } => {
            let possible_lengths = get_all_plus_match_lengths(input, node, offset);
            for &consumed in &possible_lengths {
                if let Some(rest_consumed) =
                    match_sequence(&input[consumed..], nodes, node_index + 1, offset + consumed)
                {
                    return Some(consumed + rest_consumed);
                }
            }
            None
        }
        _ => {
            if let Some(consumed) = match_from(input, current_node, offset) {
                if let Some(rest_consumed) =
                    match_sequence(&input[consumed..], nodes, node_index + 1, offset + consumed)
                {
                    Some(consumed + rest_consumed)
                } else {
                    None
                }
            } else {
                None
            }
        }
    }
}

pub fn match_star(input: &[char], node: &AstNode, offset: usize) -> Option<usize> {
    let mut current_offset = 0;
    loop {
        match match_from(&input[current_offset..], node, offset + current_offset) {
            Some(consumed) => current_offset += consumed,
            None => return Some(current_offset),
        }
    }
}

pub fn match_plus(input: &[char], node: &AstNode, offset: usize) -> Option<usize> {
    let mut current_offset = 0;

    match match_from(input, node, offset) {
        Some(consumed) => current_offset += consumed,
        None => return None,
    }

    loop {
        match match_from(&input[current_offset..], node, offset + current_offset) {
            Some(consumed) => current_offset += consumed,
            None => return Some(current_offset),
        }
    }
}

fn get_all_star_match_lengths(input: &[char], node: &AstNode, offset: usize) -> Vec<usize> {
    let mut lengths = vec![0];
    let mut current_offset = 0;

    loop {
        match match_from(&input[current_offset..], node, offset + current_offset) {
            Some(consumed) => {
                current_offset += consumed;
                lengths.push(current_offset);
            }
            None => break,
        }
    }

    lengths.reverse();
    lengths
}

fn get_all_plus_match_lengths(input: &[char], node: &AstNode, offset: usize) -> Vec<usize> {
    let mut lengths = Vec::new();
    let mut current_offset = 0;

    match match_from(input, node, offset) {
        Some(consumed) => {
            current_offset += consumed;
            lengths.push(current_offset);
        }
        None => return lengths,
    }

    loop {
        match match_from(&input[current_offset..], node, offset + current_offset) {
            Some(consumed) => {
                current_offset += consumed;
                lengths.push(current_offset);
            }
            None => break,
        }
    }

    lengths.reverse();
    lengths
}
