pub mod ast;
pub mod lexer;
pub mod matcher;
pub mod parser;
pub mod match_helpers;

use lexer::lex;
use matcher::is_match;
use parser::Parser;

pub fn match_pattern(input: &str, pattern: &str) -> Result<bool, String> {
    let tokens = lex(pattern)?;
    let mut parser = Parser::new(tokens);
    let ast = parser.parse()?;
    // println!("AST: {:?}", ast);
    Ok(is_match(input, &ast))
}
