//! `StreamInterface`: a data stream, usually a PHP stream resource.
//!
//! A stream changes as it is read, written or moved, and every message
//! holding it sees that, as every PHP variable holding the object does. So
//! the methods take `&self`, an implementation keeps its state behind its
//! own lock, and a message holds a shared [`Stream`].
//!
//! Upstream: psr/http-message src/StreamInterface.php

use std::sync;

use php2rs_compatibility_tools::value::stream::Resource;
use php2rs_compatibility_tools::value::{PhpString, Thrown, Value};

/// A `StreamInterface` object, shared as a PHP object is.
#[expect(
    clippy::disallowed_types,
    reason = "a PHP stream object is shared by every message and variable holding it"
)]
pub type Stream = sync::Arc<dyn StreamInterface + Send + Sync>;

/// The `$whence` of `seek()`, PHP's `SEEK_*` constants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Whence {
    /// `SEEK_SET`: the offset is the position.
    #[default]
    Set,
    /// `SEEK_CUR`: the offset is added to the current position.
    Cur,
    /// `SEEK_END`: the offset is added to the end of the stream.
    End,
}

impl Whence {
    /// The value of PHP's constant.
    pub const fn as_int(self) -> i64 {
        match self {
            Self::Set => 0,
            Self::Cur => 1,
            Self::End => 2,
        }
    }

    /// The case for the value of a PHP constant, `None` for any other
    /// integer.
    pub const fn from_int(value: i64) -> Option<Self> {
        match value {
            0 => Some(Self::Set),
            1 => Some(Self::Cur),
            2 => Some(Self::End),
            _ => None,
        }
    }
}

/// `Psr\Http\Message\StreamInterface`: a data stream, usually wrapping a
/// PHP stream resource.
pub trait StreamInterface {
    /// `__toString()`: every byte from the start to the end of the
    /// stream, after seeking to the start when the stream is seekable.
    ///
    /// Errs with what the implementation throws. The interface says the
    /// method must not raise an exception, for PHP before 7.4, which could
    /// not pass one on; guzzlehttp/psr7 3 and nyholm/psr7 on PHP 7.4 and
    /// later throw when seeking or reading fails.
    fn to_php_string(&self) -> Result<PhpString, Thrown>;

    /// `close()`: closes the stream and any underlying resource.
    ///
    /// The interface documents no exception, but nothing in PHP stops an
    /// implementation from throwing one, and callers pass it on.
    fn close(&self) -> Result<(), Thrown>;

    /// `detach()`: separates the underlying resource from the stream and
    /// returns it, if there is one; the stream is unusable afterwards.
    fn detach(&self) -> Option<Resource>;

    /// `(clone $stream)->detach()`: the resource a copy of this stream
    /// gives, with this stream left as PHP's shallow `clone` leaves it.
    ///
    /// PHP's `StreamInterface` has no such method. It is here because a
    /// copy of a PHP stream object shares the resource: PHP code can clone
    /// a stream, detach the copy and go on using the first one, as
    /// guzzlehttp/psr7's `StreamWrapper::stream_cast()` does. A [`Stream`]
    /// is a shared handle, whose clone is the same object, so detaching it
    /// would take the resource from every holder. The stream itself has to
    /// answer for its copy. The default refuses with a `LogicException`.
    ///
    /// Errs with what PHP's `detach()` throws.
    fn detach_clone(&self) -> Result<Option<Resource>, Thrown> {
        Err(Thrown::new(
            "LogicException",
            "StreamInterface::detach_clone() is not implemented by this stream",
            0,
        ))
    }

    /// `getSize()`: the size in bytes, if known.
    ///
    /// Errs with what the implementation throws, as [`close`](Self::close)
    /// does.
    fn get_size(&self) -> Result<Option<i64>, Thrown>;

    /// `tell()`: the position of the read/write pointer.
    ///
    /// Errs with `RuntimeException` on error.
    fn tell(&self) -> Result<i64, Thrown>;

    /// `eof()`: whether the stream is at its end.
    fn eof(&self) -> bool;

    /// `isSeekable()`: whether `seek()` can work.
    fn is_seekable(&self) -> bool;

    /// `seek()`: moves to a position, as `fseek()` does.
    ///
    /// Errs with `RuntimeException` on failure.
    fn seek(&self, offset: i64, whence: Whence) -> Result<(), Thrown>;

    /// `rewind()`: moves to the start; on a stream that cannot seek it
    /// errs.
    ///
    /// Errs with `RuntimeException` on failure.
    fn rewind(&self) -> Result<(), Thrown> {
        self.seek(0, Whence::Set)
    }

    /// `isWritable()`: whether `write()` can work.
    fn is_writable(&self) -> bool;

    /// `write()`: writes these bytes and returns how many were written.
    ///
    /// Errs with `RuntimeException` on failure.
    fn write(&self, string: &[u8]) -> Result<i64, Thrown>;

    /// `isReadable()`: whether `read()` can work.
    fn is_readable(&self) -> bool;

    /// `read()`: up to `length` bytes; fewer, or none, when fewer are
    /// available.
    ///
    /// Errs with `RuntimeException` if an error occurs.
    fn read(&self, length: i64) -> Result<PhpString, Thrown>;

    /// `getContents()`: the bytes from the current position to the end.
    ///
    /// Errs with `RuntimeException` if unable to read or if an error occurs
    /// while reading.
    fn get_contents(&self) -> Result<PhpString, Thrown>;

    /// `getMetadata()`: with no key, the array `stream_get_meta_data()`
    /// returns; with a key, that entry, or `null` when it is missing.
    fn get_metadata(&self, key: Option<&[u8]>) -> Value;
}
