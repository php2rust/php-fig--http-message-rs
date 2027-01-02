//! An unofficial Rust port of
//! [psr/http-message](https://github.com/php-fig/http-message) 2.0: the PSR-7
//! HTTP message, stream, URI and uploaded file interfaces as Rust traits.
//!
//! ```
//! use php2rs_php_fig_http_message::{ResponseInterface, Thrown};
//!
//! /// Works with every response that has the PSR-7 interface.
//! fn as_json<R: ResponseInterface>(response: &R) -> Result<R, Thrown> {
//!     response.with_header(b"Content-Type", "application/json".into())
//! }
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/php-fig--http-message-rs/blob/main/docs/differences.md
//!
//! Each PHP interface is a trait. PHP strings are bytes: arguments are
//! `&[u8]` and results are [`PhpString`]s. PHP arrays of
//! request data (server, cookie and query parameters, attributes) are
//! [`PhpArray`]s, and `mixed` values are [`Value`]s.
//! A method that the interface documents with `@throws` returns
//! `Result<_, Thrown>`; the error is the exception the implementation
//! throws (`InvalidArgumentException` or `RuntimeException`).
//! [`StreamInterface::close`] and [`StreamInterface::get_size`] return one
//! too: implementations of them throw although the interface documents none.
//!
//! Streams, URIs and uploaded files are PHP objects that any
//! implementation may supply, so they are shared trait objects: [`Stream`],
//! [`Uri`] and [`UploadedFile`]. A message's `with*()` methods return
//! `static` in every implementation, so here they return `Self`, and need a
//! concrete type; the getters also work on a trait object.
//!
//! psr/http-message copyright (c) 2014 PHP Framework Interoperability
//! Group; MIT.
//!
//! Upstream: none

#![forbid(unsafe_code)]

pub mod message;
pub mod request;
pub mod response;
pub mod server_request;
pub mod stream;
pub mod uploaded_file;
pub mod uri;

pub use message::{HeaderValue, Headers, MessageInterface};
pub use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown, Value};
pub use request::RequestInterface;
pub use response::ResponseInterface;
pub use server_request::{ServerRequestInterface, UploadedFileEntry, UploadedFiles};
pub use stream::{Stream, StreamInterface, Whence};
pub use uploaded_file::{UploadedFile, UploadedFileInterface};
pub use uri::{Uri, UriInterface};

/// `Psr\Http\Message\MessageInterface`.
pub const MESSAGE_INTERFACE: &str = "Psr\\Http\\Message\\MessageInterface";
/// `Psr\Http\Message\RequestInterface`.
pub const REQUEST_INTERFACE: &str = "Psr\\Http\\Message\\RequestInterface";
/// `Psr\Http\Message\ResponseInterface`.
pub const RESPONSE_INTERFACE: &str = "Psr\\Http\\Message\\ResponseInterface";
/// `Psr\Http\Message\ServerRequestInterface`.
pub const SERVER_REQUEST_INTERFACE: &str = "Psr\\Http\\Message\\ServerRequestInterface";
/// `Psr\Http\Message\StreamInterface`.
pub const STREAM_INTERFACE: &str = "Psr\\Http\\Message\\StreamInterface";
/// `Psr\Http\Message\UploadedFileInterface`.
pub const UPLOADED_FILE_INTERFACE: &str = "Psr\\Http\\Message\\UploadedFileInterface";
/// `Psr\Http\Message\UriInterface`.
pub const URI_INTERFACE: &str = "Psr\\Http\\Message\\UriInterface";
