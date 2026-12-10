use std::collections::BTreeMap;

use crate::token::{DICT_START, END, INT_START, LENGTH_SEPARATOR, LIST_START, MINUS};
use crate::{Error, Value};

pub(crate) const MAX_DEPTH: usize = 64;

struct Decoder<'a> {
    input: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> Decoder<'a> {
    fn new(input: &'a [u8]) -> Self {
        Self {
            input,
            pos: 0,
            depth: 0,
        }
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

    /// Consumes the next byte, failing if it isn't `expected`.
    fn expect(&mut self, expected: u8) -> Result<(), Error> {
        let pos = self.pos;
        let byte = self.advance().ok_or(Error::UnexpectedEof)?;
        if byte != expected {
            return Err(Error::UnexpectedByte { byte, pos });
        }

        Ok(())
    }

    fn parse_int(&mut self) -> Result<Value, Error> {
        let start = self.pos;
        self.expect(INT_START)?;
        let digits = self.read_until(END)?;
        let (negative, number) = match digits.strip_prefix(&[MINUS]) {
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

    /// Reads a `<len>:<bytes>` string and returns the bytes,
    /// borrowed from the input.
    fn read_bytes(&mut self) -> Result<&'a [u8], Error> {
        let start = self.pos;

        let digits = self.read_until(LENGTH_SEPARATOR)?;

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
        Ok(bytes)
    }

    fn parse_bytes(&mut self) -> Result<Value, Error> {
        Ok(Value::Bytes(self.read_bytes()?.to_vec()))
    }

    fn parse_list(&mut self) -> Result<Value, Error> {
        self.expect(LIST_START)?;
        let mut items = Vec::new();
        loop {
            match self.peek() {
                Some(END) => {
                    self.advance();
                    break;
                }

                None => return Err(Error::UnexpectedEof),

                Some(_) => {
                    let item = self.parse_value()?;
                    items.push(item);
                }
            }
        }

        Ok(Value::List(items))
    }

    fn parse_dict(&mut self) -> Result<Value, Error> {
        self.expect(DICT_START)?;

        let mut map: BTreeMap<Vec<u8>, Value> = BTreeMap::new();

        loop {
            match self.peek() {
                Some(END) => {
                    self.advance();
                    break;
                }
                None => return Err(Error::UnexpectedEof),
                Some(b'0'..=b'9') => {
                    let key_pos = self.pos;
                    let key = self.read_bytes()?;

                    let out_of_order = map
                        .last_key_value()
                        .is_some_and(|(prev, _)| key <= prev.as_slice());
                    if out_of_order {
                        return Err(Error::UnsortedKey { pos: key_pos });
                    }

                    let value = self.parse_value()?;
                    map.insert(key.to_vec(), value);
                }
                Some(byte) => {
                    return Err(Error::UnexpectedByte {
                        byte: byte,
                        pos: self.pos,
                    });
                }
            }
        }

        Ok(Value::Dict(map))
    }

    fn parse_value(&mut self) -> Result<Value, Error> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Error::TooDeep { pos: self.pos });
        }
        let result = match self.peek() {
            Some(INT_START) => self.parse_int(),
            Some(b'0'..=b'9') => self.parse_bytes(),
            Some(LIST_START) => self.parse_list(),
            Some(DICT_START) => self.parse_dict(),
            Some(byte) => Err(Error::UnexpectedByte {
                byte,
                pos: self.pos,
            }),
            None => Err(Error::UnexpectedEof),
        };
        self.depth -= 1;
        result
    }
}

pub fn decode(input: &[u8]) -> Result<Value, Error> {
    let mut decoder = Decoder::new(input);
    let value = decoder.parse_value()?;

    if decoder.input.len() != decoder.pos {
        return Err(Error::TrailingBytes { pos: decoder.pos });
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int(n: i64) -> Value {
        Value::Int(n)
    }

    fn bytes(b: &[u8]) -> Value {
        Value::Bytes(b.to_vec())
    }

    fn list(items: Vec<Value>) -> Value {
        Value::List(items)
    }

    fn dict(pairs: Vec<(&str, Value)>) -> Value {
        Value::Dict(
            pairs
                .into_iter()
                .map(|(key, value)| (key.as_bytes().to_vec(), value))
                .collect(),
        )
    }

    mod top_level {
        use super::*;

        #[test]
        fn rejects_trailing_bytes() {
            assert_eq!(decode(b"i1eXYZ"), Err(Error::TrailingBytes { pos: 3 }));
        }

        #[test]
        fn rejects_two_values() {
            assert_eq!(decode(b"i1ei2e"), Err(Error::TrailingBytes { pos: 3 }));
        }

        #[test]
        fn empty_input_is_eof() {
            assert_eq!(decode(b""), Err(Error::UnexpectedEof));
        }
    }
    mod helpers {
        use super::*;

        #[test]
        fn expect_accepts_matching_byte() {
            let mut decoder = Decoder::new(b"l");
            assert_eq!(decoder.expect(b'l'), Ok(()));
        }

        #[test]
        fn expect_reports_position_of_wrong_byte() {
            let mut decoder = Decoder::new(b"x");
            assert_eq!(
                decoder.expect(b'l'),
                Err(Error::UnexpectedByte { byte: b'x', pos: 0 })
            );
        }
    }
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
    /*
        b"le"            → Ok(Value::List(vec![]))
        b"li1ei2ee"      → Ok(Value::List(vec![Value::Int(1), Value::Int(2)]))
        b"l4:spami42ee"  → Ok(Value::List(vec![Value::Bytes(b"spam".to_vec()), Value::Int(42)]))
        b"lli1eee"       → Ok(Value::List(vec![Value::List(vec![Value::Int(1)])]))
        b"l"             → Err(Error::UnexpectedEof)
        b"li1e"          → Err(Error::UnexpectedEof)        ← list never closed
        b"lxe"           → Err(Error::UnexpectedByte { byte: b'x', pos: 1 })
    * */
    mod list {
        use super::*;

        // ---- valid ----

        #[test]
        fn parses_empty() {
            assert_eq!(decode(b"le"), Ok(list(vec![])));
        }

        #[test]
        fn parses_ints() {
            assert_eq!(decode(b"li1ei2ee"), Ok(list(vec![int(1), int(2)])));
        }

        #[test]
        fn parses_mixed_types() {
            assert_eq!(
                decode(b"l4:spami42ee"),
                Ok(list(vec![bytes(b"spam"), int(42)]))
            );
        }

        #[test]
        fn parses_nested() {
            assert_eq!(decode(b"lli1eee"), Ok(list(vec![list(vec![int(1)])])));
        }

        // ---- structural errors ----

        #[test]
        fn missing_items_and_end_is_eof() {
            assert_eq!(decode(b"l"), Err(Error::UnexpectedEof));
        }

        #[test]
        fn unclosed_list_is_eof() {
            assert_eq!(decode(b"li1e"), Err(Error::UnexpectedEof));
        }

        #[test]
        fn invalid_item_is_unexpected_byte() {
            assert_eq!(
                decode(b"lxe"),
                Err(Error::UnexpectedByte { byte: b'x', pos: 1 })
            );
        }
    }

    mod dict {
        use super::*;

        // ---- valid ----

        #[test]
        fn parses_empty() {
            assert_eq!(decode(b"de"), Ok(dict(vec![])));
        }

        #[test]
        fn parses_single_pair() {
            assert_eq!(
                decode(b"d3:cow3:mooe"),
                Ok(dict(vec![("cow", bytes(b"moo"))]))
            );
        }

        #[test]
        fn parses_multiple_pairs() {
            assert_eq!(
                decode(b"d1:ai1e1:bi2ee"),
                Ok(dict(vec![("a", int(1)), ("b", int(2))]))
            );
        }

        #[test]
        fn parses_list_value() {
            assert_eq!(
                decode(b"d4:spaml1:a1:bee"),
                Ok(dict(vec![("spam", list(vec![bytes(b"a"), bytes(b"b")]))]))
            );
        }

        #[test]
        fn parses_nested() {
            assert_eq!(
                decode(b"d1:ad1:bi1eee"),
                Ok(dict(vec![("a", dict(vec![("b", int(1))]))]))
            );
        }

        // ---- structural errors ----

        #[test]
        fn missing_end_is_eof() {
            assert_eq!(decode(b"d"), Err(Error::UnexpectedEof));
        }

        #[test]
        fn key_without_value_is_eof() {
            assert_eq!(decode(b"d1:a"), Err(Error::UnexpectedEof));
        }

        #[test]
        fn unclosed_dict_is_eof() {
            assert_eq!(decode(b"d1:ai1e"), Err(Error::UnexpectedEof));
        }

        #[test]
        fn non_string_key_is_unexpected_byte() {
            assert_eq!(
                decode(b"di1ei2ee"),
                Err(Error::UnexpectedByte { byte: b'i', pos: 1 })
            );
        }

        // ---- key order ----

        #[test]
        fn rejects_unsorted_keys() {
            assert_eq!(
                decode(b"d1:bi1e1:ai2ee"),
                Err(Error::UnsortedKey { pos: 7 })
            );
        }

        #[test]
        fn rejects_duplicate_keys() {
            assert_eq!(
                decode(b"d1:ai1e1:ai2ee"),
                Err(Error::UnsortedKey { pos: 7 })
            );
        }
    }

    mod depth {
        use super::*;

        /// `depth` empty lists nested inside each other: `ll...ee...`
        fn nested_lists(depth: usize) -> Vec<u8> {
            let mut input = vec![b'l'; depth];
            input.extend(vec![b'e'; depth]);
            input
        }

        #[test]
        fn allows_max_depth() {
            assert!(decode(&nested_lists(MAX_DEPTH)).is_ok());
        }

        #[test]
        fn rejects_one_past_max_depth() {
            assert!(matches!(
                decode(&nested_lists(MAX_DEPTH + 1)),
                Err(Error::TooDeep { .. })
            ));
        }

        #[test]
        fn deep_input_fails_without_crashing() {
            assert!(matches!(
                decode(&nested_lists(100_000)),
                Err(Error::TooDeep { .. })
            ));
        }

        #[test]
        fn wide_but_shallow_is_fine() {
            // a list holding 1000 empty lists: only 2 levels deep
            let mut input = vec![b'l'];
            for _ in 0..1000 {
                input.extend(b"le");
            }
            input.push(b'e');
            assert!(decode(&input).is_ok());
        }
    }
}
