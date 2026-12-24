//! 組み込みの関数の型付きの形（設計書 02-08「Calling built-in functions」、02-09「Built-in operations and handler tables」）。
//! 実装者は `builtin!` で名前と型の付いた引数を受け取る関数を書き、内部の共通の形（`RawFn`）を直接書かない。

use std::any::Any;
use std::ffi::OsString;
use std::fmt::Debug;
use std::io::BufRead;
use std::ops::{Deref, DerefMut};
use std::path::Path;

use crate::runtime::heap::{BytesArg, NoGcCtx, ResourceId, StrArg, Value, ValueCtx};
use crate::runtime::{ResourceKind, Stop, Stream};
use crate::vm::{InstrRef, TaskId};

pub use benitoite_core::builtin_catalog::Capability;

// ---- 応答と待つ理由 ---------------------------------------------------------

/// 出力の待ちの種類（02-09「Output buffering」）。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OutputWaitKind {
    /// 転送していない量の上限（容量が空くのを待つ）
    Capacity,
    /// その時点までの転送の完了
    Flush,
}

/// イベントループで待つ準備の種類。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Interest {
    Readable,
    Writable,
}

/// `io` の関数が返せる待つ理由。
#[derive(Debug)]
pub enum IoWait {
    Worker(WorkerWait),
    /// `Clock.sleep`。0 のときは待たずに戻ることを呼び出し側が決める
    Sleep {
        millis: u64,
    },
    Readiness {
        resource: ResourceId,
        interest: Interest,
    },
    Output {
        stream: Stream,
        kind: OutputWaitKind,
    },
}

/// タスクの終わりを待つ先。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TaskEndTarget {
    /// `Task.await`
    Await(TaskId),
    /// `TaskGroup` の解放（子のタスクの終わり）
    TaskGroupRelease(ResourceId),
}

/// `state` の関数が返せる待つ理由。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StateWait {
    TaskEnd(TaskEndTarget),
    /// 貸しているリソースの返却か、ブロックする解放の完了
    Resource(ResourceId),
}

/// close の関数が解放を始めた結果（設計書 02-09「Resource tracking」）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CloseStep {
    /// 解放を終えた。失敗したときは理由の文字列を持つ
    Done(Option<String>),
    /// 待つ。待つ理由を持つ（`begin_release` が返すものと同じ）
    Wait(StateWait),
}

/// タスクの起動の待ち方（02-08「Spawning and awaiting tasks」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpawnMode {
    All,
    AllOk,
    Race,
    /// 期限のミリ秒（0 以下を 0 に直した値）
    WithTimeout {
        millis: u64,
    },
    /// `TaskGroup.spawn`。起動したタスクを待たずに `Task` の値を結果とする
    GroupSpawn {
        group: ResourceId,
    },
}

/// タスクの起動の応答。
#[derive(Debug)]
pub struct Spawn<'e> {
    /// 引数なしで呼ぶ関数の値の並び
    pub funcs: Vec<Value<'e>>,
    pub mode: SpawnMode,
}

/// `Process.exit` の終了状態。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ExitStatus(pub u8);

/// `state` の関数の応答。
#[derive(Debug)]
pub enum StateReply<'e> {
    Done(Value<'e>),
    Wait(StateWait),
    SpawnTasks(Spawn<'e>),
}

/// `io` の関数の応答（02-09: ハンドラ表の関数が返すのは、完了・待つ・終了のどれか）。
#[derive(Debug)]
pub enum IoReply<'e> {
    Done(Value<'e>),
    Wait(IoWait),
    Exit(ExitStatus),
}

/// 待つ理由（内部の共通の形）。
#[derive(Debug)]
pub enum WaitRequest {
    Io(IoWait),
    State(StateWait),
}

/// 応答（内部の共通の形。設計書 02-08「Calling built-in functions」）。
#[derive(Debug)]
pub enum Reply<'e> {
    Done(Value<'e>),
    Wait(WaitRequest),
    SpawnTasks(Spawn<'e>),
    Exit(ExitStatus),
}

impl<'e> From<StateReply<'e>> for Reply<'e> {
    fn from(r: StateReply<'e>) -> Reply<'e> {
        match r {
            StateReply::Done(v) => Reply::Done(v),
            StateReply::Wait(w) => Reply::Wait(WaitRequest::State(w)),
            StateReply::SpawnTasks(s) => Reply::SpawnTasks(s),
        }
    }
}

impl<'e> From<IoReply<'e>> for Reply<'e> {
    fn from(r: IoReply<'e>) -> Reply<'e> {
        match r {
            IoReply::Done(v) => Reply::Done(v),
            IoReply::Wait(w) => Reply::Wait(WaitRequest::Io(w)),
            IoReply::Exit(s) => Reply::Exit(s),
        }
    }
}

// ---- 作業用のスレッドの仕事 -------------------------------------------------

/// リソースの OS の資源（ファイル、ソケットなど）。作業用のスレッドに貸すので `Send` にする。
/// 言語の値を持たない。
pub trait OsResource: Send + Debug + Any {
    /// 具体的な型で操作するために、`Any` として借りる。
    fn as_any_mut(&mut self) -> &mut dyn Any;
    /// 解放の処理（02-09「Resource tracking」のリソースの型ごとの解放）。作業用のスレッドで呼ぶ。
    /// 失敗は理由の文字列で返す。
    fn release(self: Box<Self>) -> Result<(), String>;
}

/// 仕事に貸すものの指定。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lend {
    Nothing,
    Resource(ResourceId),
    /// 実行ごとの状態の標準入力の読み手
    Stdin,
}

/// 作業用のスレッドで、仕事が借りたもの。
pub enum Lent<'a> {
    Nothing,
    Resource(&'a mut dyn OsResource),
    Stdin(&'a mut dyn BufRead),
}

/// 完了を言語の値に変える処理。環境を捕えない `fn` ポインタである（設計書 02-08「Calling built-in functions」）。
/// `args` は、待った組み込みの関数の呼び出しの引数（レジスタから読み直したもの）。
pub type CompleteFn<O> =
    for<'c, 'e> fn(&mut IoCtx<'c, 'e>, O, &[Value<'e>]) -> Result<Value<'e>, Stop>;

trait ErasedDone: Send {
    fn complete<'c, 'e>(
        self: Box<Self>,
        ctx: &mut IoCtx<'c, 'e>,
        args: &[Value<'e>],
    ) -> Result<Value<'e>, Stop>;
}

struct Pending<O> {
    output: O,
    complete: CompleteFn<O>,
}

impl<O: Send> ErasedDone for Pending<O> {
    fn complete<'c, 'e>(
        self: Box<Self>,
        ctx: &mut IoCtx<'c, 'e>,
        args: &[Value<'e>],
    ) -> Result<Value<'e>, Stop> {
        (self.complete)(ctx, self.output, args)
    }
}

type ErasedJob = Box<dyn for<'a> FnOnce(Lent<'a>) -> Box<dyn ErasedDone> + Send>;

/// 作業用のスレッドの仕事と、完了の処理の組。
pub struct WorkerWait {
    job: ErasedJob,
    lend: Lend,
    after_output_flush: bool,
}

impl Debug for WorkerWait {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WorkerWait")
            .field("lend", &self.lend)
            .field("after_output_flush", &self.after_output_flush)
            .finish_non_exhaustive()
    }
}

impl WorkerWait {
    /// 仕事 `job`（作業用のスレッドで一度だけ呼ぶ）と、完了の処理 `complete` を組にする。
    pub fn new<O: Send + 'static>(
        lend: Lend,
        job: impl for<'a> FnOnce(Lent<'a>) -> O + Send + 'static,
        complete: CompleteFn<O>,
    ) -> WorkerWait {
        WorkerWait {
            job: Box::new(move |lent| {
                let output = job(lent);
                let done: Box<dyn ErasedDone> = Box::new(Pending { output, complete });
                done
            }),
            lend,
            after_output_flush: false,
        }
    }

    /// 出力の転送の完了を待ってから仕事を始める（標準入力の読み取り、`Process.runAttached`）。
    pub fn after_output_flush(mut self) -> WorkerWait {
        self.after_output_flush = true;
        self
    }

    pub fn lend(&self) -> Lend {
        self.lend
    }

    pub fn needs_output_flush(&self) -> bool {
        self.after_output_flush
    }

    /// 仕事を実行する（作業用のスレッド、またはテスト用の実装では VM のスレッド。設計書 07-03「Ordered scheduler and virtual time (first release)」）。
    pub fn run(self, lent: Lent<'_>) -> WorkerDone {
        WorkerDone {
            done: (self.job)(lent),
        }
    }
}

/// 実行を終えた仕事。VM のスレッドへ送り、完了の処理を呼ぶ。
pub struct WorkerDone {
    done: Box<dyn ErasedDone>,
}

impl Debug for WorkerDone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WorkerDone").finish_non_exhaustive()
    }
}

impl WorkerDone {
    /// 完了の処理を呼び、結果の値を作る（VM のスレッド）。
    pub fn complete<'c, 'e>(
        self,
        ctx: &mut IoCtx<'c, 'e>,
        args: &[Value<'e>],
    ) -> Result<Value<'e>, Stop> {
        self.done.complete(ctx, args)
    }
}

// ---- ランタイムの口 ---------------------------------------------------------

/// `io` の関数が使うランタイムの口（設計書 02-09「Per-run state」）。
pub trait IoServices {
    /// 実行ごとに固定した基準（設計書 02-09「Fixing path bases and preparing execution」）。環境を読み直さず、実行の入力を返す。
    fn path_env(&self) -> &benitoite_core::types::scope::expr::PathEnv;
    /// 出力のバッファに書く（02-09「Output buffering」）。受け付けたら `None`、転送していない量の上限で
    /// 受け付けられなければ、書き込みを預けたうえで待つ理由を返す。書き出しの失敗が記録されていれば、
    /// 書き込みの失敗の実行時エラーを返す。
    fn write_output(&mut self, stream: Stream, text: &str) -> Result<Option<IoWait>, Stop>;
    /// コマンドライン引数（`Process.arguments`）
    fn arguments(&self) -> &[String];
    fn script_directory(&self) -> &Path;
    /// 基準のディレクトリ（02-09「Per-run state」）
    fn working_directory(&self) -> &Path;
    fn environment_variable(&self, name: &str) -> Option<OsString>;
    /// UTC の 1970-01-01 からのミリ秒（`Clock.now`）。値は差し替えられる時計の部品が決める
    /// （設計書 02-09「Per-run state」）。
    fn now_millis(&self) -> i64;
    /// 地方時の UTC からの差（分）
    fn local_offset_minutes(&self) -> i32;
    /// 実行を始めてからの単調な時計のミリ秒（`Clock.monotonicMilliseconds`）
    fn monotonic_millis(&self) -> i64;
    /// 隠れた乱数の生成器から次の 64 ビットを得る（`Random.Generate`）
    fn random_u64(&mut self) -> u64;
    /// 開いたリソースを表に加える（02-09「Resource tracking」）。完了の処理から呼ぶ
    fn register_resource(
        &mut self,
        kind: ResourceKind,
        handle: Box<dyn OsResource>,
        opened_at: Option<InstrRef>,
    ) -> ResourceId;
    /// 実行ごとの状態のうちランタイムが持つものと、リソースの表を借りる（設計書 02-09「Per-run state」）。
    /// `IoView` は `Some` を返す。参照インタプリタとテスト用の実装は既定の `None` のままとし、
    /// この口を使う組み込みの関数は `None` のとき `Stop::Internal` を返す。
    fn runtime_view(&mut self) -> Option<crate::runtime::io::services::IoView<'_>> {
        None
    }
}

/// `Task.await` の結果。
#[derive(Debug)]
pub enum TaskPoll<'e> {
    Done(Value<'e>),
    /// まだ終わっていない。この番号の終わりを待つ
    Pending(TaskId),
}

/// `state` の関数が使うランタイムの口。VM が実装する（設計書 02-08「Calling built-in functions」）。
pub trait StateServices {
    /// `Task` の値のタスクが終わっていれば結果を返す。
    fn task_poll<'e>(&mut self, ctx: &NoGcCtx<'e>, task: Value<'e>) -> Result<TaskPoll<'e>, Stop>;
    /// 空の `TaskGroup` をリソースの表に加える。
    fn open_task_group(&mut self, opened_at: Option<InstrRef>) -> ResourceId;
    /// リソースの解放を始める（02-08「Resource release frames」）。すぐに終われば `None`、待つなら待つ理由を返す。
    /// 解放の失敗は、リソースの型の規則に従って `Stop` にするか無視する。
    fn begin_release(&mut self, resource: ResourceId) -> Result<Option<StateWait>, Stop>;
    /// リソースの表を借りる（設計書 03-09「Server connections and reading requests」）。VM の実装だけが `Some` を返す。
    fn resource_table(&mut self) -> Option<&mut crate::runtime::io::resources::ResourceTable> {
        None
    }
    /// close の関数が解放を始める（設計書 02-09「Resource tracking」）。すぐに終われば `CloseStep::Done`、待つなら `CloseStep::Wait` を返す。
    /// 解放の失敗は `Stop` にも捨てもせず、理由の文字列を `CloseStep::Done(Some(..))` で返す。待った後にもう一度
    /// 呼ばれたときは、記録した解放の失敗を一度だけ取り出して返す。既定の本体は `begin_release` に委ね、失敗の理由を
    /// 返さない。VM の側の実装が上書きする。
    fn begin_close(&mut self, resource: ResourceId) -> Result<CloseStep, Stop> {
        Ok(match self.begin_release(resource)? {
            None => CloseStep::Done(None),
            Some(wait) => CloseStep::Wait(wait),
        })
    }
}

// ---- 文脈 -----------------------------------------------------------------

/// 一つの呼び出しで範囲付きの組込みが受け取る範囲の個数の上限。標準の署名の範囲の列は
/// 高々二つ（単一の対象、または被覆の外と内）なので、余裕を持たせた固定の大きさで足りる。
pub const MAX_CALL_RANGES: usize = 4;

/// 使わない枠を埋める値。読まれない（`RangeRefs::as_slice` は長さまでしか返さない）。
static UNUSED_RANGE: benitoite_core::types::scope::expr::RangeExpr =
    benitoite_core::types::scope::expr::RangeExpr::Secrets;

/// 一つの呼び出しの確定した範囲の列を、プログラムの表の借用として持つ。呼び出しごとに
/// 範囲の式（パスの要素の文字列を含む）を複製せず、確保もしない（設計書 07-02「Performance gate」）。
#[derive(Clone, Copy)]
pub struct RangeRefs<'a> {
    refs: [&'a benitoite_core::types::scope::expr::RangeExpr; MAX_CALL_RANGES],
    len: usize,
}

impl<'a> RangeRefs<'a> {
    pub fn new() -> RangeRefs<'a> {
        RangeRefs {
            refs: [&UNUSED_RANGE; MAX_CALL_RANGES],
            len: 0,
        }
    }

    /// 範囲を一つ足す。上限を超えるのは処理系の不具合である。
    pub fn push(
        &mut self,
        range: &'a benitoite_core::types::scope::expr::RangeExpr,
    ) -> Result<(), Stop> {
        let slot = self
            .refs
            .get_mut(self.len)
            .ok_or_else(|| Stop::Internal(String::from("too many call ranges")))?;
        *slot = range;
        self.len = self
            .len
            .checked_add(1)
            .ok_or_else(|| Stop::Internal(String::from("too many call ranges")))?;
        Ok(())
    }

    /// 持ち主のある範囲の列から作る（試験と、範囲を値として持つ経路）。
    pub fn of(
        ranges: &'a [benitoite_core::types::scope::expr::RangeExpr],
    ) -> Result<RangeRefs<'a>, Stop> {
        let mut out = RangeRefs::new();
        for range in ranges {
            out.push(range)?;
        }
        Ok(out)
    }

    pub fn as_slice(&self) -> &[&'a benitoite_core::types::scope::expr::RangeExpr] {
        self.refs.get(..self.len).unwrap_or_default()
    }
}

impl Default for RangeRefs<'_> {
    fn default() -> Self {
        RangeRefs::new()
    }
}

/// VM が組み込みの関数を呼ぶときに作る文脈（内部の共通の形）。
pub struct CallCtx<'c, 'e> {
    heap: &'c mut NoGcCtx<'e>,
    io: Option<&'c mut dyn IoServices>,
    state: Option<&'c mut dyn StateServices>,
    site: Option<InstrRef>,
    ranges: &'c [&'c benitoite_core::types::scope::expr::RangeExpr],
    refine: Option<&'c benitoite_core::types::check_plan::RefineCheckPlan>,
    hidden_values: &'c [Value<'e>],
}

impl<'c, 'e> CallCtx<'c, 'e> {
    /// VM が作る。`site` は組み込みの関数を呼んだ命令（リソースを開いた位置の記録に使う）。
    pub fn new(
        heap: &'c mut NoGcCtx<'e>,
        io: Option<&'c mut dyn IoServices>,
        state: Option<&'c mut dyn StateServices>,
        site: Option<InstrRef>,
    ) -> CallCtx<'c, 'e> {
        CallCtx {
            heap,
            io,
            state,
            site,
            ranges: &[],
            refine: None,
            hidden_values: &[],
        }
    }

    /// 型検査と検証器が受理した範囲の列を、そのまま実行本体へ渡す。
    pub fn with_ranges(
        mut self,
        ranges: &'c [&'c benitoite_core::types::scope::expr::RangeExpr],
    ) -> Self {
        self.ranges = ranges;
        self
    }

    /// VM が計画と範囲値の後ろの環境値を渡す。
    #[doc(hidden)]
    pub fn with_refinement(
        mut self,
        plan: Option<&'c benitoite_core::types::check_plan::RefineCheckPlan>,
        values: &'c [Value<'e>],
    ) -> Self {
        self.refine = plan;
        self.hidden_values = values;
        self
    }

    #[doc(hidden)]
    pub fn pure_ctx(&mut self) -> PureCtx<'_, 'e> {
        PureCtx {
            values: &mut *self.heap,
            ranges: self.ranges,
            refine: self.refine,
            hidden_values: self.hidden_values,
        }
    }

    #[doc(hidden)]
    pub fn io_ctx(&mut self) -> Result<IoCtx<'_, 'e>, Stop> {
        match self.io.as_deref_mut() {
            Some(services) => Ok(IoCtx {
                values: &mut *self.heap,
                services,
                site: self.site,
                ranges: self.ranges,
            }),
            None => Err(Stop::Internal(String::from(
                "io builtin called without io services",
            ))),
        }
    }

    #[doc(hidden)]
    pub fn state_ctx(&'c mut self) -> Result<StateCtx<'c, 'e>, Stop> {
        match self.state.as_deref_mut() {
            Some(services) => Ok(StateCtx {
                heap: self.heap,
                services,
                site: self.site,
            }),
            None => Err(Stop::Internal(String::from(
                "state builtin called without state services",
            ))),
        }
    }
}

/// `pure` の関数の文脈。作った後に変わらない値の確保と読み出しだけができる。
/// 確保の関数は `&mut self` を取るので、文脈を可変で借りて持ち、写せない。
pub struct PureCtx<'c, 'e> {
    values: &'c mut ValueCtx<'e>,
    ranges: &'c [&'c benitoite_core::types::scope::expr::RangeExpr],
    refine: Option<&'c benitoite_core::types::check_plan::RefineCheckPlan>,
    hidden_values: &'c [Value<'e>],
}

impl<'c, 'e> PureCtx<'c, 'e> {
    /// 同じ呼び出しの中で文脈を短く借り直す。値の文脈を可変で借りるので写せず、
    /// 文脈を値で受ける関数を続けて呼ぶときに使う。
    ///
    /// 借り直した二つを同時に使う:
    ///
    /// ```rust,compile_fail
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig, Value};
    /// use benitoite_vm::vm::builtin_iface::CallCtx;
    /// let mut heap = Heap::new(HeapConfig::default());
    /// heap.epoch(|ctx| {
    ///     let mut call = CallCtx::new(ctx, None, None, None);
    ///     let mut pure = call.pure_ctx();
    ///     let a = pure.reborrow();
    ///     let b = pure.reborrow(); // a が pure を可変で借りている
    ///     let _ = (a.str(Value::Unit), b.str(Value::Unit));
    /// });
    /// ```
    ///
    /// 順に借り直す:
    ///
    /// ```rust
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig, Value};
    /// use benitoite_vm::vm::builtin_iface::CallCtx;
    /// let mut heap = Heap::new(HeapConfig::default());
    /// heap.epoch(|ctx| {
    ///     let mut call = CallCtx::new(ctx, None, None, None);
    ///     let mut pure = call.pure_ctx();
    ///     let text = pure.reborrow().alloc_str("abc", "test").unwrap();
    ///     let again = pure.reborrow();
    ///     assert_eq!(again.str(text), Some("abc"));
    /// });
    /// ```
    pub fn reborrow(&mut self) -> PureCtx<'_, 'e> {
        PureCtx {
            values: &mut *self.values,
            ranges: self.ranges,
            refine: self.refine,
            hidden_values: self.hidden_values,
        }
    }

    /// 消去前の型から保存した、この呼び出しの検査の計画。
    pub fn refine_plan(&self) -> Option<&'c benitoite_core::types::check_plan::RefineCheckPlan> {
        self.refine
    }

    /// 隠れた範囲値に続く、検査の環境値。
    pub fn hidden_values(&self) -> &'c [Value<'e>] {
        self.hidden_values
    }

    /// 値の文脈を共有で借りる。確保の前に借用を終える（中身を持ち続けるときは `ValueCtx::str_arg`）。
    pub fn values(&self) -> &ValueCtx<'e> {
        self.values
    }

    /// この呼び出しの確定した範囲の列。範囲変数は含まない。
    pub fn ranges(&self) -> &'c [&'c benitoite_core::types::scope::expr::RangeExpr] {
        self.ranges
    }
}

impl<'c, 'e> Deref for PureCtx<'c, 'e> {
    type Target = ValueCtx<'e>;

    fn deref(&self) -> &ValueCtx<'e> {
        self.values
    }
}

impl<'c, 'e> DerefMut for PureCtx<'c, 'e> {
    fn deref_mut(&mut self) -> &mut ValueCtx<'e> {
        self.values
    }
}

/// `io` の関数と完了の処理の文脈。
pub struct IoCtx<'c, 'e> {
    values: &'c mut ValueCtx<'e>,
    services: &'c mut dyn IoServices,
    site: Option<InstrRef>,
    ranges: &'c [&'c benitoite_core::types::scope::expr::RangeExpr],
}

impl<'c, 'e> IoCtx<'c, 'e> {
    /// この呼び出しの確定した範囲の列。範囲変数は含まない。
    pub fn ranges(&self) -> &'c [&'c benitoite_core::types::scope::expr::RangeExpr] {
        self.ranges
    }
    pub fn values(&self) -> &ValueCtx<'e> {
        self.values
    }

    pub fn services(&mut self) -> &mut dyn IoServices {
        &mut *self.services
    }

    /// 組み込みの関数を呼んだ命令。
    pub fn site(&self) -> Option<InstrRef> {
        self.site
    }
}

impl<'c, 'e> Deref for IoCtx<'c, 'e> {
    type Target = ValueCtx<'e>;

    fn deref(&self) -> &ValueCtx<'e> {
        self.values
    }
}

impl<'c, 'e> DerefMut for IoCtx<'c, 'e> {
    fn deref_mut(&mut self) -> &mut ValueCtx<'e> {
        self.values
    }
}

/// `state` の関数の文脈。
pub struct StateCtx<'c, 'e> {
    heap: &'c mut NoGcCtx<'e>,
    services: &'c mut dyn StateServices,
    site: Option<InstrRef>,
}

impl<'c, 'e> StateCtx<'c, 'e> {
    /// タスクの状態を読む。`StateServices::task_poll` はヒープと実行時のサービスを同時に要るが、
    /// `services()` は文脈の全体を可変で借りるので、二つを分けて借りてこの関数から呼ぶ。
    pub fn task_poll(&mut self, task: Value<'e>) -> Result<TaskPoll<'e>, Stop> {
        self.services.task_poll(&*self.heap, task)
    }

    pub fn services(&mut self) -> &mut dyn StateServices {
        &mut *self.services
    }

    pub fn site(&self) -> Option<InstrRef> {
        self.site
    }
}

impl<'c, 'e> Deref for StateCtx<'c, 'e> {
    type Target = NoGcCtx<'e>;

    fn deref(&self) -> &NoGcCtx<'e> {
        self.heap
    }
}

impl<'c, 'e> DerefMut for StateCtx<'c, 'e> {
    fn deref_mut(&mut self) -> &mut NoGcCtx<'e> {
        self.heap
    }
}

// ---- 引数と結果 -------------------------------------------------------------

/// 引数の値を Rust の型にする（借用しない型）。`state` の関数の引数はこの型に限る。
pub trait FromValue<'e>: Sized {
    fn from_value(v: Value<'e>) -> Option<Self>;
}

/// 引数の値を Rust の型にする。`&'c str` など、区間の中の対象の中身を借りる型を含む。
/// 組み込みの関数の呼び出しの前に `hold` で値の文脈から離した `Held` を作り、`ArgHeld::lend` で貸す。
/// 貸した中身は文脈を借りないので、関数の中で中身を持ったまま確保の関数を呼べる。
pub trait FromArg<'c, 'e>: Sized {
    type Held;
    fn hold(values: &ValueCtx<'e>, v: Value<'e>) -> Option<Self::Held>;
}

/// `FromArg::Held` から関数へ渡す引数を貸す。
pub trait ArgHeld<'a> {
    type Out;
    fn lend(&'a self) -> Self::Out;
}

/// 借用しない型の引数（`FromValue`）をそのまま持つ。
#[doc(hidden)]
pub struct Plain<T>(T);

impl<'a, T: Copy> ArgHeld<'a> for Plain<T> {
    type Out = T;
    fn lend(&'a self) -> T {
        self.0
    }
}

impl<'a, 'e> ArgHeld<'a> for StrArg<'e> {
    type Out = &'a str;
    fn lend(&'a self) -> &'a str {
        self
    }
}

impl<'a, 'e> ArgHeld<'a> for BytesArg<'e> {
    type Out = &'a [u8];
    fn lend(&'a self) -> &'a [u8] {
        self
    }
}

impl<'c, 'e, T: FromValue<'e> + Copy> FromArg<'c, 'e> for T {
    type Held = Plain<T>;
    fn hold(_values: &ValueCtx<'e>, v: Value<'e>) -> Option<Plain<T>> {
        T::from_value(v).map(Plain)
    }
}

impl<'e> FromValue<'e> for Value<'e> {
    fn from_value(v: Value<'e>) -> Option<Value<'e>> {
        Some(v)
    }
}

impl<'e> FromValue<'e> for i8 {
    fn from_value(v: Value<'e>) -> Option<i8> {
        v.as_int8()
    }
}

impl<'e> FromValue<'e> for i16 {
    fn from_value(v: Value<'e>) -> Option<i16> {
        v.as_int16()
    }
}

impl<'e> FromValue<'e> for i32 {
    fn from_value(v: Value<'e>) -> Option<i32> {
        v.as_int32()
    }
}

impl<'e> FromValue<'e> for u16 {
    fn from_value(v: Value<'e>) -> Option<u16> {
        v.as_uint16()
    }
}

impl<'e> FromValue<'e> for u32 {
    fn from_value(v: Value<'e>) -> Option<u32> {
        v.as_uint32()
    }
}

impl<'e> FromValue<'e> for u64 {
    fn from_value(v: Value<'e>) -> Option<u64> {
        v.as_uint64()
    }
}

impl<'e> FromValue<'e> for f32 {
    fn from_value(v: Value<'e>) -> Option<f32> {
        v.as_float32()
    }
}

impl<'e> FromValue<'e> for i64 {
    fn from_value(v: Value<'e>) -> Option<i64> {
        v.as_int()
    }
}

impl<'e> FromValue<'e> for f64 {
    fn from_value(v: Value<'e>) -> Option<f64> {
        v.as_float()
    }
}

impl<'e> FromValue<'e> for u8 {
    fn from_value(v: Value<'e>) -> Option<u8> {
        v.as_byte()
    }
}

impl<'e> FromValue<'e> for bool {
    fn from_value(v: Value<'e>) -> Option<bool> {
        v.as_bool()
    }
}

impl<'e> FromValue<'e> for char {
    fn from_value(v: Value<'e>) -> Option<char> {
        v.as_char()
    }
}

impl<'e> FromValue<'e> for ResourceId {
    fn from_value(v: Value<'e>) -> Option<ResourceId> {
        v.as_resource()
    }
}

impl<'c, 'e> FromArg<'c, 'e> for &'c str {
    type Held = StrArg<'e>;
    fn hold(values: &ValueCtx<'e>, v: Value<'e>) -> Option<StrArg<'e>> {
        values.str_arg(v)
    }
}

impl<'c, 'e> FromArg<'c, 'e> for &'c [u8] {
    type Held = BytesArg<'e>;
    fn hold(values: &ValueCtx<'e>, v: Value<'e>) -> Option<BytesArg<'e>> {
        values.bytes_arg(v)
    }
}

/// `pure` の関数の結果を値にする。確保の要らない型だけに実装する。文字列やリストは、関数の中で
/// 大きさを確かめる確保の関数で値にしてから `Value` で返す。Rust の `String` などには実装しない
/// （大きさを確かめない値の作り方を型で塞ぐ。設計書 02-09「Single-operation value size limits」）。
pub trait IntoValue<'e> {
    fn into_value(self) -> Value<'e>;
}

impl<'e> IntoValue<'e> for Value<'e> {
    fn into_value(self) -> Value<'e> {
        self
    }
}

impl<'e> IntoValue<'e> for i8 {
    fn into_value(self) -> Value<'e> {
        Value::Int8(self)
    }
}

impl<'e> IntoValue<'e> for i16 {
    fn into_value(self) -> Value<'e> {
        Value::Int16(self)
    }
}

impl<'e> IntoValue<'e> for i32 {
    fn into_value(self) -> Value<'e> {
        Value::Int32(self)
    }
}

impl<'e> IntoValue<'e> for u16 {
    fn into_value(self) -> Value<'e> {
        Value::UInt16(self)
    }
}

impl<'e> IntoValue<'e> for u32 {
    fn into_value(self) -> Value<'e> {
        Value::UInt32(self)
    }
}

impl<'e> IntoValue<'e> for u64 {
    fn into_value(self) -> Value<'e> {
        Value::UInt64(self)
    }
}

impl<'e> IntoValue<'e> for f32 {
    fn into_value(self) -> Value<'e> {
        Value::Float32(self)
    }
}

impl<'e> IntoValue<'e> for i64 {
    fn into_value(self) -> Value<'e> {
        Value::Int(self)
    }
}

impl<'e> IntoValue<'e> for f64 {
    fn into_value(self) -> Value<'e> {
        Value::Float(self)
    }
}

impl<'e> IntoValue<'e> for u8 {
    fn into_value(self) -> Value<'e> {
        Value::Byte(self)
    }
}

impl<'e> IntoValue<'e> for bool {
    fn into_value(self) -> Value<'e> {
        Value::Bool(self)
    }
}

impl<'e> IntoValue<'e> for char {
    fn into_value(self) -> Value<'e> {
        Value::Char(self)
    }
}

impl<'e> IntoValue<'e> for () {
    fn into_value(self) -> Value<'e> {
        Value::Unit
    }
}

// ---- 登録 -----------------------------------------------------------------

/// 内部の共通の形（設計書 02-08「Calling built-in functions」）。`builtin!` が作り、実装者は直接書かない。
pub type RawFn = for<'c, 'e> fn(&'c mut CallCtx<'c, 'e>, &[Value<'e>]) -> Result<Reply<'e>, Stop>;

/// 組み込みの関数の登録の項目。`builtin!` が関数ごとに `DECL` として作る。
#[derive(Clone, Copy)]
pub struct BuiltinDecl {
    /// 修飾した名前（`String.byteLength` など。組み込みの表の名前と一致させる）
    pub name: &'static str,
    pub capability: Capability,
    pub arity: u16,
    pub raw: RawFn,
}

impl Debug for BuiltinDecl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BuiltinDecl")
            .field("name", &self.name)
            .field("capability", &self.capability)
            .field("arity", &self.arity)
            .finish_non_exhaustive()
    }
}

#[doc(hidden)]
pub fn arg_mismatch(name: &'static str) -> Stop {
    Stop::Internal(format!("builtin {name}: argument count or kind mismatch"))
}

/// 組み込みの関数を宣言する（設計書 02-08「Calling built-in functions」）。
///
/// 次の例は、権限と値の作り方の誤りがコンパイルの誤りになることを確かめる。
///
/// 純粋な関数が待つ応答を返す（権限の誤り）:
///
/// ```rust,compile_fail
/// use benitoite_vm::vm::builtin_iface::{IoReply, IoWait};
/// benitoite_vm::builtin! {
///     name = "Test.pureWaits",
///     pure fn pure_waits(ctx, ms: i64) -> IoReply<'e> {
///         let _ = ctx;
///         Ok(IoReply::Wait(IoWait::Sleep { millis: ms.unsigned_abs() })) // IoReply は IntoValue でない
///     }
/// }
/// fn main() {}
/// ```
///
/// ```rust,no_run
/// benitoite_vm::builtin! {
///     name = "Test.pureWaits",
///     pure fn pure_waits(ctx, ms: i64) -> i64 {
///         let _ = ctx;
///         Ok(ms)
///     }
/// }
/// fn main() {}
/// ```
///
/// 純粋な関数が IO の口を使う（権限の誤り）:
///
/// ```rust,compile_fail
/// benitoite_vm::builtin! {
///     name = "Test.pureWrites",
///     pure fn pure_writes(ctx, s: &'c str) -> () {
///         ctx.services().write_output(benitoite_vm::runtime::Stream::Stdout, s)?; // PureCtx に services はない
///         Ok(())
///     }
/// }
/// fn main() {}
/// ```
///
/// ```rust,no_run
/// benitoite_vm::builtin! {
///     name = "Test.pureWrites",
///     pure fn pure_writes(ctx, s: &'c str) -> () {
///         let _ = ctx.str(benitoite_vm::runtime::heap::Value::Unit);
///         let _ = s;
///         Ok(())
///     }
/// }
/// fn main() {}
/// ```
///
/// 大きさを確かめずに Rust の `String` を結果にする（値の作り方の誤り）:
///
/// ```rust,compile_fail
/// benitoite_vm::builtin! {
///     name = "Test.unchecked",
///     pure fn unchecked(ctx, s: &'c str) -> String {
///         let _ = ctx;
///         Ok(s.repeat(2)) // String は IntoValue でない
///     }
/// }
/// fn main() {}
/// ```
///
/// ```rust,no_run
/// use benitoite_vm::runtime::heap::Value;
/// benitoite_vm::builtin! {
///     name = "Test.unchecked",
///     pure fn unchecked(ctx, s: &'c str) -> Value<'e> {
///         ctx.alloc_str_parts(&[s, s], "Test.unchecked")
///     }
/// }
/// fn main() {}
/// ```
///
/// `state` の関数が借用する引数を読む（引数の型の誤り）:
///
/// ```rust,compile_fail
/// use benitoite_vm::vm::builtin_iface::StateReply;
/// benitoite_vm::builtin! {
///     name = "Test.stateBorrows",
///     state fn state_borrows(ctx, s: &'c str) -> StateReply<'e> { // &str は FromValue でない
///         let _ = (ctx, s);
///         Ok(StateReply::Done(benitoite_vm::runtime::heap::Value::Unit))
///     }
/// }
/// fn main() {}
/// ```
///
/// ```rust,no_run
/// use benitoite_vm::vm::builtin_iface::StateReply;
/// benitoite_vm::builtin! {
///     name = "Test.stateBorrows",
///     state fn state_borrows(ctx, n: i64) -> StateReply<'e> {
///         let _ = (ctx, n);
///         Ok(StateReply::Done(benitoite_vm::runtime::heap::Value::Unit))
///     }
/// }
/// fn main() {}
/// ```
///
/// 作業用のスレッドの仕事が言語の値を捕える（捕捉の誤り）:
///
/// ```rust,compile_fail
/// use benitoite_vm::vm::builtin_iface::{IoCtx, IoReply, IoWait, Lend, WorkerWait};
/// use benitoite_vm::runtime::{Stop, heap::Value};
/// fn done<'c, 'e>(_ctx: &mut IoCtx<'c, 'e>, _out: (), _args: &[Value<'e>]) -> Result<Value<'e>, Stop> {
///     Ok(Value::Unit)
/// }
/// benitoite_vm::builtin! {
///     name = "Test.capturesValue",
///     io fn captures_value(ctx, v: Value<'e>) -> IoReply<'e> {
///         let _ = ctx;
///         Ok(IoReply::Wait(IoWait::Worker(WorkerWait::new(Lend::Nothing, move |_lent| drop(v), done)))) // Value は Send でない
///     }
/// }
/// fn main() {}
/// ```
///
/// ```rust,no_run
/// use benitoite_vm::vm::builtin_iface::{IoCtx, IoReply, IoWait, Lend, WorkerWait};
/// use benitoite_vm::runtime::{Stop, heap::Value};
/// fn done<'c, 'e>(_ctx: &mut IoCtx<'c, 'e>, _out: (), _args: &[Value<'e>]) -> Result<Value<'e>, Stop> {
///     Ok(Value::Unit)
/// }
/// benitoite_vm::builtin! {
///     name = "Test.capturesValue",
///     io fn captures_value(ctx, v: Value<'e>) -> IoReply<'e> {
///         let _ = (ctx, v);
///         let n = 1_u64;
///         Ok(IoReply::Wait(IoWait::Worker(WorkerWait::new(Lend::Nothing, move |_lent| drop(n), done))))
///     }
/// }
/// fn main() {}
/// ```
///
/// 完了の処理が環境を捕える（捕捉の誤り）:
///
/// ```rust,compile_fail
/// use benitoite_vm::vm::builtin_iface::{IoReply, IoWait, Lend, WorkerWait};
/// use benitoite_vm::runtime::heap::Value;
/// benitoite_vm::builtin! {
///     name = "Test.capturingCompletion",
///     io fn capturing_completion(ctx, n: i64) -> IoReply<'e> {
///         let _ = ctx;
///         Ok(IoReply::Wait(IoWait::Worker(WorkerWait::new(
///             Lend::Nothing,
///             |_lent| (),
///             move |_ctx, _out: (), _args| Ok(Value::Int(n)), // 捕える閉包は fn ポインタにならない
///         ))))
///     }
/// }
/// fn main() {}
/// ```
///
/// ```rust,no_run
/// use benitoite_vm::vm::builtin_iface::{IoReply, IoWait, Lend, WorkerWait};
/// use benitoite_vm::runtime::heap::Value;
/// benitoite_vm::builtin! {
///     name = "Test.capturingCompletion",
///     io fn capturing_completion(ctx, n: i64) -> IoReply<'e> {
///         let _ = (ctx, n);
///         Ok(IoReply::Wait(IoWait::Worker(WorkerWait::new(
///             Lend::Nothing,
///             |_lent| (),
///             |_ctx, _out: (), _args| Ok(Value::Int(0)),
///         ))))
///     }
/// }
/// fn main() {}
/// ```
#[macro_export]
macro_rules! builtin {
    // 言語側の固定引数が多い頭は、Rust 側だけで型付きタプルにまとめる。
    // raw の引数数・順・各型の検査は通常の pure 宣言と同じである。
    (
        $(#[$meta:meta])*
        name = $qname:literal,
        pure fn $name:ident ($ctx:ident, ($($arg:ident : $ty:ty),* $(,)?)) -> $ret:ty $body:block
    ) => {
        $(#[$meta])*
        pub fn $name<'c, 'e>(
            mut $ctx: $crate::vm::builtin_iface::PureCtx<'c, 'e>,
            ($($arg,)*): ($($ty,)*),
        ) -> ::core::result::Result<$ret, $crate::runtime::Stop> $body

        pub mod $name {
            use super::*;

            fn raw<'c, 'e>(
                call: &'c mut $crate::vm::builtin_iface::CallCtx<'c, 'e>,
                args: &[$crate::runtime::heap::Value<'e>],
            ) -> ::core::result::Result<$crate::vm::builtin_iface::Reply<'e>, $crate::runtime::Stop> {
                let ctx = call.pure_ctx();
                let mismatch = || $crate::vm::builtin_iface::arg_mismatch($qname);
                let mut it = args.iter().copied();
                $(
                    let $arg = it
                        .next()
                        .and_then(|v| <$ty as $crate::vm::builtin_iface::FromArg<'c, 'e>>::hold(ctx.values(), v))
                        .ok_or_else(mismatch)?;
                )*
                if it.next().is_some() {
                    return Err(mismatch());
                }
                let r = $name(ctx, ($($crate::vm::builtin_iface::ArgHeld::lend(&$arg),)*))?;
                Ok($crate::vm::builtin_iface::Reply::Done(
                    $crate::vm::builtin_iface::IntoValue::into_value(r),
                ))
            }

            pub const DECL: $crate::vm::builtin_iface::BuiltinDecl = $crate::vm::builtin_iface::BuiltinDecl {
                name: $qname,
                capability: $crate::vm::builtin_iface::Capability::Pure,
                arity: <[&str]>::len(&[$(stringify!($arg)),*]) as u16,
                raw,
            };
        }
    };
    (
        $(#[$meta:meta])*
        name = $qname:literal,
        pure fn $name:ident ($ctx:ident $(, $arg:ident : $ty:ty)* $(,)?) -> $ret:ty $body:block
    ) => {
        $(#[$meta])*
        pub fn $name<'c, 'e>(
            mut $ctx: $crate::vm::builtin_iface::PureCtx<'c, 'e>,
            $($arg: $ty),*
        ) -> ::core::result::Result<$ret, $crate::runtime::Stop> $body

        pub mod $name {
            // 引数と結果の型の名前を、宣言を書いたモジュールと同じく解決する。本体の関数もこの取り込みで呼ぶ。
            use super::*;

            fn raw<'c, 'e>(
                call: &'c mut $crate::vm::builtin_iface::CallCtx<'c, 'e>,
                args: &[$crate::runtime::heap::Value<'e>],
            ) -> ::core::result::Result<$crate::vm::builtin_iface::Reply<'e>, $crate::runtime::Stop> {
                let ctx = call.pure_ctx();
                let mismatch = || $crate::vm::builtin_iface::arg_mismatch($qname);
                let mut it = args.iter().copied();
                $(
                    let $arg = it
                        .next()
                        .and_then(|v| <$ty as $crate::vm::builtin_iface::FromArg<'c, 'e>>::hold(ctx.values(), v))
                        .ok_or_else(mismatch)?;
                )*
                if it.next().is_some() {
                    return Err(mismatch());
                }
                let r = $name(ctx, $($crate::vm::builtin_iface::ArgHeld::lend(&$arg)),*)?;
                Ok($crate::vm::builtin_iface::Reply::Done(
                    $crate::vm::builtin_iface::IntoValue::into_value(r),
                ))
            }

            pub const DECL: $crate::vm::builtin_iface::BuiltinDecl = $crate::vm::builtin_iface::BuiltinDecl {
                name: $qname,
                capability: $crate::vm::builtin_iface::Capability::Pure,
                arity: <[&str]>::len(&[$(stringify!($arg)),*]) as u16,
                raw,
            };
        }
    };
    (
        $(#[$meta:meta])*
        name = $qname:literal,
        state fn $name:ident ($ctx:ident $(, $arg:ident : $ty:ty)* $(,)?) -> $ret:ty $body:block
    ) => {
        $(#[$meta])*
        pub fn $name<'c, 'e>(
            mut $ctx: $crate::vm::builtin_iface::StateCtx<'c, 'e>,
            $($arg: $ty),*
        ) -> ::core::result::Result<$ret, $crate::runtime::Stop> $body

        pub mod $name {
            // 引数と結果の型の名前を、宣言を書いたモジュールと同じく解決する。本体の関数もこの取り込みで呼ぶ。
            use super::*;

            fn raw<'c, 'e>(
                call: &'c mut $crate::vm::builtin_iface::CallCtx<'c, 'e>,
                args: &[$crate::runtime::heap::Value<'e>],
            ) -> ::core::result::Result<$crate::vm::builtin_iface::Reply<'e>, $crate::runtime::Stop> {
                let mismatch = || $crate::vm::builtin_iface::arg_mismatch($qname);
                let mut it = args.iter().copied();
                $(
                    let $arg = it
                        .next()
                        .and_then(<$ty as $crate::vm::builtin_iface::FromValue<'e>>::from_value)
                        .ok_or_else(mismatch)?;
                )*
                if it.next().is_some() {
                    return Err(mismatch());
                }
                let ctx = call.state_ctx()?;
                let r: $crate::vm::builtin_iface::StateReply<'e> = $name(ctx, $($arg),*)?;
                Ok($crate::vm::builtin_iface::Reply::from(r))
            }

            pub const DECL: $crate::vm::builtin_iface::BuiltinDecl = $crate::vm::builtin_iface::BuiltinDecl {
                name: $qname,
                capability: $crate::vm::builtin_iface::Capability::State,
                arity: <[&str]>::len(&[$(stringify!($arg)),*]) as u16,
                raw,
            };
        }
    };
    (
        $(#[$meta:meta])*
        name = $qname:literal,
        io fn $name:ident ($ctx:ident $(, $arg:ident : $ty:ty)* $(,)?) -> $ret:ty $body:block
    ) => {
        $(#[$meta])*
        pub fn $name<'c, 'e>(
            mut $ctx: $crate::vm::builtin_iface::IoCtx<'c, 'e>,
            $($arg: $ty),*
        ) -> ::core::result::Result<$ret, $crate::runtime::Stop> $body

        pub mod $name {
            // 引数と結果の型の名前を、宣言を書いたモジュールと同じく解決する。本体の関数もこの取り込みで呼ぶ。
            use super::*;

            fn raw<'c, 'e>(
                call: &'c mut $crate::vm::builtin_iface::CallCtx<'c, 'e>,
                args: &[$crate::runtime::heap::Value<'e>],
            ) -> ::core::result::Result<$crate::vm::builtin_iface::Reply<'e>, $crate::runtime::Stop> {
                let ctx = call.io_ctx()?;
                let mismatch = || $crate::vm::builtin_iface::arg_mismatch($qname);
                let mut it = args.iter().copied();
                $(
                    let $arg = it
                        .next()
                        .and_then(|v| <$ty as $crate::vm::builtin_iface::FromArg<'c, 'e>>::hold(ctx.values(), v))
                        .ok_or_else(mismatch)?;
                )*
                if it.next().is_some() {
                    return Err(mismatch());
                }
                let r: $crate::vm::builtin_iface::IoReply<'e> =
                    $name(ctx, $($crate::vm::builtin_iface::ArgHeld::lend(&$arg)),*)?;
                Ok($crate::vm::builtin_iface::Reply::from(r))
            }

            pub const DECL: $crate::vm::builtin_iface::BuiltinDecl = $crate::vm::builtin_iface::BuiltinDecl {
                name: $qname,
                capability: $crate::vm::builtin_iface::Capability::Io,
                arity: <[&str]>::len(&[$(stringify!($arg)),*]) as u16,
                raw,
            };
        }
    };
}

pub use builtin;

#[cfg(test)]
mod tests {
    // 宣言の拒否と値の食い違いはテストの失敗として報告する。
    #![allow(clippy::panic)]
    use super::*;
    use crate::runtime::heap::{Heap, HeapConfig};

    macro_rules! declare_identity {
        ($name:ident, $ty:ty) => {
            crate::builtin! {
                /// 幅の保存を確かめる型付きの宣言。
                name = "Test.widthIdentity",
                pure fn $name(ctx, n: $ty) -> $ty {
                    // 文脈は可変の束縛で渡る（確保の関数が `&mut` を取る）。使わない本体でも可変で借りる。
                    let _ = &mut ctx;
                    Ok(n)
                }
            }
        };
    }
    declare_identity!(identity_i8, i8);
    declare_identity!(identity_i16, i16);
    declare_identity!(identity_i32, i32);
    declare_identity!(identity_u16, u16);
    declare_identity!(identity_u32, u32);
    declare_identity!(identity_u64, u64);
    declare_identity!(identity_f32, f32);

    // 作成時の関門: 宣言のマクロによる幅の読み出しと戻り値、種類・個数の拒否を守る。
    // 値のアクセサのテストは、型付き宣言が選ぶ変換と Internal の応答を通らない。
    // 本番の口を増やさず、独立した境界値を同じ宣言で照合する。
    #[test]
    fn width_declarations_preserve_bits_and_reject_argument_mismatches() {
        macro_rules! check {
            ($name:ident, $ty:ty, $variant:ident, $reader:ident, $values:expr) => {{
                let mut heap = Heap::new(HeapConfig::default());
                heap.epoch(|ctx| {
                    for expected in $values {
                        let mut call = CallCtx::new(ctx, None, None, None);
                        let result = ($name::DECL.raw)(&mut call, &[Value::$variant(expected)]);
                        match result {
                            Ok(Reply::Done(value)) => assert_eq!(value.$reader(), Some(expected)),
                            other => panic!("{other:?}"),
                        }
                    }
                    for args in [
                        vec![],
                        vec![Value::Int(1)],
                        vec![Value::Unit],
                        vec![Value::$variant(0 as $ty), Value::$variant(0 as $ty)],
                    ] {
                        let mut call = CallCtx::new(ctx, None, None, None);
                        assert!(matches!(
                            ($name::DECL.raw)(&mut call, &args),
                            Err(Stop::Internal(_))
                        ));
                    }
                });
            }};
        }
        check!(identity_i8, i8, Int8, as_int8, [i8::MIN, i8::MAX]);
        check!(identity_i16, i16, Int16, as_int16, [i16::MIN, i16::MAX]);
        check!(identity_i32, i32, Int32, as_int32, [i32::MIN, i32::MAX]);
        check!(identity_u16, u16, UInt16, as_uint16, [0, u16::MAX]);
        check!(identity_u32, u32, UInt32, as_uint32, [0, u32::MAX]);
        check!(
            identity_u64,
            u64,
            UInt64,
            as_uint64,
            [0, 1_u64 << 63, u64::MAX]
        );
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            for bits in [
                0,
                0x8000_0000,
                1,
                0x3f80_0001,
                0x7f7f_ffff,
                0x7f80_0000,
                0xff80_0000,
                0x7fc0_1234,
            ] {
                let mut call = CallCtx::new(ctx, None, None, None);
                let args = [Value::Float32(f32::from_bits(bits))];
                let Ok(Reply::Done(value)) = (identity_f32::DECL.raw)(&mut call, &args) else {
                    panic!("Float32 return required");
                };
                assert_eq!(value.as_float32().map(f32::to_bits), Some(bits));
            }
            for args in [
                vec![],
                vec![Value::Float(1.0)],
                vec![Value::Int(1)],
                vec![Value::Float32(1.0), Value::Float32(1.0)],
            ] {
                let mut call = CallCtx::new(ctx, None, None, None);
                assert!(matches!(
                    (identity_f32::DECL.raw)(&mut call, &args),
                    Err(Stop::Internal(_))
                ));
            }
        });
    }
}
