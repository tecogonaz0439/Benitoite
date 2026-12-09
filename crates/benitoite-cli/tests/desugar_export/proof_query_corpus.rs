//! 応答器と formal-check が交換の文書と Lean の出力を読むときの、入れ子の深さを制限した
//! JSON 読者。容器の入れ子を明示の積み重ねで読むので、読む途中で処理系のスタックを積まない。
use serde_json::{Map, Value};

/// 構文解析器の AST の深さの上限（設計書 02-03「Nesting depth」）。値は 1,000 で `usize` に収まる。
const SYNTAX_DEPTH: usize = benitoite_core::syntax::parser::MAX_DEPTH as usize;
/// 型の深さの上限。処理系の型検査の `typeck::limits::MAX_TYPE_DEPTH`（設計書 02-03「Nesting
/// depth」の展開後の型の深さ 1,000 段）を読む。
const TYPE_DEPTH: usize = benitoite_core::typeck::MAX_TYPE_DEPTH;
/// AST の一段あたり、測った形のうちで最も多い交換の JSON の容器の段の数。`else if` の連なり
/// （`ite`・`no` のブロック・`last`・`expr`）の 4 段。束縛と文の連なり・演算・篩の述語は 2 段。
const AST_LEVEL: usize = 4;
/// 型の一段あたり、測った形のうちで最も多い容器の段の数。型構成子の適用（`tapp`・`args`・
/// 要素）の 3 段。`List` の入れ子は 2 段。
const TYPE_LEVEL: usize = 3;
/// 文書・定義・ヘッダの枠の容器の分。
const ENVELOPE: usize = 64;

/// 読む容器の入れ子の上限。
///
/// 測った形の最大から導いた値であり、全ての形の深さを証明したものではない。最も深い道は、
/// AST の入れ子を降りた先の節が持つ型（束縛の `ty` など）を型の入れ子まで降りる道と見て、
/// AST の分（一段 4 段 × 1,000）と型の分（一段 3 段 × 1,000）と枠の分を足す。超える文書は
/// 「JSON nesting exceeds … containers」の理由つきで読まない。serde_json の既定の上限 128
/// では、数十の文を持つ本体の corpus を読めない。
///
/// Lean の出力（報告・照会の索引・照会・証明書）も同じ上限で読む。証明書の深さは前提の数
/// とともに増え（束縛の連なりで束縛一つにつき 12 段）、構文の上限から導けない。
pub(crate) const MAX_DEPTH: usize = AST_LEVEL * SYNTAX_DEPTH + TYPE_LEVEL * TYPE_DEPTH + ENVELOPE;

enum Container {
    Array(Vec<Value>),
    Object(Map<String, Value>, String),
}

struct Reader<'a> {
    input: &'a [u8],
    remaining: &'a [u8],
}

impl Reader<'_> {
    fn fail(&self, reason: &str) -> String {
        let Some(offset) = self.input.len().checked_sub(self.remaining.len()) else {
            return String::from("JSON reader lost its input suffix");
        };
        format!("{reason} at byte {offset}")
    }

    fn peek(&mut self) -> Option<u8> {
        while let Some((b' ' | b'\n' | b'\r' | b'\t', tail)) = self.remaining.split_first() {
            self.remaining = tail;
        }
        self.remaining.first().copied()
    }

    fn take(&mut self, token: u8) -> bool {
        if self.peek() != Some(token) {
            return false;
        }
        match self.remaining.split_first() {
            Some((_, tail)) => {
                self.remaining = tail;
                true
            }
            None => false,
        }
    }

    fn scalar(&mut self) -> Result<Value, String> {
        // 数値・文字列・固定リテラルの字句規則は serde_json と共有する。
        if matches!(self.peek(), Some(b'[' | b'{')) {
            return Err(self.fail("expected a JSON scalar"));
        }
        let mut values = serde_json::Deserializer::from_slice(self.remaining).into_iter::<Value>();
        let value = values
            .next()
            .ok_or_else(|| self.fail("expected a JSON value"))?
            .map_err(|error| self.fail(&error.to_string()))?;
        self.remaining = self
            .remaining
            .get(values.byte_offset()..)
            .ok_or_else(|| self.fail("invalid JSON offset"))?;
        Ok(value)
    }

    fn member(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err(self.fail("expected an object member name"));
        }
        let Value::String(key) = self.scalar()? else {
            return Err(self.fail("expected an object member name"));
        };
        if !self.take(b':') {
            return Err(self.fail("expected ':' after an object member name"));
        }
        Ok(key)
    }

    fn document(&mut self) -> Result<Value, String> {
        let mut parents = Vec::new();
        'values: loop {
            let mut value = match self.peek() {
                Some(open @ (b'[' | b'{')) => {
                    if parents.len() == MAX_DEPTH {
                        return Err(
                            self.fail(&format!("JSON nesting exceeds {MAX_DEPTH} containers"))
                        );
                    }
                    self.take(open);
                    if open == b'[' {
                        if !self.take(b']') {
                            parents.push(Container::Array(Vec::new()));
                            continue;
                        }
                        Value::Array(Vec::new())
                    } else {
                        if !self.take(b'}') {
                            parents.push(Container::Object(Map::new(), self.member()?));
                            continue;
                        }
                        Value::Object(Map::new())
                    }
                }
                _ => self.scalar()?,
            };
            while let Some(parent) = parents.pop() {
                value = match parent {
                    Container::Array(mut items) => {
                        items.push(value);
                        if self.take(b',') {
                            parents.push(Container::Array(items));
                            continue 'values;
                        }
                        if !self.take(b']') {
                            return Err(self.fail("expected ',' or ']' after an array item"));
                        }
                        Value::Array(items)
                    }
                    Container::Object(mut members, key) => {
                        if members.insert(key, value).is_some() {
                            return Err(self.fail("duplicate JSON object member"));
                        }
                        if self.take(b',') {
                            parents.push(Container::Object(members, self.member()?));
                            continue 'values;
                        }
                        if !self.take(b'}') {
                            return Err(self.fail("expected ',' or '}' after an object member"));
                        }
                        Value::Object(members)
                    }
                };
            }
            return self.finish(value);
        }
    }

    fn finish(&mut self, value: Value) -> Result<Value, String> {
        if self.peek().is_some() {
            return Err(self.fail("trailing characters after JSON document"));
        }
        Ok(value)
    }
}

pub(crate) fn parse(input: &[u8]) -> Result<Value, String> {
    Reader {
        input,
        remaining: input,
    }
    .document()
}

/// 解放するときに入れ子を積み重ねで崩す値。
///
/// serde_json の値の解放と複製は入れ子の深さだけ処理系のスタックを積むので、上限の深さの
/// 文書は既定の試験のスレッドのスタックを越えうる。深い文書はこの型で持ち、複製しない。
pub(crate) struct Deep(pub(crate) Value);

impl Drop for Deep {
    fn drop(&mut self) {
        let mut pending = vec![std::mem::take(&mut self.0)];
        while let Some(value) = pending.pop() {
            match value {
                Value::Array(items) => pending.extend(items),
                Value::Object(members) => pending.extend(members.into_iter().map(|(_, v)| v)),
                Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
            }
        }
    }
}
