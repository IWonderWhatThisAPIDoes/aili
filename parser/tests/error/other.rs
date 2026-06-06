use crate::mock_error_handler::ExpectErrors;
use aili_parser::{LexerError, ParseError, ParseFailure, SyntaxError, parse_stylesheet};

/// This test verifies that a parser stack overflow is handled
/// gracefully and the right error is returned.
///
/// Parser stack overflow can be triggered by deeply nesting
/// right-associative expressions (either parenthesized, or right-associative
/// by design.
#[test]
fn stack_overflow() {
    let source = r"*.if(
		0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ?
			0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ?
				0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ?
					0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ?
						0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ? 0 ?
							0 ? 0 ? 0 ? 0 ? 0 ? 0 : 0 : 0 : 0 : 0 : 0 :
						0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 :
					0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 :
				0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 :
			0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 :
		0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 : 0 
	) { }";
    let result = parse_stylesheet(source, ExpectErrors::none().f());
    assert_eq!(result, Err(ParseFailure::StackOverflow));
}

#[test]
fn error_cooldown() {
    let source = r#" /* first line ends here */
	/      /* invalid (everything before rule body will be discarded) */
	:: abc
	/      /* invalid (not reported, still in cooldown) */
	:: { } /* Rule body (next error will be reported) */
	"         unterminated string (lexer error, will be reported)
	::     /* 1 valid token */
	123abc /* invalid number (lexer error) */
	/      /* invalid (syntax error) */
	:: abc /* 2 valid tokens */
	/      /* invalid (syntax error, not reported) */
	$      /* weird character (lexer error) */
	"#;
    let expected_errors = [
        ParseError {
            error_data: SyntaxError::UnexpectedToken.into(),
            line_number: 2,
        },
        ParseError {
            error_data: LexerError::UnterminatedQuoted.into(),
            line_number: 6,
        },
        ParseError {
            error_data: LexerError::AlphaCharacterInNumber.into(),
            line_number: 8,
        },
        ParseError {
            error_data: SyntaxError::UnexpectedToken.into(),
            line_number: 9,
        },
        ParseError {
            error_data: LexerError::Generic.into(),
            line_number: 12,
        },
    ];
    parse_stylesheet(source, ExpectErrors::exact(expected_errors).f())
        .expect("Stylesheet should have parsed");
}
