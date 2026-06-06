#![doc = include_str!("../README.md")]

mod connect;
mod grammar;
mod lexer;
pub mod symbols;

use aili_style::stylesheet::Stylesheet;
use derive_more::{Display, Error, From};
use grammar::{ErrorManager, Parser};
use lexer::Token;
use logos::Logos;

pub use grammar::{ParseFailure, SyntaxError};
pub use lexer::LexerError;

/// Error type that indicates recoverable lexer or parser input errors.
#[derive(Clone, PartialEq, Eq, Debug, Display, Error)]
#[display("line {line_number}: {error_data}")]
pub struct ParseError {
    /// Information about the error.
    #[error(source)]
    pub error_data: ParseErrorInfo,
    /// One-based number of the line where the error occurred.
    pub line_number: usize,
}

/// Internal data for recoverable lexer or parser errors.
#[derive(Clone, PartialEq, Eq, Debug, Display, Error, From)]
pub enum ParseErrorInfo {
    /// Error originating from the lexer.
    LexerError(LexerError),

    /// Error originating from the parser.
    SyntaxError(SyntaxError),
}

/// Parses a [`Stylesheet`].
///
/// The parse function attempts error recovery by discarding unparsable
/// tokens. The returned stylesheet is a parsable portion of the input.
/// An error is only returned if the parser irrecoverably fails.
pub fn parse_stylesheet(
    source: &str,
    error_handler: impl FnMut(ParseError),
) -> Result<Stylesheet, ParseFailure> {
    let lexer = Token::lexer(source);
    // Wrap error handler and lexer in a RefCell so we can access it
    // from both parser and the main loop
    let shared = std::cell::RefCell::new((lexer, error_handler));
    let report_error = |error_data| {
        let (lexer, error_handler) = &mut *shared.borrow_mut();
        error_handler(ParseError {
            error_data,
            line_number: lexer.extras.line_index + 1,
        });
    };
    // Wrap this in a callback because otherwise the borrow
    // would not be dropped in time and error reporting would fail
    let next_token_from_lexer = || shared.borrow_mut().0.next();
    // Forward syntax errors to the handler
    let parser_extra = ErrorManager::new(|err| report_error(err.into()));
    let mut parser = Parser::new(parser_extra);
    while let Some(token) = next_token_from_lexer() {
        match token {
            Ok(token) => parser.parse_with_recovery(token.into())?,
            Err(err) => {
                report_error(err.into());
                parser.set_error();
            }
        }
    }
    parser.end_of_input_checked().map(|(s, _)| s)
}
