# Network modules

## Purpose and scope

Specifies the scope, types, functions, and effects of modules performing network operations under `Benitoite.Network`. In the first release, the only module is `Benitoite.Network.Http`.

The first release has no runtime permission control and does not check permissions for network operations ("Distinguishing effect types from permission control" in [Effects](../01-spec/01-07-effects.md)).

## Background

Effects and handlers are specified in [Effects](../01-spec/01-07-effects.md), resource types and `with` in [Resource management](../01-spec/01-10-resources.md), and tasks and `TaskGroup` in [Concurrency](../01-spec/01-11-concurrency.md). Modules performing IO are specified in [IO modules](03-07-io-modules.md), and JSON value type `Json.Value` in [Text and data processing](03-08-text-and-data.md).

## Specification

[Decision] The network failure value `NetworkError` displays `NetworkError.message` directly via its `Show` implementation in `Benitoite.Trait`. The cause of `try Http.get(url) or die` also uses this implementation, so `Result.mapError` solely to convert the failure value to `String` is unnecessary. Termination adds `Process.Exit` ("Standard type classes (first release)" in [Standard library](03-06-stdlib.md#standard-type-classes-first-release), "Termination action on failure" in [Error handling](../01-spec/01-09-errors.md#termination-action-on-failure)).

The notation `f(a, b)` in function tables shows functions and their parameters. In actual code, ordinary functions taking multiple arguments are called with named arguments using their declared parameter names.

### Modules and effects

[Decision] Modules performing network operations reside under `Benitoite.Network` rather than `Benitoite.IO` and cannot be used without `import`. `Benitoite.Network.Http` declares the following two built-in effects:

| Effect | Operations represented |
|---|---|
| `Http.Listen` | Listening for connections, accepting requests, and sending responses |
| `Http.Connect` | Connecting to HTTP servers and sending requests |

- These effect names are the forms used after importing with `import Benitoite.Unofficial.Network.Http`.
- In the first release, `Benitoite.Network.Http` is an unofficial module imported via `import Benitoite.Unofficial.Network.Http` ("Standard modules and unofficial modules (first release)" in [Standard library](03-06-stdlib.md)). Usage after importing (`Http.get`, `uses Http.Connect`) is unchanged. This chapter refers to the module without `Unofficial`.
- Network effects are excluded from `IO.All`. Rationale: Network operations touch resources outside the machine running the script, with a different impact range from local operations. Functions using both IO and network write `uses IO.All, Http.Connect`.
- Network operations also go through the IO executor, can be handled by handlers, and are performed by the language implementation when unhandled by any handler ([Effects](../01-spec/01-07-effects.md)).

### Scope

[Decision] `Benitoite.Network.Http` includes an HTTP/1.1 server and client.

- The server does not handle TLS; it targets use on the local machine or behind a TLS-terminating reverse proxy.
- The client handles `http` and `https` URLs.
- TCP/UDP listening and connections, WebSocket, and HTTP/2 are excluded from the first release.

### Request and response types

[Decision] `Http.RequestIn` is a built-in opaque type indexed by an endpoint range, usable in type annotations. Bare `Http.RequestIn` denotes `Top`, and `Http.RequestIn["api.example", 443]` denotes a single range pairing host and port. It has no type arguments and cannot take multiple ranges. User construction, updates, representation patterns, and auto-generated accessors are disallowed. Index invariance and matching restrictions follow "Scoped opaque standard types" in [Type system](../01-spec/01-06-type-system.md#scoped-opaque-standard-types).

[Provisional] Requests and responses are represented by the following records. All belong to `Benitoite.Network.Http`, and fields are accessed as `Http.Request.path(request)`.

```text
record Request
  method: String
  path: String
  query: List[Pair[String, String]]
  headers: List[Pair[String, String]]
  body: Bytes
end record

record Response
  status: Integer
  headers: List[Pair[String, String]]
  body: Bytes
end record

record ClientRequest
  method: String
  url: String
  headers: List[Pair[String, String]]
  body: Bytes
  timeoutMilliseconds: Integer
end record
```

- `Request` is a request accepted by the server, `Response` is a response sent by the server or received by the client, and `ClientRequest` is a request sent by the client.
- `method` of `Request` holds the received request's method name (`"GET"`, etc.) verbatim. `path` is the part of the request target before `?` without percent-decoding; absolute-form targets are converted by the rules below, and absolute-form `OPTIONS` without path or query sets `path` to `*`. `query` splits the part after `?` on `&` and `=`, returning percent-decoded pairs with `+` converted to space.
- [Provisional] Details of `query` are as follows. Undecodable percent sequences (`%` not followed by two hex digits, such as `?q=%G0` or trailing `%`) leave that `%` verbatim while decoding other `%XX` and `+` in the same item (`b%20%G0` yields `b %G0`). Items without `=` (`?a`) form pairs with empty string values. Empty items (between `&&` in `?a&&b`) are skipped, and items with multiple `=` (`?a=b=c`) split into name and value at the first `=`. Request targets with only `?` or no `?` yield an empty `query` list. A query whose decoded result is not valid UTF-8 is treated as a malformed HTTP request per "Server connections and reading requests" below.
- `headers` of accepted requests and received responses normalize names to lowercase and preserve received order, keeping all duplicate names. However, `headers` of responses received by the client may be grouped by name (preserving received order among values of the same name).
- Bodies are represented as `Bytes`; convert to and from strings with `String.fromUTF8` and `String.toUTF8` ([Standard library](03-06-stdlib.md)).
- Accepted request bodies have a size limit; requests exceeding it receive a 413 response from the language implementation. [Provisional] The limit is 16 MiB (16,777,216 bytes).

### Server

[Provisional] The server is provided in two layers: a listening resource layer and `Http.serve`, which takes a request-to-response handler function.

| Function | Type | Behavior |
|---|---|---|
| `Http.serve(host, port, handler)` | `function[effect E](host: String, port: Integer, handler: function(request: Http.Request) -> Http.Response uses E) -> Result[Unit, NetworkError] uses Http.Listen, State, E` | Listens on `host`:`port`, spawns a task per accepted request to call `handler`, and sends its return value as the response; returns `Result.Error` and ends if listening cannot start or `Http.accept` returns a failure (cannot continue listening) |
| `Http.listen(host, port)` | `function(host: String, port: Integer) -> Result[Http.Listener, NetworkError] uses Http.Listen` | Starts listening on `host`:`port` |
| `Http.listenerPort(listener)` | `function(listener: Http.Listener) -> Integer uses Http.Listen` | Port number being listened on |
| `Http.accept(listener)` | `function(listener: Http.Listener) -> Result[Http.Exchange, NetworkError] uses Http.Listen` | Waits for and accepts the next request; advances other tasks while waiting ([Concurrency](../01-spec/01-11-concurrency.md)); does not return failure for single-connection failures or OS resource shortage ("Failure kinds" below) |
| `Http.requestOf(exchange)` | `function(exchange: Http.Exchange) -> Http.Request` | The accepted request; pure function |
| `Http.respond(exchange, response)` | `function(exchange: Http.Exchange, response: Http.Response) -> Result[Unit, NetworkError] uses Http.Listen` | Sends a response |
| `Http.closeListener(listener)` | `function(listener: Http.Listener) -> Result[Unit, NetworkError] uses State` | Stops listening |
| `Http.closeExchange(exchange)` | `function(exchange: Http.Exchange) -> Result[Unit, NetworkError] uses State` | If not a single byte of response has been sent, sends a 500 response within a 3-second total timeout before closing the connection; if partially written, closes without sending the rest; can return `Result.Error` if writing or closing fails |

- `Http.Listener` and `Http.Exchange` are resource types ([Resource management](../01-spec/01-10-resources.md)). Release when bound with `with` performs the same processing as `Http.closeListener` and `Http.closeExchange`, respectively. These two functions are built-in functions with effect `State` rather than `Http.Listen` operations and cannot be handled by handlers. The effect of release is `State`.
- [Provisional] Releasing `Http.Exchange` sends status 500 only when zero response bytes have been sent, with a 3-second total write timeout that is not extended on partial or interrupted writes; on timeout or write failure, it closes the connection. If a response is partially written, it shuts down and closes the connection without sending the rest. During the shutdown procedure on runtime errors, interrupt requests, etc., it neither sends 500 nor waits for an already-started release to complete, shutting down and closing the connection ("Resource tracking" in [Runtime](../02-impl/02-09-runtime.md)).
- [Decision] Release failure of `Http.Exchange` is neither a runtime error nor reported (an exception to "Release failure" in [Resource management](../01-spec/01-10-resources.md)). Even if a client disconnects, releasing on `with` exit never halts the server. To inspect release failures, call `Http.closeExchange` and inspect its `Result`. Release failure of `Http.Listener` is a runtime error like other resource types.
- `Http.requestOf` returns the accepted request. Because the request was fully read on accept, this function performs no external operation. [Provisional] Calling `Http.requestOf` or `Http.respond` on a released `Http.Exchange` (including after release has started) is a runtime error (use of a released resource). The language implementation drops the accepted request contents upon releasing `Http.Exchange`; to use the request after release, extract it beforehand with `Http.requestOf`.
- `host` is the listening address or name (`"127.0.0.1"`, `"localhost"`, `"0.0.0.0"`, etc.). If `port` is 0, the OS chooses a free port, queryable via `Http.listenerPort`. `port` outside 0 through 65535 inclusive is a runtime error.
- Calling `Http.respond` twice on the same `Http.Exchange` is a runtime error.
- [Decision] `Http.respond` is a runtime error (argument out of domain) if `status` is not between 200 and 599 inclusive; 1xx status codes are also runtime errors. Rationale: `Http.respond` can respond only once per `Http.Exchange`, and 1xx is not a final response (RFC 9110 §15.2, RFC 9112 §6.3). Because the script chooses the status code rather than the requester, execution may halt to report it. Presence of response body and `content-length` are determined by the language implementation per the rules in "Server connections and reading requests" below.
- `Http.respond` validates and builds the response once; when resumed after waiting for writes, it continues writing the built response without re-validating or rebuilding.
- A runtime error inside `handler` halts the entire program just like in other tasks ("Failure and shutdown" in [Concurrency](../01-spec/01-11-concurrency.md)). To represent request-handling failures as responses, have `handler` return a response such as status 500.
- `handler` runs inside a task spawned by `Http.serve`. Therefore, when an enclosing `handle` around `Http.serve` handles an effect of `handler`, that operation's clause must be a tail-resumptive clause; non-tail-resumptive clauses are runtime errors (invalid inherited handler clause) without executing ([Concurrency](../01-spec/01-11-concurrency.md)).

[Provisional] `Http.serve` is written in standard library source as follows: it loops accepting requests and spawns a task per request via `TaskGroup.spawn`. `TaskGroup.open()` can be written only as a `with` binding expression. When accept fails, `try` exits `serveLoop`, and leaving `with` waits for all spawned tasks to finish.

```text
public function serve[effect E](host: String, port: Integer, handler: function(request: Request) -> Response uses E) -> Result[Unit, NetworkError] uses Listen, State, E
  with listener = try listen(host: host, port: port) or return,
    group = TaskGroup.open() do
    return serveLoop(listener: listener, group: group, handler: handler)
  end with
end function

function serveLoop[effect E](listener: Listener, group: TaskGroup, handler: function(request: Request) -> Response uses E) -> Result[Unit, NetworkError] uses Listen, State, E
  bind exchange <- try accept(listener) or return
  bind _ <- TaskGroup.spawn(group: group, action: lambda()
    with current = exchange do
      return respond(exchange: current, response: handler(requestOf(current)))
    end with
  end lambda)
  return serveLoop(listener: listener, group: group, handler: handler)
end function
```

### Server connections and reading requests

[Provisional] HTTP server connections and request reading work as follows:

- Each connection accepts only one request and closes after sending the response or releasing `Http.Exchange`.
- [Decision] For 400, 413, and 431 responses returned by the language implementation when rejecting a request, after finishing writing the response it shuts down only the write half and drains remaining request bytes. It closes the connection when the peer closes its write half, drained bytes exceed 1 MiB (1,048,576 bytes), or 2 seconds elapse after finishing writing the response (or on read/write error). This draining progresses only while `Http.accept` is being called; when not called, connections do not close even past the deadline. No timeout is imposed on finishing writing the response. This closing behavior is not applied to `Http.Exchange` responses or releases. Rationale: Follows graceful shutdown in [RFC 9112 §9.6](https://www.rfc-editor.org/rfc/rfc9112.html#section-9.6) to reduce the chance of TCP RST from unread rejected request bytes causing the peer to lose the final response. [RFC 1122 §4.2.2.13](https://www.rfc-editor.org/rfc/rfc1122.html#section-4.2.2.13) recommends sending RST when closing with unread data or receiving data after close on implementations that cannot continue reading.
- [Decision] An HTTP/1.1 request must have exactly one `Host` header. HTTP/1.1 requests missing `Host` and requests of any version with two or more `Host` headers are treated as malformed HTTP requests (status 400). `Host` values are checked to consist solely of ASCII alphanumerics and `-._~!$&'()*+,;=:[]%`, returning 400 if any other character appears; empty values are accepted. HTTP/1.0 requests may omit `Host`. Rationale: RFC 9112 §3.2 requires rejecting HTTP/1.1 requests with missing or multiple `Host` headers with 400. Because the language implementation passes `Host` through to `handler` without using it, validation is narrowed to disallowing delimiters and whitespace rather than full RFC 3986 parsing.
- For absolute-form request targets (`GET http://example.com/path?q=1`), the scheme (`http://`, `https://`) and authority are stripped to obtain the origin-form path (`/path?q=1`) for building `path` and `query`, using `/` if no path follows the authority. However, when the method is `OPTIONS` (case-sensitive) and neither path nor query follows the authority (`OPTIONS http://example.org:8001`), `path` is `*` and `query` is empty; `OPTIONS http://h/`, `OPTIONS http://h?x=1`, and `OPTIONS http://h?` keep `path` as `/`. Empty authority, `@` (userinfo), or characters outside the `Host` character set return 400. Rationale: [RFC 9112 §3.2.2](https://www.rfc-editor.org/rfc/rfc9112.html#section-3.2.2) requires servers to accept absolute-form targets, and without stripping, `Http.pathSegments` would mis-split them. Absolute-form `OPTIONS` without path or query denotes the same target URI as `OPTIONS *` (§3.3), giving `handler` the same result as final-intermediary translation (§3.2.4). RFC 9110 §4.2.1 and §4.2.4 require rejecting empty authority and userinfo.
- [Decision] Request targets containing `#` receive status 400 regardless of form and are not passed to `handler`. `%23` is accepted without decoding `path`. Rationale: The grammars for origin-form and absolute-form in [RFC 9112 §3.2.1 and §3.2.2](https://www.rfc-editor.org/rfc/rfc9112.html#section-3.2.1) disallow fragments, and authority-form ([§3.2.3](https://www.rfc-editor.org/rfc/rfc9112.html#section-3.2.3)) and the `*` form ([§3.2.4](https://www.rfc-editor.org/rfc/rfc9112.html#section-3.2.4)) also exclude `#`. §3.2 advises rejecting syntactically invalid request-lines with 400 or a 301 to the encoded target rather than silently fixing them, so the language implementation validates the raw target and returns 400.
- [Decision] Accepted request target forms are origin-form starting with `/` (including `//a`), absolute-form starting with `http://` or `https://` (scheme case-insensitive), asterisk-form `*` when method is `OPTIONS`, and authority-form when method is `CONNECT`. Methods are case-sensitive, and `CONNECT` accepts only authority-form. Authority-form splits on the last `:` into host and port, accepted when host is non-empty and matches the `Host` character set and port is one or more ASCII digits with value 0–65535. All other forms return status 400 without reaching `handler`. Rationale: [RFC 9112 §3.2 and §3.2.1–§3.2.4](https://www.rfc-editor.org/rfc/rfc9112.html#section-3.2) define target forms, [§3.2.3](https://www.rfc-editor.org/rfc/rfc9112.html#section-3.2.3) and [§3.2.4](https://www.rfc-editor.org/rfc/rfc9112.html#section-3.2.4) restrict authority-form to `CONNECT` and `*` to `OPTIONS`, and [RFC 9110 §9.3.6](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.3.6) restricts `CONNECT` targets to host and port and requires rejecting empty or invalid ports. Whether to accept port 0 is left to `handler`. Host validation checks only the character set like `Host`, looser than RFC 3986 §3.2.2 `uri-host` ([RFC 3986 §3.2.2](https://www.rfc-editor.org/rfc/rfc3986.html#section-3.2.2)) without strict parsing.
- [Decision] Raw request targets containing `"`, `<`, `>`, or bytes >= 0x80 return status 400 regardless of form without reaching `handler`. `[`, `]`, `\`, `^`, `` ` ``, `{`, `|`, `}`, and `%` not followed by two hex digits are accepted in paths and queries of origin-form and absolute-form targets. Rationale: Both [RFC 3986 §2–§3.4](https://www.rfc-editor.org/rfc/rfc3986.html#section-2) grammar and [WHATWG URL Standard percent-encode sets](https://url.spec.whatwg.org/#percent-encoded-bytes) exclude the rejected characters from raw paths and queries. Because `[` and the others can remain raw at least in queries under the latter, they are accepted in paths too, and `%` follows query decoding below.
- Request bodies are read via either `content-length` or `transfer-encoding: chunked`; if neither is present, the body is empty. Having both or malformed framing is treated as a malformed HTTP request (status 400 in "Failure kinds" below).
- Request head (request line and headers) size is limited to 64 KiB (65,536 bytes), and header count to 100. Exceeding either causes the language implementation to return status 431, and `Http.accept` waits for the next request without returning failure. Trailers after chunked bodies are validated with the same parser and size/count limits (400 if malformed, 431 if over limit) and their contents are discarded.
- `Host` errors and malformed headers (such as two `content-length` headers) are judged before the body size limit (status 413).
- [Decision] If an HTTP/1.1 request carries `Expect: 100-continue`, needs to read a body (`transfer-encoding: chunked`, or `content-length` greater than 0), and no body bytes have arrived yet when the head finishes reading, the language implementation sends `HTTP/1.1 100 Continue` before reading the body, waiting until 100 is fully written before reading further. `Expect` on HTTP/1.0 requests is ignored. Rationale: RFC 9110 §10.1.1 requires sending 100 or a final response without waiting for the body; if body bytes have already arrived, 100 may be omitted.
- Requests whose header values or percent-decoded query are not valid UTF-8 are treated as malformed HTTP requests (status 400).
- [Decision] In `Http.respond`, if any header name in `headers` contains characters outside RFC 9110 token characters, or any value contains control characters (0x00–0x1F and 0x7F excluding horizontal tab, including CR, LF, and NUL), it is a runtime error (argument out of domain) before sending. Allowed value bytes are horizontal tab, visible characters (0x21–0x7E), space, and bytes >= 0x80.
- Response framing and connection headers are controlled by the language implementation. `content-length`, `connection`, `transfer-encoding`, `trailer`, `keep-alive`, `proxy-connection`, `te`, `upgrade`, and any header names listed in user `connection` values are stripped from `headers`, and the language implementation adds `connection: close` and `content-length` per the table below. Names are matched case-insensitively; if multiple `connection` headers exist, all values are read, split on commas, trimmed of leading/trailing spaces and horizontal tabs (OWS), and empty items are skipped. Rationale: Because the language implementation never sends chunked responses, keeping `transfer-encoding` would produce both `transfer-encoding` and `content-length`, corrupting framing (RFC 9112 §6.2, §6.3). Because connections always close and protocols never switch, connection-specific headers would contradict reality and are removed ([RFC 9110 §7.6.1, §7.8](https://www.rfc-editor.org/rfc/rfc9110.html#section-7.6.1)).
- [Decision] Response body and `content-length` are determined from request method and status code by matching the following table from top to bottom. Passing a non-empty body to `Http.respond` when no body is sent discards it without a runtime error.

  | Case | Body | `content-length` |
  |---|---|---|
  | 2xx response to `CONNECT` | Not sent | Not sent |
  | Status 204 or 304 | Not sent | Not sent |
  | Status 205 | Not sent | `0` |
  | Response to `HEAD` | Not sent | Length of passed body if non-empty; not sent if empty |
  | Otherwise | Sent | Length of body |

  Rationale: Responses to `HEAD` and 204/304 carry no body, and a 2xx response to `CONNECT` transitions the connection to a tunnel (RFC 9112 §6.3). RFC 9110 forbids sending `content-length` on 204 and 2xx to `CONNECT` (§8.6, §9.3.6), and forbids sending a body on 205 while listing `content-length: 0` to signal zero length (§15.3.6). For 304, `content-length` may be sent, but it must equal the body length of the corresponding 200 response; because the language implementation cannot verify that equality, it omits `content-length` (§8.6). The `CONNECT` 2xx rule precedes 205 because `content-length` itself cannot be sent on 2xx to `CONNECT`. For `HEAD`, `content-length` must not be sent unless it equals the `GET` response body length (§8.6), so it is sent only when a body is supplied. Because the requester chooses `HEAD` and `CONNECT`, making a body a runtime error would let a single request halt the server. Request methods are matched case-sensitively (§9.1).
- Reason phrases in status lines of responses returned by the language implementation follow the tables in RFC 9110 and RFC 6585 §3–§5 (431 is `Request Header Fields Too Large`).
- No limits are placed on the number of concurrent held connections (including draining connections) or time taken for clients to finish sending requests. Therefore, never expose the server directly to the Internet; listen on `127.0.0.1` or run behind a reverse proxy. Module documentation also states this usage to users.

### Functions for building responses and inspecting requests

[Provisional] All of the following functions are pure:

| Function | Type | Behavior |
|---|---|---|
| `Http.text(status, s)` | `function(status: Integer, s: String) -> Http.Response` | Response with UTF-8 of `s` as body and `content-type` set to `text/plain; charset=utf-8` |
| `Http.html(status, s)` | `function(status: Integer, s: String) -> Http.Response` | Response with UTF-8 of `s` as body and `content-type` set to `text/html; charset=utf-8` |
| `Http.json(status, value)` | `function(status: Integer, value: Json.Value) -> Http.Response` | Response with UTF-8 of `Json.stringify(value)` as body and `content-type` set to `application/json` |
| `Http.pathSegments(path)` | `function(path: String) -> List[String]` | Splits `path` on `/`, drops empty segments, and percent-decodes each segment; segments whose decoded result is invalid UTF-8 or containing `%` not followed by two hex digits are left undecoded as a whole |
| `Http.header(headers, name)` | `function(headers: List[Pair[String, String]], name: String) -> Option[String]` | Value of the first pair whose name matches `name` case-insensitively |

No built-in router is provided; routes are dispatched by pattern-matching `Http.pathSegments` with list patterns ("Pattern extensions (first release)" in [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md)).

```text
import Benitoite.Unofficial.Network.Http
import Benitoite.Unofficial.Json

function route(request: Http.Request) -> Http.Response
  bind segments <- Http.pathSegments(Http.Request.path(request))
  return match Pair(Http.Request.method(request), segments) with
    case Pair("GET", []) -> Http.html(status: 200, s: "<h1>Hello</h1>")
    case Pair("GET", ["items", id]) -> Http.json(status: 200, value: Json.Value.Object(Map.fromList([Pair("id", Json.Value.String(id))])))
    case otherPath -> Http.text(status: 404, s: "not found")
  end match
end function

function main() -> Result[Unit, String] uses Http.Listen, State
  return Http.serve(host: "127.0.0.1", port: 8080, handler: route) |> Result.mapError(r: _, f: lambda(error) return NetworkError.message(error))
end function
```

### Client

[Provisional] Client functions are as follows:

| Function | Type | Behavior |
|---|---|---|
| `Http.get(url)` | `function(url: String) -> Result[Http.Response, NetworkError] uses Http.Connect` | Sends a `GET` request to `url` and returns the response; equivalent to `Http.send(Http.clientRequest(method: "GET", url: url))` |
| `Http.clientRequest(method: method, url: url)` | `function(method: String, url: String) -> Http.ClientRequest` | Creates an `Http.ClientRequest` with the default values below; pure function |
| `Http.send(request)` | `function(request: Http.ClientRequest) -> Result[Http.Response, NetworkError] uses Http.Connect` | Sends a request and returns the response |
| `Http.sendIn(request)` | `function(request: Http.RequestIn[H,P]) -> Result[Http.Response, NetworkError] uses Http.Connect[H,P]` | Sends the stored request to the stored endpoint and returns responses including 3xx; does not follow redirects |

[Decision] `H`/`P` in `sendIn`'s signature are explanatory host and port ranges forming one endpoint range. Internally the standard signature holds one endpoint range variable with target position at the first parameter. The range is chosen from the target input's type and instantiates the latent effect with the same list. Function values are also instantiated from expected input types or subsequent calls, defaulting to `Top` if no input-type constraint ever appears; ranges are not inferred backward from return types.

[Decision] The following pure entry points are provided for checking, projecting, and explicitly widening requests. `H`/`P` and `H'`/`P'` in the table are explanatory host and port ranges, each pair representing one endpoint range rather than user-declared type arguments. Internally, checking and projection carry one endpoint range variable, and widening carries two (source and destination).

| Function | Type | Behavior |
|---|---|---|
| `Http.checkRequestIn(hostPattern, minimumPort, maximumPort, request)` | `function(hostPattern: String, minimumPort: Integer, maximumPort: Integer, request: Http.ClientRequest) -> Result[Http.RequestIn[H,P], Http.RequestCheckError]` | Checks whether the effective endpoint derived from `request.url` belongs to both the dynamic condition and the chosen static range |
| `Http.requestInValue(request)` | `function(request: Http.RequestIn[H,P]) -> Http.ClientRequest` | Returns the same request record stored during checking |
| `Http.widenRequestIn(request)` | `function(request: Http.RequestIn[H,P]) -> Http.RequestIn[H',P']` | Returns the same checked value when the return annotation covers the original range |

On direct calls, if type constraints do not fix the range, checking instantiates to the range chosen by the rules: when the host pattern and both port endpoints are known from literals or direct `const` references and form a valid range, that endpoint range is chosen. For unknown conditions or inverted closed intervals, mandatory range selection chooses `Top`. Additional post-body rejection of known defects is performed separately below. For example, `checkRequestIn(hostPattern: "api.example", minimumPort: 443, maximumPort: 443, request: raw)` has success type `Http.RequestIn["api.example", 443]` unless fixed by type constraints. If type constraints fix `Top` (such as passing the success value directly to a bare `Http.RequestIn` (`Top`) parameter), checking instantiates to `Top` as well. Checking with unknown conditions has success type bare `Http.RequestIn` (`Top`).

Source ranges of projection and widening are chosen from local analysis facts obtained by saving the same `Result` and matching the same `Result.Ok`. Expected type annotations alone never confer membership, and positions where facts have been forgotten require `Top`. Explicit widening chooses its destination uniquely from the return annotation and is accepted only when it covers the source endpoint range. Widening alters neither the stored request record nor the effective endpoint. Handling of non-direct calls and forgetting boundaries follow "Scoped opaque standard types" in [Type system](../01-spec/01-06-type-system.md#scoped-opaque-standard-types).

Direct calls to `checkRequestIn` perform additional post-body checks on host patterns and port endpoints known from literals or direct `const` references: malformed patterns report `E0459`, and out-of-range or inverted ports report `E0461`. Only defects guaranteed to produce a runtime `Error` for all values of unknown arguments are rejected. URLs inside requests are not parsed by this additional check, and `requestInValue` has no condition arguments to check additionally. The range list and reason chosen by mandatory pre-constraint selection are not altered by this additional rejection. Extraction scope, budgets, and target call forms follow "Post-body checks" in [Type checker](../02-impl/02-05-typechecker.md#post-body-checks).

`Http.RequestCheckError` is a public `data` type with two constructors: `InvalidUrl(message: String)` and `Scope(error: Scope.ScopeError)`. Failure to extract host and port (such as malformed URL syntax or unsupported scheme) returns `InvalidUrl`; invalid endpoint format including host format and numeric canonical form returns `Scope.InvalidTarget`; and host pattern, port, or membership failures return `Scope` as ordinary `Result.Error`. Neither network communication nor name resolution is performed.

Success values retain the exact passed `ClientRequest` record (all five fields: `method`, `url`, `headers`, `body`, `timeoutMilliseconds`) together with the effective endpoint derived from its `url`. Queries are preserved as part of `url`. Projection returns the stored record directly without reconstructing fields. Updating a projected record does not modify the original success value, and a request with a modified URL requires re-checking to be treated as checked. Even when the static range is `Top`, the dynamic condition and endpoint membership are checked, producing `Result.Ok` only on success.

[Decision] Pure request checking is kept separate from request validity checking for sending. Creating a checked value inspects `url` and endpoint membership while keeping `method`, `headers`, `body`, and `timeoutMilliseconds` untouched; whether those fields are sendable is judged during send preparation and protocol checking in `Http.send` and `sendIn`. `sendIn` reads the same five-field stored record and compares the effective host/port of the send URI against the stored endpoint using the shared algebra. A user-supplied `Host` header is accepted only if it refers to the same effective host/port, returning `NetworkErrorKind.InvalidInput` before sending if invalid or mismatched; when omitted, it is populated from the URI. Hostname case, equivalent IPv6 notations, and scheme default ports are compared by effective endpoint rather than lexical equality.

[Decision] `sendIn` does not follow 3xx responses and does not automatically connect to proxy environment variables. When the launcher gives `--http-proxy` to `run` or executing `test`, every client connection made by `Http.get`, `Http.send`, and `sendIn` goes through the specified HTTP proxy, including plain `http` destinations, for which the client sends `CONNECT host:80` and then the ordinary request inside the tunnel; it does not build absolute-form requests. The connection to the proxy is communication incidental to the request that the launcher chose, like name resolution; the observed target unit remains the single endpoint of the retained request before DNS and OS translation, and the proxy's own host and port are not included in the endpoint range. `sendIn` still checks the outgoing request against the retained endpoint before contacting the proxy. `Http.Listen` is not affected. Secondary OS communications accompanying DNS queries and TLS certificate verification are excluded from this observation; because the OS can fetch intermediate certificates or revocation data from other destinations, those destinations are outside static endpoint-range guarantees ("What each mechanism guarantees" in [Security model](../07-quality/07-01-security-model.md#what-each-mechanism-guarantees)). The number of connection attempts to multiple resolved addresses and the address family of the socket peer are also separate from this single-target accounting. Communication and send-preparation failures are `NetworkError` or existing runtime errors and are not mixed into pure checking's `RequestCheckError`. Records extracted via `requestInValue` can be passed to legacy `Http.send`, though that legacy entry point neither receives the stored endpoint nor disables redirect following. Rationale: Retaining a request and matching the target actually acted upon by communication need to be verified separately, while the proxy is chosen by the launching side rather than by the request.

[Decision] An explicit `--http-proxy` accepts only `http://[user:password@]host[:port]`. Omitting the port means 80. The path must be empty or `/`; other schemes, other paths, queries, fragments, and control characters are usage errors. The value is not written to usage errors, diagnostics, preflight summaries, or internal error reports. When the proxy returns a status other than 200 to `CONNECT`, the client returns `Result.Error(NetworkError)` with `NetworkErrorKind.Other` and the ureq reason (for example, `CONNECT proxy failed: proxy server responded 403/Forbidden`) and does not return the proxy response body. Failure to connect to the proxy is reported as the corresponding network failure and never falls back to a direct connection. When the option is absent, the client ignores proxy environment variables and connects directly. A proxy that permits `CONNECT` only to ports such as 443 rejects plain `http` destinations; such a destination can be used only with a proxy that permits its port. When the proxy URL carries user information, the client sends `Proxy-Authorization: Basic` over `CONNECT` with the base64 encoding of `user:password`; percent escapes are not decoded before encoding.

[Decision] Projection and widening are written as direct calls on the right-hand side of a `bind` recording the provenance of the same success value. Because a `sendIn` handler clause parameter lacks that provenance at entry even when narrowly typed, projecting or widening it at a narrow type is rejected; forwarding to the same narrow type, projecting a `Top` argument, and widening to `Top` are accepted ("Scoped opaque standard types" in [Type system](../01-spec/01-06-type-system.md#scoped-opaque-standard-types)).

Parsing and membership of host patterns and ports use the shared range algebra specified in "Closed scope arguments" in [Effects](../01-spec/01-07-effects.md#closed-scope-arguments). Exact hostname matches, single-label and arbitrary-positive-label patterns, exact IP matches, CIDRs, and closed port intervals are handled, without converting IPs to hostnames. Legacy `Scope.checkHost` and `checkEndpoint` use the same shared algebra to check IPs and CIDRs and normalize stored patterns. Endpoint ranges exclude scheme and contain only host and port; thus one host-and-port range covers both `http` and `https` and represents neither a fixed origin nor a content restriction.

URLs in `checkRequestIn` are restricted to ASCII absolute forms with scheme `http` or `https` and a non-empty host. Its syntax permits only ASCII alphanumerics and `-._~:/?#[]@!$&'()*+,;=%`, rejecting userinfo and `%` not followed by two valid hex digits. Non-ASCII characters in paths or queries are percent-encoded before passing to URL. Hostnames are restricted to the same ASCII labels as the range algebra. Fragments (`#` onward) are accepted and retained in the original record, but excluded from the endpoint. When the URL port is omitted or empty, the effective port is 80 for `http` and 443 for `https`. An explicit port is checked as ASCII decimal digits in 0–65535 without replacing invalid strings or out-of-range values with the default port.

Bracketed IPv6 in URLs is parsed numerically and normalized to the adopted canonical form as the effective host. However, IPv4-mapped IPv6 (`::ffff:0:0/96`) is judged numerically and rejected as `Scope.ScopeError.InvalidTarget` inside `Http.RequestCheckError.Scope`, regardless of uppercase, zero omission, dotted-quad IPv4 tail, or hexadecimal tail; because host and port can be extracted from the URL, this is not `InvalidUrl`. Patterns covering only the IPv4-mapped range are accepted but match no valid targets. IPv4 is restricted to four decimal octets in canonical form, rejecting leading zeros and malformed four-part forms. Even hosts readable as names are rejected as numeric-looking hosts if every dot-separated label starts with an ASCII digit and consists solely of `[0-9a-fA-FxX]`, including shorthand (`127.1`), integer (`2130706433`), hexadecimal (`0x7f000001`), and `0x`/`0X`-only labels (`127.0x.0.1`). Valid hostnames containing labels starting with a letter (`a0x.example`) are not rejected by this rule. Zone IDs and IPvFuture are not accepted. Such host defects extracted from a URL report `Scope`'s `InvalidTarget`. The URL's original lexical string is preserved unchanged in the request record's `url`.

- [Decision] In `Http.send` and `sendIn`, if request `headers` contain a name with non-token characters or a value with control characters (0x00–0x1F and 0x7F excluding horizontal tab), it is a runtime error before sending, just like `Http.respond`.
- `Http.clientRequest(method: method, url: url)` sets `headers` to an empty list, `body` to empty bytes, and `timeoutMilliseconds` to 30000. Use record update to change other fields.
- Responses with 4xx or 5xx status codes still return `Result.Ok`. `Result.Error` is returned when no response could be obtained (name resolution failure, connection failure, timeout, etc.).
- `timeoutMilliseconds` bounds the time from starting to send the request until finishing reading the response body; values less than 1 are runtime errors. [Provisional] Values exceeding 2^40 milliseconds are treated as 2^40 milliseconds (about 34.8 years). Rationale: Because deadlines are computed by adding the timeout to the current time, capping prevents addition overflow, and timeouts beyond ~34.8 years are indistinguishable in execution time.
- Malformed `url` syntax or schemes other than `http` and `https` return `NetworkErrorKind.InvalidInput`.
- [Decision] Request methods are restricted to standard methods (`GET`, `HEAD`, `POST`, `PUT`, `DELETE`, `CONNECT`, `OPTIONS`, `TRACE`, `PATCH`, case-sensitive). Any other method (such as `PURGE` or lowercase `get`) or invalid method-body combination (non-empty body on `GET`, `HEAD`, or `CONNECT`) returns `NetworkErrorKind.InvalidInput` without sending.
- [Decision] When name resolution fails, `NetworkErrorKind.HostNotFound` is returned regardless of the OS resolver's error kind; when resolution times out, `NetworkErrorKind.TimedOut` is returned. With `--http-proxy`, the client resolves only the proxy's name; the destination's name is resolved by the proxy, and its failure is reported as a proxy response below.
- For `https` URLs, the server certificate is verified against OS root certificates, returning `Result.Error` on verification failure.
- [Provisional] Without `--http-proxy`, the first-release client ignores proxy environment variables (`HTTPS_PROXY`, `HTTP_PROXY`, `ALL_PROXY`, `NO_PROXY`) and connects directly to destinations. With the option, all client connections go through the specified HTTP proxy as described above.
- [Provisional] Before constructing TLS for `https` URLs (including redirects switching to `https`), CPU features required by `graviola` are checked; if insufficient, `Result.Error` with `NetworkErrorKind.Other` and a reason string is returned. Checked features are `aes`, `pclmulqdq`, `bmi1`, `adx`, `avx`, and `avx2` on `x86_64`, and `neon`, `aes`, `pmull`, and `sha2` on `aarch64`. `http` URLs remain usable on machines lacking these features.
- `Http.get` and `send` follow redirect responses (3xx) up to 10 times. `sendIn` does not follow redirects and returns the 3xx `status`, `headers`, and `body`.
- Because response bodies are returned as `Bytes`, bodies exceeding 1 GiB cannot be received ("Single-operation value size limits" in [Runtime](../02-impl/02-09-runtime.md)).
- Because scripts can construct headers, Basic or Bearer authentication tokens can be sent in `headers`. The first release provides no dedicated authentication mechanisms (secret-passing entry points, OAuth flows, passkeys, etc.).

### Failure kinds

`NetworkErrorKind` carries `@extensible`, so matching outside the standard library obeys the rules in "Extensible types" in [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md#extensible-types).

[Decision] Functions that can fail in communication return `Result[T, NetworkError]` ("Kinds of network failures (first release)" in [Error handling](../01-spec/01-09-errors.md)). The main `NetworkErrorKind` values each function can return are as follows. Any function can return `NetworkErrorKind.Other`.

| `NetworkErrorKind` | Main functions returning it |
|---|---|
| `HostNotFound` | `Http.get`, `Http.send`, `Http.sendIn`, `Http.listen`, `Http.serve` (listening name cannot be resolved) |
| `ConnectionRefused` | `Http.get`, `Http.send`, `Http.sendIn` |
| `ConnectionReset` | `Http.get`, `Http.send`, `Http.sendIn`, `Http.respond` |
| `TimedOut` | `Http.get`, `Http.send`, `Http.sendIn` |
| `AddressInUse` | `Http.listen`, `Http.serve` |
| `InvalidHTTPData` | `Http.get`, `Http.send`, `Http.sendIn` (response is not valid HTTP) |
| `InvalidInput` | `Http.get`, `Http.send`, `Http.sendIn` (URL format, non-standard method, method-body combination, `sendIn` `Host` mismatch), `Http.listen`, `Http.serve` (address format) |
| `PermissionDenied` | `Http.listen`, `Http.serve` (OS rejected listening) |

- When server certificate verification fails on an `https` URL, `NetworkErrorKind.Other` is returned with the reason in `NetworkError.message`.
- When a `--http-proxy` connection fails, the client returns the same failure kind as a direct connection failure (`HostNotFound`, `ConnectionRefused`, `ConnectionReset`, or `TimedOut`). A non-200 proxy response, including the proxy's failure to resolve or reach the destination, and a proxy that closes the connection without responding to `CONNECT` are `NetworkErrorKind.Other`.
- When an accepted request is not valid HTTP, `Http.accept` does not return failure; the language implementation returns status 400 and waits for the next request.

[Decision] `Http.accept` classifies accept failures as follows:

| Failure | Cases | Handling in `Http.accept` |
|---|---|---|
| Per-connection failure | An accepted connection closed or failed to read before finishing the request; or the OS returned a network failure already incurred by a new connection during accept (Linux; "Built-in operations and handler tables" in [Runtime](../02-impl/02-09-runtime.md)) | Discards the connection and waits for the next request without returning failure |
| OS resource shortage | The OS rejected accept due to open file-descriptor limits (process or system) or memory/buffer shortage | Retries accept after a delay without returning failure |
| Listener failure | Any failure not matching the two above | Returns `Result.Error` |

- Backoff delay before retrying after OS resource shortage starts at 5 milliseconds on the first consecutive failure, doubles on each failure up to a 1-second cap, and resets upon a successful accept.
- Once when consecutive OS resource shortage failures begin, the language implementation writes one line explaining the reason to standard error. If the standard error buffer has no room ("Output buffering" in [Runtime](../02-impl/02-09-runtime.md)), this line is dropped without stopping accept. Rationale: This line is auxiliary information, and accept remains correct even if it cannot be written.
- While waiting to retry, other tasks continue running and interrupt requests are accepted ([Concurrency](../01-spec/01-11-concurrency.md)).

### Crates used in the implementation

[Decision] The server implements its HTTP/1.1 layer in-house on `httparse` and `mio`, integrated into the IO executor's task switching. The client calls `ureq` on IO executor worker threads, using `rustls` for TLS, `rustls-graviola` as cryptographic provider, and `rustls-platform-verifier` for certificate verification ([Library structure](03-01-library-structure.md)). On CPUs unsupported by `graviola`, `https` URLs cannot be used (CPU feature checking in "Client" above).
