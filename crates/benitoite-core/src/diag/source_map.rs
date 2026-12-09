//! 仮想入力と元ソースの UTF-8 位置の対応（設計書 02-02「Position mapping for doc comments」）。

use std::ops::Range;

use super::{Diagnostic, FrameName, TraceFrame};
use crate::base::{BytePos, FileId, Span};

#[derive(Clone, Debug)]
pub struct Fragment {
    range: Range<usize>,
    span: Span,
}

impl Fragment {
    pub fn new(range: Range<usize>, span: Span) -> Self {
        Self { range, span }
    }

    fn point(&self, point: usize) -> Option<BytePos> {
        if point < self.range.start || point > self.range.end {
            return None;
        }
        if point == self.range.end {
            return Some(self.span.end);
        }
        let offset = u32::try_from(point.checked_sub(self.range.start)?).ok()?;
        Some(BytePos(self.span.start.0.checked_add(offset)?))
    }
}

/// 仮想入力の範囲を元コメントへ戻す表。対応しない合成範囲は例全体へ戻す。
#[derive(Clone, Debug)]
pub struct SourceMap {
    fragments: Vec<Fragment>,
    length: usize,
    fallback: Span,
}

impl SourceMap {
    pub fn new(fragments: Vec<Fragment>, length: usize, fallback: Span) -> Self {
        Self {
            fragments,
            length,
            fallback,
        }
    }

    /// 環境を引き継ぐ合成ヘッダの後へ本文の対応を移す。合成部は例全体を示す。
    pub fn with_prefix(&self, bytes: usize) -> Self {
        let mut mapped = self.clone();
        mapped.length = mapped.length.saturating_add(bytes);
        for fragment in &mut mapped.fragments {
            fragment.range.start = fragment.range.start.saturating_add(bytes);
            fragment.range.end = fragment.range.end.saturating_add(bytes);
        }
        mapped
    }

    /// 独立したソース表へ元ファイルを加えた後、その番号へ対応を移す。
    pub fn with_original_file(&self, file: FileId) -> Self {
        let mut mapped = self.clone();
        mapped.fallback.file = file;
        for fragment in &mut mapped.fragments {
            fragment.span.file = file;
        }
        mapped
    }

    fn point(&self, point: usize, end: bool) -> Option<BytePos> {
        let index = if end {
            self.fragments
                .partition_point(|fragment| fragment.range.start < point)
                .checked_sub(1)?
        } else {
            self.fragments
                .partition_point(|fragment| fragment.range.end <= point)
        };
        let fragment = self.fragments.get(index).or_else(|| {
            self.fragments
                .last()
                .filter(|fragment| point == self.length && point == fragment.range.end)
        })?;
        fragment.point(point)
    }

    /// 一次・補助位置を元ソースへ戻す。別のファイルの位置はそのまま保つ。
    pub fn map_span(&self, virtual_file: FileId, span: Span) -> Span {
        match self.map_span_checked(virtual_file, span) {
            Some(mapped) => mapped,
            None => self.fallback,
        }
    }

    /// 確認の出どころを元の一節にまとめないため、不正な位置は失敗として返す
    /// （設計書 06-04「Doc examples」）。
    pub fn map_span_checked(&self, virtual_file: FileId, span: Span) -> Option<Span> {
        if span.file != virtual_file {
            return Some(span);
        }
        let start = usize::try_from(span.start.0).ok()?;
        let end = usize::try_from(span.end.0).ok()?;
        if start > end || end > self.length {
            return None;
        }
        Some(Span {
            file: self.fallback.file,
            start: self.point(start, false)?,
            end: self.point(end, start != end)?,
        })
    }

    pub fn range(&self, range: Range<usize>) -> Span {
        // 正規化した本文にも専用の番号を必要とせず、同じ表を使う。
        self.map_span(
            self.fallback.file,
            Span {
                file: self.fallback.file,
                start: BytePos(u32::try_from(range.start).unwrap_or(u32::MAX)),
                end: BytePos(u32::try_from(range.end).unwrap_or(u32::MAX)),
            },
        )
    }

    pub fn slice(&self, range: Range<usize>, fallback: Span) -> Self {
        let mut fragments = Vec::new();
        for fragment in &self.fragments {
            let start = range.start.max(fragment.range.start);
            let end = range.end.min(fragment.range.end);
            if start > end || (start == end && !fragment.range.is_empty()) {
                continue;
            }
            let Some(start_pos) = fragment.point(start) else {
                continue;
            };
            let Some(end_pos) = fragment.point(end) else {
                continue;
            };
            let span = Span {
                file: fragment.span.file,
                start: start_pos,
                end: end_pos,
            };
            fragments.push(Fragment {
                range: start.saturating_sub(range.start)..end.saturating_sub(range.start),
                span,
            });
        }
        Self {
            fragments,
            length: range.end.saturating_sub(range.start),
            fallback,
        }
    }

    /// 診断の位置をまとめて戻す。コメントを壊す可能性のある自動編集は説明だけを保つ。
    pub fn map_diagnostic(&self, virtual_file: FileId, diagnostic: &mut Diagnostic) {
        if let Some(label) = &mut diagnostic.primary {
            label.span = self.map_span(virtual_file, label.span);
        }
        for label in &mut diagnostic.secondary {
            label.span = self.map_span(virtual_file, label.span);
        }
        for help in &mut diagnostic.helps {
            if help.edits.iter().any(|edit| edit.span.file == virtual_file) {
                // 複数編集の一部分だけを出すと修正の意味が変わるため、案全体を説明に戻す。
                help.edits.clear();
            }
        }
        if let Some(trace) = &mut diagnostic.trace {
            for frame in &mut trace.frames {
                self.map_frame(virtual_file, frame);
            }
        }
        for frame in &mut diagnostic.task_origins {
            self.map_frame(virtual_file, frame);
        }
        for waiting in &mut diagnostic.waiting {
            self.map_frame(virtual_file, &mut waiting.task);
            waiting.location = waiting
                .location
                .map(|span| self.map_span(virtual_file, span));
        }
    }

    fn map_frame(&self, virtual_file: FileId, frame: &mut TraceFrame) {
        match &mut frame.name {
            FrameName::Lambda(span)
            | FrameName::Handle(span)
            | FrameName::Lazy(span)
            | FrameName::Case { span, .. } => *span = self.map_span(virtual_file, *span),
            FrameName::Named(_) => {}
        }
        frame.call_site = frame
            .call_site
            .map(|span| self.map_span(virtual_file, span));
    }
}
