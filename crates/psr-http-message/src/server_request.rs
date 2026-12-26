//! `ServerRequestInterface`: an incoming, server-side request.
//!
//! Upstream: psr/http-message src/ServerRequestInterface.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};

use crate::request::RequestInterface;
use crate::uploaded_file::UploadedFile;

/// An entry of the uploaded file tree: a file, or a nested level, as in
/// `$_FILES` normalised.
#[derive(Clone)]
pub enum UploadedFileEntry {
    /// A file.
    File(UploadedFile),
    /// A nested level.
    Nested(UploadedFiles),
}

/// The `getUploadedFiles()` tree: keys with their entries, in order, as
/// the PHP array has them.
pub type UploadedFiles = Vec<(Key, UploadedFileEntry)>;

/// `Psr\Http\Message\ServerRequestInterface`: a request as a server
/// receives it, with the server parameters, cookies, query string
/// arguments, uploaded files, parsed body and attributes.
///
/// Requests are immutable: every `with*()` method returns a new request.
pub trait ServerRequestInterface: RequestInterface {
    /// `getServerParams()`: the server parameters, usually `$_SERVER`.
    fn get_server_params(&self) -> PhpArray;

    /// `getCookieParams()`: the cookies, usually `$_COOKIE`.
    fn get_cookie_params(&self) -> PhpArray;

    /// `withCookieParams()`: a copy with these cookies.
    #[must_use]
    fn with_cookie_params(&self, cookies: PhpArray) -> Self
    where
        Self: Sized;

    /// `getQueryParams()`: the query string arguments, usually `$_GET`.
    fn get_query_params(&self) -> PhpArray;

    /// `withQueryParams()`: a copy with these query string arguments; the
    /// URI does not change.
    #[must_use]
    fn with_query_params(&self, query: PhpArray) -> Self
    where
        Self: Sized;

    /// `getUploadedFiles()`: the uploaded file tree; empty without one.
    fn get_uploaded_files(&self) -> UploadedFiles;

    /// `withUploadedFiles()`: a copy with this uploaded file tree.
    ///
    /// Errs with `InvalidArgumentException` for an invalid structure.
    fn with_uploaded_files(&self, uploaded_files: UploadedFiles) -> Result<Self, Thrown>
    where
        Self: Sized;

    /// `getParsedBody()`: the deserialized body, `null`, an array or an
    /// object; for a form POST, usually `$_POST`.
    fn get_parsed_body(&self) -> Value;

    /// `withParsedBody()`: a copy with this deserialized body.
    ///
    /// Errs with `InvalidArgumentException` for a value that is not
    /// `null`, an array or an object, or that the implementation does not
    /// support.
    fn with_parsed_body(&self, data: Value) -> Result<Self, Thrown>
    where
        Self: Sized;

    /// `getAttributes()`: the attributes derived from the request.
    fn get_attributes(&self) -> PhpArray;

    /// `getAttribute()`: the attribute with this name, else `default`.
    fn get_attribute(&self, name: &[u8], default: Value) -> Value;

    /// `withAttribute()`: a copy with this attribute set.
    #[must_use]
    fn with_attribute(&self, name: &[u8], value: Value) -> Self
    where
        Self: Sized;

    /// `withoutAttribute()`: a copy without this attribute.
    #[must_use]
    fn without_attribute(&self, name: &[u8]) -> Self
    where
        Self: Sized;
}
