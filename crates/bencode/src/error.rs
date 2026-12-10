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
