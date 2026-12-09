# ライブラリの構成

> この文書は、[英語版](../../../design/03-interop/03-01-library-structure.md)（`docs/design/03-interop/03-01-library-structure.md`）の日本語の訳である。訳の元: 英語版 `docs/design/03-interop/03-01-library-structure.md`（blob `eba06eb33604a4da811f39e29c796cfdbb9b9482`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

標準ライブラリ（standard library）をどう作るかを定める。対象は、標準ライブラリ（standard library）の関数の実装の方法の区分、prelude と import を要するモジュール（module）の分担、外部に作用する関数が守る規則、実装に使う Rust のクレートとそのライセンス、処理系（language implementation）が特別に扱う型と関数である。各モジュールの関数は、[標準ライブラリ](03-06-stdlib.md)、[IO のモジュール](03-07-io-modules.md)、[テキストとデータの処理](03-08-text-and-data.md)、[ネットワークのモジュール](03-09-network.md)で定める。

## 前提

標準ライブラリ（standard library）は、処理系（language implementation）と一緒に配るモジュール（module）の全体であり、名前空間（namespace） `Benitoite` の下に置く。初回リリース版（first release）は、パッケージ管理、外部の関数（external function）の層、標準ライブラリ（standard library）と別に配る公式のライブラリを持たない（[ロードマップ](../00-overview/00-03-roadmap.md)）。その範囲でスクリプトに要る機能（正規表現、JSON、CSV、パス、時刻、HTTP など）は標準ライブラリ（standard library）にそろえる。その後、実験的（experimental）として手元の[パッケージ](../06-tooling/06-09-packages.md)の取り込みと、WASM のコンポーネント（component）から本体を与える[外部の関数](03-10-external-functions.md)を加えた。

## 仕様

### 実装の方法

【決定】標準ライブラリ（standard library）の関数は、次の四つの方法のどれかで作る。どの方法で作るかは、利用者からは見えず、prelude に入るかどうかとも関係しない。

| 方法 | 対象 | 例 |
|---|---|---|
| 標準ライブラリのソース（standard library source。言語で書き、処理系（language implementation）に埋め込む） | 関数を引数にとる関数（タスク（task）を起動する関数と `Reference.update` を除く）、標準の型クラス（standard type class）の実装など、言語で書ける関数 | `List.map`・`Option.map`、`Benitoite.Trait` の実装、`Http.serve` |
| 自作の組み込みの関数（built-in function。Rust） | 言語の中核（永続コレクション、基本型の演算、`Decimal`）と、小さな機能 | `List`・`Map`・`Set` の操作、16 進数の変換、乱数の生成器、HTTP サーバの接続の層（解析はクレート） |
| Rust の標準ライブラリ（standard library）で作る組み込みの関数（built-in function） | OS の機能を使う関数 | ファイル、ディレクトリ（木の操作の `File.walk`・`File.removeTree` は `rustix` を使う）、プロセス、環境変数、標準入力、パス、時刻の読み取り |
| Rust のクレートを包む組み込みの関数（built-in function） | 既存の OSS の実装を使う機能 | 正規表現、JSON、CSV、時刻の書式、Base64、SHA-256、HTTP のクライアントと TLS |

標準ライブラリのソース（standard library source）の書き方は[標準ライブラリ](03-06-stdlib.md)の「標準ライブラリのソースの書き方」で、組み込みの関数（built-in function）と標準ライブラリのソース（standard library source）を名前解決で結ぶ方法は[名前解決とモジュール読込](../02-impl/02-04-resolver.md)で定める。

【方針】言語の中核（型システム・エフェクト（effect）・コレクション）に当たる関数は自作し、それ以外の機能は既存の OSS を使う（[目的と設計原則](../00-overview/00-01-goals.md)の「目的の衝突」）。

### prelude と import を要するモジュール

【決定】幅付きの数（sized numeric type）の七モジュール `Integer8`・`Integer16`・`Integer32`・`UnsignedInteger16`・`UnsignedInteger32`・`UnsignedInteger64`・`Float32` と、`Integer64`・`Float64`・`UnsignedInteger8`・`UnsignedInteger` も prelude の標準モジュールとする。型名とモジュール（module）の修飾名を import なしで使え、`Unofficial` を挟まない。既存の標準モジュールの順序を保ち、これらを一覧の末尾に加える。

`Integer64`・`Float64`・`UnsignedInteger8` の公開の関数は、それぞれ既存の `Integer`・`Float`・`Byte` の関数へ転送する言語の関数である。`UnsignedInteger` も `UnsignedInteger64` の関数へ転送する。型の別名（type alias）だけではモジュール（module）の関数名の別名にはならないので、型の同一性と関数の転送を分けて扱う。Rust の本体と組み込みの関数（built-in function）の番号、型クラス（type class）の実装を複製しない。理由: 幅付きの名前を型と関数にそろえて使えるようにし、既存の関数の振る舞いと診断（diagnostic）の名前を保つためである。

【決定】prelude には、基本型、コレクション、`Option`・`Result` など、ほとんどのスクリプトが使うモジュール（module）を入れる。IO を行うモジュール（module。`Benitoite.IO` の下）、ネットワークの操作（network operation）を行うモジュール（module。`Benitoite.Network` の下）、標準の型クラス（standard type class。`Benitoite.Trait`）、テキストとデータを扱う純粋（pure）なモジュール（module。`Benitoite.Path`・`Benitoite.Json` など）は、import を要する。一覧は[標準ライブラリ](03-06-stdlib.md)の「名前空間と prelude（初回リリース版）」で定める。

【決定】初回リリース版（first release）では、prelude のモジュール（module）と `Benitoite.Trait` を標準のモジュール（standard module）とし、IO・ネットワーク・テキストとデータのモジュール（module）を非公式のモジュール（unofficial module）とする。非公式のモジュール（unofficial module）は `Benitoite.Unofficial` の下の名前で取り込む（[標準ライブラリ](03-06-stdlib.md)の「標準のモジュールと非公式のモジュール（初回リリース版）」）。本章は、非公式のモジュール（unofficial module）も `Unofficial` を挟まない名前（モジュール（module）の同一性に使う名前。`Benitoite.IO.Console` など）で書く。

【決定】`Benitoite.Refinement` も import を要する非公式モジュールであり、`Benitoite.Unofficial.Refinement` として取り込む。`check` の宣言・`CheckError` と Show は標準ソースに置き、型引数の許容、消去前の計画の構築、実行時の判定は処理系（language implementation）が扱う。Scope の `PathIn`・`PathBases` は標準ソースに構成子（constructor）を持たない組み込みの不透明型（opaque type）であり、At の保存型は通常の公開 data・record とする。

### 外部に作用する関数の規則

【決定】初回リリース版（first release）では、外部に作用する経路は標準ライブラリ（standard library）の IO とネットワークの関数だけである。これらの関数は、次の規則を守る。

- 外部に作用する操作は、すべて IO 実行器（IO executor）を通す（[ランタイム](../02-impl/02-09-runtime.md)の「IO 実行器」）。操作を処理する言語のハンドラ（handler）は VM が探し、どのハンドラ（handler）も処理しなかった操作だけを IO 実行器（IO executor）が受け取って行う（[ランタイム](../02-impl/02-09-runtime.md)の「操作の振り分け」）。
- 関数の型は、行う操作の組み込みのエフェクト（built-in effect）を持つ（[エフェクト](../01-spec/01-07-effects.md)）。
- クレートを包む組み込みの関数（built-in function）のうち外部に作用するものも、同じ規則に従う。クレートが OS の資源に直接触れる場合は、その呼び出しを IO 実行器（IO executor）の中で行う。

`Process.pathBases` は固定した実行入力を発行する組み込みの関数（built-in function）であり、IO 実行器（IO executor）を通さず、言語のハンドラ（handler）でも処理しない。その型には `Process.Environment` を残す。起点（path base）の取得と、操作の実行の差し替えは区別する。

### 使う Rust のクレート

【決定】標準ライブラリ（standard library）と外部の関数（external function）の検査に、次のクレートを使う。

| 用途 | クレート | リポジトリ | ライセンス |
|---|---|---|---|
| WASM のコンポーネント（component）の検査と実行系 | `wasmtime` | https://github.com/bytecodealliance/wasmtime | Apache-2.0 WITH LLVM-exception |
| 正規表現 | `regex` | https://github.com/rust-lang/regex | MIT OR Apache-2.0 |
| JSON | `serde_json` | https://github.com/serde-rs/json | MIT OR Apache-2.0 |
| JSON の値の組み立て（`serde_json` が呼ぶ読み手の trait） | `serde_core` | https://github.com/serde-rs/serde | MIT OR Apache-2.0 |
| CSV | `csv-core` | https://github.com/BurntSushi/rust-csv | Unlicense OR MIT |
| 時刻の計算と書式 | `jiff` | https://github.com/BurntSushi/jiff | Unlicense OR MIT |
| Base64 | `base64` | https://github.com/marshallpierce/rust-base64 | MIT OR Apache-2.0 |
| SHA-256 | `sha2` | https://github.com/RustCrypto/hashes | MIT OR Apache-2.0 |
| OS の乱数（乱数の種） | `getrandom` | https://github.com/rust-random/getrandom | MIT OR Apache-2.0 |
| ディレクトリの木の操作（`File.walk`・`File.removeTree`） | `rustix` | https://github.com/bytecodealliance/rustix | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| 表示の幅（display width）の計算 | `unicode-width` | https://github.com/unicode-rs/unicode-width/tree/v0.2.2 | MIT OR Apache-2.0 |

- `unicode-width` は、通常の直接依存として `version = "=0.2.2"`・`default-features = false`・`features = ["cjk"]` を指定する。表示の幅（display width）の Unicode の版は 17.0.0 に固定し、Character の分類の版と区別する。通常構成で必須の依存を持たず、`no_std` で使える（出典: [0.2.2 の Cargo.toml](https://github.com/unicode-rs/unicode-width/blob/v0.2.2/Cargo.toml)、[API 文書](https://docs.rs/unicode-width/0.2.2/unicode_width/)、[生成済み表の UNICODE_VERSION](https://github.com/unicode-rs/unicode-width/blob/v0.2.2/src/tables.rs)）。共通の本体は `base::display_width` に置き、VM・言語の値・Host・Wasmtime に依存させない。依存の更新による幅の変更は互換性の変更として記録する。理由: OS や構成によらず同じ幅を計算し、文字列全体の例外を含む算法を基盤の OSS に委ねるためである。String の純粋（pure）な関数の集合を構成によって変えないため、組込み向けの構成でもこの依存を共通に含め、Cargo の機能では外さない。
- `jiff` は、タイムゾーンのデータを同梱する機能を切って使う。jiff 0.2.37 は、プロセスで一つ持つ二つの内部の大域の状態を使う。システムのタイムゾーンを 5 分保持するキャッシュ（出典: jiff 0.2.37 の `src/tz/system/mod.rs` の `TTL`・`CACHE`）と、プロセスで一つだけ作る zoneinfo のデータベース（出典: 同 `src/tz/db/mod.rs` の `DB`）である。データベースは、読んだゾーンのデータと名前の一覧を 5 分ごとに読み直す（出典: 同 `src/tz/db/zoneinfo/enabled.rs` の `DEFAULT_TTL`）。処理系（language implementation）は `crates/benitoite-vm/src/runtime/sched/parts.rs` の `TimeZone::try_system()` でこれらを使う。同じプロセスの中では、システムのタイムゾーンの変更が最大 5 分遅れて `Clock.localOffsetMinutes` に現れ、テストの実行器の複数の実行もこのキャッシュを共有する。
- `serde_json` は、機能 `float_roundtrip` を付け、機能 `arbitrary_precision` を付けずに使う。JSON の値は、`serde_core` の読み手の trait を実装して直接組み立て、数が整数か浮動小数点数かは元の字面で決める（[テキストとデータの処理](03-08-text-and-data.md)の「Json」）。理由: `arbitrary_precision` は数を特別な鍵のオブジェクトとして渡すので、同じ鍵を持つ入力のオブジェクトを数と取り違えるからである。
- 16 進数の変換と乱数の生成器は自作する。乱数の生成器は、アルゴリズムを仕様で定め、同じ種から同じ列を作る（[IO のモジュール](03-07-io-modules.md)の「Random」）。
- HTTP と TLS には、次のクレートを使う。HTTP サーバは、`httparse` と `mio` の上に接続の層を自作する。`mio` は、HTTP に限らず、IO 実行器（IO executor）のイベントループ（event loop。`Clock.sleep` の時間の経過を待つことを含む）に使う。TLS の暗号の provider には `rustls-graviola` を使う。理由: 本番に使える TLS の暗号の実装のうち `ring` と `aws-lc-rs` はビルドに C コンパイラを要するが、`graviola` は Rust のコンパイラだけでビルドできる。ルート証明書は OS のものを使い、`webpki-roots` は使わない。

  | 用途 | クレート | リポジトリ | ライセンス |
  |---|---|---|---|
  | HTTP の解析 | `httparse` | https://github.com/seanmonstar/httparse | MIT OR Apache-2.0 |
  | イベントループ（event loop。接続の待ち受けと読み書き、時間の経過を待つこと） | `mio` | https://github.com/tokio-rs/mio | MIT |
  | HTTP のクライアント | `ureq` | https://github.com/algesten/ureq | MIT OR Apache-2.0 |
  | HTTP のクライアントの要求と応答の処理 | `ureq-proto` | https://github.com/algesten/ureq-proto | MIT OR Apache-2.0 |
  | TLS | `rustls` | https://github.com/rustls/rustls | Apache-2.0 OR ISC OR MIT |
  | TLS の暗号 | `rustls-graviola`・`graviola` | https://github.com/ctz/graviola | Apache-2.0 OR ISC OR MIT-0 |
  | ルート証明書の検証 | `rustls-platform-verifier` | https://github.com/rustls/rustls-platform-verifier | MIT OR Apache-2.0 |

  `rustls` は `=0.23.46` に固定し、既定の機能を無効にして `std`・`tls12` を有効にする。`ureq` は `=3.4.2` の `rustls-no-provider`・`platform-verifier`、`rustls-graviola` は `=0.4.0` を使う。間接依存の `rustls-platform-verifier` は 0.7.1、`rustls-webpki` は 0.103.16、`webpki-root-certs` は 1.0.10 とし、ルートと fuzz の lock で同じ版を解決する。理由: `rustls` の四件の勧告と、証明書の経路・ルート証明書の勧告への修正版を取り込むためである（出典: [RUSTSEC-2026-0346](https://rustsec.org/advisories/RUSTSEC-2026-0346.html)・[0347](https://rustsec.org/advisories/RUSTSEC-2026-0347.html)・[0348](https://rustsec.org/advisories/RUSTSEC-2026-0348.html)・[0349](https://rustsec.org/advisories/RUSTSEC-2026-0349.html)・[0382](https://rustsec.org/advisories/RUSTSEC-2026-0382.html)・[0383](https://rustsec.org/advisories/RUSTSEC-2026-0383.html)、2026-10-24 確認）。この更新は、一般の証明書の失効確認を保証しない。

- Wasmtime 51.0.1 の機能 `runtime` は、対応する対象で小さな C のファイル `helpers.c` を C コンパイラでビルドする。同じ build.rs は `has_unix_signal_handler` でネイティブのシグナルの対応を判定する（出典: [Wasmtime の build.rs](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/build.rs#L102-L157) の `build_c_helpers` と `has_unix_signal_handler`）。これを C コンパイラを要する依存の唯一の例外とする。ほかの依存は C のコードを含まず、Rust のツールチェーンだけでビルドできる。この性質は、上の表のクレートを選んだ結果として成り立っている。

Wasmtime 51.0.1 は、機能 `runtime`・`component-model`・`std`・`cranelift` だけを有効にし、事前にコンパイルしたコードの読み込みを使わない。ルートと fuzz の lock は Wasmtime 内部のクレートも 51.0.1、Cranelift は 0.138.1 にそろえる。理由: 51 系列の修正版を取り込み、既存の同期呼び出しの構成を維持するためである（出典: [51.0.1 のリリース](https://github.com/bytecodealliance/wasmtime/releases/tag/v51.0.1)と [Cranelift 0.138.1](https://docs.rs/crate/cranelift-codegen/0.138.1)、2026-12-07 確認）。検査と `run` の起動ごとに `Engine` を作る。`benitoite test` は一回の起動の `ExternalSession` を各テストの実行へ渡し、最初の外部の呼び出しでエンジンを作り、各コンポーネント（component）は最初に使うときに一度だけコンパイルする。`Store`・`Instance` などは実行ごとに分ける（[スクリプト実行と埋め込み](../02-impl/02-11-embedding.md)の「テストの実行」）。Wasmtime 内部の次の状態は共有される。

- プロセス全体のコードの登録表 `GLOBAL_CODE`（`src/runtime/module/registry.rs`）。コンパイルしたコードの位置からトラップの情報を引く。
- スレッドごとの活性化の記録 `TLS`（`src/runtime/vm/sys/std_tls.rs`）。
- プロセス全体のページの大きさの記録（`src/runtime/vm.rs`）と `Store` の番号の計数器（`src/runtime/store/data.rs`）。
- Linux では、プロセス全体の `sigaction` の処理器を SIGSEGV・SIGILL に登録し、x86_64 と s390x では SIGFPE にも登録する。Wasm のトラップでなければ前の処理器へ委ねる。SIGBUS の登録は Apple と FreeBSD の条件に限られ、Linux では行わない。Wasm に入るスレッドの代替シグナルスタック `sigaltstack` は、既存のものが無効か 256 KiB より小さい場合に付け替える（出典: [signals.rs の `foreach_handler`](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/runtime/vm/sys/unix/signals.rs#L72)、[`trap_handler`](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/runtime/vm/sys/unix/signals.rs#L131)、[`lazy_per_thread_init`](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/runtime/vm/sys/unix/signals.rs#L488)）。
- macOS では、既定の Mach ports の経路を使う。プロセスの寿命の例外処理のスレッドを一つ起こし、`pthread_atfork` の子の処理器を登録する。fork した子で Wasm に入ると panic する。Wasm に入るスレッドごとに `thread_set_exception_ports` で例外ポートを設定し、この経路では `sigaltstack` を付け替えない。別に、ホストのファイバのスタックあふれを検出する SIGBUS の処理器を登録し、該当しないシグナルは前の処理器へ委ねる（出典: [config.rs の既定値](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/config.rs#L312)、[machports.rs の `TrapHandler::new`](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/runtime/vm/sys/unix/machports.rs#L75)、[`sigbus_handler`](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/runtime/vm/sys/unix/machports.rs#L133)、[`lazy_per_thread_init`](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/runtime/vm/sys/unix/machports.rs#L496)）。

トラップの処理と Spectre の緩和の設定は、Wasmtime の既定のままとする。

出典: [Wasmtime 51.0.1 のソース](https://github.com/bytecodealliance/wasmtime/tree/v51.0.1/crates/wasmtime/src)。これらは依存の内部の状態であり、処理系（language implementation）のコードに大域の可変状態を加えない。

### 依存のライセンス

【決定】依存のクレートのライセンスとして、MIT・Apache-2.0・Apache-2.0 WITH LLVM-exception・BSD-2-Clause・BSD-3-Clause・ISC・Zlib・0BSD・Unicode-3.0 を許可する。Unlicense は、MIT と選べる形のときに限り許可する。GPL・LGPL・MPL などのコピーレフトのライセンスは許可しない。理由: LLVM の例外は Apache-2.0 の条件を緩めるものであり、コピーレフトではない（出典: [Wasmtime のライセンス](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/LICENSE)）。

- `graviola` のライセンス（`Apache-2.0 OR ISC OR MIT-0`）や `rustix` のライセンス（`Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`）のように、許可の一覧にないライセンス（MIT-0）が OR の選択肢の一つとして含まれるときは、許可の一覧のライセンスを選んで使う。
- 依存を加えるときは、`cargo deny` のライセンスの検査で確かめ、許可の一覧のうち実際に要るものだけを `deny.toml` に加える。
- 配布物には、依存のクレートの著作権とライセンスの表示をまとめたファイルを同梱する。ファイルの作り方は[配布形態](../05-platform/05-01-distribution.md)で定める。

### 処理系が特別に扱う型と関数

【方針】処理系（language implementation）は、標準ライブラリ（standard library）の一部の型・関数・エフェクト（effect）を、言語の規則の中で特別に扱う。

- 構文や型の規則が参照する型: `List`（リストのリテラル）、`Option`・`Result`（`try`。[エラー処理](../01-spec/01-09-errors.md)。`Result` は `main` の戻り値の型 `Result[Unit, String]` の判定にも使う）、`Pair`・`Triple`、`Map`・`Set`（定数式（constant expression）。[構文](../01-spec/01-02-syntax.md)）。
- ソースに宣言を置かず、処理系（language implementation）の表で与えるもの: 組み込みの型（基本型、`List`・`Map`・`Set`・`Bytes`・`Reference`・`Lazy`・`Task`・`TaskGroup`・`IOError`・`NetworkError`、リソース（resource）の型、`Regex.Pattern`・`Regex.Match`・`Random.Generator`・`Scope.PathIn`・`Scope.PathBases`・`Http.RequestIn`）、操作を持たないエフェクト（effect） `State`、まとめたエフェクト（effect） `IO.All`。
- 組み込みのエフェクト（built-in effect。[エフェクト](../01-spec/01-07-effects.md)）と、テストの実行器がハンドラ（handler）として処理する `Assert.Check`（[利用者プログラムのテスト](../06-tooling/06-04-test-runner.md)）。
- 書ける位置が限られる関数: `TaskGroup.open`（`with` の束縛の式としてだけ書ける）。
- 定数式（constant expression）に書ける関数: `Map.fromList`・`Set.fromList`・`Map.empty`・`Set.empty`（[構文](../01-spec/01-02-syntax.md)の「定数（初回リリース版）」）。
- 算術の確実な誤りを調べるために定数（constant）の評価器が評価する関数: `Integer.absolute`・`Integer.floorDivide`・`Integer.floorModulo`（[型検査器](../02-impl/02-05-typechecker.md)の「警告」）。
- 専用の命令で実装する関数: `Reference.update`・`Lazy.force`（受け取った関数を呼ぶため。[ランタイム](../02-impl/02-09-runtime.md)）。
- 解放（release）の失敗を実行時エラー（runtime error）にしないリソース（resource）の型: `Http.Exchange`（[リソース管理](../01-spec/01-10-resources.md)の「解放の失敗」、[ネットワークのモジュール](03-09-network.md)の「サーバ」）。

処理系（language implementation）は、これらを綴りではなく `Benitoite` の名前空間（namespace）のどの名前かで照合する。理由: 利用者の宣言や取り込みが prelude と同じ名前を持っても、組み込みの型やエフェクト（effect）を取り違えないためである。非公式のモジュール（unofficial module）の型と関数（`Http.Exchange` など）も、取り込みの名前ではなく、`Unofficial` を挟まない名前（`Benitoite.Network.Http.Exchange`）で照合する。

【方針】ソースに宣言を置かない組み込みの型は、次のモジュール（module）のトップレベルの型とする。名前解決は、組み込みの型の表のこの対応から束縛を作る（[名前解決とモジュール読込](../02-impl/02-04-resolver.md)の「標準ライブラリのソースの持ち方」）。

| 型 | 属するモジュール（module） |
|---|---|
| `Unit` | 同じ名前のモジュール（module）を持たないので、`State` と同じく名前空間（namespace）の根 `Benitoite` の直下の prelude の名前とする（`Benitoite.Unit`） |
| そのほかの基本型、`List`・`Map`・`Set`・`Bytes`・`Reference`・`Lazy`・`Task`・`TaskGroup`・`IOError`・`NetworkError` | 同じ名前の prelude のモジュール（module。`Benitoite.Integer` の型 `Integer`、`Benitoite.IOError` の型 `IOError` など）。名前 `X` は、型を書く位置では型を、修飾の段ではモジュール（module）を指す |
| `Scope.PathIn`・`Scope.PathBases` | `Benitoite.Scope` |
| リソース（resource）の型と、IO・ネットワーク・テキストとデータのモジュール（module）の不透明型（opaque type） | その型を定める章のモジュール（module。`Benitoite.IO.File` の `Reader`・`Writer`、`Benitoite.IO.Random` の `Generator`、`Benitoite.Regex` の `Pattern`・`Match`、`Benitoite.Network.Http` の `Listener`・`Exchange` など。[IO のモジュール](03-07-io-modules.md)、[テキストとデータの処理](03-08-text-and-data.md)、[ネットワークのモジュール](03-09-network.md)） |

数の正の名前（canonical name）・別名・表示名（display name）は、型の定義と別の内部の表で対応付ける（[名前解決とモジュール読込](../02-impl/02-04-resolver.md)の「標準ライブラリのソースの持ち方」）。新しい七種は同名のモジュール（module）に属し、既存の `Integer`・`Float`・`Byte` の定義の所属は保つ。幅付きの名前と別名の各モジュールでも、同名の型の束縛と標準ライブラリ（standard library）の索引が同じ型の番号を指す。例えば `Integer64` モジュール内の型 `Integer64` は、`Integer` モジュール内の型 `Integer` と同一である。`Show`・`Order` の実装は各型に一つずつ置き、別名のモジュール（module）には追加しない。

標準ライブラリ（standard library）を読み込む前に処理系（language implementation）が必要とする情報（組み込みの関数（built-in function）の表）は、[名前解決とモジュール読込](../02-impl/02-04-resolver.md)で定める。
