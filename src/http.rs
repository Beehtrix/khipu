use std::rc::Rc;

use serde_json::Value as Json;

use crate::value::{Fields, Native, Value};

pub static NATIVES: [Native; 13] = [
    Native {
        name: "serve#",
        function: serve,
    },
    Native {
        name: "emit#",
        function: emit_chunk,
    },
    Native {
        name: "serve_tls#",
        function: serve_tls,
    },
    Native {
        name: "fetch#",
        function: fetch,
    },
    Native {
        name: "listen#",
        function: listen,
    },
    Native {
        name: "accept#",
        function: accept,
    },
    Native {
        name: "respond#",
        function: respond,
    },
    Native {
        name: "websocket_request#",
        function: websocket_request,
    },
    Native {
        name: "websocket_protocols#",
        function: websocket_protocols,
    },
    Native {
        name: "websocket_connect#",
        function: websocket_connect,
    },
    Native {
        name: "websocket_protocol#",
        function: websocket_protocol,
    },
    Native {
        name: "json_parse#",
        function: json_parse,
    },
    Native {
        name: "json_stringify#",
        function: json_stringify,
    },
];

fn text(value: &Value, what: &str) -> Result<String, String> {
    match value {
        Value::Str(text) => Ok(text.to_string()),
        other => Err(format!("{what} needs a string, got {}", other.type_name())),
    }
}

fn record(pairs: Vec<(String, Value)>) -> Value {
    let fields: Fields = pairs
        .into_iter()
        .map(|(name, value)| (Rc::from(name.as_str()), value))
        .collect();
    Value::record(fields)
}

#[cfg(not(target_arch = "wasm32"))]
fn headers(value: &Value) -> Vec<(String, String)> {
    match value {
        Value::Record(record) => record
            .borrow()
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect(),
        _ => Vec::new(),
    }
}

fn to_json(value: &Value) -> Result<Json, String> {
    let Some(_guard) = crate::value::Nesting::enter() else {
        return Err(format!(
            "cannot write values nested more than {} levels deep as JSON, does one contain itself?",
            crate::value::MAX_DEPTH
        ));
    };
    Ok(match value {
        Value::None => Json::Null,
        Value::Bool(b) => Json::Bool(*b),
        Value::Number(n) if n.fract() == 0.0 && n.abs() < 9e15 => Json::from(*n as i64),
        Value::Number(n) => serde_json::Number::from_f64(*n)
            .map(Json::Number)
            .ok_or_else(|| format!("{n} cannot be written as JSON"))?,
        Value::Str(text) => Json::String(text.to_string()),
        Value::List(items) => Json::Array(
            items
                .borrow()
                .iter()
                .map(|item| to_json(&item))
                .collect::<Result<_, _>>()?,
        ),
        Value::Record(fields) => Json::Object(
            fields
                .borrow()
                .iter()
                .map(|(name, value)| Ok((name.to_string(), to_json(value)?)))
                .collect::<Result<_, String>>()?,
        ),
        Value::Instance(instance) => Json::Object(
            instance
                .def
                .fields
                .iter()
                .zip(instance.fields().iter())
                .map(|(name, value)| Ok((name.to_string(), to_json(value)?)))
                .collect::<Result<_, String>>()?,
        ),
        other => return Err(format!("a {} cannot be written as JSON", other.type_name())),
    })
}

fn from_json(json: Json) -> Value {
    match json {
        Json::Null => Value::None,
        Json::Bool(b) => Value::Bool(b),
        Json::Number(n) => Value::Number(n.as_f64().unwrap_or(f64::NAN)),
        Json::String(text) => Value::str(&text),
        Json::Array(items) => Value::list(items.into_iter().map(from_json).collect()),
        Json::Object(fields) => record(
            fields
                .into_iter()
                .map(|(name, value)| (name, from_json(value)))
                .collect(),
        ),
    }
}

fn json_parse(args: &[Value]) -> Result<Value, String> {
    let source = text(&args[0], "Json.parse")?;
    serde_json::from_str(&source)
        .map(from_json)
        .map_err(|error| format!("invalid JSON: {error}"))
}

fn websocket_protocol(args: &[Value]) -> Result<Value, String> {
    match &args[0] {
        Value::Channel(channel) => {
            Ok(crate::task::protocol(channel).map_or(Value::None, |name| Value::str(&name)))
        }
        other => Err(format!(
            "protocol needs a channel, got {}",
            other.type_name()
        )),
    }
}

fn json_stringify(args: &[Value]) -> Result<Value, String> {
    Ok(Value::str(&to_json(&args[0])?.to_string()))
}

#[cfg(target_arch = "wasm32")]
fn unavailable(_: &[Value]) -> Result<Value, String> {
    Err("HTTP is not available in the playground".to_string())
}

#[cfg(target_arch = "wasm32")]
use unavailable as fetch;
#[cfg(target_arch = "wasm32")]
use unavailable as listen;
#[cfg(target_arch = "wasm32")]
use unavailable as accept;
#[cfg(target_arch = "wasm32")]
use unavailable as respond;
#[cfg(target_arch = "wasm32")]
use unavailable as serve;
#[cfg(target_arch = "wasm32")]
use unavailable as emit_chunk;
#[cfg(target_arch = "wasm32")]
use unavailable as serve_tls;
#[cfg(target_arch = "wasm32")]
use unavailable as websocket_request;
#[cfg(target_arch = "wasm32")]
use unavailable as websocket_protocols;
#[cfg(target_arch = "wasm32")]
use unavailable as websocket_connect;

#[cfg(not(target_arch = "wasm32"))]
pub use server::{
    accept, active_count, begin_shutdown, drain, emit_chunk, fetch, is_shutdown, listen,
    reset_shutdown, respond, serve, serve_tls, websocket_connect, websocket_protocols,
    websocket_request,
};

#[cfg(all(test, not(target_arch = "wasm32")))]
mod testing;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

#[cfg(not(target_arch = "wasm32"))]
mod client;

#[cfg(not(target_arch = "wasm32"))]
mod tls;

#[cfg(not(target_arch = "wasm32"))]
mod request;

#[cfg(not(target_arch = "wasm32"))]
mod response;

#[cfg(not(target_arch = "wasm32"))]
mod websocket;

#[cfg(not(target_arch = "wasm32"))]
mod server {
    use std::collections::HashMap;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::os::fd::{AsRawFd, RawFd};
    use std::rc::Rc;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::mpsc::{Receiver, SyncSender};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use super::{record, text};
    use crate::value::{StructDef, Value};
    use crate::vm::Vm;

    pub(super) const MAX_BODY: usize = 10 * 1024 * 1024;
    pub(super) const MAX_REQUEST_HEAD: usize = 16 * 1024;
    pub(super) const MAX_HEADER_LINE: usize = 8 * 1024;
    pub(super) const MAX_HEADERS: usize = 100;
    pub(super) const READ_TIMEOUT: Duration = Duration::from_secs(10);
    const IDLE_TIMEOUT: Duration = Duration::from_secs(5);
    pub(super) const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
    pub(super) const MAX_CONNECTIONS: usize = 10_000;

    #[derive(Clone, Copy)]
    pub(super) struct Limits {
        pub(super) max_body: usize,
        pub(super) max_request_head: usize,
        pub(super) max_header_line: usize,
        pub(super) max_headers: usize,
        pub(super) max_requests: usize,
        pub(super) max_connections: usize,
        pub(super) read_timeout: Duration,
        pub(super) idle_timeout: Duration,
        pub(super) request_timeout: Duration,
    }

    impl Default for Limits {
        fn default() -> Self {
            Limits {
                max_body: MAX_BODY,
                max_request_head: MAX_REQUEST_HEAD,
                max_header_line: MAX_HEADER_LINE,
                max_headers: MAX_HEADERS,
                max_requests: usize::MAX,
                max_connections: MAX_CONNECTIONS,
                read_timeout: READ_TIMEOUT,
                idle_timeout: IDLE_TIMEOUT,
                request_timeout: REQUEST_TIMEOUT,
            }
        }
    }

    fn num(record: &crate::value::Record, name: &str, current: usize) -> usize {
        match record.get(name) {
            Some(Value::Number(n)) if n.fract() == 0.0 && n >= 0.0 => n as usize,
            _ => current,
        }
    }

    fn secs(record: &crate::value::Record, name: &str, current: Duration) -> Duration {
        match record.get(name) {
            Some(Value::Number(n)) if n >= 0.0 && n.is_finite() => Duration::from_secs_f64(n),
            _ => current,
        }
    }

    fn limits_from(value: Option<&Value>) -> Limits {
        let base = Limits::default();
        let Some(Value::Record(record)) = value else {
            return base;
        };
        let record = record.borrow();
        let record = &*record;
        let read_timeout = secs(record, "read_timeout", base.read_timeout);
        Limits {
            max_body: num(record, "max_body", base.max_body),
            max_request_head: num(record, "max_request_head", base.max_request_head),
            max_header_line: num(record, "max_header_line", base.max_header_line),
            max_headers: num(record, "max_headers", base.max_headers),
            max_requests: num(record, "max_requests", base.max_requests),
            max_connections: num(record, "max_connections", base.max_connections),
            read_timeout,
            idle_timeout: secs(record, "idle_timeout", base.idle_timeout.min(read_timeout)),
            request_timeout: secs(record, "request_timeout", base.request_timeout),
        }
    }

    static NEXT: AtomicU64 = AtomicU64::new(1);
    static LISTENERS: Mutex<Option<HashMap<u64, TcpListener>>> = Mutex::new(None);
    pub(super) static CONNECTIONS: Mutex<Option<HashMap<u64, TcpStream>>> = Mutex::new(None);

    pub(super) fn store<T>(table: &Mutex<Option<HashMap<u64, T>>>, item: T) -> u64 {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        table
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get_or_insert_with(HashMap::new)
            .insert(id, item);
        id
    }

    pub(super) fn take<T>(table: &Mutex<Option<HashMap<u64, T>>>, id: u64) -> Option<T> {
        table
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_mut()?
            .remove(&id)
    }

    pub(super) fn id(value: &Value) -> u64 {
        match value {
            Value::Number(n) => *n as u64,
            _ => 0,
        }
    }

    pub use super::client::fetch;
    pub(super) use super::request::{
        Parsed, Raw, build_request, parse_request, read_request, take_request,
    };
    pub(super) use super::response::{
        INTERNAL_ERROR, SharedStream, marker, response_parts, stream_response, struct_def,
        write_response,
    };
    pub use super::response::{emit_chunk, respond};
    pub(super) use super::tls::{Patient, Stream};
    use super::websocket::{
        Open, SOCKET_QUEUE, Upgrade, offered, offers_deflate, upgrade_key, websocket,
    };
    pub use super::websocket::{websocket_connect, websocket_protocols, websocket_request};

    pub fn listen(args: &[Value]) -> Result<Value, String> {
        let port = match &args[0] {
            Value::Number(n) if n.fract() == 0.0 && (1.0..=65535.0).contains(n) => *n as u16,
            other => {
                return Err(format!(
                    "Http.serve needs a port from 1 to 65535, got {other}"
                ));
            }
        };
        let listener = TcpListener::bind(("127.0.0.1", port))
            .map_err(|error| format!("cannot listen on port {port}: {error}"))?;
        Ok(Value::Number(store(&LISTENERS, listener) as f64))
    }

    const BAD_REQUEST: &[u8] =
        b"HTTP/1.1 400 Bad Request\r\ncontent-length: 0\r\nconnection: close\r\n\r\n";

    pub(super) fn lock<T: ?Sized>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
        mutex.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub(super) fn send_all(
        stream: &SharedStream,
        bytes: &[u8],
        timeout: Duration,
    ) -> std::io::Result<()> {
        let deadline = Instant::now() + timeout;
        let mut sent = 0;
        loop {
            let (result, fd) = {
                let mut stream = lock(stream);
                let result = if sent < bytes.len() {
                    stream.write(&bytes[sent..]).map(Some)
                } else {
                    stream.flush().map(|_| None)
                };
                (result, stream.tcp().as_raw_fd())
            };
            match result {
                Ok(Some(0)) => return Err(std::io::ErrorKind::WriteZero.into()),
                Ok(Some(wrote)) => sent += wrote,
                Ok(None) => return Ok(()),
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    let left = deadline.saturating_duration_since(Instant::now());
                    if left.is_zero() || !crate::poll::writable(fd, left) {
                        return Err(std::io::ErrorKind::TimedOut.into());
                    }
                }
                Err(error) => return Err(error),
            }
        }
    }

    pub(super) fn read_into(stream: &SharedStream, buf: &mut Vec<u8>, cap: usize) -> bool {
        let mut scratch = [0u8; 16 * 1024];
        while buf.len() < cap {
            match lock(stream).read(&mut scratch) {
                Ok(0) => return false,
                Ok(read) => {
                    buf.extend_from_slice(&scratch[..read]);
                    if read < scratch.len() {
                        return true;
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => return true,
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => return false,
            }
        }
        true
    }

    pub(super) struct Ticket(Arc<std::sync::atomic::AtomicUsize>);

    impl Ticket {
        pub(super) fn new(open: &Arc<std::sync::atomic::AtomicUsize>) -> Ticket {
            open.fetch_add(1, Ordering::SeqCst);
            Ticket(Arc::clone(open))
        }
    }

    impl Drop for Ticket {
        fn drop(&mut self) {
            self.0.fetch_sub(1, Ordering::SeqCst);
        }
    }

    pub(super) struct Conn {
        _ticket: Ticket,
        stream: SharedStream,
        fd: RawFd,
        buf: Vec<u8>,
        served: usize,
        since: Instant,
        started: Option<Instant>,
    }

    impl Conn {
        fn reject(self) {
            let mut stream = lock(&self.stream);
            let _ = stream.write_all(BAD_REQUEST);
            let _ = stream.flush();
            stream.close();
        }
    }

    pub fn accept(args: &[Value]) -> Result<Value, String> {
        let server = id(&args[0]);
        let listener = take(&LISTENERS, server).ok_or("the server is not listening")?;
        let result = loop {
            let stream = match listener.accept() {
                Ok((stream, _)) => stream,
                Err(error) => break Err(format!("the server stopped: {error}")),
            };
            match read_request(&stream) {
                Some((method, target, found, body)) => {
                    let (path, query) = target.split_once('?').unwrap_or((&target, ""));
                    let (path, query) = (path.to_string(), query.to_string());
                    let connection = store(&CONNECTIONS, stream);
                    let found = found
                        .into_iter()
                        .map(|(name, value)| (name, Value::str(&value)))
                        .collect();
                    break Ok(Value::list(vec![
                        Value::Number(connection as f64),
                        Value::str(&method),
                        Value::str(&path),
                        Value::str(&query),
                        record(found),
                        Value::str(&String::from_utf8_lossy(&body)),
                    ]));
                }
                None => {
                    let mut stream = stream;
                    let _ = stream.write_all(BAD_REQUEST);
                }
            }
        };
        LISTENERS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get_or_insert_with(Default::default)
            .insert(server, listener);
        result
    }

    fn answer(
        vm: &mut Vm,
        handler: &Value,
        request: Value,
        conn: &Conn,
        keep_alive: bool,
        upgrade: Option<Upgrade>,
        hub: &Hub,
    ) {
        let stream = Arc::clone(&conn.stream);
        let returned = match vm.call(handler.clone(), vec![request]) {
            Ok(value) => value,
            Err(error) => {
                eprintln!("{}", crate::task::render(&error));
                write_response(
                    lock(&stream).as_mut(),
                    500,
                    INTERNAL_ERROR.as_bytes(),
                    &Value::record(Vec::new()),
                    keep_alive,
                )
                .ok();
                return;
            }
        };
        if let Some(socket_handler) = marker(&returned, "khipu_websocket") {
            let protocol = match marker(&returned, "khipu_options")
                .as_ref()
                .and_then(|o| marker(o, "protocol"))
            {
                Some(Value::Str(name)) => Some(name.to_string()),
                _ => None,
            };
            match upgrade {
                Some(upgrade)
                    if protocol
                        .as_ref()
                        .is_some_and(|name| !upgrade.protocols.contains(name)) =>
                {
                    eprintln!(
                        "in a request handler: the client did not offer the websocket protocol '{}'",
                        protocol.unwrap_or_default()
                    );
                    let _ = write_response(
                        lock(&stream).as_mut(),
                        500,
                        INTERNAL_ERROR.as_bytes(),
                        &Value::record(Vec::new()),
                        keep_alive,
                    );
                }
                Some(upgrade) => websocket(stream, conn.fd, socket_handler, protocol, upgrade, hub),
                None => {
                    let _ = write_response(
                        lock(&stream).as_mut(),
                        426,
                        b"this address only speaks websockets",
                        &Value::record(vec![(Rc::from("sec-websocket-version"), Value::str("13"))]),
                        keep_alive,
                    );
                }
            }
            return;
        }
        if let Some(producer) = marker(&returned, "khipu_stream") {
            stream_response(stream, vm, producer, keep_alive);
            return;
        }
        let (status, response_body, response_headers) = match response_parts(&returned) {
            Ok(response) => response,
            Err(message) => {
                eprintln!("in a request handler: {message}");
                (
                    500,
                    INTERNAL_ERROR.as_bytes().to_vec(),
                    Value::record(Vec::new()),
                )
            }
        };
        if write_response(
            lock(&stream).as_mut(),
            status,
            &response_body,
            &response_headers,
            keep_alive,
        )
        .is_err()
        {
            let _ = write_response(
                lock(&stream).as_mut(),
                500,
                INTERNAL_ERROR.as_bytes(),
                &Value::record(Vec::new()),
                keep_alive,
            );
        }
    }

    const NEXT_REQUEST: Duration = Duration::from_millis(1);

    pub(super) struct Job {
        conn: Conn,
        incoming: Raw,
        keep_alive: bool,
    }

    fn handle(
        job: Job,
        vm: &mut Vm,
        handler: &Value,
        request_def: Option<&Rc<StructDef>>,
        hub: &Hub,
    ) {
        let Job {
            mut conn,
            mut incoming,
            mut keep_alive,
        } = job;
        let limits = hub.limits;
        ACTIVE.fetch_add(1, Ordering::SeqCst);
        lock(&conn.stream).wait(Some(limits.request_timeout));
        loop {
            let upgrade = {
                let found = incoming.headers();
                upgrade_key(incoming.text(&incoming.head.method), &found).map(|key| Upgrade {
                    key,
                    leftover: std::mem::take(&mut conn.buf),
                    protocols: offered(&found, "sec-websocket-protocol"),
                    deflate: offers_deflate(&offered(&found, "sec-websocket-extensions").join(",")),
                })
            };
            let request = build_request(request_def, incoming);
            let more = keep_alive
                && upgrade.is_none()
                && conn.served + 1 < limits.max_requests
                && !is_shutdown();
            answer(vm, handler, request, &conn, more, upgrade, hub);
            conn.served += 1;
            if !more {
                break;
            }
            if conn.buf.is_empty()
                && hub.queued.load(Ordering::SeqCst) == 0
                && crate::poll::readable(conn.fd, NEXT_REQUEST)
            {
                let cap = limits.max_request_head + limits.max_body + 4;
                read_into(&conn.stream, &mut conn.buf, cap);
            }
            match parse_request(&conn.buf, &limits) {
                Parsed::Request(head, alive, used) => {
                    incoming = Raw {
                        buf: take_request(&mut conn.buf, used),
                        head,
                    };
                    keep_alive = alive;
                }
                Parsed::Bad => {
                    conn.reject();
                    break;
                }
                Parsed::Incomplete => {
                    lock(&conn.stream).wait(None);
                    conn.since = Instant::now();
                    conn.started = (!conn.buf.is_empty()).then_some(conn.since);
                    hub.park(Entry::Http(conn));
                    break;
                }
            }
        }
        ACTIVE.fetch_sub(1, Ordering::SeqCst);
    }

    fn http_worker(packed: crate::task::Graph, jobs: Arc<Mutex<Receiver<Job>>>, hub: Arc<Hub>) {
        let handler = crate::task::unpack(packed).remove(0);
        let handler_globals = match &handler {
            Value::Function(closure) => Some(Rc::clone(&closure.globals)),
            _ => None,
        };
        let mut vm = Vm::task(&crate::task::program_dir());
        vm.preemptive = false;
        if let Some(globals) = &handler_globals {
            vm.globals = Rc::clone(globals);
        }
        let request_def = handler_globals
            .as_ref()
            .and_then(|g| struct_def(g, "Request"));
        loop {
            let job = lock(&jobs).recv();
            let Ok(job) = job else { break };
            hub.queued.fetch_sub(1, Ordering::SeqCst);
            handle(job, &mut vm, &handler, request_def.as_ref(), &hub);
        }
    }

    pub(super) enum Entry {
        Http(Conn),
        Socket(Open),
    }

    impl Entry {
        fn fd(&self) -> RawFd {
            match self {
                Entry::Http(conn) => conn.fd,
                Entry::Socket(open) => open.socket.fd,
            }
        }

        fn expired(&self, now: Instant, limits: &Limits) -> bool {
            match self {
                Entry::Http(conn) => match conn.started {
                    None if conn.served == 0 => now > conn.since + limits.read_timeout,
                    None => now > conn.since + limits.idle_timeout,
                    Some(started) => {
                        now > started + limits.request_timeout
                            || now > conn.since + limits.read_timeout
                    }
                },
                Entry::Socket(open) if open.held => {
                    open.socket.closed.load(Ordering::SeqCst)
                        || crate::task::pending(&open.channel) < SOCKET_QUEUE / 2
                }
                Entry::Socket(open) => now > open.reader.since + open.reader.timeout,
            }
        }
    }

    pub(super) struct Hub {
        poller: crate::poll::Poller,
        pub(super) entries: Mutex<HashMap<u64, Entry>>,
        next: AtomicU64,
        queued: std::sync::atomic::AtomicUsize,
        pub(super) open: Arc<std::sync::atomic::AtomicUsize>,
        pub(super) limits: Limits,
    }

    const LISTENER: u64 = 0;
    const TICK: Duration = Duration::from_millis(50);

    impl Hub {
        pub(super) fn new(limits: Limits) -> Result<Hub, String> {
            Ok(Hub {
                poller: crate::poll::Poller::new()
                    .map_err(|error| format!("cannot start the event loop: {error}"))?,
                entries: Mutex::new(HashMap::new()),
                next: AtomicU64::new(LISTENER + 1),
                queued: std::sync::atomic::AtomicUsize::new(0),
                open: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
                limits,
            })
        }

        pub(super) fn hold(&self, entry: Entry) {
            let token = self.next.fetch_add(1, Ordering::Relaxed);
            lock(&self.entries).insert(token, entry);
        }

        pub(super) fn park(&self, entry: Entry) {
            let token = self.next.fetch_add(1, Ordering::Relaxed);
            let fd = entry.fd();
            lock(&self.entries).insert(token, entry);
            if self.poller.arm(fd, token).is_err() {
                lock(&self.entries).remove(&token);
            }
        }

        pub(super) fn readable(&self, entry: Entry, jobs: &SyncSender<Job>) {
            let now = Instant::now();
            match entry {
                Entry::Http(mut conn) => {
                    let cap = self.limits.max_request_head + self.limits.max_body + 4;
                    let before = conn.buf.len();
                    let open = read_into(&conn.stream, &mut conn.buf, cap);
                    if conn.buf.len() > before {
                        conn.since = now;
                        conn.started.get_or_insert(now);
                    }
                    match parse_request(&conn.buf, &self.limits) {
                        Parsed::Request(head, keep_alive, used) => {
                            let incoming = Raw {
                                buf: take_request(&mut conn.buf, used),
                                head,
                            };
                            conn.started = None;
                            self.queued.fetch_add(1, Ordering::SeqCst);
                            let _ = jobs.send(Job {
                                conn,
                                incoming,
                                keep_alive,
                            });
                        }
                        Parsed::Bad => conn.reject(),
                        Parsed::Incomplete if open => self.park(Entry::Http(conn)),
                        Parsed::Incomplete if conn.buf.is_empty() => {}
                        Parsed::Incomplete => conn.reject(),
                    }
                }
                Entry::Socket(mut open) => {
                    let before = open.reader.buf.len();
                    let cap = open.reader.max + 14;
                    let alive = read_into(&open.socket.stream, &mut open.reader.buf, cap);
                    if open.reader.buf.len() > before {
                        open.reader.since = now;
                        open.reader.pinged = false;
                    }
                    open.heard(self, alive);
                }
            }
        }

        pub(super) fn sweep(&self) {
            let now = Instant::now();
            let expired: Vec<Entry> = {
                let mut entries = lock(&self.entries);
                let tokens: Vec<u64> = entries
                    .iter()
                    .filter(|(_, entry)| entry.expired(now, &self.limits))
                    .map(|(token, _)| *token)
                    .collect();
                tokens
                    .iter()
                    .filter_map(|token| entries.remove(token))
                    .collect()
            };
            for entry in expired {
                match entry {
                    Entry::Http(conn) if conn.buf.is_empty() => {}
                    Entry::Http(conn) => conn.reject(),
                    Entry::Socket(open) if open.socket.closed.load(Ordering::SeqCst) => {}
                    Entry::Socket(mut open) if open.held => {
                        open.held = false;
                        open.reader.since = now;
                        open.heard(self, true);
                    }
                    Entry::Socket(open) if open.reader.pinged => {
                        open.socket.shut(Some(&1001u16.to_be_bytes()), false)
                    }
                    Entry::Socket(mut open) => {
                        if open.socket.write(0x9, b"", false).is_err() {
                            open.socket.shut(None, false);
                            continue;
                        }
                        open.reader.pinged = true;
                        open.reader.since = now;
                        self.park(Entry::Socket(open));
                    }
                }
            }
        }

        fn full(&self) -> bool {
            self.open.load(Ordering::SeqCst) >= self.limits.max_connections
        }

        fn accept(&self, listener: &TcpListener, tls: Option<&Arc<rustls::ServerConfig>>) {
            while !self.full() {
                let tcp = match listener.accept() {
                    Ok((tcp, _)) => tcp,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => return,
                    Err(error) => {
                        eprintln!("could not accept a connection: {error}");
                        std::thread::sleep(Duration::from_millis(1));
                        return;
                    }
                };
                if is_shutdown() || tcp.set_nonblocking(true).is_err() {
                    continue;
                }
                let fd = tcp.as_raw_fd();
                let tcp = Patient { tcp, wait: None };
                let stream: Box<dyn Stream> = match tls {
                    Some(config) => match rustls::ServerConnection::new(Arc::clone(config)) {
                        Ok(conn) => Box::new(rustls::StreamOwned::new(conn, tcp)),
                        Err(error) => {
                            eprintln!("TLS handshake setup failed: {error}");
                            continue;
                        }
                    },
                    None => Box::new(tcp),
                };
                self.park(Entry::Http(Conn {
                    _ticket: Ticket::new(&self.open),
                    stream: Arc::new(Mutex::new(stream)),
                    fd,
                    buf: Vec::new(),
                    served: 0,
                    since: Instant::now(),
                    started: None,
                }));
            }
        }

        fn run(
            &self,
            listener: &TcpListener,
            jobs: &SyncSender<Job>,
            tls: Option<&Arc<rustls::ServerConfig>>,
            flag: &AtomicBool,
        ) {
            let listening = listener.as_raw_fd();
            let _ = self.poller.arm(listening, LISTENER);
            let mut tokens = Vec::new();
            let mut swept = Instant::now();
            let mut accepting = true;
            while !flag.load(Ordering::SeqCst) {
                tokens.clear();
                if self.poller.wait(&mut tokens, TICK).is_err() {
                    std::thread::sleep(TICK);
                }
                for &token in &tokens {
                    if token == LISTENER {
                        self.accept(listener, tls);
                        accepting = !self.full();
                        if accepting {
                            let _ = self.poller.arm(listening, LISTENER);
                        }
                        continue;
                    }
                    let entry = lock(&self.entries).remove(&token);
                    if let Some(entry) = entry {
                        self.readable(entry, jobs);
                    }
                }
                if swept.elapsed() >= TICK {
                    self.sweep();
                    swept = Instant::now();
                    if !accepting && !self.full() {
                        accepting = true;
                        let _ = self.poller.arm(listening, LISTENER);
                    }
                }
            }
            let left: Vec<Entry> = lock(&self.entries)
                .drain()
                .map(|(_, entry)| entry)
                .collect();
            for entry in left {
                if let Entry::Socket(open) = entry {
                    open.socket.shut(Some(&1001u16.to_be_bytes()), false);
                }
            }
        }
    }

    pub fn serve(args: &[Value]) -> Result<Value, String> {
        let port = match &args[0] {
            Value::Number(n) if n.fract() == 0.0 && (1.0..=65535.0).contains(n) => *n as u16,
            other => {
                return Err(format!(
                    "Http.serve needs a port from 1 to 65535, got {other}"
                ));
            }
        };
        let handler = args
            .get(1)
            .cloned()
            .ok_or("Http.serve needs a handler".to_string())?;
        match &handler {
            Value::Function(_) | Value::Native(_) => {}
            _ => return Err("Http.serve needs a function to handle requests".to_string()),
        }
        let listener = TcpListener::bind(("127.0.0.1", port))
            .map_err(|error| format!("cannot listen on port {port}: {error}"))?;
        let limits = limits_from(args.get(2));
        start_pool(listener, handler, limits, None, port, "http")
    }

    pub fn serve_tls(args: &[Value]) -> Result<Value, String> {
        let port = match &args[0] {
            Value::Number(n) if n.fract() == 0.0 && (1.0..=65535.0).contains(n) => *n as u16,
            other => {
                return Err(format!(
                    "Http.serve_tls needs a port from 1 to 65535, got {other}"
                ));
            }
        };
        let cert_path = text(&args[1], "Http.serve_tls")?;
        let key_path = text(&args[2], "Http.serve_tls")?;
        let handler = args
            .get(3)
            .cloned()
            .ok_or("Http.serve_tls needs a handler".to_string())?;
        match &handler {
            Value::Function(_) | Value::Native(_) => {}
            _ => return Err("Http.serve_tls needs a function to handle requests".to_string()),
        }
        let certs = {
            use rustls::pki_types::pem::PemObject;
            rustls::pki_types::CertificateDer::pem_file_iter(&cert_path)
                .map_err(|error| format!("cannot read certificate {cert_path}: {error}"))?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| format!("cannot read certificate {cert_path}: {error}"))?
        };
        let key = {
            use rustls::pki_types::pem::PemObject;
            rustls::pki_types::PrivateKeyDer::from_pem_file(&key_path)
                .map_err(|error| format!("cannot read key {key_path}: {error}"))?
        };
        let _ = rustls::crypto::CryptoProvider::install_default(
            rustls::crypto::ring::default_provider(),
        );
        let config = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(certs, key)
            .map_err(|error| format!("cannot build TLS config: {error}"))?;
        let listener = TcpListener::bind(("127.0.0.1", port))
            .map_err(|error| format!("cannot listen on port {port}: {error}"))?;
        start_pool(
            listener,
            handler,
            Limits::default(),
            Some(std::sync::Arc::new(config)),
            port,
            "https",
        )
    }

    const WORKER_STACK: usize = 16 * 1024 * 1024;
    const WORKERS_PER_CORE: usize = 2;
    const MIN_WORKERS: usize = 4;
    const MAX_WORKERS: usize = 64;
    const DRAIN_TIMEOUT: Duration = Duration::from_secs(10);

    static SHUTDOWN_ARC: std::sync::OnceLock<std::sync::Arc<std::sync::atomic::AtomicBool>> =
        std::sync::OnceLock::new();
    pub(super) static ACTIVE: std::sync::atomic::AtomicUsize =
        std::sync::atomic::AtomicUsize::new(0);

    fn shutdown_flag() -> std::sync::Arc<std::sync::atomic::AtomicBool> {
        SHUTDOWN_ARC
            .get_or_init(|| std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)))
            .clone()
    }

    pub fn is_shutdown() -> bool {
        shutdown_flag().load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn begin_shutdown() {
        shutdown_flag().store(true, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn reset_shutdown() {
        shutdown_flag().store(false, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn active_count() -> usize {
        ACTIVE.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn drain(max: Duration) {
        let start = Instant::now();
        while ACTIVE.load(std::sync::atomic::Ordering::SeqCst) > 0 && start.elapsed() < max {
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn start_pool(
        listener: TcpListener,
        handler: Value,
        limits: Limits,
        tls: Option<Arc<rustls::ServerConfig>>,
        port: u16,
        scheme: &str,
    ) -> Result<Value, String> {
        listener
            .set_nonblocking(true)
            .map_err(|error| format!("cannot listen on port {port}: {error}"))?;
        let hub = Arc::new(Hub::new(limits)?);
        let flag = shutdown_flag();
        let _ = signal_hook::flag::register(signal_hook::consts::SIGINT, flag.clone());
        let _ = signal_hook::flag::register(signal_hook::consts::SIGTERM, flag.clone());
        println!("listening on {scheme}://localhost:{port}");
        let workers = std::thread::available_parallelism()
            .map_or(4, |n| n.get())
            .saturating_mul(WORKERS_PER_CORE)
            .clamp(MIN_WORKERS, MAX_WORKERS);
        let (sender, receiver) = std::sync::mpsc::sync_channel::<Job>(workers.saturating_mul(2));
        let receiver = Arc::new(Mutex::new(receiver));
        for _ in 0..workers {
            let packed = crate::task::pack(std::slice::from_ref(&handler));
            let receiver = Arc::clone(&receiver);
            let hub = Arc::clone(&hub);
            std::thread::Builder::new()
                .name("khipu-http".to_string())
                .stack_size(WORKER_STACK)
                .spawn(move || http_worker(packed, receiver, hub))
                .expect("could not start a request worker");
        }
        hub.run(&listener, &sender, tls.as_ref(), &flag);
        drop(sender);
        drain(DRAIN_TIMEOUT);
        Ok(Value::None)
    }
}
