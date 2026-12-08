use crate::{Error, Value};

struct Decoder<'a> {
    input: &'a [u8],
    pos: usize,
}

impl<'a> Decoder<'a> {
    fn new(input: &'a [u8]) -> Self {
        Self { input, pos: 0 }
    }

    fn peek(&self) -> Option<u8> {
        self.input.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.pos += 1;
        Some(byte)
    }

    fn parse_int(&mut self) -> Result<Value, Error> {
        let start = self.pos;
        let first = self.advance().ok_or(Error::UnexpectedEof)?;
        if first != b'i' {
            return Err(Error::UnexpectedByte {
                byte: first,
                pos: start,
            });
        }
        let digits_start = self.pos;
        loop {
            let byte = self.advance().ok_or(Error::UnexpectedEof)?;
            if byte == b'e' {
                break;
            }
        }
        let digits = &self.input[digits_start..self.pos - 1];

        let (negative, number) = match digits.strip_prefix(b"-") {
            Some(rest) => (true, rest),
            None => (false, digits),
        };

        // parsed number is all ints
        if number.is_empty() || !number.iter().all(|b| b.is_ascii_digit()) {
            return Err(Error::InvalidInteger { pos: start });
        }
        // number does not contain leading zeroes
        if number.starts_with(b"0") && number.len() > 1 {
            return Err(Error::InvalidInteger { pos: start });
        }
        // is not a negative zero
        if negative && number == b"0" {
            return Err(Error::InvalidInteger { pos: start });
        }

        let text = std::str::from_utf8(digits).map_err(|_| Error::InvalidInteger { pos: start })?;
        let n = text
            .parse::<i64>()
            .map_err(|_| Error::InvalidInteger { pos: start })?;
        Ok(Value::Int(n))
    }
}

pub fn decode(input: &[u8]) -> Result<Value, Error> {
    let mut decoder = Decoder::new(input);
    decoder.parse_int()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_positive_int() {
        assert_eq!(decode(b"i42e"), Ok(Value::Int(42)));
    }

    #[test]
    fn parses_negative_int() {
        assert_eq!(decode(b"i-7e"), Ok(Value::Int(-7)));
    }

    #[test]
    fn rejects_leading_zero() {
        assert!(decode(b"i02e").is_err());
    }
    /*b"i0e"   → Ok(Value::Int(0))
    b"ie"    → error
    b"i-e"   → error
    b"i-0e"  → error
    b"i+5e"  → error
    b"i42"   → Err(Error::UnexpectedEof)
    b"x42e"  → Err(Error::UnexpectedByte { byte: b'x', pos: 0 })
    */

    #[test]
    fn parses_positive_zero() {
        assert_eq!(decode(b"i0e"), Ok(Value::Int(0)));
    }

    #[test]
    fn rejects_empty_number() {
        assert!(decode(b"ie").is_err());
    }

    #[test]
    fn rejects_negative_zero() {
        assert!(decode(b"i-0e").is_err());
    }

    #[test]
    fn rejects_non_digit_number() {
        assert!(decode(b"i+5e").is_err());
        assert!(decode(b"i-e").is_err());
    }

    #[test]
    fn rejects_no_terminator() {
        assert_eq!(decode(b"i42"), Err(Error::UnexpectedEof));
    }

    #[test]
    fn wrong_first_byte_is_unexpected_byte() {
        assert_eq!(
            decode(b"x42e"),
            Err(Error::UnexpectedByte { byte: b'x', pos: 0 })
        );
    }
}
