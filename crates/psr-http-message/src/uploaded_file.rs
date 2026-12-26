//! `UploadedFileInterface`: a file uploaded with a request.
//!
//! Upstream: psr/http-message src/UploadedFileInterface.php

use std::sync;

use php2rs_compatibility_tools::value::{PhpString, Thrown};

use crate::stream::Stream;

/// An `UploadedFileInterface` object, shared as a PHP object is.
#[expect(
    clippy::disallowed_types,
    reason = "a PHP uploaded file object is shared by every request and variable holding it"
)]
pub type UploadedFile = sync::Arc<dyn UploadedFileInterface + Send + Sync>;

/// `Psr\Http\Message\UploadedFileInterface`: a file uploaded through an
/// HTTP request.
///
/// Instances are immutable, except that `moveTo()` may be called once.
pub trait UploadedFileInterface {
    /// `getStream()`: a stream of the file.
    ///
    /// Errs with `RuntimeException` when no stream is available, such as
    /// after `moveTo()`.
    fn get_stream(&self) -> Result<Stream, Thrown>;

    /// `moveTo()`: moves the file to this path, as `move_uploaded_file()`
    /// does in a SAPI environment.
    ///
    /// Errs with `InvalidArgumentException` for an invalid path and with
    /// `RuntimeException` on any error while moving, or on a second call.
    fn move_to(&self, target_path: &[u8]) -> Result<(), Thrown>;

    /// `getSize()`: the size in bytes, if known.
    fn get_size(&self) -> Option<i64>;

    /// `getError()`: the `UPLOAD_ERR_*` value of the upload; `0`
    /// (`UPLOAD_ERR_OK`) when it succeeded.
    fn get_error(&self) -> i64;

    /// `getClientFilename()`: the file name the client sent. Untrusted.
    fn get_client_filename(&self) -> Option<PhpString>;

    /// `getClientMediaType()`: the media type the client sent. Untrusted.
    fn get_client_media_type(&self) -> Option<PhpString>;
}
