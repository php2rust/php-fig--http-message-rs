//! `RequestInterface`: an outgoing, client-side request.
//!
//! Upstream: psr/http-message src/RequestInterface.php

use php2rs_compatibility_tools::value::{PhpString, Thrown};

use crate::message::MessageInterface;
use crate::uri::Uri;

/// `Psr\Http\Message\RequestInterface`: an outgoing request, with its
/// method, URI and request target as well as a message's protocol version,
/// headers and body.
///
/// Requests are immutable: every `with*()` method returns a new request.
pub trait RequestInterface: MessageInterface {
    /// `getRequestTarget()`: the request target as set, else the URI's
    /// origin-form (its path and query), or `"/"`.
    fn get_request_target(&self) -> PhpString;

    /// `withRequestTarget()`: a copy with this request target, which may
    /// be in any form (origin, absolute, authority or asterisk).
    ///
    /// The interface documents no exception, but implementations throw
    /// `InvalidArgumentException` for a value that they refuse.
    fn with_request_target(&self, request_target: &[u8]) -> Result<Self, Thrown>
    where
        Self: Sized;

    /// `getMethod()`: the HTTP method.
    fn get_method(&self) -> PhpString;

    /// `withMethod()`: a copy with this method, kept as given (methods are
    /// case-sensitive).
    ///
    /// Errs with `InvalidArgumentException` for an invalid method.
    fn with_method(&self, method: &[u8]) -> Result<Self, Thrown>
    where
        Self: Sized;

    /// `getUri()`: the URI.
    fn get_uri(&self) -> Uri;

    /// `withUri()`: a copy with this URI. Unless `preserve_host` is set,
    /// the `Host` header becomes the URI's host when it has one; with it
    /// set, the header changes only when it is missing or empty and the
    /// URI has a host.
    ///
    /// The interface documents no exception, but implementations throw
    /// `InvalidArgumentException` for a value that they refuse.
    fn with_uri(&self, uri: Uri, preserve_host: bool) -> Result<Self, Thrown>
    where
        Self: Sized;
}
