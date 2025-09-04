#[cfg(test)]
mod tests {
    use codecrafters_grep::match_pattern;

    #[test]
    fn test_others_and_alternation() {
        assert!(match_pattern(
            "I see 1 cat, 2 dogs and 3 cows",
            r"^I see (\d (cat|dog|cow)s?(, | and )?)+$"
        )
        .unwrap());
    }

    #[test]
    fn test_optional() {
        assert!(match_pattern("a", "a?").unwrap());
        assert!(match_pattern("", "a?").unwrap());
    }

    #[test]
    fn test_wildcard() {
        assert!(match_pattern("cat", "c.t").unwrap());
        assert!(match_pattern("cot", "c.t").unwrap());
        assert!(!match_pattern("coot", "c.t").unwrap());
    }

    #[test]
    fn test_wildcard_with_plus() {
        assert!(match_pattern("goøö0Ogol", "g.+gol").unwrap());
    }

    #[test]
    fn test_alternation() {
        assert!(match_pattern("cat", "cat|dog").unwrap());
        assert!(match_pattern("dog", "cat|dog").unwrap());
        assert!(!match_pattern("cow", "cat|dog").unwrap());
    }

    #[test]
    fn test_group_and_alternation() {
        assert!(match_pattern("abe", "(ab|cd)e").unwrap());
        assert!(match_pattern("cde", "(ab|cd)e").unwrap());
        assert!(!match_pattern("ace", "(ab|cd)e").unwrap());
    }

    #[test]
    fn test_star_quantifier() {
        assert!(match_pattern("aaaab", "a*b").unwrap());
        assert!(match_pattern("cb", "a*b").unwrap());
        assert!(!match_pattern("c", "a*b").unwrap());
    }

    #[test]
    fn test_plus_quantifier() {
        assert!(match_pattern("aaaab", "a+b").unwrap());
        assert!(match_pattern("ab", "a+b").unwrap());
        assert!(!match_pattern("b", "a+b").unwrap());
    }

    #[test]
    fn test_combined_star_plus() {
        assert!(match_pattern("aaabbb", "a+b+").unwrap());
        assert!(!match_pattern("aaac", "a+b+").unwrap());
    }

    #[test]
    fn test_end_anchor_match() {
        assert!(match_pattern("hello", "hello$").unwrap());
        assert!(match_pattern("abc123", "123$").unwrap());
        assert!(!match_pattern("123 abc", "123$").unwrap());
        assert!(match_pattern("abc$", r"abc\$").unwrap());
    }

    #[test]
    fn test_combined_anchors() {
        assert!(match_pattern("abc", "^abc$").unwrap());
        assert!(!match_pattern(" abc ", "^abc$").unwrap());
    }

    #[test]
    fn test_start_anchor_match() {
        assert!(match_pattern("abc", r"^abc").unwrap());
        assert!(match_pattern("abc def", r"^abc").unwrap());
        assert!(!match_pattern("123 abc", r"^abc").unwrap());
        assert!(match_pattern("^abc", r"\^abc").unwrap());
    }

    #[test]
    fn test_digits_then_word() {
        assert!(match_pattern("10 apples", r"\d apple").unwrap());
        assert!(!match_pattern("1 apple", r"\d\d\d apple").unwrap());
        assert!(!match_pattern("1 dog", r"\d \w\w\ws").unwrap());
    }

    #[test]
    fn test_within_larger_text() {
        assert!(match_pattern("The 3 dogs ran fast", r"\d \w\w\ws").unwrap());
        assert!(!match_pattern("The dogs ran fast", r"\d \w\w\ws").unwrap());
    }

    #[test]
    fn test_negative_char_group_match() {
        assert!(match_pattern("cat", "[^abc]").unwrap());
        assert!(!match_pattern("cab", "[^abc]").unwrap());
        assert!(!match_pattern("", "[^abc]").unwrap());
        assert!(match_pattern("!", "[^abc]").unwrap());
    }

    #[test]
    fn test_char_group_match() {
        assert!(!match_pattern("dog", "[abc]").unwrap());
        assert!(match_pattern("xray", "[xyz]").unwrap());
        assert!(match_pattern("bbbb", "[abc]").unwrap());
        assert!(!match_pattern("", "[abc]").unwrap());
    }

    #[test]
    fn test_word_match() {
        assert!(match_pattern("abc123", r"\w").unwrap());
        assert!(match_pattern("_", r"\w").unwrap());
        assert!(!match_pattern("$!", r"\w").unwrap());
    }

    #[test]
    fn test_digit_match() {
        assert!(match_pattern("abc123", r"\d").unwrap());
        assert!(!match_pattern("abcdef", r"\d").unwrap());
    }

    #[test]
    fn test_literal_match() {
        assert!(match_pattern("hello", "hello").unwrap());
        assert!(!match_pattern("hello", "world").unwrap());
    }
}
