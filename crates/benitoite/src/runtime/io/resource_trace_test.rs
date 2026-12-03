//! File・HTTP の既存の実行境界から、資源の比較用の記録を書き出す。

#![allow(clippy::panic, clippy::unwrap_used)]

use std::path::PathBuf;

use serde_json::{Value, json};

use super::resources::{ResourceState, ResourceTable};
use crate::runtime::heap::ResourceId;
use crate::runtime::{ResourceKind, RuntimeError, Stop};

pub(crate) struct Trace {
    ids: Vec<ResourceId>,
    initial: Vec<Value>,
    rows: Vec<Value>,
}

pub(crate) struct Call<'a> {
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

pub(crate) enum Event {
    Io,
    Release,
    None,
}

impl Event {
    pub(crate) fn explicit_close(is_closed: bool) -> Self {
        if is_closed { Self::Release } else { Self::None }
    }

    pub(crate) fn automatic(was_closed: bool, is_closed: bool) -> Self {
        if !was_closed && is_closed {
            Self::Release
        } else {
            Self::None
        }
    }
}

impl Trace {
    pub(crate) fn new() -> Self {
        Self {
            ids: Vec::new(),
            initial: Vec::new(),
            rows: Vec::new(),
        }
    }

    pub(crate) fn issue(&mut self, id: ResourceId) -> usize {
        assert!(!self.ids.contains(&id));
        let issued = self.ids.len();
        self.ids.push(id);
        issued
    }

    pub(crate) fn seed(&mut self, id: ResourceId, state: Value) {
        assert!(self.rows.is_empty());
        assert!(!state.is_null());
        let issued = self.issue(id);
        assert_eq!(issued, self.initial.len());
        self.initial.push(state);
    }

    pub(crate) fn record(&mut self, call: Call<'_>) {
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

    pub(crate) fn write(self, name: &str) {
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

pub(crate) fn closed(table: &ResourceTable, id: ResourceId) -> bool {
    match table.state(id) {
        Some(ResourceState::Open) => false,
        Some(ResourceState::Released) => true,
        state => panic!("resource at a call boundary: {state:?}"),
    }
}

pub(crate) fn snapshot(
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

pub(crate) fn result(tag: &str, detail: Value) -> Value {
    json!({ "tag": tag, "detail": detail })
}

pub(crate) fn stop(stop: Stop) -> Value {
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
