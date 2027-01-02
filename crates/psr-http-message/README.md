<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-php-fig-http-message

An unofficial Rust port of
[psr/http-message](https://github.com/php-fig/http-message) 2.0: the PSR-7
HTTP message, stream, URI and uploaded file interfaces as Rust traits.

[Documentation](https://docs.rs/php2rs-php-fig-http-message) ·
[Source](https://github.com/php2rust/php-fig--http-message-rs/tree/main/crates/psr-http-message) ·
[Original PHP package](https://github.com/php-fig/http-message)

```toml
[dependencies]
php2rs-php-fig-http-message = "0.1.0"
```

```rust
use php2rs_php_fig_http_message::{ResponseInterface, Thrown};

/// Works with every response that has the PSR-7 interface.
fn as_json<R: ResponseInterface>(response: &R) -> Result<R, Thrown> {
    response.with_header(b"Content-Type", "application/json".into())
}
```

Not affiliated with or endorsed by PHP-FIG (the PHP Framework Interoperability
Group). MIT, as the original: see LICENSE and LICENSE-UPSTREAM for the
licenses and copyright notices.

| Contract | Source | Evidence |
|---|---|---|
| `MessageInterface`: protocol version, case-insensitive headers (`HeaderValue` is the `string\|string[]` argument), body | `MessageInterface.php` | `tests/main.rs` implements it |
| `RequestInterface`: request target, method, URI and the `Host` header rule of `withUri()` | `RequestInterface.php` | `tests/main.rs` |
| `ResponseInterface`: status code and reason phrase | `ResponseInterface.php` | `tests/main.rs` |
| `ServerRequestInterface`: server, cookie and query parameters (`PhpArray`), uploaded file tree, parsed body and attributes (`Value`) | `ServerRequestInterface.php` | `tests/main.rs` |
| `StreamInterface`: read, write, seek (`Whence` is `SEEK_*`), `__toString()` (`to_php_string()`), `detach()` (a `Resource`), metadata | `StreamInterface.php` | `tests/main.rs` |
| `UploadedFileInterface` | `UploadedFileInterface.php` | `tests/main.rs` |
| `UriInterface` | `UriInterface.php` | `tests/main.rs` |
| The interface names, for implementations' `instanceof` | all | Constants only |

The package has no PHPUnit tests upstream (`parity/psr/http-message.tsv`
is empty).

Rust shape:

- Method names are the PHP names in snake case (`getHeaderLine()` is
  `get_header_line()`); PHP strings are bytes (`&[u8]` in, `PhpString` out).
- A method documented with `@throws`, and each `with*()` method except
  `withFragment()`, returns `Result<_, Thrown>`; the
  `Thrown` is the PHP exception (`InvalidArgumentException`,
  `RuntimeException`).
  `StreamInterface`'s `close()`, `getSize()` and `__toString()`
  (`to_php_string()`) do too, though the interface documents no exception
  for them and forbids one in `__toString()`: implementations throw there,
  and PHP passes the exception on. A stream has no `Display`, which would
  have to hide the exception.
- `StreamInterface::detach_clone()` is an addition: PHP has no such method.
  It answers `(clone $stream)->detach()`. In PHP the copy shares the
  resource and the first stream stays usable (guzzlehttp/psr7's
  `StreamWrapper::stream_cast()` relies on it); a clone of a Rust handle is
  the same stream, so detaching it would take the resource from every
  holder. Unless the implementation answers it, it is a `LogicException`.
- Streams, URIs and uploaded files are shared trait objects (`Stream`,
  `Uri`, `UploadedFile`), as PHP objects are handles. Stream methods take
  `&self`: a stream's position changes for every holder.
- A message's `with*()` methods return `Self` (every implementation
  returns `static`), so they need a concrete type; the getters also work
  on `dyn` trait objects. A URI's `with*()` methods return a `Uri`, so
  they work through `getUri()`.
- `getHeaders()` is a list of `(name, values)` pairs in order; PHP would
  turn a numeric header name into an integer array key.
