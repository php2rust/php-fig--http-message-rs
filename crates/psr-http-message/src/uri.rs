//! `UriInterface`: an RFC 3986 URI.
//!
//! A request holds any implementation's URI and code changes it through
//! the interface (`$request->getUri()->withHost(...)`), so a URI is a
//! shared trait object, [`Uri`], and its `with*()` methods return one, as
//! the PHP methods' declared `UriInterface` return type does.
//!
//! Upstream: psr/http-message src/UriInterface.php

use std::sync;

use php2rs_compatibility_tools::value::{PhpString, Thrown};

/// A `UriInterface` object. URIs are immutable, so sharing one is safe.
#[expect(
    clippy::disallowed_types,
    reason = "a PHP URI object is shared by every request and variable holding it"
)]
pub type Uri = sync::Arc<dyn UriInterface + Send + Sync>;

/// `Psr\Http\Message\UriInterface`: a URI, per RFC 3986.
///
/// URIs are immutable: every `with*()` method returns a new URI. The
/// components are returned as stored, percent-encoded; an empty string or
/// `None` stands for a missing component.
pub trait UriInterface {
    /// `getScheme()`: the scheme, lowercase, without the trailing `:`.
    fn get_scheme(&self) -> PhpString;

    /// `getAuthority()`: `[user-info@]host[:port]`, without a port that is
    /// the scheme's standard one.
    fn get_authority(&self) -> PhpString;

    /// `getUserInfo()`: `username[:password]`, empty without one.
    fn get_user_info(&self) -> PhpString;

    /// `getHost()`: the host, lowercase.
    fn get_host(&self) -> PhpString;

    /// `getPort()`: the port, or `None` when it is missing or is the
    /// scheme's standard one.
    fn get_port(&self) -> Option<i64>;

    /// `getPath()`: the path, which may be empty, absolute or rootless.
    fn get_path(&self) -> PhpString;

    /// `getQuery()`: the query string, without the leading `?`.
    fn get_query(&self) -> PhpString;

    /// `getFragment()`: the fragment, without the leading `#`.
    fn get_fragment(&self) -> PhpString;

    /// `withScheme()`: a copy with this scheme; empty removes it.
    ///
    /// Errs with `InvalidArgumentException` for an invalid or unsupported
    /// scheme.
    fn with_scheme(&self, scheme: &[u8]) -> Result<Uri, Thrown>;

    /// `withUserInfo()`: a copy with this user name and password; an empty
    /// user removes the user information.
    ///
    /// The interface documents no exception, but implementations throw
    /// `InvalidArgumentException` for a URI that would be invalid.
    fn with_user_info(&self, user: &[u8], password: Option<&[u8]>) -> Result<Uri, Thrown>;

    /// `withHost()`: a copy with this host; empty removes it.
    ///
    /// Errs with `InvalidArgumentException` for an invalid host name.
    fn with_host(&self, host: &[u8]) -> Result<Uri, Thrown>;

    /// `withPort()`: a copy with this port; `None` removes it.
    ///
    /// Errs with `InvalidArgumentException` for an invalid port.
    fn with_port(&self, port: Option<i64>) -> Result<Uri, Thrown>;

    /// `withPath()`: a copy with this path.
    ///
    /// Errs with `InvalidArgumentException` for an invalid path.
    fn with_path(&self, path: &[u8]) -> Result<Uri, Thrown>;

    /// `withQuery()`: a copy with this query string; empty removes it.
    ///
    /// Errs with `InvalidArgumentException` for an invalid query string.
    fn with_query(&self, query: &[u8]) -> Result<Uri, Thrown>;

    /// `withFragment()`: a copy with this fragment; empty removes it.
    fn with_fragment(&self, fragment: &[u8]) -> Uri;

    /// `__toString()`: the URI reference, built from the components as
    /// RFC 3986 section 5.3 does.
    fn to_php_string(&self) -> PhpString;
}
