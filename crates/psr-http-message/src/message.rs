//! `MessageInterface`: what requests and responses share, the protocol
//! version, the headers and the body.
//!
//! Upstream: psr/http-message src/MessageInterface.php

use php2rs_compatibility_tools::value::{PhpString, Thrown};

use crate::stream::Stream;

/// The result of `getHeaders()`: each header name, as the message was
/// given it, with its values, in insertion order.
///
/// PHP returns an array keyed by name, so a numeric name such as `"123"`
/// becomes an integer key there; here every name stays a string.
pub type Headers = Vec<(PhpString, Vec<PhpString>)>;

/// The `string|string[]` value of `withHeader()` and `withAddedHeader()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeaderValue {
    /// One value.
    One(PhpString),
    /// Several values.
    Many(Vec<PhpString>),
}

impl HeaderValue {
    /// The values, one for [`HeaderValue::One`].
    pub fn into_values(self) -> Vec<PhpString> {
        match self {
            Self::One(value) => vec![value],
            Self::Many(values) => values,
        }
    }
}

impl From<&str> for HeaderValue {
    fn from(value: &str) -> Self {
        Self::One(value.into())
    }
}

impl From<&[u8]> for HeaderValue {
    fn from(value: &[u8]) -> Self {
        Self::One(value.into())
    }
}

impl From<String> for HeaderValue {
    fn from(value: String) -> Self {
        Self::One(value.into())
    }
}

impl From<PhpString> for HeaderValue {
    fn from(value: PhpString) -> Self {
        Self::One(value)
    }
}

impl From<Vec<PhpString>> for HeaderValue {
    fn from(values: Vec<PhpString>) -> Self {
        Self::Many(values)
    }
}

impl<const N: usize> From<[&str; N]> for HeaderValue {
    fn from(values: [&str; N]) -> Self {
        Self::Many(values.into_iter().map(PhpString::from).collect())
    }
}

/// `Psr\Http\Message\MessageInterface`: an HTTP message, a request from a
/// client to a server or a response from a server to a client.
///
/// Messages are immutable: every `with*()` method returns a new message
/// and leaves this one as it is. Header names are case-insensitive.
pub trait MessageInterface {
    /// `getProtocolVersion()`: the HTTP version number, such as `"1.1"`.
    fn get_protocol_version(&self) -> PhpString;

    /// `withProtocolVersion()`: a copy with this HTTP version number.
    ///
    /// The interface documents no exception, but implementations throw
    /// `InvalidArgumentException` for a value that they refuse.
    fn with_protocol_version(&self, version: &[u8]) -> Result<Self, Thrown>
    where
        Self: Sized;

    /// `getHeaders()`: every header, with the original case of its name.
    fn get_headers(&self) -> Headers;

    /// `hasHeader()`: whether a header has this name, compared without
    /// regard to case.
    fn has_header(&self, name: &[u8]) -> bool;

    /// `getHeader()`: the values of the header with this name (compared
    /// without regard to case); empty when there is no such header.
    fn get_header(&self, name: &[u8]) -> Vec<PhpString>;

    /// `getHeaderLine()`: the values of the header with this name, joined
    /// with a comma; empty when there is no such header.
    fn get_header_line(&self, name: &[u8]) -> PhpString;

    /// `withHeader()`: a copy where this header has these values and no
    /// others.
    ///
    /// Errs with `InvalidArgumentException` for an invalid header name or
    /// value.
    fn with_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown>
    where
        Self: Sized;

    /// `withAddedHeader()`: a copy where these values follow the values
    /// this header already has; a new header when there is none.
    ///
    /// Errs with `InvalidArgumentException` for an invalid header name or
    /// value.
    fn with_added_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown>
    where
        Self: Sized;

    /// `withoutHeader()`: a copy without the header with this name
    /// (compared without regard to case).
    #[must_use]
    fn without_header(&self, name: &[u8]) -> Self
    where
        Self: Sized;

    /// `getBody()`: the body, the same stream object on every call.
    fn get_body(&self) -> Stream;

    /// `withBody()`: a copy with this body.
    ///
    /// Errs with `InvalidArgumentException` when the body is not valid.
    fn with_body(&self, body: Stream) -> Result<Self, Thrown>
    where
        Self: Sized;
}
