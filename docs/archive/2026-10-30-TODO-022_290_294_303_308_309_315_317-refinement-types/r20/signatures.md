# R20 の完全署名（下書き、再開3）

2026-11-11。[detail.md](detail.md) 第3節を、大きさのためにこのファイルへ分けた。基準は `7b84a72f6ddea0a7143e28fefa4197163ffd8294`。再開3で処置の確認の所見 15・17・18・21 を反映した（`ProofReport` の借用、`CheckFailure` の置き場所、`ConName` の順序と空の名前の説明、深い入力の確かめ方）。再開2で 2026-11-11 の設計者の決定（detail.md 第8節）を写し、J-R20-1 の案 B の `ConName` と二つの欄の変更を第1.2節に置いた。再開1で [RV-R20-plan](../reviews/RV-R20-plan.md) の所見 1〜6・8 を反映した（処置の表は [results.md](results.md) の「再開1」の節）。Rust の型と関数は、ここに書いた欄・構成子・引数のまま実装する。変える必要が生じたら、実装を進めずに取りまとめへ報告する（共通依頼文「実装の条件」）。非公開の補助の関数と型は自由に足してよい。`R/` は `formal/Benitoite/Release/Refinement/` を指す。単位の番号は units.md の再開1の番号である。

各項の「確度」は、**確かめた**（Lean か処理系のソースを読んで形を照らした、又は `<tmp>` の小さなクレートで `cargo check`・`cargo test`・`cargo build` を通した。results.md 第3節と再開1の節）と、**未確定**（第21節の単位で確かめる）の二つで示す。

全ての公開の型は、特記しない限り `Clone, PartialEq, Eq, Debug` を導出する（`Ticket`・`StepMeter` は `Clone` を導出しない）。整数の番号は `u32`、steps の数は `u64`、係数は `i128` で持ち、`usize` との変換は `usize::try_from`・`u32::try_from` で行う。コードの中の `meter: &mut StepMeter<'_, S>` は全て `S: ActionSink` の型引数を伴う（書き落としを避けるため各署名に書いた）。

## 0. 守る既存の不変条件

| 既存の不変条件 | 出どころ | R20 の扱い |
|---|---|---|
| 篩の述語と項は `crate::base` と `crate::types`（`scope` を含む）だけを使う | `types/refine.rs` の冒頭、r10a/u07.md 第3節 | 保つ。`crate::proof` も `crate::base`・`crate::types::refine`・`crate::types::scope` だけを使う。`Ty` を読む写しは `typeck::refine_query` に置く |
| `Pred` の `And`・`Or` の連なりは再帰せずに辿る | `types/refine.rs` の `Pred` の文書コメント | 保つ。`Not` の入れ子と `Term` の深い木も再帰せずに辿る形へ広げる（第1.4節、単位 .04） |
| `Term` は `Clone`・`PartialEq`・`Eq`・`Hash`・`Debug`・`PartialOrd`・`Ord` を導出する | `types/refine.rs` の `Term` | **変える**（.04）。同じ trait を手書きで実装し、結果と `Debug` の書式は導出と同じにする。署名は変わらない |
| `Pred::ConstructorIs` と `Term::DataValue` は構成子を束縛の番号 `BindingId` で持つ | `types/refine.rs` | **変える**（J-R20-1 の決定の案 B。単位 .04a）。Lean の `ConName` と同じ情報の `ConName` にする。名目型の検査と `TesterInfo` は束縛の番号のまま。表示の字面は変えない。第1.2節 |
| `ArgSlot` の sort は `SortCtx` から引かない（`UnboundVar`） | r10a/signatures.md 第11節の 1 | **変える**（J-R20-4 の決定の案 A。.04）。既定の実装は `None` のままで、既存の実装者の振る舞いは変えない。第1.2節 |
| 大域の可変状態を持たない | AGENTS.md「大域の状態」 | 保つ。計上器は判定ごとの値で、予約の印は寿命の引数（実行時の値ではない） |

## 1. モジュールの配置・依存・共通の規則

### 1.1 新しいファイル

```text
crates/benitoite/src/lib.rs            pub mod proof;  （一行を足す）
crates/benitoite/src/proof/mod.rs      pub mod steps; pub mod wide; pub mod coefficient; pub mod certificate;
                                       pub mod query; pub mod outcome; pub mod term; pub mod keys; pub mod nnf;
                                       pub mod linear_step; pub mod closed; pub mod builtin; pub mod kernel;
                                       pub mod search; pub mod arith; pub mod realize; pub mod decide; mod text;
                                       pub use decide::decide;
crates/benitoite/src/proof/kernel/{mod.rs, branch.rs, refute.rs, eq.rs, certificate.rs}
crates/benitoite/src/proof/builtin/{mod.rs, schema.rs, field.rs}
crates/benitoite/src/proof/search/{mod.rs, branch.rs, atoms.rs}
crates/benitoite/src/proof/arith/{mod.rs, interval.rs, difference.rs, fm.rs, integer.rs, rational.rs}
crates/benitoite/src/typeck/refine_query.rs   （typeck/mod.rs に pub mod refine_query; の一行）
crates/benitoite/src/typeck/tests/refine_query.rs （typeck/tests.rs に mod refine_query; の一行）
```

依存の規則: `proof::kernel` は `proof::{steps, wide, coefficient, certificate, query, outcome, term, keys, nnf, linear_step, closed, builtin}` と `types::refine`・`types::scope`・`base` だけを使う。`proof::search`・`arith`・`realize`・`decide` は `kernel` 以外の全てを使ってよく、`decide` だけが `kernel::check_certificate` を呼ぶ。確度: 確かめた（`<tmp>` の写しで `types::refine`・`types::scope` が `base` の番号の型と `literal::quoted` だけで通る）。

### 1.2 変える既存の項目（J-R20-4 の決定の案 A は単位 .04、J-R20-1 の決定の案 B は単位 .04a）

```rust
// crates/benitoite/src/types/refine.rs
pub trait SortCtx {
    fn bound(&self, index: u32) -> Option<Sort>;
    fn local(&self, id: BindingId) -> Option<Sort>;
    /// 呼び出しの評価済みの引数の sort。既定は持たない（型検査の中の既存の実装者の振る舞いを保つ）。
    fn arg_slot(&self, call: NodeId, index: u32) -> Option<Sort> { let _ = (call, index); None }
}
```

`ArgSlot` を断る経路は二つある。`Term::sort` の `TermVar::ArgSlot` の腕と、`check_references`（列・対応・集合・data の snapshot の中の変数の参照を確かめる非公開の関数）の `ArgSlot` の腕である。どちらも `ctx.arg_slot(call, index)` が `Some` ならその sort で続け、`None` なら今と同じ `SortError::UnboundVar` を返す。確度: 確かめた（二つの経路を `types/refine.rs` で読んだ。取りまとめも所見8を確かめた）。

```rust
// crates/benitoite/src/types/refine.rs（単位 .04a。Lean の ConName := String は formal/Benitoite/Release/Types.lean）
/// 構成子の名前。等号は Lean の String の等号と同じく字面の一致。宣言された構成子の字面は "#<束縛の番号>"。
/// 空の字面 "" は、declared が作る宣言の名前とは一致しない（空の名前の dataValue とは一致する。raw の比較は字面の一致のまま）。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct ConName(ConNameRepr);
/// 内部の形。宣言された名前は番号、他は字面。from_text は正規の "#<n>" を Declared にし、他を Text にするので、
/// 導出した等号は字面の一致と同じになる（Text が正規の "#<n>" を持つことは無い）。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum ConNameRepr { Declared(BindingId), Text(std::sync::Arc<str>) }
impl Ord for ConName { /* Declared どうしは束縛の番号の数の順。Declared は Text より前。Text どうしは字面の byte の順 */ }
impl PartialOrd for ConName { /* Ord と同じ */ }
impl ConName {
    pub fn declared(binding: BindingId) -> Self;
    pub fn empty() -> Self;
    /// 任意の字面。正規の "#<n>"（先頭の 0 が無い十進で u32 に収まる）だけを宣言された名前にする。
    pub fn from_text(text: &str) -> Self;
    /// 字面。宣言された名前は "#<n>" を作って返す。
    pub fn text(&self) -> std::borrow::Cow<'_, str>;
    pub fn binding(&self) -> Option<BindingId>;
    pub fn is_empty(&self) -> bool;
}
// 変える欄（Lean の Pred.constructorIs (value : Term) (constructor : ConName)・Term.dataValue (constructor : ConName) (fields)）
//   Pred::ConstructorIs { value: Term, constructor: ConName }              （前: constructor: BindingId）
//   Term::DataValue { constructor: ConName, fields: Vec<Option<Term>> }    （前: constructor: BindingId）
```

順序の定め方（所見18）: 宣言された名前どうしの順序を束縛の番号の数の順にするので、型検査が作る述語と型（全て宣言された名前）の順序は今と同じになる。`EffectSet::insert_failure`（`types/mod.rs`）が `Ty` の順序の `binary_search` で並べる失敗型の列の保存の順と、`Failure.Fail[...]` の表示の順は変わらない（.04a の `failure_types_keep_order_and_display` で 9/10 と 99/100 の対照を確かめる）。宣言された名前の字面 "#<n>" は今の述語の表示（`format!("#{}", constructor.0)`）と同じなので、表示の字面も変わらない。

Lean で `ConName` の順序が意味を持つ箇所: `R/Observation.lean` の `Observation.keyCode?` が data の値の鍵を `textCode c`（字面の文字の符号の列）で符号化し、`sortCodes` が対応と集合の閉じた観測の鍵を整列する。そこで観測される結果（大きさと鍵の一致）は鍵の符号の一致だけに依り、整列の向きには依らない。処理系の閉じた評価（.14）は対応と集合の大きさを鍵の一致で数え、`ConName` の順序を使わない。他に Lean で `ConName` や `String` の順序を読む規則は見つからなかった（`grep` で `mergeSort`・`orderedInsert`・`instance : Ord` などを探した。results.md 第11節）。したがって、等号を Lean と一致させれば、順序を Lean の字面の順と違えても Lean との一致は崩れない。字面と Lean の交換の構成子の名前の対応は R50 が決める（第21節の 16）。確度: 順序の読者は確かめた。表示の順の不変は .04a で確かめる（第21節の 17）。

### 1.3 計上の規則（所見3）

1. 可変長の仕事（走査・比較・複製・生成・確保・hash・多語の算術）を行う全ての公開の関数は、`meter: &mut StepMeter<'_, S>` を受け取り、各基本操作の直前に `work`・`work_many`・`create` を呼ぶ。上限が尽きたら、その操作を行わずに `Err(ProofStop::StepsExhausted)` を返す。
2. 計上器を受け取らない公開の関数は、O(1) の読み出し（`get`・`len`・`root`・`is_zero`・`id` など）と、計上器そのものの関数だけとする。この一覧は .43 の照合表の付表で確かめる。
3. `proof` の中のテストの外では、`Term`・`Pred` の導出の `==`・`clone`・`hash`・`cmp` を使わず、`proof::term` の数える関数を使う（`Term`・`Pred` の trait の実装は数えないため）。2026-11-13（RV-R20.A の所見6）: 同じく、`WideInt`・`Linear`・`LinearStep`・`EqNode`・`BuiltinLemma`・`PreparedLeaf`・`RefutationNode`・`CertificateNode`・`CertificateTree`・`NnfNode`・`NnfArena`・`KeyTable`（RV-R20.B の所見6）・`ClosedValue`（RV-R20.C）の導出の `==`・`clone` も、`proof` の中のテストの外で使わない（可変長の複製と比較を数えないため）。.43 の照合表の付表で確かめる。
3a. 2026-11-13（R20.07 の取りまとめの判断）: `scope::Target`・`scope::Range` の内部の比較と複製は、`proof::term` で一つの葉として扱い数えない（`types::scope` に部品からの構築の入口が無いため）。大きさは利用者のソースの字面に抑えられる。計上の外の可変長の仕事として .43 の照合表の付表に載せ、数える入口を足すかを .43 で決める。
4. 作った要素の後始末は、作るときに `create` で予約する。予約を明示に破棄しない要素（証明書の節など、結果として残るもの）は、`with_meter` の終わりの一括の破棄で数える。結果として残らない証明書の一時の木（整数の分枝の一時の木と、組み立て前の中間の木。閉じたときと、開いた枝で終わったときを含む）は、木を捨てるときに `CertificateTree::discard_reservations` で節ごとの予約を破棄する（2026-11-14、RV-R20.F の所見4・所見12。停止の経路は計上器が止まっているので、`with_meter` の終わりの一括の破棄で数える）。
   2026-11-13（RV-R20.B の所見3、取りまとめの判断。設計者の不在中の委任により推す案 (a) で決めた）: 判定の手続きの中で作る項・述語・鍵・NNF の節は、生成を `Operation::Element`（配列の節は `Operation::Node`）で数え、個別の予約を持たない。破棄の仕事は生成の数に抑えられる。枝の配列の戻しは探索の取り消しの記録（`Cleanup::RollbackEntry`）と `NnfArena::truncate` が数える。`create` と予約を使うのは、証明書の節（`CertificateTree::push_*`）と、探索の取り消しの記録（`Cleanup::RollbackEntry`）である。探索の積み重ね（`frames`・`pending`・試行の `steps`）の要素は、`Operation::Node`・`Operation::Element` の仕事で生成を数え、個別の予約を持たない（RV-R20.E の所見8 の処置。積み重ねの要素は .43 の照合表の付表に載せる）。`truncate` が `Literal` の述語の破棄の大きさを数えない点は、.43 の照合表の付表に載せる。01-12 は例示の操作数を規範にしないので、この割り当ては規則の範囲にある。

### 1.4 深い項の扱い（所見4。単位 .04・.07）

`Term` は `Box<Term>` の木で、`Add` の連なりは線形式の符号化（Lean の `linearTerm`）で鍵の数に比例する深さになる。.04 は `Term` の `Clone`・`PartialEq`・`PartialOrd`・`Ord`・`Hash`・`Debug`・`Drop` を明示の積み重ねで辿る手書きの実装にし、`Pred::bind`・`Pred::shift`・`Pred::check_sorts`・`Term::shift`・`Term::bind`・`Term::sort`・`check_references` の再帰（`Not` の腕と子の項）を除く。.07 は数える版（第9.0節）を置く。深い入力の検査は 07-03 の長いテストに置く。計上器を受け取る `proof` の側の試験は、上限を `u64::MAX` にして、期待の結果と、使用数が入力の節の数以上であることを確かめる（入口で止まった実行を成功としない）。計上器を受け取らない .04 の試験は、正しい結果と各操作・破棄の完遂で到達を確かめ、steps の使用数を条件にしない（所見17の ②）。

## 2. steps（`proof/steps.rs`、Lean の `StepAccounting`・`ProofStop`）

```rust
pub const STEPS_VERSION: &str = "proof-steps-v1";                       // StepAccounting.version
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Phase { Input, Normalize, Search, Realize, WriteCertificate, CheckCertificate, Cleanup }   // Phase（7）
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Operation { ReadByte, CompareByte, Node, Edge, Element, Add, Sub, Mul, Divide, Negate, CompareWord } // Operation（11）
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Cleanup { Handle, Body, RollbackEntry, StackEntry }             // Cleanup（4）
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ProofStop { Malformed, CoefficientRepresentation, StepsExhausted } // ProofStop（3）
/// 計上器ごとの印。不変の寿命の引数で、別の計上器の予約を渡す形をコンパイルの誤りにする。
type Brand<'id> = std::marker::PhantomData<fn(&'id ()) -> &'id ()>;
/// 後始末の予約（Lean の Ticket = Nat × Cleanup）。複製できず、destroy が消費する。
#[derive(PartialEq, Eq, Debug)]
#[must_use]
pub struct Ticket<'id> { id: u64, cleanup: Cleanup, brand: Brand<'id> }
impl<'id> Ticket<'id> { pub fn id(&self) -> u64; pub fn cleanup(&self) -> Cleanup; }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Action { Work { phase: Phase, op: Operation }, Create(Cleanup), Destroy { id: u64, cleanup: Cleanup } } // Action（3）
/// 計上した操作の記録先。交換の書き出し（R50）とテストが使う。計上の判定には関わらない。
pub trait ActionSink { fn record(&mut self, action: Action); }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct NoRecord;                                   // impl ActionSink（何もしない）
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ActionLog { pub actions: Vec<Action> }      // impl ActionSink（末尾へ足す）
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StepUsage { pub limit: u64, pub used: u64, pub reserved: u64 }
/// limit・used・未消費の予約の集合（番号ごとの種類）を持つ（Lean の StepState）。
pub struct StepMeter<'id, S: ActionSink> { limit: u64, used: u64, reserved: u64, pending: Vec<Option<Cleanup>>, sink: S, brand: Brand<'id> }
/// 計上器を作って f に渡し、f の後に残った予約を Lean の pending の順（新しい予約から）に一度ずつ破棄して記録する（rollback_all）。
pub fn with_meter<S: ActionSink, R>(limit: u64, sink: S, f: impl for<'id> FnOnce(&mut StepMeter<'id, S>) -> R) -> (R, StepUsage, S);
impl<'id, S: ActionSink> StepMeter<'id, S> {
    /// 一つの基本操作。used + reserved + 1 ≦ limit のときだけ数える（stepAction の work）。
    pub fn work(&mut self, phase: Phase, op: Operation) -> Result<(), ProofStop>;
    /// count 回の同じ操作。足りなければ残りの分だけ数えてから止める（execute の停止した接頭辞）。
    pub fn work_many(&mut self, phase: Phase, op: Operation, count: u64) -> Result<(), ProofStop>;
    /// 一要素の生成と、その後始末の予約。used + reserved + 2 ≦ limit のときだけ（stepAction の create）。
    pub fn create(&mut self, cleanup: Cleanup) -> Result<Ticket<'id>, ProofStop>;
    /// 予約の集合にある同じ組を一度だけ使用済みへ移す。無ければ Malformed（stepAction の destroy）。残りを要求しない。
    pub fn destroy(&mut self, ticket: Ticket<'id>) -> Result<(), ProofStop>;
    pub fn usage(&self) -> StepUsage;
    pub fn remaining(&self) -> u64;
}
```

`destroy` が `Malformed` を返すのは、同じ計上器の中で同じ予約を二度渡す場合だけである（`Ticket` は複製できないので、型の上では起きない。番号の変換の失敗だけが残る）。別の計上器の予約は印でコンパイルの誤りになる。確度: 確かめた（`<tmp>/brand` で `with_meter`・`create`・`destroy`・終わりの破棄の記録を書き、テストが通り、別の計上器の予約を渡す例が E0521 になり、同じ計上器の対照が通ることを確かめた。results.md の再開1の節）。`work_many` と `Phase`・`Operation` を記録に含めることは未確定（第21節の 1）。

## 3. 固定幅

### 3.1 一時の正確な整数（`proof/wide.rs`、Lean の `temporaryProduct`・`decimalAligned` の計算域）

```rust
/// 符号と u32 の語の大きさの列。語の幅はホストに依存しない。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct WideInt { negative: bool, magnitude: Vec<u32> }
impl WideInt {
    pub fn zero() -> Self;
    pub fn from_i128<S: ActionSink>(value: i128, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Self, ProofStop>;
    /// 収まらなければ Ok(None)（保存の検査は coefficient::store）。
    pub fn to_i128<S: ActionSink>(&self, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Option<i128>, ProofStop>;
    pub fn add<S: ActionSink>(&self, other: &Self, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Self, ProofStop>;
    pub fn sub<S: ActionSink>(&self, other: &Self, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Self, ProofStop>;
    pub fn mul<S: ActionSink>(&self, other: &Self, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Self, ProofStop>;
    pub fn neg<S: ActionSink>(&self, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Self, ProofStop>;
    pub fn mul_pow10<S: ActionSink>(&self, exponent: u32, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Self, ProofStop>;
    pub fn compare<S: ActionSink>(&self, other: &Self, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<std::cmp::Ordering, ProofStop>;
    pub fn is_zero(&self) -> bool;
    pub fn is_negative(&self) -> bool;
}
```

確度: 未確定（第21節の 2）。

### 3.2 係数（`proof/coefficient.rs`、Lean の `CoefficientModel`・`storeCoefficient`）

```rust
pub const STORAGE_BITS: u32 = 128;                     // CoefficientModel.storageBits、ProofContract.coefficientBits
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Binary { Add, Sub, Mul, Divide }              // CoefficientModel.Binary（4）
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CoefficientFailure { NotRepresented, ZeroDivisor }
/// binary: 入力と結果が保存幅に収まり、零除数でないときだけ成功。除算はユークリッド除算。
pub fn binary<S: ActionSink>(op: Binary, a: i128, b: i128, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Result<i128, CoefficientFailure>, ProofStop>;
pub fn neg<S: ActionSink>(a: i128, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Result<i128, CoefficientFailure>, ProofStop>;
/// storeCoefficient: 収まらなければ ProofStop::CoefficientRepresentation。
pub fn store<S: ActionSink>(value: &WideInt, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<i128, ProofStop>;
```

外側の `Result` は steps の停止、内側の `Result` は部分演算の失敗である。確度: 確かめた（ユークリッド除算と u64 の最大値の二乗。results.md 第3節）。

## 4. 証明書のデータ（`proof/certificate.rs`）

```rust
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)] pub struct RefIx(pub u32);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)] pub struct CertIx(pub u32);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)] pub struct EqIx(pub u32);
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Linear { pub coefficients: Vec<i128>, pub bound: i128 }      // Linear
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LinearStep {                                                   // LinearStep（2）
    Combine { terms: Vec<(u32, i128)>, expected: Linear },
    Round { source: u32, divisor: i128, expected: Linear },
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EqualityMode { Structural, Integer }                           // EqualityMode（2）
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum EqNode {                                                       // EqProof（9）
    Refl, Symm(EqIx), Trans { middle: Term, left: EqIx, right: EqIx }, Add(EqIx, EqIx),
    Neg(EqIx), Scale(i128, EqIx), Hyp(u32), Field(EqIx), Measure(EqIx),
}
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum BuiltinLemma {                                                 // BuiltinLemma（14）
    Closed, LengthNonnegative, MeasureNonnegative, BooleanApart, CompareComplement, CharactersSubset,
    ConstructorApart, SameObservation, ScalarOrder, CharacterCodeRange, CharacterCompare, FloatCompareClass,
    FieldAtom { sort: Sort, constructors: Vec<ConName> }, Measured,
}
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PreparedLeaf { pub predicate: Pred, pub lemma: BuiltinLemma, pub arguments: Vec<Term>, pub references: Vec<u32> } // PreparedLeaf（構成子の名前は Term::String で渡す。Lean と同じ）
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RefutationNode {                                               // Refutation（9）
    Consume(RefIx), Cases(RefIx, RefIx), Derive(LinearStep, RefIx), CloseLinear(u32),
    CloseAtom { positive: u32, negative: u32 }, Split { key: u32, cut: i128, left: RefIx, right: RefIx },
    DiscardTodo(RefIx), DiscardFact(u32, RefIx), Builtin(Box<PreparedLeaf>, RefIx),
}
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CertificateNode {                                              // Certificate（7）
    Use(u32), Leaf(Box<PreparedLeaf>),
    Substitute { predicate: Box<Pred>, left: Box<Term>, right: Box<Term>, eq: EqIx, proof: CertIx, mode: EqualityMode },
    Consume(CertIx), Cases(CertIx, CertIx), Discard(CertIx), Refute(RefIx),
}
/// 平らな配列の証明書。木に限る（J-R20-10）: 子の番号は親より小さい、各節は一度だけ参照される、
/// 根から全ての節に届く、配列をまたぐ参照は相手の配列の範囲内。節の数が Lean の木の節の数と一致する。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct CertificateTree { refutations: Vec<RefutationNode>, certificates: Vec<CertificateNode>, equalities: Vec<EqNode>, root: Option<CertIx> }
impl CertificateTree {
    pub fn new() -> Self;
    pub fn push_refutation<S: ActionSink>(&mut self, node: RefutationNode, meter: &mut StepMeter<'_, S>) -> Result<Result<RefIx, Malformation>, ProofStop>;
    pub fn push_certificate<S: ActionSink>(&mut self, node: CertificateNode, meter: &mut StepMeter<'_, S>) -> Result<Result<CertIx, Malformation>, ProofStop>;
    pub fn push_equality<S: ActionSink>(&mut self, node: EqNode, meter: &mut StepMeter<'_, S>) -> Result<Result<EqIx, Malformation>, ProofStop>;
    /// 根を決め、届かない節が無いことを確かめる。
    pub fn set_root<S: ActionSink>(&mut self, root: CertIx, meter: &mut StepMeter<'_, S>) -> Result<Result<(), Malformation>, ProofStop>;
    pub fn root(&self) -> Option<CertIx>;
    pub fn refutation(&self, ix: RefIx) -> Option<&RefutationNode>;
    pub fn certificate(&self, ix: CertIx) -> Option<&CertificateNode>;
    pub fn equality(&self, ix: EqIx) -> Option<&EqNode>;
    /// 外から受けた節の列（R50 の読者・テスト）。全ての節に push・set_root と同じ検査を行う。
    pub fn from_parts<S: ActionSink>(refutations: Vec<RefutationNode>, certificates: Vec<CertificateNode>, equalities: Vec<EqNode>, root: CertIx, meter: &mut StepMeter<'_, S>) -> Result<Result<Self, Malformation>, ProofStop>;
    /// 節の総数（ProofMeasures の最終の証明書の節の数。木なので展開の節の数と同じ）。
    pub fn node_count(&self) -> u64;
}
```

`Term`・`Pred`・`Sort`・`ConName` は `types::refine`、`BindingId` は `base`。再開2で迂回の `LeafArg` を除いた（J-R20-1 の決定）。2026-11-13（取りまとめ、R20.05 の点検）: `Substitute` の三つの欄を `Box` に入れた。欄を直接持つと他の構成子より 200 バイトを超えて大きくなり、`clippy::large_enum_variant` を AGENTS.md の許可の表の外で許すことになるためである。Lean の構成子との対応（欄の数と順）は変わらない。`NnfArena` に `len` の対の `is_empty` を足した（`clippy::len_without_is_empty`）。確度: 子の番号の規則は確かめた（`<tmp>` の写し）。一度だけ参照・届く・配列をまたぐ検査は未確定（第21節の 3。.05 で確かめる）。

## 5. 問い合わせ（`proof/query.rs`）

```rust
/// 葉の問い合わせ一つ（Lean の LogicCertificate.result の Φ と goal）。前提は並びの順に読む。
#[derive(Clone, PartialEq, Debug)]
pub struct LogicQuery { pub premises: Vec<Pred>, pub goal: Pred, pub sorts: VarSorts }
/// 問い合わせに現れる値の変数の sort。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct VarSorts { entries: std::collections::BTreeMap<TermVar, Sort> }
impl VarSorts {
    pub fn new() -> Self;
    /// 同じ変数を違う sort で二度入れたら Err。
    pub fn insert(&mut self, var: TermVar, sort: Sort) -> Result<(), QueryError>;
    pub fn get(&self, var: &TermVar) -> Option<Sort>;
}
impl SortCtx for VarSorts { /* bound・local・arg_slot を entries から引く */ }
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum QueryError {
    /// 前提か結論が sort の検査を通らない（問い合わせを作った側の不具合。Lean の LeCertificate.check の Pred.Sorted に当たる条件）。
    IllSorted(SortError),
    ConflictingSort(TermVar),
    /// 関数の @proofSteps が 0（構文解析が断るはずの値）。
    ZeroFunctionLimit,
    /// 文脈の型の篩に、自身以外の値の束縛の番号が残る。
    OpenContext,
}
```

`BTreeMap` の鍵の `TermVar` は .04 の手書きの `Ord` を使う（探索の数える比較とは別。問い合わせを作る側の仕事で、steps に数えない）。確度: 未確定（第21節の 4）。

## 6. 結果（`proof/outcome.rs`）

```rust
#[derive(Clone, PartialEq, Debug)]
pub enum Decision {
    /// 検査器が受理した証明書。
    Proved { certificate: CertificateTree },
    /// 元の型に属する具体値で確かめた反例（J-R20-2 の決定の案 B）。
    Refuted(Counterexample),
    /// 実現できなかった候補（候補不足）。
    Unproved(Candidate),
    /// steps の超過か係数の表現外。
    Unknown(UnknownReason),
    /// 検査器が証明書を断ったか、探索・実現・入口の内部の不具合で止まった
    /// （処理系の不具合）。
    Rejected(Malformation),
}
impl Decision { pub fn is_proved(&self) -> bool; }
#[derive(Clone, PartialEq, Debug)]
pub struct Counterexample { pub assignment: Vec<(TermVar, Term)> }     // 値は閉じた項
#[derive(Clone, PartialEq, Debug)]
pub struct Candidate { pub keys: Vec<(Term, i128)>, pub reason: UnrealizedReason }
/// 量ごとの数。上限ではない（O025）。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ProofMeasures {
    /// 前提と結論の述語と項の節の数（入力の走査）。
    pub input_nodes: u64,
    /// 探索が作った線形式と葉の数（使わなかったものを含む累計）。
    pub generated_constraints: u64,
    /// 最終の証明書の節の数。
    pub certificate_nodes: u64,
    /// 枝の facts へ足した要素の累計（取り消したものを含む）。
    pub appended_facts: u64,
    /// 探索した枝の数。
    pub branches: u64,
}
#[derive(Clone, PartialEq, Debug)]
pub struct ProofOutcome {
    pub decision: Decision,
    pub usage: StepUsage,
    pub limit: StepLimit,
    pub version: &'static str,          // STEPS_VERSION
    pub measures: ProofMeasures,
}
/// 人向けの確認と診断に渡す形。証明書と節の番号を持たない（O152・D36）。
/// 反例は結果を指す参照で持ち、作るときに複製しない（J-R20-12 の案 A。report は O(1)）。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ProofReport<'a> {
    pub kind: ReportKind,
    pub used: u64,
    pub limit: u64,
    pub source: LimitSource,
    pub version: &'static str,
    pub counterexample: Option<&'a Counterexample>,
    pub unrealized: Option<UnrealizedReason>,
    pub unknown: Option<UnknownReason>,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ReportKind { Proved, Refuted, Unproved, Unknown, Rejected }
impl ProofOutcome { pub fn report(&self) -> ProofReport<'_>; }
impl ReportKind { pub fn text(self) -> &'static str; }
```

確度: 未確定（第21節の 5）。

## 7. 理由

```rust
// proof/outcome.rs
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UnknownReason { StepsExhausted, CoefficientRepresentation }      // 二つだけ（U08 の案 A）
impl UnknownReason { pub fn from_stop(stop: ProofStop) -> Option<Self>; } // Malformed は None
impl UnknownReason { pub fn text(self) -> &'static str; }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UnrealizedReason {
    NegativeMeasure, StringLengthsInconsistent, NonEmptyCollection, InvalidCharacterCode,
    UnsupportedKey, UnconstrainedAtom, PremiseNotTrue, GoalNotFalse,
}
impl UnrealizedReason { pub fn text(self) -> &'static str; }
// proof/certificate.rs（.05。.09 の certificate_keys・.13 の check_linear_step が最初に使うので、群 A で置く）
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CheckFailure { Malformed(Malformation), Stopped(ProofStop) }  // Stopped(Malformed) は作らない
// proof/certificate.rs
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Malformation {
    // 配列の形（木の規則）
    ForwardChild, SharedChild, UnreachableNode, CrossReferenceOutOfRange, MissingRoot,
    // 枝の読み
    ReferenceOutOfRange, FactOutOfRange, KeyOutOfRange, WrongFactKind, WrongTodoShape, EmptyTodo,
    // 線形の導出と閉鎖
    LengthMismatch, NegativeMultiplier, NonPositiveDivisor, BadRounding, ExpectedMismatch, NotContradiction, AtomMismatch,
    // 正規化・葉・等号・結論
    NormalizeFailed, LeafRejected, EqProofRejected, RewritePosition, UsePredicateMismatch, GoalMismatch,
    // 内部の不具合（Lean に無い。処理系の不具合の分類）
    Internal,
}
```

`Internal` は 2026-11-14 に RV-R20.G の所見3 の処置で足した。探索・実現・入口の内部の不具合（`ProofStop::Malformed`）を表し、Lean の `classify` が `.stopped .malformed` を `.rejected` へ写すのに合わせて `Rejected(Internal)` とする。Lean に対応する構成子は無い（処理系の不具合の分類）。`proof::text` の `REJECTED` は、検査器の拒否と内部の不具合の両方を表す文にした。

再開1で `SortMismatch`・`UnknownField` を除いた（検査器は raw の検査だけを行う。J-R20-8）。sort の検査は `decide` の入口の `QueryError::IllSorted` に置く。`SharedChild`・`UnreachableNode`・`CrossReferenceOutOfRange` を足した（所見5・7）。Lean の raw の検査器は理由を持たない `false` を返すので、理由の構成子は処理系だけの詳細であり、受理と拒否は Lean と一致させる。確度: 未確定（第21節の 5。.24 で過不足を確かめる。足すときは取りまとめへ報告する）。

## 8. 上限（`proof/query.rs`）

```rust
/// 仮の値（D44）。R70 の測り直しの後に設計者が決める。
pub const DEFAULT_PROOF_STEPS: u64 = 100_000;
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LimitSource { Function(Span), CommandLine, EntryPackage, DependencyPackage, Default }
impl LimitSource { pub fn text(self) -> &'static str; }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StepLimit { pub value: u64, pub source: LimitSource }
impl StepLimit {
    pub fn default_limit() -> Self;                 // DEFAULT_PROOF_STEPS と LimitSource::Default
    /// 関数の指定（値と元位置）があればそれを優先する（01-12「篩を含む表層の検査と受理」）。0 は QueryError::ZeroFunctionLimit。
    pub fn for_function(function: Option<(u64, Span)>, inherited: StepLimit) -> Result<StepLimit, QueryError>;
}
```

`proof` を `typeck` に依存させないため、`typeck::refine_query::function_limit`（第19節）が `ProofSteps` の `value` と `span` を渡す。`CommandLine`・`EntryPackage`・`DependencyPackage` を作るのは R70。確度: 未確定（第21節の 7）。

## 9. 項の操作・鍵と連言

### 9.0 計上する項の操作（`proof/term.rs`、単位 .07）

```rust
pub fn term_eq<S: ActionSink>(left: &Term, right: &Term, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<bool, ProofStop>;   // termEq
pub fn pred_eq<S: ActionSink>(left: &Pred, right: &Pred, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<bool, ProofStop>;   // predEq
pub fn term_hash<S: ActionSink>(term: &Term, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<u64, ProofStop>;
pub fn clone_term<S: ActionSink>(term: &Term, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Term, ProofStop>;
pub fn clone_pred<S: ActionSink>(pred: &Pred, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Pred, ProofStop>;
pub fn pred_size<S: ActionSink>(pred: &Pred, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<u64, ProofStop>;
/// Pred.open p t（番号 0 を t へ、1 以上を一つ下げる）。
pub fn open<S: ActionSink>(pred: &Pred, term: &Term, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Pred, ProofStop>;
/// Pred::check_sorts と同じ規則を数えながら行う。
pub fn check_sorts<S: ActionSink>(pred: &Pred, ctx: &dyn SortCtx, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Result<(), SortError>, ProofStop>;
```

`term_hash` は処理系の中で決まる関数で計算し、値を外へ出さない。確度: 未確定（第21節の 8）。

### 9.1 連言と線形の鍵（`proof/keys.rs`）

```rust
pub fn conjuncts<S: ActionSink>(pred: &Pred, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Vec<Pred>, ProofStop>;      // Pred.conjuncts
pub fn of_conjuncts<S: ActionSink>(preds: Vec<Pred>, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Pred, ProofStop>;    // Pred.ofConjuncts
pub fn term_linear_keys<S: ActionSink>(term: &Term, out: &mut Vec<Term>, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<(), ProofStop>; // Term.linearKeys
pub fn pred_linear_keys<S: ActionSink>(pred: &Pred, out: &mut Vec<Term>, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<(), ProofStop>; // Pred.linearKeys
```

### 9.2 鍵の表（`proof/keys.rs`）

```rust
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct KeyTable { keys: Vec<Term>, index: std::collections::HashMap<u64, Vec<u32>> }
impl KeyTable {
    pub fn from_keys<S: ActionSink>(keys: Vec<Term>, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Self, ProofStop>;
    pub fn len(&self) -> u32;
    pub fn is_empty(&self) -> bool;                // len の対（2026-11-13、R20.09）
    pub fn get(&self, index: u32) -> Option<&Term>;
    /// keyIndex: 最初の構造一致。
    pub fn lookup<S: ActionSink>(&self, term: &Term, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Option<u32>, ProofStop>;
}
/// Certificate.keys premise goal c（premise.linearKeys ++ goal.linearKeys ++ c.extraKeys）。
pub fn certificate_keys<S: ActionSink>(premise: &Pred, goal: &Pred, certificate: &CertificateTree, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<KeyTable, CheckFailure>;
/// Refutation.keys（refute の節の鍵）。
pub fn refutation_keys<S: ActionSink>(tree: &CertificateTree, root: RefIx, out: &mut Vec<Term>, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<(), CheckFailure>;
```

## 10. 否定標準形（`proof/nnf.rs`）

### 10.1 線形化

```rust
/// linearize: 鍵が無ければ Ok(None)。係数の表現外は Err(CoefficientRepresentation)。
pub fn linearize<S: ActionSink>(keys: &KeyTable, term: &Term, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Option<(Vec<i128>, i128)>, ProofStop>;
pub fn key_coefficients<S: ActionSink>(n: u32, key: u32, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Vec<i128>, ProofStop>;   // keyCoefficients
```

### 10.2 正規化

```rust
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)] pub struct NnfIx(pub u32);
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NnfNode { Truth, Falsity, Linear(Linear), Literal { atom: Pred, negative: bool }, And(NnfIx, NnfIx), Or(NnfIx, NnfIx) } // NNF（6）
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct NnfArena { nodes: Vec<NnfNode> }
impl NnfArena {
    pub fn new() -> Self;
    pub fn push<S: ActionSink>(&mut self, node: NnfNode, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<NnfIx, ProofStop>;
    pub fn get(&self, ix: NnfIx) -> Option<&NnfNode>;
    pub fn len(&self) -> u32;
    pub fn is_empty(&self) -> bool;                // len の対（2026-11-13、R20.05）
    /// 枝を出るときに長さを戻す（作った節の後始末の予約は呼ぶ側の取り消しの記録が持つ）。
    pub fn truncate<S: ActionSink>(&mut self, len: u32, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<(), ProofStop>;
}
/// normalize keys p negative。線形化の失敗は Ok(None)。
pub fn normalize<S: ActionSink>(keys: &KeyTable, pred: &Pred, negative: bool, arena: &mut NnfArena, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Option<NnfIx>, ProofStop>;
```

### 10.3 述語への写し

```rust
pub fn linear_to_pred<S: ActionSink>(keys: &KeyTable, linear: &Linear, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Pred, ProofStop>;  // Linear.toPred
pub fn nnf_to_pred<S: ActionSink>(keys: &KeyTable, arena: &NnfArena, ix: NnfIx, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Pred, ProofStop>; // NNF.toPred
```

確度: 未確定（第21節の 9）。

## 11. 線形の導出の検査（`proof/linear_step.rs`）

```rust
/// LinearStep.check n facts step。facts は枝の facts の NNF の番号の並び。成功なら結果の線形式。
pub fn check_linear_step<S: ActionSink>(n: u32, facts: &[NnfIx], arena: &NnfArena, step: &LinearStep, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Linear, CheckFailure>;
```

確度: 確かめた（Lean の `linearCombination` と `LinearStep.check` の引数と照らした）。

## 12. 検査器（`proof/kernel/`。raw の検査だけ。J-R20-8）

### 12.1 反証（`kernel/branch.rs`・`kernel/refute.rs`）

```rust
/// CertificateKernel.refute keys todo facts r。todo は [start]、facts は空から始まる。
pub fn refute<S: ActionSink>(keys: &KeyTable, start: NnfIx, arena: &mut NnfArena, tree: &CertificateTree, root: RefIx, meter: &mut StepMeter<'_, S>) -> Result<(), CheckFailure>;
```

枝の状態（facts と todo の一本の配列、取り消しの記録とその予約）は `kernel/branch.rs` の非公開の型でよい。確度: 未確定（第21節の 9）。

### 12.2 等号（`kernel/eq.rs`）

```rust
/// EqProof.checkRaw Φ mode t u c。
pub fn check_eq<S: ActionSink>(premises: &[Pred], mode: EqualityMode, left: &Term, right: &Term, tree: &CertificateTree, proof: EqIx, meter: &mut StepMeter<'_, S>) -> Result<(), CheckFailure>;
/// rewritePosition p mode。
pub fn rewrite_position<S: ActionSink>(pred: &Pred, mode: EqualityMode, meter: &mut StepMeter<'_, S>) -> Result<bool, ProofStop>;
```

`Pred.open` は第9.0節の `term::open` を使う。

### 12.3 入口（`kernel/mod.rs`・`kernel/certificate.rs`）

```rust
/// CertificateKernel.check (ofConjuncts premises) goal c。前提を ofConjuncts してから conjuncts で分けて
/// Certificate.check へ渡す（Lean の LogicCertificate.result が使う入口）。鍵と NNF は自分で作る。
pub fn check_certificate<S: ActionSink>(premises: &[Pred], goal: &Pred, certificate: &CertificateTree, meter: &mut StepMeter<'_, S>) -> Result<(), CheckFailure>;
/// Certificate.check Φ goal c。前提の列を分解せずに受ける（Lean の例と R50 の比較の入口）。
pub fn check_certificate_list<S: ActionSink>(premises: &[Pred], goal: &Pred, certificate: &CertificateTree, meter: &mut StepMeter<'_, S>) -> Result<(), CheckFailure>;
```

再開1で、問い合わせの sort（`VarSorts`）の引数を除いた。検査器は sort と欄の宣言を検査しない（Lean の上層の `checkIn` は R20 の対象外。J-R20-8）。確度: 確かめた（Lean の `Certificate.check`・`CertificateKernel.check`・`LogicCertificate.result` と、`legacySix` が `Certificate.check` の例であることを読んだ。取りまとめも所見6を確かめた）。

## 13. 閉じた評価（`proof/closed.rs`、Lean の `evalWith`・`evalClosed`・`closedTrue`・`sameClosedObservation`）

```rust
/// 閉じた項の値。評価できなければ None。整数は数学の整数で持つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ClosedValue { Integer(WideInt), Term(Term) }
pub fn eval_term<S: ActionSink>(term: &Term, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Option<ClosedValue>, ProofStop>;
/// Lean の `evalClosed`（強い Kleene の三値）。閉じていない述語は `None`。
pub fn eval_pred<S: ActionSink>(pred: &Pred, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Option<bool>, ProofStop>;
pub fn closed_true<S: ActionSink>(pred: &Pred, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<bool, ProofStop>;
pub fn same_closed_observation<S: ActionSink>(left: &Term, right: &Term, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<bool, ProofStop>;
/// 変数を閉じた項へ置き換えてから評価する（反例の確認）。
pub fn eval_pred_with<S: ActionSink>(pred: &Pred, assignment: &[(TermVar, Term)], phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Option<bool>, ProofStop>;
```

確度: 確かめた（2026-11-13、RV-R20.C。#11 を閉じた）。
2026-11-13（RV-R20.C の処置、取りまとめの判断。設計者の不在中の委任により推す案で決めた）: 第13・14節の関数に計上の段 `phase: Phase` を足した。群 D の検査器は `Phase::CheckCertificate`、群 E の探索は `Phase::Search` で呼ぶ。`candidates` は `FieldAtom`・`Measured` も含めて Lean の `BuiltinSchema.candidates` と同じ集合を返す一つの入口とし、`check_raw` はそれを使う。`eval_pred` は Lean の `evalClosed`（閉じた述語だけを評価し、閉じていなければ `None`）に当たり、`eval_pred_with` が `evalWith` に当たる。`ClosedValue` の整数の位置は `i128` に限る（.42 の「処理系が Lean より狭い点」に載せる）。


## 14. 登録済みの論理補題（`proof/builtin/`）

### 14.1 候補（`builtin/schema.rs`、Lean の `BuiltinSchema.candidates`）

```rust
/// candidates lemma arguments。Lean と同じ順と同じ集合（data の observationAtom と、名前を Term::String で受ける constructorApart を含む。J-R20-1 の決定）。
pub fn candidates<S: ActionSink>(lemma: &BuiltinLemma, arguments: &[Term], phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Vec<Pred>, ProofStop>;
```

### 14.2 欄の関係（`builtin/field.rs`）

```rust
pub fn field_relation<S: ActionSink>(sort: &Sort, constructors: &[ConName], measure: Option<Measure>, left: &Term, right: &Term, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Pred, ProofStop>; // fieldRelation
pub fn field_candidates<S: ActionSink>(sort: &Sort, constructors: &[ConName], arguments: &[Term], phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Vec<Pred>, ProofStop>; // fieldCandidates
pub fn measured_candidates<S: ActionSink>(left: &Term, right: &Term, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Vec<Pred>, ProofStop>; // measuredCandidates
```

再開1で `field_relation` に計上器を足した（所見3。述語の節を作る直前に数える）。

### 14.3 欠番

（探索の側の葉の選び方は第15節に置いた。番号を詰めない。）

### 14.4 葉の検査（`builtin/mod.rs`、Lean の `PreparedLeaf.checkRaw`）

```rust
/// fact(i) は枝の i 番目の事実を述語として返す（参照された番号だけを写す）。
/// closed・lengthNonnegative は Lean と同じく未使用の引数と参照を許す（J-R20-11）。
pub fn check_raw<S: ActionSink>(leaf: &PreparedLeaf, fact: &mut dyn FnMut(u32, &mut StepMeter<'_, S>) -> Result<Option<Pred>, ProofStop>, phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<bool, ProofStop>;
```

確度: 未確定（第21節の 12）。

## 15. 探索（`proof/search/`）

```rust
pub enum SearchResult {
    /// 全ての枝を閉じた証明書。
    Closed(CertificateTree),
    /// 開いた枝の候補。
    Open(Candidate),
    /// steps の超過か係数の表現外。
    Stopped(ProofStop),
}
pub fn search<S: ActionSink>(premises: &[Pred], goal: &Pred, sorts: &VarSorts, meter: &mut StepMeter<'_, S>, measures: &mut ProofMeasures) -> SearchResult;
```

`SearchResult` は `Clone, PartialEq, Debug` を導出する。確度: 未確定（第21節の 13）。

## 16. 算術（`proof/arith/`）

```rust
/// 枝の葉の線形式（facts の番号と線形式）に対する算術の結果。
pub enum ArithOutcome {
    /// 証明書の節を足して閉じた（足した節の根）。
    Closed(RefIx),
    /// 整数の割当（鍵の番号ごとの値）。
    Model(Vec<(u32, i128)>),
    Stopped(ProofStop),
}
pub fn close_branch<S: ActionSink>(keys: &KeyTable, facts: &[(u32, Linear)], next_fact: u32, tree: &mut CertificateTree, meter: &mut StepMeter<'_, S>, measures: &mut ProofMeasures) -> ArithOutcome;
```

`next_fact` は、検査器が同じ枝で次に足す事実の番号。`Model` は、整数の割当を
作れなかったとき（有理数の解が無い、または作った割当が事実を満たさない）に空の
割当を返す。呼ぶ側は空の割当を「閉じなかった」として扱い、証明書の受理には使わない。
保存幅の外で割当を確かめられない場合は、空の割当にせず
`Stopped(CoefficientRepresentation)` を返す（2026-11-14、RV-R20.F の所見7）。
確度: 未確定（第21節の 13）。

## 17. 反例の実現（`proof/realize.rs`）

```rust
/// 候補を元の値へ写し、閉じた評価で前提が真・結論が偽なら反例、他は候補不足。
pub fn realize<S: ActionSink>(query: &LogicQuery, candidate: Candidate, meter: &mut StepMeter<'_, S>) -> Result<Result<Counterexample, Candidate>, ProofStop>;
```

確度: 未確定（J-R20-2 の答え）。

## 18. 判定の入口（`proof/decide.rs`）

```rust
/// 葉の問い合わせ一つを判定する。with_meter で計上器を作り、探索の後に同じ計上器で検査器を走らせ、受理したときだけ Proved。
pub fn decide(query: &LogicQuery, limit: StepLimit) -> Result<ProofOutcome, QueryError>;
/// 操作の記録を取る版（R50 の書き出しとテスト）。
pub fn decide_recorded<S: ActionSink>(query: &LogicQuery, limit: StepLimit, sink: S) -> Result<(ProofOutcome, S), QueryError>;
```

確度: 未確定（第21節の 5）。

## 19. 葉の問い合わせの写し（`typeck/refine_query.rs`）

```rust
#[derive(Clone, PartialEq, Debug)]
pub enum QueryShape {
    /// 頂上の篩の葉の問い合わせ。
    Leaf(Box<crate::proof::query::LogicQuery>),
    // 2026-11-14、R20.39 のずれ 2 の取りまとめの判断: clippy の large_enum_variant を許可せずに通すため箱に入れた。
    /// 行き先の型のどこにも篩を持たない（義務ではない）。
    NoRefinement,
    /// 構造の分解が要る（R10b の受け持ち）。受理ではない。
    NeedsDecomposition,
}
/// Ty.carrierFacts（七整数と Byte の上下端、Decimal の表現可能性。篩型は芯の事実）。self は TermVar::Bound(0)。
pub fn carrier_facts(ty: &Ty) -> Vec<Pred>;
/// Ty.assume（継続の型を除き、値域の事実と篩の述語を連ねる）。
pub fn assume(ty: &Ty) -> Vec<Pred>;
/// RefineOutcome の頂上の篩から葉の問い合わせを作る（assumptions Γ Φ a の形）。
pub fn leaf_query(outcome: &RefineOutcome) -> Result<QueryShape, crate::proof::query::QueryError>;
/// 関数の @proofSteps を上限に写す。
pub fn function_limit(proof_steps: &crate::base::BindingMap<ProofSteps>, def: BindingId, inherited: crate::proof::query::StepLimit) -> Result<crate::proof::query::StepLimit, crate::proof::query::QueryError>;
```

型検査の側の写しは steps を数えない（問い合わせを作る仕事は判定の手続きの外。判定の入口の入力の走査で数える）。確度: 未確定（第21節の 14）。

## 20. 件数の集計

| 区分 | 新規 | 変更 |
|---|---:|---:|
| 型（enum・struct・trait） | 51（steps 11: `Phase`・`Operation`・`Cleanup`・`ProofStop`・`Ticket`・`Action`・`ActionSink`・`NoRecord`・`ActionLog`・`StepUsage`・`StepMeter`。固定幅 3: `WideInt`・`Binary`・`CoefficientFailure`。構成子の名前 1: `ConName`（`types/refine.rs`）。証明書 12: `RefIx`・`CertIx`・`EqIx`・`Linear`・`LinearStep`・`EqualityMode`・`EqNode`・`BuiltinLemma`・`PreparedLeaf`・`RefutationNode`・`CertificateNode`・`CertificateTree`。問い合わせと上限 5: `LogicQuery`・`VarSorts`・`QueryError`・`LimitSource`・`StepLimit`。結果と理由 11: `Decision`・`Counterexample`・`Candidate`・`ProofMeasures`・`ProofOutcome`・`ProofReport`・`ReportKind`・`UnknownReason`・`UnrealizedReason`・`CheckFailure`・`Malformation`。鍵と NNF 4: `KeyTable`・`NnfIx`・`NnfNode`・`NnfArena`。閉じた評価 1: `ClosedValue`。探索と算術 2: `SearchResult`・`ArithOutcome`。写し 1: `QueryShape`。再開2で `LeafArg` を除き `ConName` を足した） | 4（`SortCtx` に既定の実装を持つ `arg_slot` を足す。`Term` の trait を導出から手書きへ。この二つは署名を変えない。`Pred::ConstructorIs` の欄と `Term::DataValue` の欄を `BindingId` から `ConName` へ（J-R20-1 の決定）） |
| 構成子（enum の変種） | 1（`Malformation::Internal`。RV-R20.G の所見3 の処置で足した。Lean に無い処理系の不具合の分類） | 0 |
| 公開の関数（`pub fn`。トレイトの実装の関数を除く） | 107（再開1の 95 に `ConName` の 6 を足した 101 に、`KeyTable::is_empty`・`NnfArena::is_empty` の 2 と、R20.40 で足した四つの読み出し `ReportKind::text`・`UnknownReason::text`・`UnrealizedReason::text`・`LimitSource::text` を足した数。R20.42 で実装を数え直した。内訳は `r20/r20.42/correspondence.md`） | 2（`Term::sort` と `check_references` の `ArgSlot` の腕の振る舞い） |
| 定数 | 3（`STEPS_VERSION`・`STORAGE_BITS`・`DEFAULT_PROOF_STEPS`） | 0 |
| 既存のファイルの一行の宣言 | 3（`lib.rs` の `pub mod proof;`、`typeck/mod.rs` の `pub mod refine_query;`、`typeck/tests.rs` の `mod refine_query;`） | — |

数え方: 第1〜19節の ` ```rust ` ブロックの `pub enum`・`pub struct`・`pub trait` と `pub fn` を数える。R20.40 で足した四つの読み出し（`ReportKind::text`・`UnknownReason::text`・`UnrealizedReason::text`・`LimitSource::text`）も第6〜8節のブロックに書いた。型は 51（第1.2節の既存の `SortCtx` は新規に数えない）、公開の関数は 107 である。R20.42 で実装を数え直して 107 に直した。`Malformation::Internal` は既存の型の構成子を一つ足すので、型の数は変えず、構成子の欄に 1 と数える。J-R20-1 の決定で変える二つの欄を除き、既存の公開の型の欄と構成子、既存の公開の関数の引数と戻り値は変えない。

## 21. 未確定の点

| # | 点 | 確かめる単位 |
|---:|---|---|
| 1 | `work_many` の停止した接頭辞の扱いと `ActionSink` の記録の形（R50 の書き出しに足りること） | .01（R50 の詳細化で照らす）。**閉じた**（2026-11-13、群 A。RV-R20.A。停止の理由は記録でなく戻り値にあることを R50 の詳細化で書き出しの形に入れる） |
| 2 | `WideInt` の語の幅と計上の粒度 | .02。**閉じた**（2026-11-13、群 A。RV-R20.A の所見1の処置の後） |
| 3 | 木の規則（一度だけ参照・届く・配列をまたぐ範囲）の検査の形、`Box<PreparedLeaf>` | .05。**閉じた**（2026-11-13、群 A。RV-R20.A の所見2の処置の後） |
| 4 | `VarSorts` の `BTreeMap<TermVar, Sort>` と `SortCtx` の実装 | .06。**閉じた**（2026-11-13、群 A） |
| 5 | `Decision`・`ProofOutcome`・`ProofReport`・`Malformation` の欄と構成子が R10b・R60 の読む形に足りること | .06・.24・.36（R10b・R60 の詳細化で照らす）。**群 A の範囲で閉じた**（2026-11-13。`Malformation` の過不足は .24。RV-R20.A の所見9: R10b は `decide` の戻り値だけを型付けの根拠にする、`usage.limit` と `limit.value` の一致を .36 で確かめる、`CheckFailure` を作る関数を .13 で一つに絞る） |
| 6 | （再開1で確かめた。`ArgSlot` を断る経路は `Term::sort` と `check_references` の二つ。.04 で両方を直す） | — |
| 7 | `LimitSource` の種類 | .40（R70 の詳細化で照らす） |
| 8 | 項の hash の計算の計上の粒度 | .07。**閉じた**（2026-11-13、群 B。RV-R20.B。`scope::Target` の内部は .43 の付表に残す。hash の値はホストの `usize` の幅に依るので R50 で書き出さない） |
| 9 | 検査器と探索が別々に `NnfArena` と枝の状態を持つこと | .20・.25 |
| 10 | （再開1で決めた。検査器は raw の検査だけ。J-R20-8） | — |
| 11 | `ClosedValue` の形 | .14。**閉じた**（2026-11-13、群 C。`i128` の制約を .42 に載せる） |
| 12 | 葉の検査が参照された事実だけを写す閉包の形 | .19・.21。**閉じた**（2026-11-13、群 D。RV-R20.D）。形は群 C で確かめた（`fact` の約束を `check_raw` の `///` に書く）。.21 で `facts.map (NNF.toPred keys)` の i 番目を返すこと・範囲外で `Ok(None)` を確かめて閉じる |
| 13 | `SearchResult`・`ArithOutcome` と `next_fact` の受け渡し | .25・.30 |
| 14 | `leaf_query` が読む `RefineOutcome`・`RefinedTy` の読み出しの形 | .38・.39 |
| 15 | `Term` の手書きの `Debug` が導出と同じ書式になること | .04。**`{:?}` に限って閉じた**（2026-11-13、群 A。`{:#?}` の整形は導出と違う） |
| 16 | 宣言された構成子の `ConName` の字面 "#<n>" と、Lean の交換の構成子の名前（`Materials.constructors` の名前）の対応 | R50 の詳細化（R20 は字面の一意性だけを .04a で確かめる） |
| 17 | `ConName` の順序（宣言された名前どうしは番号の順）で、述語の並びに依る型検査の出力・失敗型の列の表示の順が変わらないこと | .04a（`failure_types_keep_order_and_display`、R10a の既存の試験、反例の台本 87 件）。**閉じた**（2026-11-13、群 A） |
| 18 | `ProofReport<'a>` の借用の形が R60 の診断の読む形に足りること（J-R20-12） | .06・.40（R60 の詳細化で照らす） |

群 A の終わりに #1〜#5・#15・#17 を閉じる。
