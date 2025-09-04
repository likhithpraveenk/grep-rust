#[cfg(test)]
mod tests {
    use codecrafters_grep::ast::{AstNode, QuantifierKind};
    use codecrafters_grep::lexer::lex;
    use codecrafters_grep::parser::Parser;

    fn parse_pattern(pattern: &str) -> AstNode {
        let tokens = lex(pattern).unwrap();
        let mut parser = Parser::new(tokens);
        parser.parse().unwrap()
    }

    #[test]
    fn test_start_anchor() {
        let ast = parse_pattern("^abc");
        assert_eq!(
            ast,
            AstNode::Sequence(vec![
                AstNode::AnchorStart,
                AstNode::Literal('a'),
                AstNode::Literal('b'),
                AstNode::Literal('c')
            ])
        )
    }

    #[test]
    fn test_simple_sequence() {
        let ast = parse_pattern("abc");
        assert_eq!(
            ast,
            AstNode::Sequence(vec![
                AstNode::Literal('a'),
                AstNode::Literal('b'),
                AstNode::Literal('c'),
            ])
        );
    }

    #[test]
    fn test_group_and_alternation() {
        let ast = parse_pattern("(ab|cd)");
        assert_eq!(
            ast,
            AstNode::Group(Box::new(AstNode::Alternation(vec![
                AstNode::Sequence(vec![AstNode::Literal('a'), AstNode::Literal('b'),]),
                AstNode::Sequence(vec![AstNode::Literal('c'), AstNode::Literal('d'),]),
            ])))
        );
    }

    #[test]
    fn test_quantifiers() {
        let ast = parse_pattern("a*");
        assert_eq!(
            ast,
            AstNode::Quantifier {
                kind: QuantifierKind::Star,
                node: Box::new(AstNode::Literal('a')),
            }
        );

        let ast = parse_pattern("b+");
        assert_eq!(
            ast,
            AstNode::Quantifier {
                kind: QuantifierKind::Plus,
                node: Box::new(AstNode::Literal('b')),
            }
        );

        let ast = parse_pattern("c?");
        assert_eq!(
            ast,
            AstNode::Quantifier {
                kind: QuantifierKind::Optional,
                node: Box::new(AstNode::Literal('c')),
            }
        );
    }

    #[test]
    fn test_escaped_classes() {
        let ast = parse_pattern("\\d\\w");
        assert_eq!(ast, AstNode::Sequence(vec![AstNode::Digit, AstNode::Word,]));
    }

    #[test]
    fn test_character_class_simple() {
        let ast = parse_pattern("[abc]");
        assert_eq!(ast, AstNode::CharGroup(vec!['a', 'b', 'c']));
    }

    #[test]
    fn test_negative_character_class() {
        let ast = parse_pattern("[^abc]");
        assert_eq!(ast, AstNode::NegativeCharGroup(vec!['a', 'b', 'c']));
    }

    #[test]
    fn test_character_class_with_range() {
        let ast = parse_pattern("[a-z]");
        let expected: Vec<char> = ('a'..='z').collect();
        assert_eq!(ast, AstNode::CharGroup(expected));
    }

    #[test]
    fn test_character_class_with_multiple_ranges() {
        let ast = parse_pattern("[a-cx-z]");
        let expected: Vec<char> = ('a'..='c').chain('x'..='z').collect();
        assert_eq!(ast, AstNode::CharGroup(expected));
    }

    #[test]
    fn test_character_class_with_literal_dash() {
        let ast = parse_pattern("[-a]");
        assert_eq!(ast, AstNode::CharGroup(vec!['-', 'a']));

        let ast = parse_pattern("[a-]");
        assert_eq!(ast, AstNode::CharGroup(vec!['a', '-']));
    }

    #[test]
    fn test_character_class_invalid_range() {
        let tokens = lex("[z-a]").unwrap();
        let mut parser = Parser::new(tokens);
        let result = parser.parse();
        assert!(result.is_err());
    }

    #[test]
    fn test_mixed_pattern() {
        let ast = parse_pattern("^(ab|cd)+[x-z]?\\d$");

        assert_eq!(
            ast,
            AstNode::Sequence(vec![
                AstNode::AnchorStart,
                AstNode::Quantifier {
                    kind: QuantifierKind::Plus,
                    node: Box::new(AstNode::Group(Box::new(AstNode::Alternation(vec![
                        AstNode::Sequence(vec![AstNode::Literal('a'), AstNode::Literal('b'),]),
                        AstNode::Sequence(vec![AstNode::Literal('c'), AstNode::Literal('d'),]),
                    ])))),
                },
                AstNode::Quantifier {
                    kind: QuantifierKind::Optional,
                    node: Box::new(AstNode::CharGroup(vec!['x', 'y', 'z'])),
                },
                AstNode::Digit,
                AstNode::AnchorEnd,
            ])
        );
    }

    #[test]
    fn test_nested_groups() {
        let ast = parse_pattern("((a|b)c)+");
        assert_eq!(
            ast,
            AstNode::Quantifier {
                kind: QuantifierKind::Plus,
                node: Box::new(AstNode::Group(Box::new(AstNode::Sequence(vec![
                    AstNode::Group(Box::new(AstNode::Alternation(vec![
                        AstNode::Literal('a'),
                        AstNode::Literal('b'),
                    ]))),
                    AstNode::Literal('c'),
                ])))),
            }
        );
    }

    #[test]
    fn test_wildcard() {
        let ast = parse_pattern("a.c");
        assert_eq!(
            ast,
            AstNode::Sequence(vec![
                AstNode::Literal('a'),
                AstNode::Wildcard,
                AstNode::Literal('c')
            ])
        )
    }
}
