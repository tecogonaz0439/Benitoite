//! File・HTTP の既存の実行境界から、資源の比較用の記録を書き出す。

#![allow(clippy::panic, clippy::unwrap_used)]

use std::path::PathBuf;

use serde_json::{Value, json};

use super::resources::{ResourceState, ResourceTable};
use crate::runtime::heap::ResourceId;
use crate::runtime::{ResourceKind, RuntimeError, Stop};

#[doc(hidden)]
pub struct Trace {
    ids: Vec<ResourceId>,
    initial: Vec<Value>,
    rows: Vec<Value>,
}

#[doc(hidden)]
pub struct Call<'a> {
    pub key: &'a str,
    pub kind: &'a str,
    pub id: ResourceId,
    pub argument: &'a str,
    pub before: Value,
    pub after: Value,
    pub result: Value,
    pub event: Event,
    pub targets: &'a [&'a str],
}

#[doc(hidden)]
pub enum Event {
    Io,
    Release,
    None,
}

impl Event {
    #[doc(hidden)]
    pub fn explicit_close(is_closed: bool) -> Self {
        if is_closed { Self::Release } else { Self::None }
    }

    #[doc(hidden)]
    pub fn automatic(was_closed: bool, is_closed: bool) -> Self {
        if !was_closed && is_closed {
            Self::Release
        } else {
            Self::None
        }
    }
}

impl Trace {
    #[doc(hidden)]
    pub fn new() -> Self {
        Self {
            ids: Vec::new(),
            initial: Vec::new(),
            rows: Vec::new(),
        }
    }

    #[doc(hidden)]
    pub fn issue(&mut self, id: ResourceId) -> usize {
        assert!(!self.ids.contains(&id));
        let issued = self.ids.len();
        self.ids.push(id);
        issued
    }

    #[doc(hidden)]
    pub fn seed(&mut self, id: ResourceId, state: Value) {
        assert!(self.rows.is_empty());
        assert!(!state.is_null());
        let issued = self.issue(id);
        assert_eq!(issued, self.initial.len());
        self.initial.push(state);
    }

    #[doc(hidden)]
    pub fn record(&mut self, call: Call<'_>) {
        let id = self.ids.iter().position(|&id| id == call.id).unwrap();
        let event = match call.event {
            Event::Io => "io",
            Event::Release => "release",
            Event::None => "none",
        };
        let closed = |state: &Value| state.get("closed").and_then(Value::as_bool).unwrap();
        let is_closed = closed(&call.after);
        let release_started = !call.before.is_null() && !closed(&call.before) && is_closed;
        self.rows.push(json!({
            "seq": self.rows.len(), "key": call.key, "kind": call.kind, "id": id,
            "argument": call.argument, "before": call.before, "after": call.after,
            "result": call.result, "event": event, "targets": call.targets,
            "releaseStarted": release_started,
        }));
    }

    #[doc(hidden)]
    pub fn write(self, name: &str) {
        assert!(!self.rows.is_empty());
        if let Some(directory) = std::env::var_os("BENITOITE_RESOURCE_TRACE_DIR") {
            let directory = PathBuf::from(directory);
            assert!(directory.is_dir());
            let trace = json!({
                "version": "resource-trace-v1", "case": name,
                "initial": self.initial, "rows": self.rows,
            });
            std::fs::write(directory.join(format!("{name}.json")), trace.to_string()).unwrap();
        }
    }
}

#[doc(hidden)]
pub fn closed(table: &ResourceTable, id: ResourceId) -> bool {
    match table.state(id) {
        Some(ResourceState::Open) => false,
        Some(ResourceState::Released) => true,
        state => panic!("resource at a call boundary: {state:?}"),
    }
}

#[doc(hidden)]
pub fn snapshot(
    kind: &str,
    closed: bool,
    failure: Option<&str>,
    request: Value,
    responded: bool,
    path: Option<&str>,
) -> Value {
    json!({
        "kind": kind, "closed": closed, "failure": failure,
        "request": request, "responded": responded, "path": path,
    })
}

#[doc(hidden)]
pub fn result(tag: &str, detail: Value) -> Value {
    json!({ "tag": tag, "detail": detail })
}

#[doc(hidden)]
pub fn stop(stop: Stop) -> Value {
    let detail = match stop {
        Stop::Runtime(RuntimeError::ResponseSentTwice) => "responseSentTwice",
        Stop::Runtime(RuntimeError::ReleasedResourceUsed {
            kind: ResourceKind::HttpExchange,
        }) => "releasedExchangeUsed",
        other @ (Stop::Runtime(_) | Stop::Resource(_) | Stop::Internal(_)) => {
            panic!("unrepresentable stop: {other:?}")
        }
    };
    result("stop", json!(detail))
}
