//! docの本文・仮想入力と元ソースのUTF-8位置の対応
//! （設計書 02-02「Position mapping for doc comments」、07-04「Correspondence with 01-12」）。

use benitoite_core::base::{BytePos, Span};
use benitoite_core::diag::source_map::{Fragment, SourceMap};
use benitoite_core::diag::{DiagBuilder, DiagCode, Diagnostic};
use benitoite_core::syntax::ast::{DocComment, Item, Module};

use super::{Expectation, Format, blocks, example};

/// 独立した仮想モジュールへそのまま渡せる例。importや宣言を暗黙に補わない。
#[derive(Clone, Debug)]
pub struct DocExample {
    pub source: String,
    pub expectation: Expectation,
    /// フェンスと期待を含む、元ソースの例全体。
    pub span: Span,
    pub source_map: SourceMap,
}

/// 同じ発見一覧を後の検査・実行・報告へ渡すための読み取り結果。
#[derive(Clone, Debug, Default)]
pub struct Extraction {
    pub examples: Vec<DocExample>,
    pub ignored_blocks: usize,
}

fn normalized(doc: &DocComment) -> (String, SourceMap) {
    let mut text = String::new();
    let mut fragments = Vec::new();
    for (index, line) in doc.lines.iter().enumerate() {
        let raw = doc.text.get(line.text.clone()).unwrap_or_default();
        let body = raw.strip_prefix(' ').unwrap_or(raw);
        let skipped = u32::from(raw.starts_with(' '));
        let start = text.len();
        text.push_str(body);
        fragments.push(Fragment::new(
            start..text.len(),
            Span {
                start: BytePos(line.content.start.0.saturating_add(skipped)),
                ..line.content
            },
        ));
        if index.saturating_add(1) < doc.lines.len() {
            let start = text.len();
            text.push('\n');
            fragments.push(Fragment::new(
                start..text.len(),
                Span {
                    start: line.content.end,
                    end: line.span.end,
                    file: line.span.file,
                },
            ));
        }
    }
    let length = text.len();
    (text, SourceMap::new(fragments, length, doc.span))
}

/// 一つのコメントを明示的に実行用として抽出する。通常の構文解析からは呼ばない。
pub fn extract_comment(doc: &DocComment) -> Result<Extraction, Vec<Diagnostic>> {
    let (text, source_map) = normalized(doc);
    let diagnostic = |error: super::ExtractError| {
        vec![
            DiagBuilder::new(DiagCode::E0260)
                .arg("reason", error.reason)
                .primary(source_map.range(error.range))
                .help("syntax")
                .build(),
        ]
    };
    let blocks = blocks(&text).map_err(diagnostic)?;
    let mut extraction = Extraction::default();
    let mut index = 0_usize;
    while index < blocks.len() {
        match example(&blocks, index, Format::Comment).map_err(diagnostic)? {
            Some((example, next)) => {
                let span = source_map.range(example.range);
                extraction.examples.push(DocExample {
                    source: example.source,
                    expectation: example.expectation,
                    span,
                    source_map: source_map.slice(example.content, span),
                });
                index = next;
            }
            None => {
                extraction.ignored_blocks = extraction.ignored_blocks.saturating_add(1);
                index = index.saturating_add(1);
            }
        }
    }
    Ok(extraction)
}

/// モジュール・公開/非公開の宣言・構成子・欄・メソッド・操作のdocを元位置順に集める。
/// import先は辿らず、抽出はこの入口を呼んだときだけ行う。
pub fn extract(module: &Module) -> Result<Extraction, Vec<Diagnostic>> {
    let mut docs = Vec::new();
    docs.extend(module.doc.iter());
    for decl in &module.decls {
        docs.extend(decl.doc.iter());
        match &decl.item {
            Item::Data(data) => {
                for variant in &data.variants {
                    docs.extend(variant.doc.iter());
                }
            }
            Item::Record(record) => {
                for field in &record.fields {
                    docs.extend(field.doc.iter());
                }
            }
            Item::Trait(class) => {
                for method in &class.methods {
                    docs.extend(method.doc.iter());
                }
            }
            Item::Impl(implementation) => {
                for function in &implementation.fns {
                    docs.extend(function.doc.iter());
                }
            }
            Item::Effect(effect) => {
                for operation in &effect.ops {
                    docs.extend(operation.doc.iter());
                }
            }
            Item::Fn(_)
            | Item::Const(_)
            | Item::Alias(_)
            | Item::ExternalType(_)
            | Item::Error(_) => {}
        }
    }
    docs.sort_by_key(|doc| doc.span.start.0);
    let mut extraction = Extraction::default();
    let mut diagnostics = Vec::new();
    for doc in docs {
        match extract_comment(doc) {
            Ok(mut found) => {
                extraction.examples.append(&mut found.examples);
                extraction.ignored_blocks = extraction
                    .ignored_blocks
                    .saturating_add(found.ignored_blocks);
            }
            Err(mut errors) => diagnostics.append(&mut errors),
        }
    }
    if diagnostics.is_empty() {
        Ok(extraction)
    } else {
        Err(diagnostics)
    }
}
