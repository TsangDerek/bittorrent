//! The bytes that give structure to bencode.
//!
//! Shared by the decoder and the encoder, so the format is defined in one place.

/// Starts an integer: `i42e`.
pub(crate) const INT_START: u8 = b'i';

/// Starts a list: `l...e`.
pub(crate) const LIST_START: u8 = b'l';

/// Ends an integer, list or dictionary.
pub(crate) const END: u8 = b'e';

/// Starts a dictionary: `d...e`.
pub(crate) const DICT_START: u8 = b'd';

/// Separates a byte string's length from its contents: `4:spam`.
pub(crate) const LENGTH_SEPARATOR: u8 = b':';

/// Marks a negative integer: `i-42e`.
pub(crate) const MINUS: u8 = b'-';
