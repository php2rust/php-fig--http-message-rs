//! The one test binary: small in-memory implementations written against
//! the traits, to check that each interface can be implemented and used as
//! PSR-7 describes: immutable `with*()` copies, shared streams and URIs,
//! case-insensitive headers. The package has no PHPUnit tests upstream.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "streams, URIs and uploaded files are shared PHP objects"
)]
#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a poisoned lock or an oversized buffer is a test bug"
)]
#![expect(
    clippy::significant_drop_tightening,
    reason = "test streams hold their lock for the whole call, as a PHP call runs to its end"
)]

use std::sync::{Arc, Mutex, MutexGuard};

use php2rs_compatibility_tools::value::stream::Resource;
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpString, Thrown, Value};
use php2rs_php_fig_http_message::{
    HeaderValue, Headers, MessageInterface, RequestInterface, ResponseInterface,
    ServerRequestInterface, Stream, StreamInterface, UploadedFileEntry, UploadedFileInterface,
    UploadedFiles, Uri, UriInterface, Whence,
};

fn invalid(message: &str) -> Thrown {
    Thrown::new("InvalidArgumentException", message, 0)
}

fn runtime(message: &str) -> Thrown {
    Thrown::new("RuntimeException", message, 0)
}

// --- Stream ----------------------------------------------------------------

#[derive(Default)]
struct Buffer {
    bytes: Vec<u8>,
    position: usize,
    closed: bool,
}

#[derive(Default)]
struct MemoryStream(Mutex<Buffer>);

impl MemoryStream {
    fn shared(bytes: &[u8]) -> Stream {
        Arc::new(Self(Mutex::new(Buffer {
            bytes: bytes.to_vec(),
            ..Buffer::default()
        })))
    }

    fn buffer(&self) -> MutexGuard<'_, Buffer> {
        self.0.lock().unwrap()
    }
}

impl StreamInterface for MemoryStream {
    fn to_php_string(&self) -> Result<PhpString, Thrown> {
        let mut buffer = self.buffer();
        if buffer.closed {
            return Err(runtime("Stream is detached"));
        }
        buffer.position = buffer.bytes.len();
        Ok(PhpString::from(buffer.bytes.clone()))
    }

    fn close(&self) -> Result<(), Thrown> {
        self.buffer().closed = true;
        Ok(())
    }

    fn detach(&self) -> Option<Resource> {
        self.buffer().closed = true;
        None
    }

    fn get_size(&self) -> Result<Option<i64>, Thrown> {
        let buffer = self.buffer();
        Ok((!buffer.closed).then(|| i64::try_from(buffer.bytes.len()).unwrap()))
    }

    fn tell(&self) -> Result<i64, Thrown> {
        let buffer = self.buffer();
        if buffer.closed {
            return Err(runtime("Stream is detached"));
        }
        Ok(i64::try_from(buffer.position).unwrap())
    }

    fn eof(&self) -> bool {
        let buffer = self.buffer();
        buffer.closed || buffer.position >= buffer.bytes.len()
    }

    fn is_seekable(&self) -> bool {
        !self.buffer().closed
    }

    fn seek(&self, offset: i64, whence: Whence) -> Result<(), Thrown> {
        let mut buffer = self.buffer();
        let base = match whence {
            Whence::Set => 0,
            Whence::Cur => i64::try_from(buffer.position).unwrap(),
            Whence::End => i64::try_from(buffer.bytes.len()).unwrap(),
        };
        let target = usize::try_from(base + offset)
            .map_err(|_| runtime("Unable to seek to stream position"))?;
        buffer.position = target;
        Ok(())
    }

    fn is_writable(&self) -> bool {
        !self.buffer().closed
    }

    fn write(&self, string: &[u8]) -> Result<i64, Thrown> {
        let mut buffer = self.buffer();
        if buffer.closed {
            return Err(runtime("Cannot write to a non-writable stream"));
        }
        let start = buffer.position;
        let end = start + string.len();
        if buffer.bytes.len() < end {
            buffer.bytes.resize(end, 0);
        }
        buffer.bytes[start..end].copy_from_slice(string);
        buffer.position = end;
        Ok(i64::try_from(string.len()).unwrap())
    }

    fn is_readable(&self) -> bool {
        !self.buffer().closed
    }

    fn read(&self, length: i64) -> Result<PhpString, Thrown> {
        let mut buffer = self.buffer();
        if buffer.closed {
            return Err(runtime("Cannot read from non-readable stream"));
        }
        let length =
            usize::try_from(length).map_err(|_| runtime("Length parameter cannot be negative"))?;
        let start = buffer.position.min(buffer.bytes.len());
        let end = (start + length).min(buffer.bytes.len());
        buffer.position = end;
        Ok(PhpString::from(&buffer.bytes[start..end]))
    }

    fn get_contents(&self) -> Result<PhpString, Thrown> {
        self.read(i64::MAX / 2)
    }

    fn get_metadata(&self, key: Option<&[u8]>) -> Value {
        let mut meta = PhpArray::new();
        meta.insert(Key::Str("seekable".into()), Value::Bool(self.is_seekable()));
        match key {
            None => Value::Array(meta),
            Some(key) => meta.get(&Key::Str(key.into())).cloned().unwrap_or_default(),
        }
    }
}

// --- Uri -------------------------------------------------------------------

#[derive(Clone, Default)]
struct SimpleUri {
    scheme: Vec<u8>,
    user_info: Vec<u8>,
    host: Vec<u8>,
    port: Option<i64>,
    path: Vec<u8>,
    query: Vec<u8>,
    fragment: Vec<u8>,
}

impl SimpleUri {
    const fn standard_port(&self) -> Option<i64> {
        match self.scheme.as_slice() {
            b"http" => Some(80),
            b"https" => Some(443),
            _ => None,
        }
    }

    fn shared(self) -> Uri {
        Arc::new(self)
    }
}

impl UriInterface for SimpleUri {
    fn get_scheme(&self) -> PhpString {
        self.scheme.clone().into()
    }

    fn get_authority(&self) -> PhpString {
        let mut authority = Vec::new();
        if !self.user_info.is_empty() {
            authority.extend_from_slice(&self.user_info);
            authority.push(b'@');
        }
        authority.extend_from_slice(&self.host);
        if let Some(port) = self.get_port() {
            authority.extend_from_slice(format!(":{port}").as_bytes());
        }
        authority.into()
    }

    fn get_user_info(&self) -> PhpString {
        self.user_info.clone().into()
    }

    fn get_host(&self) -> PhpString {
        self.host.clone().into()
    }

    fn get_port(&self) -> Option<i64> {
        self.port.filter(|port| Some(*port) != self.standard_port())
    }

    fn get_path(&self) -> PhpString {
        self.path.clone().into()
    }

    fn get_query(&self) -> PhpString {
        self.query.clone().into()
    }

    fn get_fragment(&self) -> PhpString {
        self.fragment.clone().into()
    }

    fn with_scheme(&self, scheme: &[u8]) -> Result<Uri, Thrown> {
        Ok(Self {
            scheme: scheme.to_ascii_lowercase(),
            ..self.clone()
        }
        .shared())
    }

    fn with_user_info(&self, user: &[u8], password: Option<&[u8]>) -> Result<Uri, Thrown> {
        let mut user_info = user.to_vec();
        if let Some(password) = password.filter(|p| !p.is_empty() && !user.is_empty()) {
            user_info.push(b':');
            user_info.extend_from_slice(password);
        }
        Ok(Self {
            user_info,
            ..self.clone()
        }
        .shared())
    }

    fn with_host(&self, host: &[u8]) -> Result<Uri, Thrown> {
        Ok(Self {
            host: host.to_ascii_lowercase(),
            ..self.clone()
        }
        .shared())
    }

    fn with_port(&self, port: Option<i64>) -> Result<Uri, Thrown> {
        if port.is_some_and(|port| !(0..=65535).contains(&port)) {
            return Err(invalid("Invalid port: must be between 0 and 65535"));
        }
        Ok(Self {
            port,
            ..self.clone()
        }
        .shared())
    }

    fn with_path(&self, path: &[u8]) -> Result<Uri, Thrown> {
        Ok(Self {
            path: path.to_vec(),
            ..self.clone()
        }
        .shared())
    }

    fn with_query(&self, query: &[u8]) -> Result<Uri, Thrown> {
        Ok(Self {
            query: query.to_vec(),
            ..self.clone()
        }
        .shared())
    }

    fn with_fragment(&self, fragment: &[u8]) -> Uri {
        Self {
            fragment: fragment.to_vec(),
            ..self.clone()
        }
        .shared()
    }

    fn to_php_string(&self) -> PhpString {
        let mut uri = Vec::new();
        if !self.scheme.is_empty() {
            uri.extend_from_slice(&self.scheme);
            uri.push(b':');
        }
        let authority = self.get_authority();
        if !authority.is_empty() {
            uri.extend_from_slice(b"//");
            uri.extend_from_slice(&authority);
        }
        uri.extend_from_slice(&self.path);
        if !self.query.is_empty() {
            uri.push(b'?');
            uri.extend_from_slice(&self.query);
        }
        if !self.fragment.is_empty() {
            uri.push(b'#');
            uri.extend_from_slice(&self.fragment);
        }
        uri.into()
    }
}

// --- Messages --------------------------------------------------------------

/// What every message holds.
#[derive(Clone)]
struct Message {
    version: PhpString,
    headers: Headers,
    body: Stream,
}

impl Message {
    fn new() -> Self {
        Self {
            version: "1.1".into(),
            headers: Vec::new(),
            body: MemoryStream::shared(b""),
        }
    }

    fn find(&self, name: &[u8]) -> Option<usize> {
        self.headers
            .iter()
            .position(|(n, _)| n.eq_ignore_ascii_case(name))
    }

    fn validate(name: &[u8], values: &[PhpString]) -> Result<(), Thrown> {
        if name.is_empty() || !name.iter().all(|b| b.is_ascii_graphic() && *b != b':') {
            return Err(invalid(
                "Header name must be an RFC 7230 compatible string.",
            ));
        }
        if values.is_empty()
            || values
                .iter()
                .any(|v| v.contains(&b'\n') || v.contains(&b'\r'))
        {
            return Err(invalid("Header value must be RFC 7230 compatible."));
        }
        Ok(())
    }

    fn with_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
        let values = value.into_values();
        Self::validate(name, &values)?;
        let mut copy = self.clone();
        copy.headers.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
        copy.headers.push((name.into(), values));
        Ok(copy)
    }

    fn with_added_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
        let values = value.into_values();
        Self::validate(name, &values)?;
        let mut copy = self.clone();
        match copy.find(name) {
            Some(i) => copy.headers[i].1.extend(values),
            None => copy.headers.push((name.into(), values)),
        }
        Ok(copy)
    }

    fn without_header(&self, name: &[u8]) -> Self {
        let mut copy = self.clone();
        copy.headers.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
        copy
    }

    fn header(&self, name: &[u8]) -> Vec<PhpString> {
        self.find(name)
            .map_or_else(Vec::new, |i| self.headers[i].1.clone())
    }
}

/// Implements `MessageInterface` for a type with a `message: Message`
/// field.
macro_rules! message {
    ($type:ty) => {
        impl MessageInterface for $type {
            fn get_protocol_version(&self) -> PhpString {
                self.message.version.clone()
            }

            fn with_protocol_version(&self, version: &[u8]) -> Result<Self, Thrown> {
                let mut copy = self.clone();
                copy.message.version = version.into();
                Ok(copy)
            }

            fn get_headers(&self) -> Headers {
                self.message.headers.clone()
            }

            fn has_header(&self, name: &[u8]) -> bool {
                self.message.find(name).is_some()
            }

            fn get_header(&self, name: &[u8]) -> Vec<PhpString> {
                self.message.header(name)
            }

            fn get_header_line(&self, name: &[u8]) -> PhpString {
                self.message
                    .header(name)
                    .iter()
                    .map(|v| v.as_bytes())
                    .collect::<Vec<_>>()
                    .join(&b","[..])
                    .into()
            }

            fn with_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
                Ok(Self {
                    message: self.message.with_header(name, value)?,
                    ..self.clone()
                })
            }

            fn with_added_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
                Ok(Self {
                    message: self.message.with_added_header(name, value)?,
                    ..self.clone()
                })
            }

            fn without_header(&self, name: &[u8]) -> Self {
                Self {
                    message: self.message.without_header(name),
                    ..self.clone()
                }
            }

            fn get_body(&self) -> Stream {
                Arc::clone(&self.message.body)
            }

            fn with_body(&self, body: Stream) -> Result<Self, Thrown> {
                let mut copy = self.clone();
                copy.message.body = body;
                Ok(copy)
            }
        }
    };
}

#[derive(Clone)]
struct Request {
    message: Message,
    method: PhpString,
    uri: Uri,
    target: Option<PhpString>,
}

impl Request {
    fn new(method: &str, uri: Uri) -> Self {
        Self {
            message: Message::new(),
            method: method.into(),
            uri,
            target: None,
        }
        .with_uri_host(false)
    }

    fn with_uri_host(mut self, preserve_host: bool) -> Self {
        let host = self.uri.get_host();
        if host.is_empty() || (preserve_host && !self.get_header_line(b"Host").is_empty()) {
            return self;
        }
        let mut value = host.to_vec();
        if let Some(port) = self.uri.get_port() {
            value.extend_from_slice(format!(":{port}").as_bytes());
        }
        // Host goes first, as RFC 7230 section 5.4 asks.
        self.message
            .headers
            .retain(|(n, _)| !n.eq_ignore_ascii_case(b"Host"));
        self.message
            .headers
            .insert(0, ("Host".into(), vec![value.into()]));
        self
    }
}

message!(Request);

impl RequestInterface for Request {
    fn get_request_target(&self) -> PhpString {
        if let Some(target) = &self.target {
            return target.clone();
        }
        let mut target = self.uri.get_path().to_vec();
        if target.is_empty() {
            target.push(b'/');
        }
        let query = self.uri.get_query();
        if !query.is_empty() {
            target.push(b'?');
            target.extend_from_slice(&query);
        }
        target.into()
    }

    fn with_request_target(&self, request_target: &[u8]) -> Result<Self, Thrown> {
        Ok(Self {
            target: Some(request_target.into()),
            ..self.clone()
        })
    }

    fn get_method(&self) -> PhpString {
        self.method.clone()
    }

    fn with_method(&self, method: &[u8]) -> Result<Self, Thrown> {
        if method.is_empty() {
            return Err(invalid("Method must be a non-empty string."));
        }
        Ok(Self {
            method: method.into(),
            ..self.clone()
        })
    }

    fn get_uri(&self) -> Uri {
        Arc::clone(&self.uri)
    }

    fn with_uri(&self, uri: Uri, preserve_host: bool) -> Result<Self, Thrown> {
        Ok(Self {
            uri,
            ..self.clone()
        }
        .with_uri_host(preserve_host))
    }
}

#[derive(Clone)]
struct Response {
    message: Message,
    status: i64,
    reason: PhpString,
}

message!(Response);

impl ResponseInterface for Response {
    fn get_status_code(&self) -> i64 {
        self.status
    }

    fn with_status(&self, code: i64, reason_phrase: &[u8]) -> Result<Self, Thrown> {
        if !(100..600).contains(&code) {
            return Err(invalid(
                "Status code must be an integer value between 1xx and 5xx.",
            ));
        }
        let reason = match (reason_phrase, code) {
            (b"", 404) => "Not Found".into(),
            (b"", 200) => "OK".into(),
            (phrase, _) => phrase.into(),
        };
        Ok(Self {
            status: code,
            reason,
            ..self.clone()
        })
    }

    fn get_reason_phrase(&self) -> PhpString {
        self.reason.clone()
    }
}

struct File {
    stream: Stream,
    moved: Mutex<bool>,
}

impl UploadedFileInterface for File {
    fn get_stream(&self) -> Result<Stream, Thrown> {
        if *self.moved.lock().unwrap() {
            return Err(runtime(
                "Cannot retrieve stream after it has already been moved",
            ));
        }
        Ok(Arc::clone(&self.stream))
    }

    fn move_to(&self, target_path: &[u8]) -> Result<(), Thrown> {
        if target_path.is_empty() {
            return Err(invalid(
                "Invalid path provided for move operation; must be a non-empty string",
            ));
        }
        let mut moved = self.moved.lock().unwrap();
        if *moved {
            return Err(runtime("Cannot move file; already moved!"));
        }
        *moved = true;
        Ok(())
    }

    fn get_size(&self) -> Option<i64> {
        self.stream.get_size().unwrap()
    }

    fn get_error(&self) -> i64 {
        0
    }

    fn get_client_filename(&self) -> Option<PhpString> {
        Some("a.txt".into())
    }

    fn get_client_media_type(&self) -> Option<PhpString> {
        None
    }
}

#[derive(Clone)]
struct ServerRequest {
    request: Request,
    message: Message,
    attributes: PhpArray,
    query: PhpArray,
    cookies: PhpArray,
    files: UploadedFiles,
    parsed_body: Value,
}

message!(ServerRequest);

impl ServerRequest {
    fn new(uri: Uri) -> Self {
        let request = Request::new("POST", uri);
        Self {
            message: request.message.clone(),
            request,
            attributes: PhpArray::new(),
            query: PhpArray::new(),
            cookies: PhpArray::new(),
            files: Vec::new(),
            parsed_body: Value::Null,
        }
    }
}

impl RequestInterface for ServerRequest {
    fn get_request_target(&self) -> PhpString {
        self.request.get_request_target()
    }

    fn with_request_target(&self, request_target: &[u8]) -> Result<Self, Thrown> {
        Ok(Self {
            request: self.request.with_request_target(request_target)?,
            ..self.clone()
        })
    }

    fn get_method(&self) -> PhpString {
        self.request.get_method()
    }

    fn with_method(&self, method: &[u8]) -> Result<Self, Thrown> {
        Ok(Self {
            request: self.request.with_method(method)?,
            ..self.clone()
        })
    }

    fn get_uri(&self) -> Uri {
        self.request.get_uri()
    }

    fn with_uri(&self, uri: Uri, preserve_host: bool) -> Result<Self, Thrown> {
        Ok(Self {
            request: self.request.with_uri(uri, preserve_host)?,
            ..self.clone()
        })
    }
}

impl ServerRequestInterface for ServerRequest {
    fn get_server_params(&self) -> PhpArray {
        PhpArray::new()
    }

    fn get_cookie_params(&self) -> PhpArray {
        self.cookies.clone()
    }

    fn with_cookie_params(&self, cookies: PhpArray) -> Self {
        Self {
            cookies,
            ..self.clone()
        }
    }

    fn get_query_params(&self) -> PhpArray {
        self.query.clone()
    }

    fn with_query_params(&self, query: PhpArray) -> Self {
        Self {
            query,
            ..self.clone()
        }
    }

    fn get_uploaded_files(&self) -> UploadedFiles {
        self.files.clone()
    }

    fn with_uploaded_files(&self, uploaded_files: UploadedFiles) -> Result<Self, Thrown> {
        Ok(Self {
            files: uploaded_files,
            ..self.clone()
        })
    }

    fn get_parsed_body(&self) -> Value {
        self.parsed_body.clone()
    }

    fn with_parsed_body(&self, data: Value) -> Result<Self, Thrown> {
        match data {
            Value::Null | Value::Array(_) | Value::Object(_) => Ok(Self {
                parsed_body: data,
                ..self.clone()
            }),
            _ => Err(invalid(
                "Parsed body value must be an array, an object, or null",
            )),
        }
    }

    fn get_attributes(&self) -> PhpArray {
        self.attributes.clone()
    }

    fn get_attribute(&self, name: &[u8], default: Value) -> Value {
        self.attributes
            .get(&Key::Str(name.into()))
            .cloned()
            .unwrap_or(default)
    }

    fn with_attribute(&self, name: &[u8], value: Value) -> Self {
        let mut copy = self.clone();
        copy.attributes.insert(Key::Str(name.into()), value);
        copy
    }

    fn without_attribute(&self, name: &[u8]) -> Self {
        let mut copy = self.clone();
        copy.attributes.remove(&Key::Str(name.into()));
        copy
    }
}

// --- Tests -----------------------------------------------------------------

fn uri() -> Uri {
    SimpleUri {
        scheme: b"https".to_vec(),
        host: b"example.com".to_vec(),
        port: Some(443),
        path: b"/a".to_vec(),
        query: b"q=1".to_vec(),
        ..SimpleUri::default()
    }
    .shared()
}

#[test]
fn headers_are_case_insensitive_and_keep_their_case() {
    let request = Request::new("GET", uri());
    let request = request.with_header(b"X-Foo", "a".into()).unwrap();
    let request = request
        .with_added_header(b"x-foo", ["b", "c"].into())
        .unwrap();

    assert!(request.has_header(b"X-FOO"));
    assert_eq!(request.get_header_line(b"x-foo").as_bytes(), b"a,b,c");
    let names: Vec<_> = request
        .get_headers()
        .into_iter()
        .map(|(n, _)| n.to_vec())
        .collect();
    assert_eq!(names, [b"Host".to_vec(), b"X-Foo".to_vec()]);

    assert!(!request.without_header(b"X-FOO").has_header(b"x-foo"));
    assert_eq!(request.get_header(b"missing"), Vec::<PhpString>::new());
    assert!(request.get_header_line(b"missing").is_empty());
}

#[test]
fn with_methods_leave_the_original_unchanged() {
    let request = Request::new("GET", uri());
    let changed = request
        .with_method(b"post")
        .unwrap()
        .with_protocol_version(b"2")
        .unwrap();

    assert_eq!(request.get_method().as_bytes(), b"GET");
    assert_eq!(request.get_protocol_version().as_bytes(), b"1.1");
    assert_eq!(
        changed.get_method().as_bytes(),
        b"post",
        "methods are case-sensitive"
    );
    assert_eq!(changed.get_protocol_version().as_bytes(), b"2");
}

#[test]
fn invalid_arguments_throw_invalid_argument_exception() {
    let request = Request::new("GET", uri());

    let error = request.with_header(b"Bad Name", "x".into()).err().unwrap();
    assert_eq!(error.class, "InvalidArgumentException");
    assert!(request.with_header(b"X", "a\r\nb".into()).is_err());
    assert!(request.with_method(b"").is_err());
    assert!(request.get_uri().with_port(Some(70000)).is_err());
}

#[test]
fn the_request_target_comes_from_the_uri() {
    let request = Request::new("GET", uri());
    assert_eq!(request.get_request_target().as_bytes(), b"/a?q=1");
    assert_eq!(
        request
            .with_request_target(b"*")
            .unwrap()
            .get_request_target()
            .as_bytes(),
        b"*"
    );

    let root = Request::new(
        "GET",
        uri().with_path(b"").unwrap().with_query(b"").unwrap(),
    );
    assert_eq!(root.get_request_target().as_bytes(), b"/");
}

#[test]
fn with_uri_updates_the_host_header_unless_preserved() {
    let request = Request::new("GET", uri());
    assert_eq!(request.get_header_line(b"Host").as_bytes(), b"example.com");

    let other = uri()
        .with_host(b"Other.Test")
        .unwrap()
        .with_port(Some(8080))
        .unwrap();
    assert_eq!(
        request
            .with_uri(Arc::clone(&other), false)
            .unwrap()
            .get_header_line(b"host")
            .as_bytes(),
        b"other.test:8080"
    );
    assert_eq!(
        request
            .with_uri(Arc::clone(&other), true)
            .unwrap()
            .get_header_line(b"host")
            .as_bytes(),
        b"example.com"
    );

    let hostless = request.without_header(b"Host");
    assert_eq!(
        hostless
            .with_uri(other, true)
            .unwrap()
            .get_header_line(b"host")
            .as_bytes(),
        b"other.test:8080"
    );
}

#[test]
fn uri_components_and_string_form() {
    let uri = uri()
        .with_user_info(b"user", Some(b"pass"))
        .unwrap()
        .with_fragment(b"top");
    assert_eq!(uri.get_scheme().as_bytes(), b"https");
    assert_eq!(uri.get_port(), None, "443 is the standard https port");
    assert_eq!(uri.get_authority().as_bytes(), b"user:pass@example.com");
    assert_eq!(
        uri.to_php_string().as_bytes(),
        b"https://user:pass@example.com/a?q=1#top"
    );
    assert_eq!(
        uri.with_port(Some(8443))
            .unwrap()
            .get_authority()
            .as_bytes(),
        b"user:pass@example.com:8443"
    );
    assert_eq!(
        uri.with_user_info(b"", Some(b"x"))
            .unwrap()
            .get_user_info()
            .as_bytes(),
        b""
    );
}

#[test]
fn a_body_stream_is_shared_between_message_copies() {
    let response = Response {
        message: Message::new(),
        status: 200,
        reason: "OK".into(),
    };
    let response = response.with_body(MemoryStream::shared(b"hello")).unwrap();
    let copy = response
        .with_header(b"Content-Type", "text/plain".into())
        .unwrap();

    assert_eq!(response.get_body().read(2).unwrap().as_bytes(), b"he");
    // The copy holds the same stream object, so it sees the moved pointer.
    assert_eq!(copy.get_body().tell().unwrap(), 2);
    assert_eq!(copy.get_body().get_contents().unwrap().as_bytes(), b"llo");
    assert!(copy.get_body().eof());
    assert_eq!(
        copy.get_body().to_php_string().unwrap().as_bytes(),
        b"hello"
    );
}

#[test]
fn stream_seek_write_and_metadata() {
    let stream = MemoryStream::shared(b"abc");
    stream.seek(-1, Whence::End).unwrap();
    stream.write(b"XY").unwrap();
    stream.rewind().unwrap();
    assert_eq!(stream.get_contents().unwrap().as_bytes(), b"abXY");
    assert_eq!(stream.get_size().unwrap(), Some(4));
    assert!(stream.seek(-10, Whence::Cur).is_err());

    assert_eq!(stream.get_metadata(Some(b"seekable")), Value::Bool(true));
    assert_eq!(stream.get_metadata(Some(b"missing")), Value::Null);
    assert!(matches!(stream.get_metadata(None), Value::Array(_)));

    let refused = stream.detach_clone().unwrap_err();
    assert_eq!(refused.class, "LogicException");
    assert!(stream.detach().is_none());
    assert!(stream.read(1).is_err());
    assert_eq!(stream.get_size().unwrap(), None);
    assert_eq!(
        stream.to_php_string().unwrap_err(),
        runtime("Stream is detached")
    );
}

#[test]
fn whence_matches_php_constants() {
    for whence in [Whence::Set, Whence::Cur, Whence::End] {
        assert_eq!(Whence::from_int(whence.as_int()), Some(whence));
    }
    assert_eq!(Whence::Set.as_int(), 0);
    assert_eq!(Whence::End.as_int(), 2);
    assert_eq!(Whence::from_int(3), None);
}

#[test]
fn responses_have_a_status_and_reason() {
    let response = Response {
        message: Message::new(),
        status: 200,
        reason: "OK".into(),
    };
    let missing = response.with_status(404, b"").unwrap();
    assert_eq!(missing.get_status_code(), 404);
    assert_eq!(missing.get_reason_phrase().as_bytes(), b"Not Found");
    assert_eq!(
        response
            .with_status(299, b"Custom")
            .unwrap()
            .get_reason_phrase()
            .as_bytes(),
        b"Custom"
    );
    assert!(response.with_status(99, b"").is_err());
}

#[test]
fn server_request_attributes_params_and_body() {
    let request = ServerRequest::new(uri());
    let mut query = PhpArray::new();
    query.insert(Key::Str("q".into()), Value::String("1".into()));

    let request = request
        .with_attribute(b"id", Value::Int(7))
        .with_query_params(query.clone())
        .with_cookie_params(query.clone())
        .with_parsed_body(Value::Array(query.clone()))
        .unwrap();

    assert_eq!(request.get_attribute(b"id", Value::Null), Value::Int(7));
    assert_eq!(
        request
            .without_attribute(b"id")
            .get_attribute(b"id", Value::Bool(false)),
        Value::Bool(false)
    );
    assert_eq!(request.get_attributes().len(), 1);
    assert_eq!(request.get_query_params(), query);
    assert_eq!(request.get_cookie_params(), query);
    assert_eq!(request.get_parsed_body(), Value::Array(query));
    assert!(request.get_server_params().is_empty());
    assert!(request.with_parsed_body(Value::Int(1)).is_err());
    assert_eq!(request.get_method().as_bytes(), b"POST");
}

#[test]
fn uploaded_files_form_a_tree() {
    let file: php2rs_php_fig_http_message::UploadedFile = Arc::new(File {
        stream: MemoryStream::shared(b"data"),
        moved: Mutex::new(false),
    });
    let tree: UploadedFiles = vec![(
        Key::Str("docs".into()),
        UploadedFileEntry::Nested(vec![(
            Key::Int(0),
            UploadedFileEntry::File(Arc::clone(&file)),
        )]),
    )];
    let request = ServerRequest::new(uri()).with_uploaded_files(tree).unwrap();

    let files = request.get_uploaded_files();
    let UploadedFileEntry::Nested(docs) = &files[0].1 else {
        panic!("a nested level")
    };
    let UploadedFileEntry::File(first) = &docs[0].1 else {
        panic!("a file")
    };
    assert_eq!(first.get_size(), Some(4));
    assert_eq!(first.get_error(), 0);
    assert_eq!(first.get_client_filename().unwrap().as_bytes(), b"a.txt");
    assert_eq!(first.get_client_media_type(), None);

    assert!(first.move_to(b"").is_err());
    first.move_to(b"/tmp/a.txt").unwrap();
    assert_eq!(
        first.move_to(b"/tmp/a.txt").err().unwrap().class,
        "RuntimeException"
    );
    assert!(
        file.get_stream().is_err(),
        "the stream is gone after moveTo()"
    );
}

#[test]
fn getters_work_through_trait_objects() {
    let request: Box<dyn ServerRequestInterface> = Box::new(ServerRequest::new(uri()));
    assert_eq!(request.get_uri().get_host().as_bytes(), b"example.com");
    assert_eq!(request.get_header_line(b"host").as_bytes(), b"example.com");
}
