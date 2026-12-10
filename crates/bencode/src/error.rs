use std::fmt;

use crate::decode::MAX_DEPTH;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    UnexpectedEof,

    UnexpectedByte { byte: u8, pos: usize },

    InvalidInteger { pos: usize },

    InvalidLength { pos: usize },

    UnsortedKey { pos: usize },

    TrailingBytes { pos: usize },

    TooDeep { pos: usize },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnexpectedEof => write!(f, "unexpected end of input"),
            Error::UnexpectedByte { byte, pos } => {
                write!(
                    f,
                    "unexpected byte '{}' at position {pos}",
                    byte.escape_ascii()
                )
            }
            Error::InvalidInteger { pos } => write!(f, "invalid integer at position {pos}"),
            Error::InvalidLength { pos } => {
                write!(f, "invalid byte string length at position {pos}")
            }
            Error::UnsortedKey { pos } => write!(
                f,
                "dictionary key at position {pos} is out of order or duplicated"
            ),
            Error::TrailingBytes { pos } => {
                write!(f, "unexpected trailing bytes at position {pos}")
            }
            Error::TooDeep { pos } => write!(
                f,
                "nesting deeper than {MAX_DEPTH} levels at position {pos}"
            ),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_unexpected_eof() {
        assert_eq!(Error::UnexpectedEof.to_string(), "unexpected end of input");
    }

    #[test]
    fn displays_unexpected_byte() {
        let err = Error::UnexpectedByte { byte: b'x', pos: 3 };
        assert_eq!(err.to_string(), "unexpected byte 'x' at position 3");
    }

    #[test]
    fn displays_non_printable_byte_escaped() {
        let err = Error::UnexpectedByte { byte: 0xff, pos: 0 };
        assert_eq!(err.to_string(), "unexpected byte '\\xff' at position 0");
    }

    #[test]
    fn displays_invalid_integer() {
        let err = Error::InvalidInteger { pos: 5 };
        assert_eq!(err.to_string(), "invalid integer at position 5");
    }

    #[test]
    fn displays_invalid_length() {
        let err = Error::InvalidLength { pos: 0 };
        assert_eq!(err.to_string(), "invalid byte string length at position 0");
    }

    #[test]
    fn displays_unsorted_key() {
        let err = Error::UnsortedKey { pos: 7 };
        assert_eq!(
            err.to_string(),
            "dictionary key at position 7 is out of order or duplicated"
        );
    }

    #[test]
    fn displays_trailing_bytes() {
        let err = Error::TrailingBytes { pos: 3 };
        assert_eq!(err.to_string(), "unexpected trailing bytes at position 3");
    }

    #[test]
    fn displays_too_deep() {
        let err = Error::TooDeep { pos: 64 };
        assert_eq!(
            err.to_string(),
            "nesting deeper than 64 levels at position 64"
        );
    }
}
