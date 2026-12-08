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

    /// Reads bytes up to `terminator`, consumes the terminator,
    /// and returns the bytes before it.
    fn read_until(&mut self, terminator: u8) -> Result<&'a [u8], Error> {
        let start = self.pos;
        loop {
            let byte = self.advance().ok_or(Error::UnexpectedEof)?;
            if byte == terminator {
                break;
            }
        }
        Ok(&self.input[start..self.pos - 1])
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
        let digits = self.read_until(b'e')?;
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

    fn parse_bytes(&mut self) -> Result<Value, Error> {
        let start = self.pos;

        let digits = self.read_until(b':')?;

        if digits.is_empty() || !digits.iter().all(|b| b.is_ascii_digit()) {
            return Err(Error::InvalidLength { pos: start });
        }
        if digits.starts_with(b"0") && digits.len() > 1 {
            return Err(Error::InvalidLength { pos: start });
        }

        let text = std::str::from_utf8(digits).map_err(|_| Error::InvalidLength { pos: start })?;
        let len: usize = text
            .parse()
            .map_err(|_| Error::InvalidLength { pos: start })?;

        let remaining = self.input.len() - self.pos;
        if len > remaining {
            return Err(Error::UnexpectedEof);
        }

        let bytes = &self.input[self.pos..self.pos + len];
        self.pos += len;
        Ok(Value::Bytes(bytes.to_vec()))
    }

    fn parse_value(&mut self) -> Result<Value, Error> {
        match self.peek() {
            Some(b'i') => self.parse_int(),
            Some(b'0'..=b'9') => self.parse_bytes(),
            Some(byte) => Err(Error::UnexpectedByte {
                byte,
                pos: self.pos,
            }),
            None => Err(Error::UnexpectedEof),
        }
    }
}

pub fn decode(input: &[u8]) -> Result<Value, Error> {
    let mut decoder = Decoder::new(input);
    decoder.parse_value()
}

#[cfg(test)]
mod tests {
    use super::*;

    mod int {
        use super::*;

        // ---- valid ----

        #[test]
        fn parses_positive() {
            assert_eq!(decode(b"i42e"), Ok(Value::Int(42)));
        }

        #[test]
        fn parses_negative() {
            assert_eq!(decode(b"i-7e"), Ok(Value::Int(-7)));
        }

        #[test]
        fn parses_zero() {
            assert_eq!(decode(b"i0e"), Ok(Value::Int(0)));
        }

        // ---- invalid number ----

        #[test]
        fn rejects_leading_zero() {
            assert!(matches!(decode(b"i03e"), Err(Error::InvalidInteger { .. })));
        }

        #[test]
        fn rejects_negative_zero() {
            assert!(matches!(decode(b"i-0e"), Err(Error::InvalidInteger { .. })));
        }

        #[test]
        fn rejects_empty() {
            assert!(matches!(decode(b"ie"), Err(Error::InvalidInteger { .. })));
        }

        #[test]
        fn rejects_lone_minus() {
            assert!(matches!(decode(b"i-e"), Err(Error::InvalidInteger { .. })));
        }

        #[test]
        fn rejects_plus_sign() {
            assert!(matches!(decode(b"i+5e"), Err(Error::InvalidInteger { .. })));
        }

        // ---- structural errors ----

        #[test]
        fn missing_end_is_eof() {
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

    mod bytes {
        #[allow(unused_imports)] // TODO: remove once byte string tests are added
        use super::*;

        //  ---- valid ----

        #[test]
        fn parses_byte_string() {
            assert_eq!(decode(b"4:spam"), Ok(Value::Bytes(b"spam".to_vec())));
        }

        #[test]
        fn parses_empty_string() {
            assert_eq!(decode(b"0:"), Ok(Value::Bytes(vec![])));
        }

        #[test]
        fn parses_raw_bytes() {
            assert_eq!(decode(b"2:\xff\xfe"), Ok(Value::Bytes(vec![0xff, 0xfe])));
        }

        //  ---- structural errors -----
        #[test]
        fn incorrect_length_is_eof() {
            assert_eq!(decode(b"5:spam"), Err(Error::UnexpectedEof));
        }

        #[test]
        fn missing_colon_is_eof() {
            assert_eq!(decode(b"4"), Err(Error::UnexpectedEof));
        }

        #[test]
        fn rejects_leading_zero_in_length() {
            assert!(matches!(
                decode(b"03:abc"),
                Err(Error::InvalidLength { .. })
            ));
        }
    }
}
