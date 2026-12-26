//! `ResponseInterface`: an outgoing, server-side response.
//!
//! Upstream: psr/http-message src/ResponseInterface.php

use php2rs_compatibility_tools::value::{PhpString, Thrown};

use crate::message::MessageInterface;

/// `Psr\Http\Message\ResponseInterface`: a response, with its status code
/// and reason phrase as well as a message's protocol version, headers and
/// body.
///
/// Responses are immutable: every `with*()` method returns a new response.
pub trait ResponseInterface: MessageInterface {
    /// `getStatusCode()`: the three-digit status code.
    fn get_status_code(&self) -> i64;

    /// `withStatus()`: a copy with this status code and reason phrase; an
    /// empty phrase may become the code's standard one (PHP's default
    /// argument is `''`).
    ///
    /// Errs with `InvalidArgumentException` for an invalid status code.
    fn with_status(&self, code: i64, reason_phrase: &[u8]) -> Result<Self, Thrown>
    where
        Self: Sized;

    /// `getReasonPhrase()`: the reason phrase; it may be empty.
    fn get_reason_phrase(&self) -> PhpString;
}
