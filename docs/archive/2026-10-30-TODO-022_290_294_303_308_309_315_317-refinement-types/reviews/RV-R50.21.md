# RV-R50.21 の報告（R50.21 の独立レビュー）

対象はコミット `29993a89b`（ブランチ `m014/r50.21`）で、基準は群 E の受け入れ `1a3622656` である。`git diff 1a3622656 29993a89b` と `git show 29993a89b:<パス>` で読んだ。`cargo`・`lake`・`lean`・検査の台本は走らせていない。実行しないと分からない振る舞いの所見は、机上であることを明記した。

読んだもの: `AGENTS.md` の該当節、改造の `r50/units.md` の R50.21 の行、`r50/signatures.md` の「5. 一つのプログラムを検査する道具」、`r50/detail.md` の J50-12 と 2026-11-21 の決定、`r50/r50.21/results.md` と `check_distribution.py`、`crates/benitoite/src` の差分の全体（`cli/formal_check.rs`・`cli/formal_check/cycle.rs`・`cli/mod.rs`・`lib.rs`・`main.rs`）、共用の書き出し器の差分（`catalog.rs`・`catalog_identity.rs`・`external.rs`・`program.rs`・`desugar_export.rs` は通読し、`exchange.rs`・`builtins.rs`・`named_calls.rs`・`atom_order.rs`・`scope.rs` は抜き取りと機械的な照合で確認した）。

## 判定

**条件付きで可。**

既定の構成の振る舞いは変わらず、道具の判定の経路にも、失敗・打切りを受理や一致に数える経路は見つからなかった。ただし次の条件を満たす必要がある。

- 中-1（大域の状態の規約違反）を直す。
- 中-2（文言の規約違反）を直す。
- 中-3（全件の書き出しの基準との照合）を、群 F の F-CONN の前に済ませるか、計画に割り当てる。
- 中-4・中-5（配布の台本と依存の記録）を、Linux とツールチェーンの無い macOS での残りの検査の前に直す。
- 中-6（完了条件の残り）を、単位を閉じる前に満たす。

## 判定してほしい点への答え

1. **既定の構成への影響**: 影響はない。`cli::main` は `main_with(invoke)` を呼ぶだけで、手順も読み込みも変わらない。可視性の拡大（`invoke`・`write_plain`・`usage_error`・`prelude_error`・`report_check` を `pub(crate)` に）はクレートの外へ出ない。`lib.rs` の `formal_check`・`cli_main` と、`main.rs` の分岐は、どちらも `feature = "formal-exchange"` の下にある。機能は既定で無効であり、依存も増えていない（`getrandom`・`sha2`・`serde_json` は既存の必須の依存）。組込み向けの構成の境界（Cargo の機能で外せること）は保たれている。ただし、機能を有効にしたビルドには大域の状態が入る（中-1）。
2. **`formal-check` の契約**: 次の点は契約を満たす。
   - Rust の拒否のときは、Lean を起動せず `notRun` とし、Rust の診断を通常の `check` と同じ標準エラー出力に出す。
   - 受理の条件は厳しい。`stage=rechecked`、`result={"ok":true}`、`nextRound=null`、未処理の照会なし、観測と発行の一致、`rejectedCertificates` が空、をすべて求める。照会のない入力では、初回の受理を求める。
   - 打切り（60 秒、二巡の上限、進展なし）は `stopped` とし、終了 1 になる。
   - 子の起動の失敗、待ちの失敗、報告の欠け、ハッシュと基準の不一致は、いずれも `Failure` の値として返る。
   
   範囲外の表示の出どころ（軽-1）と、分類の名の重なり（軽-2）は、改善を勧める。
3. **共用の書き出し器**: 抜き取った箇所では、`assert!`・`expect` を `require!`・`ok_or`・`return Err` に置き換えて条件を保っている。差分から消えた `assert!`/`panic!` の文言 99 種を新しい版と照合した。文言が見当たらない 2 件（`partial type`、`signature rvar outside rkinds`）も、`require_eq!` と `range_at` で同じ条件を検査している。`should_panic` の 3 件は、Err の文字列を含む panic に接続していて、期待の部分文字列も残る。試験の側には、`.ok()` や既定値で Err を落とす新しい経路はない（`try_from(..).ok() == Some(..)` の比較 3 件は同値の検査である）。`as` の数値の変換は、共用のファイルにも新しい Rust のファイルにも無い。`unwrap`・`expect`・添字は、機能付きの Clippy（記録では終了 0）が非試験のターゲットで禁じる。ただし、バイト一致の照合は三つの書き出しの試験に限られる（中-3）。
4. **実装の規約**: `unsafe` と `#[allow]` の追加はない。大域の状態（中-1）と文言（中-2）に違反がある。
5. **配布の検査**: 台本は PATH を `/usr/bin:/bin:/usr/sbin:/sbin` に絞り、ツールチェーンが PATH に無いことを確かめる。HOME も渡さない。これはツールチェーンを外した環境の近似であって、同等ではない（ファイルは絶対パスに残っている）。記録は、ツールチェーンの無い macOS と Linux での検査を未実施と明記している（中-6）。Linux の判定には誤り（中-4）があり、外部コマンドへの依存の記録（中-5）も欠けている。
6. **弱め方**: 失敗を真として返す経路、件数 0 を成功と数える経路、期待を出力から作る経路は見つからなかった。照会のない入力の受理は、初回の実入口の `ok:true` に依る（契約に合う）。試験は消されておらず、弱められてもいない。

## 所見

### 中-1 機能付きのビルドに `OnceLock` の大域の状態が入る

- 箇所: `crates/benitoite/tests/desugar_export/catalog_identity.rs` の `manifest`（10〜17 行。`static JSON: OnceLock<Result<Value, String>>`）。
- 問題: 機能 `formal-exchange` を有効にすると、`lib.rs` → `formal_check.rs`（`#[path]` で `exchange.rs`）→ `catalog.rs` → `catalog_identity.rs` の経路で、このファイルが処理系のライブラリに入る。`cfg(test)` の外にあるので、非試験のビルドにも入る。
- 根拠: AGENTS.md「大域の状態」は、`OnceLock` などの大域の可変状態を、四つの例外を除いて禁じている。基準では、このファイルは試験のビルド（`exchange_tests` と統合試験）からしか読まれていなかった。今回の変更で、本番のライブラリの構成に初めて入る。
- 修正案: `manifest()` が呼ぶたびに `CATALOG` を解析して `Value` を返すようにするか、`formal_check::exchange_material` で一度解析した値を引数で渡す。試験の側で速さが要るなら、`OnceLock` を `#[cfg(test)]` の補助に限る。例外にするなら、設計者の了承を得て「大域の状態」の一覧に加える。

### 中-2 利用者に見せる文言を処理の関数に直接書いている

- 箇所: `cli/formal_check.rs` の `USAGE`（23 行。`text` の子のモジュールの外）、`parse` の `"expected formal-check <entry> [--lean-bin <path>]"`（55 行）、`execute` の `"Rust rejected the input before producing exchange material"`・`"Rust static check failed"`（132〜135 行）、`"remove temporary directory: {error}"`（182 行）。また `cli/formal_check/cycle.rs` の `Failure` の理由の文の全体（`"report group differs"`、`"proof basis differs"`、`"exchange ended without a successful recheck"`、`"surfaceCheck round {round} exceeded {} seconds"` など 30 件余り）。
- 問題: これらは終了 1 または 2 の報告の JSON の `lean.reason` に入り、利用者が読む。終了状態 3 の、処理系の不具合を調べるための説明（`"static check did not produce material or a diagnostic"` など）とは違う。
- 根拠: AGENTS.md「文言」は、処理を書く関数の中に英語の文を直接書かず、`cli::text` か、各モジュールの `text` という子のモジュールに定数としてまとめる、と定める。
- 修正案: `formal_check::text`（`cycle` の分も含めるか、`cycle::text` を別に置く）に定数として移し、型板の値は `{name}` の形で埋める。Lean の報告と照合する理由の文字列（`"comparisonStepsExhausted"`、`"strict entry failed and the walk produced no external query"` など。cycle.rs 221〜239 行）は交換の約束事なので、名前の付いた定数の表にまとめる（軽-5 と合わせる）。

### 中-3 署名の変更の後の書き出しの一致は三つの試験でしか確かめていない

- 箇所: `results.md`「群 E の書き出しとの一致」と「局所検査」の末尾。
- 問題: 署名を変えた関数は、書き出し器のほぼ全体（`exchange.rs` の `Surface`・`Core` の 100 を超える関数）に及ぶ。それなのに、基準との照合は `export_connection_examples`・`exports_at_entry_comparison`・`export_named_calls_smoke` の 199 ファイルだけである。全件の書き出し（`export_desugar_corpus` は `#[ignore = "formal: ..."]`）は未実施と記録されている。抜き取りでは、置き換えは同値か、より厳しい（欠けた欄を Err にする）。より厳しい側の違いは試験の失敗として表に出るが、値を作り替えた箇所に違いがあれば、黙って出力が変わる恐れが机上では残る。たとえば `row["name"]` を `name(row, "name")?` に替えた箇所は、文字列のときに限り同値である。F-CONN は Rust と Lean の一致を比べるので、基準と変更後の出力の違いは、Lean も同じに扱う限り見逃す。
- 修正案: F-CONN の前に、基準 `1a3622656` と変更後で `export_desugar_corpus`（と `result_annotations.rs` の ignored の書き出し）を同じ指定で実行する。出力の一覧の SHA-256 とファイルごとのバイト一致を、199 ファイルと同じ方法で記録する。長い場合は見込み時間を示し、計画の割り当てに加える。

### 中-4 Linux の依存の判定が `/usr/lib64` の配置で誤って失敗する（机上）

- 箇所: `r50/r50.21/check_distribution.py` の `dependencies`（59〜65 行）。
- 問題: `Path(value).resolve(strict=True)` の結果を `is_relative_to("/usr/lib")` または `is_relative_to("/lib")` で判定している。`is_relative_to` はパスの成分で比べるので、`/usr/lib64/libc.so.6` は `/usr/lib` の下とみなされない。RHEL 系（Fedora を含む）の x86_64 と aarch64 は、標準ライブラリを `/lib64`（→ `/usr/lib64`）に置く。そのため、正しい配置でも `non-system ELF dependency` で止まる。失敗は安全な側に出るが、残りの Linux の検査を妨げる。机上の判断であり、実行していない。
- 根拠: Python の `PurePath.is_relative_to` は成分ごとの比較である。
- 修正案: 許す根に `/usr/lib64` と `/lib64` を加える。ELF インタプリタ（`readelf -l` の `Requesting program interpreter`）の解決先も同じ根で検査する（今は印字だけで、手で確かめる手順になっている）。

### 中-5 `surfaceCheck` が PATH 上の `sha256sum` に依存することが、配布の依存の記録に無い

- 箇所: `formal/Benitoite/Exchange/StandardSource.lean` 12 行、`ProofQueries.lean` 27 行（`IO.Process.run {cmd := "sha256sum"}`）。`check_distribution.py` 125 行は存在を確かめるだけである。`results.md`「macOS の配布検査」は一文で触れるだけで、依存の表に無い。
- 問題: signatures.md の 5 節は、動的に読むものを対象 OS の標準ライブラリに限り、「標準ライブラリ以外を検索する実行時のパスの有無も記録する」と定める。PATH で探す外部コマンドは `otool -L`・`ldd` に現れないので、記録から漏れる。古い macOS や最小の Linux の環境に `sha256sum` が無いかどうかは、確かめていない。無いときに CLI がどの分類を返すか（受理にはならないはずだが、`preparationFailed` か `toolFailure` か）も試していない。
- 修正案: 配布の前提に「PATH 上の `sha256sum`」を、確かめた OS の版とともに記録する。台本に、PATH から `sha256sum` を外した場合の 1 例を加え、受理にならず分類が決まることを確かめる。

### 中-6 完了条件のうち、二 OS のツールチェーンの無い環境での検査が残っている

- 箇所: `results.md` の完了条件の表の「macOS の配布先」と「Linux の配布先」、units.md の R50.21 の行。
- 問題: units.md の完了条件は、macOS と Linux で Lean の依存を検査し、両ツールチェーンの無い環境で、受理・拒否・範囲外・実行ファイル不在と版不一致を通すことである。実施したのは、ツールチェーンのある macOS で PATH を絞った 10 例だけである。記録は残りを明記していて、隠してはいない。
- 修正案: 中-4・中-5 を直した台本で、二 OS のツールチェーンの無い環境で検査してから、単位を閉じる。結果は二つの成果物のハッシュとともに、この単位の記録に加える。

### 軽-1 Rust の側で判定した範囲外を `lean.status = "outside"` と表示する

- 箇所: `cli/formal_check.rs` 154〜166 行。
- 問題: カタログの対象外の名前と `outOfScope` の定義を Rust の側で見つけると、Lean を起動せずに `lean.status="outside"` を返す。Lean 自身が範囲外として断った場合（cycle.rs 502 行の `out of scope definitions:`）と、表示の上で区別できない。契約は「Lean が断った場合は実際の段・位置・理由を表示」と求めている。
- 修正案: `lean.status` を `notRun` とし、理由に範囲外と名前・定義を入れる。または `detail` に `"source":"catalog"` を加え、Lean の判定と区別する。

### 軽-2 `preparationFailed` の名に、出どころの違う三つの失敗が重なる

- 箇所: `cli/formal_check.rs` 141〜150 行（Rust の書き出しの失敗。終了 3）、170 行と 179〜183 行（一時ディレクトリの作成と削除の失敗。終了 1）、cycle.rs 503 行（Lean の読者の準備エラー。終了 1）。
- 問題: 契約は Lean の準備エラーを独立に区別することを求める。今の形では、ホストの一時ディレクトリの失敗や Rust の書き出しの失敗が、同じ名で表示される。特に削除の失敗は、Lean が受理した後でも結果を `preparationFailed` に置き換える。安全な側ではあるが、名が誤る。
- 修正案: Rust の書き出しの失敗は `rust.status` の側か `exportFailed`、ホストの失敗は `toolFailure` か `hostFailure` とする。

### 軽-3 入口の誤りと処理系の不具合のときの標準エラー出力が、通常の `check` と違う

- 箇所: `cli/formal_check.rs` 62〜73 行（`NoMainFile`）、75〜85 行と 117〜121 行（panic とスタックの失敗）。
- 問題: 通常の `check` は、`NoMainFile` を `usage_error` の 2 行として標準エラー出力に書く。処理系の不具合は `write_internal` で報告する。`formal-check` は JSON の `lean.reason` にしか書かない。契約は「通常の静的検査と同じ入口」と求めるので、診断の出し方も揃えるのがよい。
- 修正案: 同じ報告の関数で標準エラー出力に書いてから、JSON を出す。

### 軽-4 道具の自動の回帰試験が無い

- 箇所: `lib.rs` 30〜38 行（`not(test)`）。
- 問題: `formal_check` と `cycle` は試験のビルドに入らず、CLI の 10 例は手で走らせる台本だけにある。`check.sh` のどの水準でも、`cycle::compare` の分類（とくに Lean の理由の文字列による `stopped`・`rejected` の判定）は検査されない。
- 修正案: `cycle` の分類の関数を、報告の JSON を受け取る純粋な関数に分け、偽の報告で単体試験を書く。または `cli_process` に、機能付きで `--lean-bin` に偽の子を渡す試験を加える。test-audit の関門に照らして要否を決める。

### 軽-5 Lean の理由の文字列への結合

- 箇所: `cycle.rs` 221〜239 行。
- 問題: Lean の理由の文が変わると、分類は `exchangeFailed` に落ちる。安全な側だが、`rejected` と `stopped` の区別を黙って失う。
- 修正案: 中-2 の定数の表にまとめ、Lean の側の定義と照合する試験か注記を置く。

### 軽-6 配布の台本は、照会のある入力（二巡の一巡）を通していない

- 箇所: `check_distribution.py` の `smoke`。
- 問題: 受理の例は照会 0 件の `main` だけである（`rounds == []`）。照会・応答・再検査の経路（`proof_queries::answer`、`--read-answers`、証明書の索引）は、ツールチェーンのある機械の `json-wasm-same` でしか通していない。
- 修正案: 照会を 1 件以上持つ小さな固定入力を加え、配布先でも `stage=rechecked` の受理を確かめる。

### 軽-7 打切りの時間が固定である

- 箇所: `cycle.rs` 17 行（`INPUT_TIMEOUT = 60 秒`）。
- 問題: 遅い配布先や大きな入力では、`stopped` になる。誤って受理することはない。
- 修正案: 表示に出しているので、このままでもよい。必要なら `--lean-timeout` を加える。

### 情報

- `lean-rejected` の例は、台本の包み（`RELAY_NEGATIVE_FOR_TEST`）が、変更した資料を拒否させたうえで、報告の `corpusSha256` を元の資料のハッシュへ書き換えて CLI に渡す。CLI が拒否の位置と理由を伝えることは確かめているが、Rust が受理し Lean が実際に拒否する一続きの経路ではない。test-audit の表にその旨の記述があり、妥当である。
- `otool -l` の `minos 99.0` の扱い: 実機で動いたので起動を妨げてはいない。配布先の下限の OS は経験的に決めるしかないので、残りの検査の記録で最古の OS の版を控える（results.md も同じ趣旨を書いている）。
- 機能付きのビルドの `--help` は、`text::USAGE` の `"  benitoite --help\n"` を置換で探す。この行が変わると、`formal-check` の行が黙って消える。機能付きの CLI の試験で 1 行あることを確かめておくとよい。
