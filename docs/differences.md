# Differences from PHP

This is the list of the known differences between `php2rs-php-fig-http-message` and `psr/http-message` 2.0.
Each one has its reason, and the test that fixes the behaviour of the port.
"Types" in the last column means that the compiler enforces it.

Review: the list was made from the source, the notes and the tests of the port on
2026-12-26. It waits for the approval of the owner.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | Any method of an implementation can throw, also one without `@throws`. | `detach()`, `eof()`, `isSeekable()`, `isWritable()`, `isReadable()`, `getMetadata()`, `UriInterface::withFragment()` and the getters cannot return an error. All other `with*()`, stream and file methods return `Result`. | A getter that returns `Result` makes each use longer. The methods that throw in the known implementations return `Result`. Streams that take callbacks have extra `try_*` methods. | Types |
| 2 | A message with a numeric header name gives an int key in `getHeaders()`. | `get_headers()` is a list of `(name, values)` with the name as a string. | The name stays as it was given. | `main.rs::headers_are_case_insensitive_and_keep_their_case` |
| 3 | `$whence` of `seek()` is any int. | It is the enum `Whence` with the three `SEEK_*` values. | Rust types. | `main.rs::whence_matches_php_constants`, Types |
| 4 | A message is an object: two variables can hold the same request. | A message is a value, and `with*()` returns a copy. The body stream, the URI and the uploaded files are shared handles. | `with*()` returns `static` in PHP, so the trait returns `Self`. | `main.rs::a_body_stream_is_shared_between_message_copies` |
| 5 | There is no `detachClone()`. `(clone $stream)->detach()` gives the resource, and the first stream stays usable. | `StreamInterface::detach_clone()` does this. The default is a `LogicException`. | A copy of a Rust handle is the same stream. | guzzle--psr7-rs, `stream_wrapper_test.rs` |
