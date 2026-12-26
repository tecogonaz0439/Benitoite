# 処理系のテスト戦略

> この文書は、[英語版](../../../design/07-quality/07-03-compiler-testing.md)（`docs/design/07-quality/07-03-compiler-testing.md`）の日本語の訳である。訳の元: 英語版 `docs/design/07-quality/07-03-compiler-testing.md`（blob `9a1afe611b4e07e87399ab5240ef8c936e658f03`）。英語版を正とし、食い違うときは英語版に従う。


## 目的と範囲

テストの設計の原則、ゴールデンテスト（golden test）、型検査器・VM のテスト、fuzzing、言語仕様の例の検査、実装の規約と静的な検査を定める。ロードマップの完了条件として挙げた受け入れ例と、言語仕様の各項目とを対応づける方針も扱う。

ランダムに生成した型の付くプログラムで反例を探すことは、形式検証の段階 1 として行う（[ロードマップ](../00-overview/00-03-roadmap.md)の「形式検証の範囲」）。後述の「差分テスト」に、その要点だけを書く。初回リリース版（first release）の後に実験的（experimental）として加えた外部の関数（external function）は、`benitoite-cli` の `testdata/external/` のゴールデンで照合・実行・失敗を、`tests/external_signals.rs` でプロセス全体のシグナルと中断を確かめる。

## 前提

処理系のテストは、Rust の標準のテストの仕組みで書き、`cargo test` で実行する。テストは、処理系（language implementation）を別のプロセスとして起動せず、処理系（language implementation）の Rust の API を直接呼んで検査と実行を行う。ただし、プロセス全体に関わる次の振る舞いは、API からは確かめられないので、CLI を別のプロセスとして起動するテストで確かめる。

- panic hook の設定と、処理系の不具合（internal error）の報告が標準エラー出力に出る順序（[ランタイム](../02-impl/02-09-runtime.md)の「panic 境界」）。そのテストでは、開発用の環境変数 `BENITOITE_DEV_PANIC` で意図して panic を起こす。
- 中断の要求（interrupt request。`SIGINT`・`SIGTERM`）を受けたときの振る舞い。後述の「中断の要求のテスト（初回リリース版）」で定める。

API を呼ぶテストは、本番と同じ IO の実装で実行する。標準出力と標準エラー出力はメモリに捕らえ、ファイルはテストごとの一時ディレクトリに置いて、そこを作業ディレクトリにする。外部コマンドは実際に起動し、ネットワークの操作（network operation）も実際に行う（後述の「HTTP のテスト（初回リリース版）」）。テスト用の実装に差し替えられる部品は、スケジューラ（scheduler）の次に進めるタスク（task）を選ぶ部品・時計・作業用のスレッド（worker thread）に出す仕事の実行（後述の「順序を与えるスケジューラと仮想の時間（初回リリース版）」）と、ネットワークの失敗の表（後述の「HTTP のテスト（初回リリース版）」）だけである。

## 仕様

### テストの設計の原則

【決定】処理系のテストは、Vladimir Khorikov『Unit Testing Principles, Practices, and Patterns』（邦訳『単体テストの考え方/使い方』）の考え方に沿った次の原則で書く。同書の要約は、原典の該当箇所で確かめていない（docs/todo の TODO-160）。

【方針】原則は次のとおりである。

- **テストの価値**: テストは維持の費用がかかる。退行を捕まえる力、振る舞いを変えない作り直しに耐えること、速いフィードバック、読みやすさの四つで価値を判断する。作り直しに耐えることは、ほかの性質と引き換えに手放さない。
- **確かめるもの**: 観察可能な振る舞い（observable behavior）を確かめ、実装の詳細（implementation detail）を確かめない。処理系（language implementation）では、観察可能な振る舞い（observable behavior）は、各段の公開の関数と型が返す結果、診断（diagnostic）、スクリプトの出力と終了状態（exit status）である。段の中の非公開の関数や、中間のデータの並びの順序などは確かめない。
- **テストの単位**: テストの単位は、クラスや関数ではなく、振る舞いの単位である。処理系（language implementation）の中の段や型を、テストダブル（test double）で置き換えない。
- **テストダブル（test double）を使う範囲**: テストダブル（test double）は、処理系（language implementation）の外にあり、処理系（language implementation）が管理しない依存（ファイル・プロセス・標準出力・環境変数など）にだけ使う。処理系（language implementation）では、前述の「前提」に挙げた差し替えの部品（タスク（task）を選ぶ部品・時計・作業用のスレッド（worker thread）に出す仕事の実行・ネットワークの失敗の表）がこれに当たる。ファイル・プロセス・標準出力は置き換えず、一時ディレクトリと出力の捕捉で隔てる。
- **確かめ方の優先順位**: 出力を確かめるテストを最も優先し、次に状態を確かめるテスト、最後に呼び出しのやり取りを確かめるテストとする。処理系（language implementation）の段の多くは外部に作用しない関数なので、出力を確かめるテストで書ける。
- **網羅率**: 網羅率を目標にしない。網羅率は、テストの足りない箇所を探す手がかりとしてだけ使う。
- **テストの形**: 準備・実行・確認（Arrange・Act・Assert）の三つの部分に分けて書く。似た場合は、表の形のテスト（パラメータを並べたテスト）の行として足す。
- **持ち主の境界**: 一つの契約は、最も適した境界の一つのテストで守る。別の層にテストを足すのは、その層に固有の危険があるときに限る。持ち主の境界は、次の三つである。
  1. 処理系（language implementation）の各段（モジュール（module）の読み込み、字句解析（lexical analysis）、構文解析（parsing）、名前解決、型検査（type checking）、脱糖（desugaring）、判定の木（decision tree）への変換、コード生成、VM、VM のスケジューラ（scheduler）、ランタイム、フォーマッタ（formatter））の公開の関数と型。ランタイムには永続コレクションを含み、リストを単純なモデルと突き合わせるテストはその公開の関数を境界にする。段の中の非公開の関数は、境界ではない。ただし、ヒープの内部の層の入口（モジュール（module）`runtime::heap::core`。`unsafe` を使う層では `runtime/heap/core.rs`、既定の層では `runtime/heap/safe/mod.rs` から建てる）は、層の不変条件（`unsafe` を使う層では `unsafe` の不変条件を含む）を確かめるテストの境界とする。
  2. CLI のゴールデンテスト（golden test）。
  3. 言語仕様の例の検査と、参照インタプリタ（reference interpreter）との差分テスト（differential testing）。
- **退行テスト**: 不具合を直したときに足すテストは、直す前のコードで失敗し、直した後に通ることを確かめてから加える。

【決定】持ち主の境界は、前述の三つとする。持ち主の境界は本章で定め、スキル `test-audit` の「持ち主の境界」の節は本章と同じ内容を書く。

### テストの種類

【方針】処理系のテストは、次の種類を基本とする。

| 種類 | 内容 |
|---|---|
| 段ごとの単体テスト | 字句解析（lexical analysis。改行の判定を含む）、構文解析（AST の形、誤りからの回復）、名前解決、型検査（type checking。制約と診断（diagnostic））、脱糖（desugaring）、判定の木（decision tree）への変換、コード生成、VM の命令、ランタイムを、段ごとに Rust のテストで確かめる |
| ゴールデンテスト（golden test） | スクリプトを `check` または `run` し、結果を期待値のファイルと比べる |
| 差分テスト（differential testing） | 同じスクリプトを、参照インタプリタ（reference interpreter）と VM で実行して結果を比べる |
| IO の方式のテスト | 同じスクリプトを、IO の二つの方式で実行して結果を比べる |
| コア IR（core IR） の検査 | 脱糖（desugaring）の結果に、コア計算（core calculus）の型付け規則（typing rule）で型が付くことを確かめる |
| fuzzing（ファジング） | 任意の入力で、処理系（language implementation）の検査の段が不具合を起こさないことを確かめる |

### テストの種類（初回リリース版）

【方針】初回リリース版（first release）では、前述の種類を次のように広げ、種類を二つ加えた。各行の詳細は、右の列に示した節で定める。

| 種類 | 初回リリース版（first release）で加えるもの | 詳細 |
|---|---|---|
| 段ごとの単体テスト | モジュール（module）の読み込み（ルートディレクトリ（root directory）の下のファイルの探索、循環する import の診断（diagnostic））、パターンの拡張を含む判定の木（decision tree）への変換、フォーマッタ（formatter）、VM のスケジューラ（scheduler）、ランタイムの永続コレクション。スケジューラ（scheduler）は、切り替える順序を指定できるスケジューラ（scheduler）で確かめる（[仮想機械](../02-impl/02-08-vm.md)の「タスクの切り替え」）。リストは単純なモデルと突き合わせる | 後述の「ほかの章が求めるテスト（初回リリース版）」 |
| ゴールデンテスト（golden test） | 複数のモジュール（module）からなるスクリプト、`test`・`fmt`・`fmt-check` の方式、CLI のオプション。すべての `check` と `run` のテストで、フォーマッタ（formatter）の性質を確かめる | 後述の「ゴールデンテストの形式（初回リリース版）」 |
| 差分テスト（differential testing） | 無作為に生成した型の付くプログラム | 後述の「差分テスト」 |
| IO の方式のテスト | タスク（task）を待たせる操作を含むスクリプト | 後述の「IO の方式のテスト」 |
| コア IR（core IR） の検査 | コア計算（core calculus）の初回リリース版（first release）の拡張（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「初回リリース版の拡張」）の型付け規則（typing rule） | 後述の「コア IR の検査」 |
| fuzzing | モジュール（module）の読み込み（複数のファイルからなる入力）とフォーマッタ（formatter） | 後述の「fuzzing」 |
| 中断の要求（interrupt request）のテスト（新たに加える） | CLI を別のプロセスとして起動し、シグナルを送る | 後述の「中断の要求のテスト（初回リリース版）」 |
| HTTP のテスト（新たに加える） | 同じスクリプトの中のループバックの通信 | 後述の「HTTP のテスト（初回リリース版）」 |

### ゴールデンテスト

【決定】ゴールデンテスト（golden test）は、スクリプトのファイルと、期待する結果のファイルを並べて書く。実際の結果で期待値のファイルを書き直す指定を用意する。

【方針】テストは、`benitoite-cli` の `testdata/` の下に、区分ごとのディレクトリ（`lexical`、`syntax`、`names`、`types`、`effects`、`patterns`、`eval`、`io`、`acceptance` など）を作って置く。一つのテストは、同じ名前で拡張子の違う次のファイルからなる。

| ファイル | 内容 | 必須 |
|---|---|---|
| `<名前>.bnt` | スクリプト | 必須 |
| `<名前>.mode` | `check`・`run`・`test`・`fmt`・`fmt-check` のどれか | 必須 |
| `<名前>.exit` | 期待する終了状態（exit status。[CLI](../06-tooling/06-01-cli.md)の「終了状態」） | 必須。期待値の書き直しでは省いてよい |
| `<名前>.stdout` | 期待する標準出力 | `run`・`test` のとき |
| `<名前>.stderr` | 期待する、スクリプトが書いた標準エラー出力と `main` の `Result.Error` の文字列 | `run` で書くとき |
| `<名前>.diag.json` | 期待する診断（diagnostic）、実行時エラー（runtime error）、資源の不足（resource exhaustion）の報告。JSON の形式（[診断エンジン](../02-impl/02-10-diagnostics.md)）で、一行に一つ | 報告があるとき |
| `<名前>.args` | スクリプトに渡すコマンドライン引数。一行に一つ | 任意 |
| `<名前>.stdin` | スクリプトの標準入力に与えるバイト列。ないときは空の入力を与える | 任意 |
| `<名前>.files/` | テストの一時ディレクトリ（作業ディレクトリ）に写すファイルとディレクトリ | 任意 |
| `<名前>.text.stderr` | 期待する、文章の形式の診断（diagnostic） | 任意。文章の体裁を確かめるテストだけに置く |
| `<名前>.text.stdout` | 期待する、文章の形式の標準出力（`test` の報告） | `test` のとき任意。文章の体裁を確かめるテストだけに置く |

診断（diagnostic）は JSON の形式で比べ、文言・コード・位置・補助の位置・注記・修正案（suggestion）がすべて一致することを求める。文章の形式の体裁は、少数のテストの `.text.stderr` で確かめる。

スクリプトの先頭のコメントに、そのテストが確かめる仕様の項目を書く（`// spec: 01-05 網羅性の検査` など）。一つのテストが複数の項目を確かめてよい。

### ゴールデンテストの形式（初回リリース版）

【決定】初回リリース版（first release）では、ゴールデンテスト（golden test）の置き方と方式を次のように広げる。前述の表のファイルは、そのまま使う。

| ファイル | 内容 | 必須 |
|---|---|---|
| `<名前>/` | `<名前>.bnt` の代わりに置くディレクトリ。実行を始めるファイル `main.bnt` と、それが取り込むモジュール（module）を入れる。処理系（language implementation）にはディレクトリを与える（[CLI](../06-tooling/06-01-cli.md)の「ディレクトリの指定（初回リリース版）」）。期待値のファイルはディレクトリの隣に置く | `<名前>.bnt` かこのディレクトリのどちらか |
| `<名前>.mode` | `check`・`run` に加えて、`test`・`fmt`・`fmt-check` のどれか | 必須 |
| `<名前>.options` | CLI のオプション（`--deny-warnings` など）。一行に一つ | 任意 |
| `<名前>.formatted` | 期待する整形の結果。スクリプトがディレクトリのときは、同じ構成のディレクトリ `<名前>.formatted/` | `fmt` のとき |

対応する元のスクリプトがない `.formatted` のファイルと、`fmt` 以外の方式のケースに置いた `.formatted` は、実行器が誤りにする。環境変数 `BENITOITE_BLESS=1` を与えた期待値の書き直しでは、それらを削除する。書き直しでは `.exit` がなくてもよく、実際の終了状態（exit status）を書く。`fmt` の方式で冪等性（idempotence）の確かめが失敗したテストは、期待値を書き直さない。

方式ごとに確かめるものは、次のとおりである。

| 方式 | 確かめるもの |
|---|---|
| `test` | 終了状態（exit status）、`.stdout` のテストの結果の報告と集計（[利用者プログラムのテスト](../06-tooling/06-04-test-runner.md)の「結果の報告」）、検査の誤りの診断（diagnostic） |
| `fmt` | 整形の結果が `.formatted` と一致することと、実際の整形の結果を再び整形しても変わらないこと（冪等性（idempotence））。構文の誤りで整形できないファイルは、冪等性（idempotence）の確認から除く。整形は、テストの一時ディレクトリに写したものに対して行い、元のファイルを変えない |
| `fmt-check` | `--check` を指定したときの終了状態（exit status）と標準エラー出力 |

【決定】`check` と `run` のすべてのゴールデンテスト（golden test）について、テストの実行器が次の二つを自動で確かめる。

- `fmt` の結果を `check` したときに、元のスクリプトと同じ診断（diagnostic）が出る。
- `fmt` を二度適用しても、二度目で変わらない（冪等性（idempotence））。

【方針】整形で位置が変わるので、同じ診断（diagnostic）かどうかは、診断（diagnostic）のコードと文言の並びで比べ、位置は比べない。構文の誤りがあるスクリプトは `fmt` が書き換えないので、この二つの確認から除く。

【方針】初回リリース版（first release）では、区分のディレクトリに次のものを加える。

| 区分 | 主な内容 |
|---|---|
| `modules` | モジュール（module）と import、公開、ルートディレクトリ（root directory）、ディレクトリを指定した実行 |
| `traits` | 型クラス（type class）の宣言と実装、制約、上位の型クラス（superclass） |
| `handlers` | 利用者が定義するエフェクト（effect）とハンドラ（handler）、組み込みの操作の差し替え |
| `concurrency` | タスク（task）、`TaskGroup`、取り消し、失敗の伝わり方 |
| `network` | HTTP のサーバとクライアント（後述の「HTTP のテスト（初回リリース版）」） |
| `stdlib` | 標準ライブラリ（standard library）のモジュール（module）の関数 |
| `warnings` | 警告と `--deny-warnings`（後述の「警告のテスト（初回リリース版）」） |
| `test` | `test` の方式 |
| `fmt` | `fmt` と `fmt-check` の方式 |

【方針】`concurrency` と `network` のテストのスクリプトは、出力の順序がタスク（task）を切り替える時機によらないように書く（`Task.all` の結果を受け取ってから書くなど）。タスク（task）を切り替える順序そのものは、段ごとの単体テストで、切り替える順序を指定できるスケジューラ（scheduler）を使って確かめる（[仮想機械](../02-impl/02-08-vm.md)の「タスクの切り替え」）。

### 差分テスト

【決定】同じプログラムを参照インタプリタ（reference interpreter）と VM で実行し、結果を突き合わせる差分テスト（differential testing）を行う。参照インタプリタ（reference interpreter）は、VM と値の実装を共有しない。共有すると、値の実装の不具合が両方に同じく現れ、差分テスト（differential testing）で見つからないからである。ただし、組み込みの関数（built-in function）の本体は、参照インタプリタ（reference interpreter）も VM と同じ実装を呼ぶ（[仮想機械](../02-impl/02-08-vm.md)の「参照インタプリタ」）。したがって、差分テスト（differential testing）は評価・値の表現・ヒープ・VM の不具合を見つける手段であり、組み込みの関数（built-in function）の不具合は見つけない。組み込みの関数（built-in function）は、関数ごとの単体テストで確かめる。ただし、応答を組み立てるだけの `Task`・`TaskGroup` の七つの組み込みの関数（built-in function）は、スクリプトの受け入れテストで確かめ、独立した境界条件（`Task.withTimeout` の期限の正規化）だけを単体テストにする。

【方針】差分テスト（differential testing）の対象は、`run` のゴールデンテスト（golden test）と、[性能](07-02-performance.md)のベンチマーク（benchmark。入力を小さくしたもの）のうち、タスク（task）を起動する組み込みの関数（built-in function）を使わないものとする。タスク（task）はコア計算（core calculus）に含まれず、参照インタプリタ（reference interpreter）はタスク（task）を起動する組み込みの関数（built-in function）を実行しない（[中間表現と脱糖](../02-impl/02-06-ir-and-lowering.md)の「参照インタプリタの範囲」）。

【決定】通常値の共有は差分比較から外す理由にしない。橋渡しの境界では、引数全体で同じ対象を再利用することと、戻り値の共有を独立に確認する。構成子（constructor）のタグと種類の区別、呼び出し間の世代の拒否、回収後の読み直しも検査する。深い共有入力は小さい整数・真偽の観察結果で VM と参照評価を照合し、構造全体の等値の再走査を橋渡しの検査に混ぜない。String・Bytes・List の構築器（builder）の copy 後の追記は、実 Host の snapshot と共有する子の内容を独立した文字列・バイト列・並びの期待値で照合し、GC 後にも確認する。抽象ストア（store）の定理だけを物理表現の根拠にしない。

差分比較から外した理由ごとの件数と名前、および回収の強制の構成でゴールデンテスト（golden test）から除いたケースの件数と名前は、`CARGO_TARGET_TMPDIR` の下の `golden-summary.txt`（回収の強制の構成では `golden-summary-gc-stress.txt`）で確認できる。最後の実行の集計を残し、ファイルの先頭に、その実行のフィルタと選んだ件数も記録する。

【方針】比べるのは、標準出力と標準エラー出力に書いた内容、終わり方（値で終わったか、どの種類の実行時エラー（runtime error）で止まったか）、実行時エラー（runtime error）の位置である。資源の不足（resource exhaustion）で止まるゴールデンテスト（golden test）のスクリプトは、比べる対象から外す。ベンチマーク（benchmark）は正常に終わること（値で終わること）を求め、資源の不足（resource exhaustion）で止まったときも失敗とする。処理系の制限（implementation limit。`L` のコード）で止まることを期待するゴールデンテスト（golden test。期待する終了状態（exit status）が 2 で、期待する診断（diagnostic）に `L` のコードを含むもの）も、比べる対象から外す。処理系の制限（implementation limit）は抽象機械（abstract machine）の規則にないからである。期待していない処理系の制限（implementation limit）に当たったときは、差分テスト（differential testing）は失敗する。参照インタプリタ（reference interpreter）が処理系の不具合（internal error。`Stop::Internal`）で止まったときも、差分テスト（differential testing）は失敗する。結果が食い違ったときは、[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の規則に照らして、どちらが誤っているかを調べる。

【方針】長いリストに標準ライブラリ（standard library）の高階関数（higher-order function）を使う `list_hof_long` は、差分比較から外す。理由: 参照インタプリタ（reference interpreter）は組み込みの関数（built-in function）を呼ぶたびに引数と結果のリストの全体を変換し、`List.map`・`filter`・`fold` の実装は要素ごとに組み込みの関数（built-in function。`get`・`append`）を呼ぶので、コードからは、呼び出しごとの変換量はリストの長さに比例し、このケース全体の変換量は長さの二乗に比例すると見積もられる。2026-10-12 の測定では、要る根（root）だけを読み、回収を予算に従わせた実装でも、5 万要素の差分比較が 300 秒の上限に達して終わらなかった。参照インタプリタ（reference interpreter）は簡単さを優先する道具であり、このケースの値は VM 側のゴールデンの期待値で確かめる。

回収の強制の構成を除き、このケースの CLI の二方式の比較とコア IR（core IR） の検査も行う。

【決定】差分テスト（differential testing）の対象に、無作為に生成した型の付くプログラムを加える。これは形式検証の段階 1 であり、参照インタプリタ（reference interpreter）を実行可能な意味論として使う。反例から 01-12 の規則の誤りが分かったときは、規則を直す（[ロードマップ](../00-overview/00-03-roadmap.md)の「形式検証の範囲」、[形式意味論](07-04-formal-semantics.md)）。

【決定】脱糖（desugaring）についての差分テスト（differential testing）として、処理系（language implementation）の脱糖（desugaring）と、性質 1 を証明した Lean の脱糖（desugaring。[形式意味論](07-04-formal-semantics.md)）が、同じ入力に同じコアの項を作ることを確かめる。入力は、ゴールデンテスト（golden test）の入力と、無作為に生成したプログラム（形式化の範囲に収まる構文だけを使う設定で、固定の種の 1,000 件）である。処理系（language implementation）の側は、型の情報を付けた表層の構文（elaborated surface syntax）と脱糖したコア IR（core IR） を JSON に書き出し（`benitoite-cli` の統合テスト `tests/desugar_export.rs`）、Lean の実行ファイルが Lean の脱糖（desugaring）の結果と比べる。比べる前に、変数の名前と番号、`match` の行と分岐の表し方、比べない付随情報（型の注釈、由来、ラムダ（lambda）の番号と引数の名前）を揃える。書き出しは、処理系（language implementation）の脱糖（desugaring）が関数の戻り値の型で移す位置（末尾位置（tail position）の `with` の本体から伝わる位置）の `return` と `match` の型の注釈を、関数の戻り値の型にする（01-12「型の情報を付けた表層の構文と型付け」）。形式化の範囲の外の要素を含む定義は、要素の名前とともに対象外として数える。`BenitoiteFormal` の `scripts/check-formal.sh` がこれをまとめて走らせ、範囲の内の定義が一致しなければ失敗する。理由: 性質 1 は Lean の脱糖（desugaring）についての定理なので、処理系（language implementation）の脱糖（desugaring）が Lean の脱糖（desugaring）と同じであることを確かめないと、処理系（language implementation）について何も言わないからである。

【決定】形式化の段階 E（[形式意味論](07-04-formal-semantics.md)）が Lean の手順と検査の関数について証明した性質を処理系（language implementation）に結び付けるため、次の四つの検査を `BenitoiteFormal` の `scripts/check-formal.sh` に含める。入力は、四つ目の網羅性の手順の差分テスト（differential testing）を除き、脱糖（desugaring）の差分テスト（differential testing）と同じ入力のうち型検査を通ったもの（ゴールデンテスト（golden test）の 258 入力と無作為な 1,000 プログラム）である。理由: 段階 E の定理は Lean の定義についてのものなので、処理系（language implementation）の判定と出力が Lean の定義と一致することを入力ごとに確かめないと、処理系（language implementation）について何も言わないからである。

- 組み込みの関数（built-in function）の表の検査（Lean の実行ファイル `builtinCheck`）: 入力ごとに処理系（language implementation）の組み込みの関数（built-in function）とデータ型の宣言の表を書き出し、入力が使うすべての組み込みの関数（built-in function）と構成子（constructor）が表にあって Lean の表現に変換できること、宣言から Lean が求めた型の要約（等値の型（equality type）・鍵の型（key type）か）が処理系（language implementation）の書き出しと一致することを確かめる（約 9 万 3 千項目）。
- 型検査（type checking）を通ったプログラムの網羅性の確かめ（`coverageProgramDiff`）: 脱糖（desugaring）の書き出しに、照合する式の型と各分岐のガード（guard）の有無を加え、すべての `match`（約 1 万 6 千）とパターンを左辺に書いた束縛の文（binding statement。約 6 千）について、Lean の手順が網羅と判定し、選ばれない選択肢（alternative）がなく、束縛の左辺が必ず照合すると判定することを確かめる。`try` とレコード（record）の更新が脱糖（desugaring）で作る照合は、型検査（type checking）の網羅性の判定に対応しないので含めない。
- 型検査（type checking）の出力の検査（`surfaceCheckAll`）: 利用者の関数の定義と実装（約 4 万 9 千）を、Lean の表層の検査の関数で検査する。末尾位置（tail position）の `match` で分岐がすべて抜けるとき、型検査（type checking）は決めなかった型を既定の型のまま注釈に残しうるので、この場合に限り注釈を関数の戻り値の型に置き換えてから検査し、置き換えた数を書き出しの記録と比べる（分岐の値は使われないので、注釈は意味を持たない）。型を Lean の表現に変換できない組み込みの関数（built-in function。`Task.await`・`TaskGroup.spawn`）を使う定義は、対象外として数える。
- 網羅性の手順の差分テスト（differential testing。`coverageDiff`）: `benitoite-cli` の統合テスト `tests/coverage_export.rs` が、固定の種で無作為な型（データ型の宣言を含む）と分岐の並びを 10,000 件生成し、境界の入力 20 件（網羅性の誤りを期待するゴールデンテスト（golden test）と同じ形、`Integer` の両端、`Character` のサロゲートの前後、リストの長さの境）を加えて、処理系（language implementation）の網羅性の判定を直接呼んだ結果を書き出す。Lean の実行ファイルが、網羅しているか、反例の文字列、選ばれない選択肢（alternative）の位置、覆っている分岐、束縛の左辺が必ず照合するかとその反例を比べる。網羅性の誤りを期待する入力は型検査（type checking）を通らず脱糖（desugaring）の書き出しに現れないので、この差分テスト（differential testing）で比べる。書き出しは、処理系（language implementation）の網羅性の判定の仕事量の予算（[型検査器](../02-impl/02-05-typechecker.md)の「本体の後の検査」）に当たった件数と、一回の判定の仕事量の最大を記録し、予算に当たった件数が 0 でなければ失敗する。予算に当たった入力は処理系（language implementation）が結果を出さず、Lean と比べられないからである。

四つの検査のどれかで処理系（language implementation）と Lean の結果が違うとき、Lean の手順の燃料（fuel）が尽きたとき、書き出しの読み込みに失敗したときは、スクリプトは失敗する。2026-10-11 の時点で、不一致と燃料切れは 0 件である。処理系（language implementation）が 0.0.2 まで受け付けていた型検査（type checking）の誤り（プレースホルダ（placeholder）の引数の中の `return`・`try`・`resume`）は、処理系（language implementation）の診断（E0401・E0441・E0509）を期待するゴールデンテスト（golden test）の入力で確かめる。検査の関数がこれらの形を拒否することを確かめる Lean の例は、今はない（docs/todo の TODO-388）。

【決定】区間解析（interval analysis）の比較も `BenitoiteFormal` の `scripts/check-formal.sh` に含める。既存の六入口（脱糖（desugaring）・組み込みの表・通常網羅性・プログラム網羅性・surfaceCheck・surfaceCheckAll）と各独立交換を維持し、独立した `interval-corpus` の五 profile、実ソースの全関係定義の Rust/Lean 解析、閉じた対象入力の評価関係と実 VM を比較する。正常な型検査（type checking）・解析対象外・Top・予算停止・未着手・未発見を分け、キー単位の候補と統合後の利用者向け警告、操作数・最大同時保持・停止位置と分類を照合する。独立期待値と実ソース由来の期待値、評価関係との比較と VM の独立期待値による照合の件数を混ぜない。具体的な範囲は [07-04「区間解析の独立交換の読者」](07-04-formal-semantics.md#区間解析の独立交換の読者)に定める。

全比較は、処理系（language implementation）の作業ツリーの `target/interval-diff/run-ID/` に、脱糖（desugaring）・網羅性と分けて区間の出力を保存する。その作業ツリーの外の出力先は、`BenitoiteFormal` の中を含めて断る。実行前の入力ハッシュ、実行後の三出力先の全入力・全報告のハッシュと件数を manifest へ記録し、最後に読み戻す。全関係定義の対応漏れ・不一致・空の比較・全 Top だけの一致・解析の深さ除外を成功にしない。`Log.formatRecord` を直接使う公開利用の入力も、既存の六入口の報告と入力ハッシュで照合する。出力先と保存物は [`BenitoiteFormal` の README-ja.md「検査」](https://github.com/tecogonaz0439/BenitoiteFormal/blob/v0.0.15/README-ja.md#検査)に記す。理由: Lean のビルドだけでは Rust の解析と評価の接続を確かめられず、一部の入口の成功だけでは入力の欠落や古い報告の混入を見つけられないためである。

区間の全定義の manifest で認める理由付き除外は、交換の対象外の範囲変数（range variable。`outsideRangeVariable`）と生成された構成子（constructor）の判定の関数（`outsideGeneratedTester`）である。元定義と全別本体の名前を残し、全本体の発見と観測が揃い、候補が空で、通常の整数区間が Top または Bottom だけであることを確かめる。残る本体は除外した本体の消費・保存・最大保持を含む元の入口状態から再実行し、比較件数は Lean と照合した本体から数える。負例では許容した各理由について四つの観測欄を壊し、未知の理由も拒否させる。詳しい受け入れ条件は [07-04「資源の記録の照合」](07-04-formal-semantics.md#資源の記録の照合)で定める。

全件と独立プログラムの連結は、元ファイルへの相対パスを持つ索引として保存し、material・manifest・読者 corpus・観測の本文を複写しない。索引と参照先の両方を実行前後のハッシュ照合に含める。実ソースの比較で Lean へ渡した JSON 全文は、実行後に gzip で圧縮して残す。比較する入力・期待値・報告の件数は圧縮のために減らさない。

【決定】`String.matches` の実行時の全体一致に使う Thompson NFA と Lean の模型の比較を、`BenitoiteFormal` の `scripts/check-formal.sh` の独立の段 `regex-nfa` として走らせる。有限個のパターン、直接作った構文木、文字列について、解析の結果、組み立てた命令、文字の集まりへの所属、状態の列とその受理、最後の一致の値を比べる。処理系（language implementation）のソースから書き出しを作るので、前の結果を再利用しない。比較の範囲は [07-04「篩を含む形式化の範囲」](07-04-formal-semantics.md#篩を含む形式化の範囲)に定める。

【方針】全件の書き出しのテストには `#[ignore = "formal: ..."]` を付け、`BenitoiteFormal` の `scripts/check-formal.sh` が走らせる。区間専用の四書き出し（identity・manifest・range・vm）は通常のテストであり、同スクリプトがそれぞれ別の出力先へ一度ずつ実行する。`benitoite-core` の NFA の書き出し `nfa_dump_for_formal_comparison` は、環境変数 `BENITOITE_NFA_DUMP` が出力のファイルを指すときだけ書き出し、無いときは何もしない通常のテストであり、段 `regex-nfa` が走らせる。水準なしの互換指定 long/full の `--include-ignored` でも書き出しは走るが、そのときは書き出しが処理系の不具合（internal error）なく終わることだけを確かめる。新水準の long_only は formal の対象を選ばない。全比較の所要時間は関係状態ごとの実測を記録する。理由: 比べるには Lean のツールチェーンが要るので、Rust の普段の検査から分ける（07-04「道具と置き場所」）。

### IO の方式のテスト

【方針】`run` のゴールデンテスト（golden test）のすべてを、IO の二つの方式（直接呼び出しと、要求と応答。[ランタイム](../02-impl/02-09-runtime.md)）で実行し、どちらの方式でも期待値と一致することを確かめる。

【方針】どちらの方式でも、組み込みの操作の応答に「待つ」があり、待つタスク（task）はスケジューラ（scheduler）の待ちの表に移り、操作が完了したら進められるタスク（task）の待ち行列に戻る（[ランタイム](../02-impl/02-09-runtime.md)の「IO 実行器」）。この移り変わりも二つの方式で同じ結果になることを、`concurrency` と `network` の `run` のテストを両方の方式で実行して確かめる。

形式化との差分検査では、全入力を corpus 15・型表とプログラム網羅性の sidecar 7・独立した網羅性の入力（corpus と付随の型表・プログラム網羅性は版4）へ書き出し、六つの正式入口（desugarDiff・builtinCheck・coverageDiff・coverageProgramDiff・surfaceCheck・surfaceCheckAll）で比較する。入力識別子・除外理由・対象内の定義数・対象外の理由を manifest と照合する。名前・対応位置・穴・挿入の情報を壊した入力は、意図した契約の誤りとして拒否されることを確認する。

### コア IR の検査

【方針】ゴールデンテスト（golden test）と差分テスト（differential testing）で脱糖（desugaring）を通るすべてのスクリプトについて、脱糖（desugaring）の結果をコア IR（core IR） の検査器（[中間表現と脱糖](../02-impl/02-06-ir-and-lowering.md)）にかけ、型が付くことを確かめる。型が付かなければ、処理系の不具合（internal error）としてテストを失敗させる。

### 派生した診断が出ないことのテスト

【方針】型検査（type checking）は、関数の本体の中でも誤りの後に検査を続ける（[型検査器](../02-impl/02-05-typechecker.md)）。これを確かめるために、次のゴールデンテスト（golden test）を置く。

- 一つの関数に、互いに独立した型の誤りが複数あるスクリプト。すべての誤りが報告されることを確かめる。
- 一つの誤りが、後の式の型に波及しうるスクリプト（誤った型の変数を、後で何度も使うなど）。最初の誤りだけが報告されることを確かめる。

期待値のファイルは診断（diagnostic）の一覧すべてを持つので、余分な診断（diagnostic）が出ればテストは失敗する。

### fuzzing

【方針】cargo-fuzz で、字句解析（lexical analysis）・構文解析（parsing）・名前解決・型検査（type checking）に任意のバイト列と、既存のテストのスクリプトを変形したものを与える。確かめる性質は次のとおりである。

- 処理系の不具合（Rust の panic、処理系の不具合（internal error）の報告）が起きない。
- すべての診断（diagnostic）の span が、ソースの範囲の中にある。
- 誤りがないと判定したスクリプトは、脱糖（desugaring）とコード生成を不具合なしに通る。

【方針】初回リリース版（first release）では、次の二つを fuzzing の対象に加える。

- モジュール（module）の読み込み: 複数のファイルからなる入力（ファイルの名前と中身の組の並び）を、ルートディレクトリ（root directory）の下に置いたものとして読み込み、型検査（type checking）まで通す。確かめる性質は、前述の三つと同じである。
- フォーマッタ（formatter）: 任意の入力に `fmt` を適用する。処理系の不具合（internal error）が起きないこと、構文の誤りのない入力について冪等性（idempotence）が成り立つこと、整形の前後で `check` の診断（diagnostic）が同じであること（前述の「ゴールデンテストの形式（初回リリース版）」と同じ比べ方）を確かめる。

【方針】fuzzing のクレートは、リポジトリの `fuzz/` に置く。cargo-fuzz は libFuzzer を使い、nightly の Rust のコンパイラを必要とする（[Rust Fuzz Book](https://rust-fuzz.github.io/book/cargo-fuzz/setup.html)）。ほかの検査は stable の Rust で行うので、`fuzz/` は Cargo のワークスペースから除き、fuzzing だけ nightly で実行する。

【方針】fuzzing は、後述の完了条件の検査には含めず、別に実行する。短時間の実行は `scripts/fuzz-short.sh` で行う。このスクリプトは、`scripts/fuzz-seed.sh` でゴールデンテスト（golden test）のスクリプトを変形の元の入力として写してから、各対象を短時間ずつ動かす。長時間の実行は、対象ごとに時間を指定して別に行う。

### ほかの章が求めるテスト（初回リリース版）

【決定】try の処置は、構文と整形の境界で処置・説明・改行と再解析を、型検査（type checking）で戻り値・Show・説明の純粋性・Process.Exit を検査する。die の入力一回、成功側の未評価、説明→Show の順、ハンドラ後の情報の破棄、Direct/Request の結果、子タスク（task）の取消しと解放（release）は、それぞれの公開の実行境界で確認する。純粋（pure）な説明と表示の一回性は、結果だけでは区別できないため、独立した期待コアの失敗側の let でも確認する。CLI と test runner は文章・JSON の報告順、一回性、終了状態（exit status）と次のテストの続行を確認する。これらは型保存の証明と分担し、裸の try の成功・失敗の検査も保つ。

【方針】ほかの章が処理系のテストに委ねた確認を、次のテストで受け持つ。

| 確かめること | 求めた章 | テストの種類 |
|---|---|---|
| 標準ライブラリのソース（standard library source）のすべてのモジュール（module）が、名前解決と型検査（type checking）を誤りなしに通る。`@builtin` の名前がすべて組み込みの関数（built-in function）の表にあり、宣言の型が Rust の実装と合う | [名前解決とモジュール読込](../02-impl/02-04-resolver.md)の「標準ライブラリのソースの持ち方」 | 段ごとの単体テスト（名前解決と型検査（type checking）） |
| 標準ライブラリ（standard library）のすべての本体が、篩の義務（refinement obligation）を判定されて診断なしに通り、飛ばした本体が無い。葉を持つ本体ごとに、葉の数、採った steps、葉一つの steps の最大を上限と並べて出力し、閾値を置かずに記録する | [型検査器](../02-impl/02-05-typechecker.md)の「標準ライブラリ（standard library）の本体の検査の範囲」と「判定の上限と steps の計上」 | すべての標準のモジュールを import する入力をライブラリの入口で検査する段ごとの単体テスト（型検査（type checking））。既定のライブラリのテスト（`work` の `lib_default`）と一緒に走る |
| 組み込みの関数（built-in function）の実装が持つ構成子（constructor）のタグの定数が、標準ライブラリのソース（standard library source）の型の宣言の順と一致する | [バイトコードとコード生成](../02-impl/02-07-bytecode.md)の「コンパイル済みプログラム」 | 段ごとの単体テスト（コード生成） |
| 組み込みの関数（built-in function）が、[標準ライブラリ](../03-interop/03-06-stdlib.md)などで定めた意味どおりに結果・実行時エラー（runtime error）・応答を返す。参照インタプリタ（reference interpreter）は VM と同じ組み込みの関数（built-in function）の実装を呼ぶので、差分テスト（differential testing）ではこの確認を受け持てない | [仮想機械](../02-impl/02-08-vm.md)の「参照インタプリタ」 | 段ごとの単体テスト（ランタイムの組み込みの関数（built-in function））。組み込みの関数（built-in function）ごとに書く。応答を組み立てるだけの `Task`・`TaskGroup` の七つは、スクリプトの受け入れテストで確かめる |
| タスク（task）の切り替え、待ち、取り消しの動き | [仮想機械](../02-impl/02-08-vm.md)の「タスクの切り替え」 | 段ごとの単体テスト（VM のスケジューラ（scheduler））。切り替える順序を指定できるスケジューラ（scheduler）で、切り替えの位置ごとにテストが与えた順序でタスク（task）を選ぶ |
| IO の二つの方式で、タスク（task）の待ちを含めて同じ結果になる | [ランタイム](../02-impl/02-09-runtime.md)の「IO 実行器」 | IO の方式のテスト |
| リストの操作の列が、単純なモデル（Rust の `Vec`）と同じ要素の並びと長さを作る。どの関数も引数のリストを変更しない | [標準ライブラリ](../03-interop/03-06-stdlib.md)の「List の内部の表現」 | 段ごとの単体テスト（ランタイムの永続コレクション） |
| `Map` と `Set` の操作の列が、単純なモデル（Rust の `BTreeMap`・`BTreeSet`）と同じ内容と鍵の順序（key order）を作る。木の平衡の条件は、テストではなく `debug_assert!` で確かめる | [標準ライブラリ](../03-interop/03-06-stdlib.md)の「Map と Set（初回リリース版）」 | 段ごとの単体テスト（ランタイムの永続コレクション） |
| 標準ライブラリのソース（standard library source）が正規形（canonical form）である（整形しても変わらない） | [フォーマッタ](../06-tooling/06-03-formatter.md)の「標準ライブラリのソース」 | 段ごとの単体テスト（フォーマッタ（formatter））。標準ライブラリのソース（standard library source）として整形する |
| 整形後の検証（字句（token）の並びとコメントの比較）が、整形の誤りを見つける | [フォーマッタ](../06-tooling/06-03-formatter.md)の「整形後の検証」 | 段ごとの単体テスト（フォーマッタ（formatter））。検証の関数に、字句（token）やコメントを変えた出力を与える |

### 警告のテスト（初回リリース版）

【方針】警告は、`check` でも `run` でも報告し、`--deny-warnings` を指定したときは誤りとして扱う（[CLI](../06-tooling/06-01-cli.md)の「オプション」）。これを `warnings` の区分のゴールデンテスト（golden test）で確かめる。同じスクリプトについて、`.options` のないテスト（警告を報告し、`check` は終了状態（exit status） 0 で終え、`run` は実行する）と、`.options` に `--deny-warnings` を書いたテスト（終了状態（exit status） 2 で終え、実行しない）を並べる。診断（diagnostic）の件数の行が誤りと警告を分けて数えることは、`.text.stderr` で確かめる。

### HTTP のテスト（初回リリース版）

【決定】HTTP のテストの主な方法は、実際のループバックの通信とする。`network` の区分のゴールデンテスト（golden test）では、一つのスクリプトが `Http.listen(host: "127.0.0.1", port: 0)` で待ち受け、選ばれたポートを `Http.listenerPort` で調べ（[ネットワークのモジュール](../03-interop/03-09-network.md)の「サーバ」）、サーバをタスク（task）で動かして、同じスクリプトからクライアントとして接続する。イベントループ（event loop）、タスク（task）の切り替え、HTTP の要求の解析と応答の生成を、外部のネットワークに出ずに一緒に確かめる。

【決定】ネットワークの失敗の表は、ループバックでは起こしにくい失敗（名前の解決の失敗、接続の拒否、接続のリセット、時間切れ）を、決まった結果として作るためだけに使う（[ランタイム](../02-impl/02-09-runtime.md)の「組み込みの操作とハンドラ表」）。【方針】失敗は、Rust のテストから、処理系（language implementation）の実行に差し替えの部品として渡すネットワークの失敗の表で与える。ゴールデンテスト（golden test）の形式に、失敗を指定するファイルを加えない。

【方針】`network` の区分のテストのスクリプトは、ループバックのアドレスにだけ接続する。

【決定】HTTPS のクライアントは外部に接続しなければ確かめられないので、証明書の検証を伴う接続は処理系のテストに含めない。【方針】手元で動かす TLS のサーバで TLS の組み立てを確かめることもしない。

### 中断の要求のテスト（初回リリース版）

【決定】中断の要求（interrupt request）のテストは、CLI を別のプロセスとして起動するテストで行う。理由: シグナルはプロセス全体に届き、中断の印（interrupt request）もプロセスで一つなので、テストのプロセスの中で送ると、ほかのテストを巻き込むからである。テストは次の手順で進める。

1. ビルドした `benitoite` の実行ファイルを、Cargo が統合テストのビルドのときに設定する環境変数 `CARGO_BIN_EXE_<name>` で見つけ（[The Cargo Book: Environment variables Cargo sets for crates](https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-crates)）、子プロセスとして起動する。
2. スクリプトは、準備ができたことを示す行を標準出力に書いてから待つ（標準入力を読む、または長く待つ）。
3. テストは、その行を読んだ後に `SIGINT` か `SIGTERM` を送る。
4. 終了状態（exit status）が 130 であること、バッファに残っていた出力が書き出されたこと、`with` のリソース（resource）が解放されたこと（書き込みで開いたファイルの内容が書き出されていること）を確かめる。

`crates/benitoite-cli/tests/interrupt_process.rs` は、実際の `File.Writer` を `with` で開き、バッファに収まる短文を書いてから標準入力を待つ。親は準備行を読み、出力先がまだ空であることを確認してから中断する。SIGINT・SIGTERM と direct・request の全組み合わせで、終了状態（exit status） 130、短文の全内容、準備行だけの標準出力と空の標準エラー出力を照合する。明示した `closeWriter` やファイルに何かあるだけの判定では代用せず、ディスクへの同期は要求しない。

【決定】解放（release）の途中で二度目のシグナルを送り、解放（release）を待たずに OS の既定の振る舞いで終えることを確かめる場合を一つ置く。これらのテストは Unix に限る。処理系（language implementation）の対象の環境は、どれも Unix 系である（[配布形態](../05-platform/05-01-distribution.md)の「対応環境（初回リリース版）」）。

この場合も両 IO 方式で実際の `File.Writer` を使う。二つの `with` を入れ子にし、別々の FIFO へ内容をバッファする。準備行の時点で両 FIFO が空であることを確認し、外側の FIFO を親の非ブロッキング書き込みが満杯を報告するまで詰め物で満たす。一度目の SIGINT 後、内側の解放（release）が書いた目印の全内容を読む。次に外側の詰め物だけを一部読み、以後は読み取りを止めたまま、未読バイト数の増加で外側の flush の部分書き込みを確認する。二度目の SIGINT 後はシグナル終了を要求し、残る詰め物と Writer の本文の一部だけが FIFO にあることも照合する。これにより、通常の write が始めた出力や、観測後に flush が全量を書き終えた場合を成功にしない。

準備行・kill の成功・固定時間の経過だけでは解放中と判断しない。待ちには期限を設け、失敗時も `Process` の `Drop` で子を kill/wait し、標準出力の読み手を起こして join する。FIFO の親の両端は非ブロッキングの fd として同じ所有者に保持し、待つ読み手スレッドを増やさず、最後に fd・FIFO・一時ディレクトリを片付ける。本番のテスト専用フラグは設けない。

【決定】同じ別プロセスのテストで、準備の行の後に待ちを挟まず、並びの崩れた大きなリストの `List.sort` を実行し、その後に呼び出しを通らずに `main` が値で終わる場合も確かめる。準備の行と 2 MiB の詰め物を一回で書き、親は準備の行の後の読み取りを止めて `SIGINT` を送る。`Unit` を返す場合と `Result.Error` を返す場合について、両 IO 方式で終了状態（exit status） 130、受け付けた出力の転送、`Result.Error` の文字列を報告しないことを確かめる。この手順は、最後の転送の完了より前にシグナルを送ることを保証するが、`List.sort` の途中で届くことは保証しない。

ランタイムの単体テストでは、シグナルを送らず既存の読み口で印を立て、呼び出しのない `main` とテストの関数（test function）が値で終わる場合を両 IO 方式で確かめる。

【方針】`test` の実行中の中断（実行中のテストを止め、それまでの結果を報告して終了状態（exit status） 130 で終える。[スクリプト実行と埋め込み](../02-impl/02-11-embedding.md)の「テストの実行」）も、同じ手順で一つ確かめる。

### 順序を与えるスケジューラと仮想の時間（初回リリース版）

【決定】処理系のテストのために、スケジューラ（scheduler）の次に進めるタスク（task）を選ぶ部品、時計とタイマー、作業用のスレッド（worker thread）に出す仕事の実行を、テスト用の実装に差し替えられるようにする。テスト用の実装は、テストが与えた順序でタスク（task）を選び、テストが時間を進めたときにだけタイマーを満了させ、テストが指示した時点で仕事を VM のスレッドで実行して完了を返す。差し替えは処理系のテストだけが行い、利用者が書くテスト（`benitoite test`）と CLI からは使えない。

【決定】切り替えの順序に依存する振る舞いの再現テストは、実時間の待ちやスレッドの実行の順序の偶然に頼らず、この仕組みで順序を与えて書く。

### プロファイラのテスト

【決定】プロファイラ（profiler）（[CLI](../06-tooling/06-01-cli.md#プロファイラ)の「プロファイラ」、[仮想機械](../02-impl/02-08-vm.md#プロファイラの標本)の「プロファイラの標本」）は、次のようにテストする。テストはプロファイラ（profiler）の内部の表ではなく、観察できる結果（プロファイル、出力、終了状態（exit status）、切り替えの記録）を比べ、断りのない限り実時間の時機に依存しない。

| 確かめること | テストの種類 |
|---|---|
| テストが与えた切り替えの順序に従うスケジューラ（scheduler）で、タスク（task）・ハンドラ（handler）・`Lazy`・セル・回収・外部の関数（external function）の呼び出しを含むプログラムが、時間の標本、呼び出しの回数の標本、プロファイラ（profiler）なしのどれでも、同じ切り替えの順序・出力・終了状態（exit status）になる | 段ごとの単体テスト（VM のスケジューラ（scheduler））。各プログラムを三つの形の全てで実行する |
| 決定的なプログラムの呼び出しの回数の標本が、繰り返した実行で同じ `samples`・`summary`・`allocations`・`operations` を同じ配列の順で書くこと。呼び出しの回数が分かっている小さなプログラムで、期待したスタックになること（例えば `--profiler-calls-interval=1` では全ての呼び出しが標本になるので、重みが呼び出しの回数と等しい。初めの予算より多く呼び出す再帰、譲るタスク（task）、呼び出しをやり直す回収を含む） | 段ごとの単体テスト（VM）と CLI の統合テスト |
| 呼び出しの回数の標本のための予算の切り分けが、切り替えの間の呼び出しの回数を変えないこと。切り分けの後に回収の要求か取り消しの要求が届く場合と、回収が同じ呼び出しをやり直す場合を含む。数え下げは、遅い経路に入った処理の終わり（回収の要求のある入りでは回収の後）、譲る位置、待ちに入る位置（park）、タスク（task）の終わり、切り替えで入るときの譲った呼び出しの再開で減らす。初めのタスク（task）の始めと、譲った後に同じタスク（task）が再び選ばれる場合を含む。回収の後にやり直す呼び出しと、譲った後に再開する呼び出しは、それぞれちょうど一度数え、再開する前にタスク（task）が取り消されたときは再開する呼び出しを数えない。標本は数え下げが 0 になったときにだけ取り、回収・取り消し・使い切った予算だけで入った遅い経路では取らない | 段ごとの単体テスト（VM の予算と遅い経路） |
| 長い組み込みの関数（built-in function）の前に求めた時間の標本が、その組み込みの関数（built-in function）の葉に付くこと。回収の間に求めた標本は `<gc>` の葉、外部の関数（external function）の呼び出しの間に求めた標本は外部の関数（external function）の葉（呼び出しがトラップ・燃料（fuel）の切れ・中断の要求（interrupt request）で終わったときも）、待ちに入る前に求めた標本は、組み込みの関数（built-in function）が行う待ちでは待っている組み込みの関数（built-in function）の葉、`FORCE`・`handle` の終わり・解放（release）の枠では待っている命令のスタックに付き、直接呼び出しの形の `IO` の要求の一瞬の `response` の待ちには付かないこと。idle の間の刻みはどこにも付けないこと。止める手順（shutdown procedure）の間の刻みは止めた位置のスタックに付けること。刻みの数が 0 で印が立っていても何も記録しないこと。`late` は切り替えの位置での読み取りだけを数えること | 段ごとの単体テスト（VM）。標本のスレッドの代わりにテストから標本の要求の印と刻みの数を立てる |
| プロファイラ（profiler）を使っている間も、両方の形で、中断の要求（interrupt request）を次の切り替えの位置で扱い、終了状態（exit status） 130 で終え、プロファイルを書くこと。`time` の形では、直ちに終わる組み込みの関数（built-in function）・回収・外部の関数（external function）の呼び出しの間に届いた要求が、その後の刻みを取る読み取りが標本の要求の印を見ても失われないこと。`calls` の形では標本のスレッドが動かないこと | CLI の統合テスト（中断の要求のテスト）と段ごとの単体テスト（VM） |
| スタックの作り方: 補助の関数（helper function）の枠を示さないこと、起動したタスク（task）が `<task>` と起動した側の枠を示すこと、節の枠が継続（continuation）を捕らえたときは `handle` を評価した枠の上に、直接の再開では呼び出した枠の上に現れること、末尾呼び出し（tail call）が枠を置き換えること、`--profiler-max-frames` より深いスタックが、根の側の最後の枠の行を持つ `floor(n / 8)` の根の側の枠、葉の側の枠、正しい `m` を持つ `<truncated m>` を残すこと。上限の境 8 と 4,096 の場合と、葉の側の枠が全て補助の関数（helper function）の枠である場合を含む | 段ごとの単体テスト（VM）。深いスタックは `gc-stress` で大きさを下げる |
| 割当ての標本: 合わせた閾値が、ヒープの二つの内部の層のどちらでも回収の時機を変えないこと。標本の知らせが確保した命令で届くこと。一つの大きな確保が一定の手間で重みを受けること。間隔 1 では重みの和が確保したバイト数と等しく、より大きな間隔でも、間隔に近い大きさの確保を含めて、重み × 間隔が確保したバイト数に近く、二つの層で重みが同じであること。次の標本の位置までの距離が回収をまたいで引き継がれること。二つの閾値を越える確保が両方の知らせを立てること。外部の関数（external function）の呼び出しの結果から変換した値が外部の関数（external function）の葉を受けること。`totalBytes` がヒープの確保の合計と等しいこと | 段ごとの単体テスト（ヒープの両方の層）と VM の単体テスト |
| エフェクト（effect）の操作（operation）の回数: 捕らえる節、直接の再開、`resume`、E-DropRel、タスク（task）の取り消しで捨てた継続（continuation）を数え、操作を呼ぶ命令に付け、一行の二つの呼び出しをまとめ、止める手順（shutdown procedure）で捨てた継続（continuation）を数えないこと。繰り返した実行でも `gc-stress` でも同じであること | 段ごとの単体テスト（VM のハンドラ（handler））と CLI の統合テスト |
| オプションの解析: 値の形、単位、`GiB` を含む接尾辞、範囲、0、符号、小数、`--profiler-sampling` と `--profiler-output` との組み合わせ（`--profiler-output` の無い全てのオプション。既定値と同じ値のときも）、`check` が拒否するオプション、二度の指定、受け付けないサブコマンド（`test --check`・`fmt`・`package`・`skill`）、`checkReport` と `testCheckReport` の中への取り込み、開けないプロファイルのパス、使い方の誤りが既存のプロファイルのファイルを変えないこと | CLI の統合テスト |
| 実行のプロファイルと検査のプロファイルが、それぞれの表の全ての欄を、定めた型と配列の順で持つこと。`--version=json` が `runProfile` と `checkProfile` を示すこと。folded stacks が `;` と制御の文字を逃がし、枠の名前の等しいスタックをまとめ、標本が無ければ空であること。`run` と `test` のそれぞれの終わり方で、定めた `end.kind` とテストの結果（走っていたテストの `interrupted` と `internalError` を含む）のプロファイルを書くこと。`test` のプロファイルの全てのスタックが、テストの結果の行と同じ名前の `<test …>` の枠で始まること（`test` と `run` の doc の例の枠の名前を含む）。複数の入口のプロファイルを一つにまとめること。プロファイルの書き込みの失敗が終了状態（exit status）を変えないこと | CLI の統合テスト |
| 検査のプロファイル: 篩型（refinement type）の定数を含む、標準ライブラリ（standard library）の外の本体の採った歩数の和が、同じ検査の検査報告の `proofSteps.totalUsed` と等しく、`work` の和が `proofSteps.work.totalUsed` と等しいこと。段の名前が定めた順であること | CLI の統合テスト |
| プロファイラ（profiler）が `check` の診断（diagnostic）も検査報告も変えないこと | `--profiler-output` の有無で報告を比べる CLI の統合テスト |

### 実時間の待ちの上限とテストの後片付け

スケジューラ（scheduler）の差し替えで順序を与えられない、実際のスレッドとループバックの通信を待つ Rust のテストの決まりである。

【方針】実時間の待ちの上限は停止の検出にだけ使い、内側の待ち（10〜30 秒）より外側の待ち（120 秒）を長くする。回収の強制の構成でだけ上限を延ばすことはしない。理由: 内側の待ちが続いたときに外側が先に時間切れになるのを避け、構成ごとの上限を追わずに停止の原因を調べられるようにするためである。

【方針】時間切れの文言には待っていたものを書き、時間切れのときは中断の印（interrupt request）を立てるか、保持しているロックを放してから失敗させる。中断の印（interrupt request）で解けない待ちがあるので、時間切れのときは止まったスレッドを待たずに離す。理由: 止まった待ちを報告に残し、残った実行やロック、スレッドの終了待ちによって後の検査が止まるのを避けるためである。

【方針】テストの後片付けを行う `Drop` は panic しない。理由: 巻き戻しの途中で二度目の panic を起こすと、最初の失敗の報告が失われるためである。

【方針】ポートの競合は、競合と分かる結果のときだけ、最初の試行に加えて 3 回までやり直す。理由: 偶然の競合で落ちる頻度を減らしながら、競合以外の失敗を再試行で隠さないためである。

### 実装の規約と静的な検査

処理系（language implementation）は LLM が実装する。実装 LLM（implementation LLM） は、文章で書いた規約を読んでも守りきれないことがある。そこで、規約はできるだけ、型の定義、コンパイラと lint、テストで守らせ、文章で頼む規約は、それらで決めにくいものに限る。

【方針】処理系設計（`02-impl/`）が定めるデータ構造は、実装の前に、Rust の型の定義と、主要な関数のシグネチャとして示す。型には、構文木・値・命令・誤りの種類の列挙型と、意味の違う整数（ファイル ID、位置、レジスタの番号など）を取り違えないための専用の型を含める。

【方針】規約のうち道具で確かめられるものは道具で確かめる。

【決定】検査は、作業（work）・段（stage）・改造（change）・リリース（release）の四水準で責任を分ける。水準は検査の時期を表し、単体・統合といった対象の区分とは別である。作業でも本物の部品をつないだ統合テストを行う。

理由: 作業中の局所検査、初めてつながる部品の検査、改造全体の回帰、実際の公開候補の受け入れを割り当てれば、同じ全件の反復を減らしながら必要な構成を残せる。

#### 四水準の責任と例外

| 水準 | 確認すること | 実行する検査の集合 | 次の時期に任せるもの |
|---|---|---|---|
| work（作業） | 変更した契約と入力の利用側が通ること | 途中は関係するテストのみ。Rustを変える作業の終わりに既定のlib全件・関連統合テスト・clippy・fmtを各一度。clippyはexamplesのコンパイルとlintも含む。関係する生成物・仕様集計・文書例・道具の自己検査。ヒープ（heap）等の例外は下表 | examples を含む全ターゲットのテスト（change で行う）、全件の特殊構成、長いテストの全件、公開候補の確認 |
| stage（段） | 初めてつながる部品間の受け渡し | `--only` で名指しした接続の検査だけ。最後の作業で同じ接続まで確認済みなら本節の条件で引用 | 作業のlib全件やlintの再実行、段数を理由にした全件検査 |
| change（改造） | 統合後の回帰と構成の選択漏れ | Rustの変更があれば、既定・heap-verifyのworkspace all-targets、既定の文書コメントのテスト（doctest）、heap-verify+gc-stressのlib/tests、二構成のclippy（既定はlib/tests/examples、heap-verifyはworkspace all-targets）、fmt、規約の機械検査、生成Skillと仕様集計、長い対象のみ。道具・依存等の変更には対応する検査も行う。差分の有無にかかわらず `formal_exchange` で書き出し層を検査し、`advisories` で依存の勧告を照合・表示する | 公開候補の版・配布・実CLIの確認。済んだヒープ・形式化の全比較は関係状態が同じなら引用 |
| release（リリース） | 実際の候補と証拠の一致 | 改造の検査記録との照合、候補の識別、版・同梱物・生成物・移行案内、実CLIの代表例、配布手順。`formal_exchange` で書き出し層を検査し、最適化した構成の `release_stack` を一度実行し、`advisories` で依存の勧告を照合・表示する | 同じ関係状態の回帰全件の反復 |

【決定】作業途中は関係するテストだけを直接実行する。作業末は `scripts/check.sh --level work --base <前の作業の取り込みのコミット> [--test <関連ターゲット> ...]` を一度実行する。文書・シェル・Pythonだけ、またはLeanだけの作業には関係しないRustの全libを要求しない。Rustの作業末のlib全件・関連統合テスト・clippy・fmtはこの入口で各一度実行し、直接のコマンドを重ねない。

共有の型や入力を変えたら、その入力を読む側まで関連統合テストを広げる。例えばgoldenの追加はcodegen corpus・verifyの読者も、構文の移行はRust文字列中の入力も対象にする。ファイルの分類だけでは決めきれない対象と構成は補う。

段の検査は、新しい接続、複数作業の相互作用、共有契約の切り替えがあるときに行う。最後の作業で同じ接続まで確認済み、独立した文書変更だけ、または直後の改造全体の検査がその接続を覆う場合は、段の検査を省ける。失敗の修正や関係する追加変更の後は、古くなった検査だけを再実行する。期待値・大きさ・ignore・時間制限を実行時間の短縮のために緩めない。

| 例外の条件 | 作業時・接続時に必要な検査 | 改造末の扱い |
|---|---|---|
| 確保・回収・ポインタの生存・根（root）・書き込みの障壁の不変条件を変える | 関係する既定・heap-verify、doc_default（compile_fail を含む文書テスト）、局所のgc-stress、必要な長い対象と `check-heap.sh`。次の作業の前提にする前に成功させる | 最後の関係変更に対する成功を引用できれば繰り返さない |
| VM等で安全点（safepoint）を越える値の保存を変える | 場所がheap/の外でも関係するheap-verifyとgc-stress。GC本体に及ぶならcheck-heapも加える | 全件の特殊構成も一度実行する |
| ヒープのコメント等だけを変える | 実装・入力・構成に影響しないときは明示して絞る | パスだけを理由にMiriを反復しない |
| 形式化の内側の規則・脱糖（desugaring）を変える | 定義・証明・01-12の写し・必要な対応表。既定の `lake build` とsorryの拒否、定義・言明・仮定のレビュー | RustとLeanが接続した区切りと最終の関係状態で `BenitoiteFormal` の `check-formal.sh` 全体。成功済みなら引用する |
| 再帰の形・枠・最適化やビルド設定を変える | 関係するrelease_stackを名指しする | 公開するなら最終候補の構成に対応する成功をそろえる。公開しない改造ならchangeで行う |

#### 入口・基準・終了状態

【決定】`scripts/check.sh` の引数なしはworkである。`--level work|stage|change|release` で水準を指定し、work/changeは変更から自動選択し、change は差分の有無にかかわらず `formal_exchange` と `advisories` も選ぶ。stageは `--only` を必須とし、releaseは分類せず、Rustの変更がなくても `formal_exchange`・`release_stack`・`advisories` を自動選択する。releaseでは、版・コミット・未コミット状態・ビルド構成・同梱物で実際の候補を識別し、回帰の証拠・生成物・移行案内・実CLIの代表例・配布手順を手動で照合する。check.shの終了0だけで完了にしない。

`--base` の既定は `origin/yamagoe` である。releaseは `--base` を表示するだけで、候補は別に識別する。自動選択は基準から現在の作業ツリーまでのステージ済み・未コミット・未追跡を含める。`git diff --name-only --no-renames <基準> --` と `git ls-files --others --exclude-standard` の重複を除き、削除と改名の旧パスも分類する。`BenitoiteFormal` へ移したパスは、作業ツリーに存在しなければ検査を選ばず、分類不能にもならない。

`--test <統合テスト名>` はwork/stageで繰り返せる。tests_related・heap_local・stress_localへ同じ対象を渡し、一回のCargo呼び出しにまとめる。Rustの自動workで省略したtests_relatedは `cargo test --workspace --test '*'` とする。`*` は一つの引数としてCargoへ渡す。対象の存在は実行時のCargoが判断し、通常テストの件数は解析しない。

| 指定 | 保つ意味・新しい制限 |
|---|---|
| 水準なしの `--only` | 従来の12名（rust・default_lib・long・release_stack・licenses・heap・spec_examples・reference_examples・skill・spec_coverage・skill_eval・python）を保ち、rust の旧集合に組み込みの関数の宣言の表の検査を加える。policy_selftest も名指しできる。rust は従来の整形、両構成の lint、heap-verify のワークスペースのテスト、gc-stress、ソースの規約、Skill の生成、集計に加え、宣言の表の再生成を検査する。longはrustを追加してinclude-ignored。default_libは単独でも指定可能。heap は check-heap だけ。旧名の `formal` は未知の検査名として拒否する |
| 水準なしの `--full` | 従来のrust・default_lib・long・release_stack・licenses・spec_examples・spec_coverage・reference_examples・skill・skill_eval・python を保つ。rust の集合には組み込みの関数の宣言の表の検査を含める。heap・formal_exchange・check-formal 全体や二構成 all-targets は追加しない。releaseの別名にはしない |
| `--level` と `--only` | 当該水準の検査名だけを許す。名指しした検査だけを走らせ、差分の分類も分類による停止も行わない。`--base` は表示に使うだけ。部分選択と表示する。rust・long・python・skill などの旧複合名は拒否 |
| `--test` | work・stageのtests_related・heap_local・stress_localだけに使う。水準なしの旧only/fullとの併用を拒否。存在しないターゲットは実行時にCargoが失敗し、check.shは検査失敗の1を返す。dry-runでは存在を確認しない |
| `--base` | work/changeの自動選択だけがコミットの存在を検査する。旧only/full、新水準のonly、releaseでは表示だけ |
| `--dry-run` | 計画表示だけで、ビルド・テスト・生成をしない。停止なら水準指定の有無によらず3。旧自動選択の「停止予告を出して0」の扱いは引き継がない |
| `--none` | 検査を走らせないことの明示指定。ほかの実行指定と併用しない |

【決定】指定の誤りは終了2とする。`--full` と `--level`、full/only/noneの相互併用、不正な水準、値の欠落、空のonly要素、重複した単一オプション、空・重複・不要なtest、stageのonly欠落、明示したtests_relatedや局所検査の対象欠落を含む。

自動分類の分類不能と基準不明は、検査を始めず `== stop:` を示して終了3とし、dry-runも同じとする。再実行には、当該水準の `--level … --only`（停止までに選んだ単位を並べ、分類不能のファイルに必要な単位を補う）、互換の `--full`・水準なしの `--only`、`--none`のどれかを使う。通常の検査失敗と必要な道具の不在は1、選んだ検査の成功は0であり、水準全体の完了とは区別する。advisoriesは例外として、勧告あり・取得不能・道具不在を表示・記録して終了0、設定の誤り・実行器の不具合を終了1とする。

dry-runはビルド・テスト・生成を行わず、水準・基準・変更数・検査名・完全なコマンド・構成・対象・理由・包含で省く検査・後の担当を表示する。分類しない指定では `changed files not classified` と表示する。見込み時間は検査ごとの固定値で、実行時も同じ選択を使う。

#### 検査の実行単位と選択

| 検査名 | 実行するもの・範囲 |
|---|---|
| fmt | `cargo fmt --all --check` |
| lint_default | `cargo clippy --workspace --lib --bins --no-default-features --features gc-mark-sweep,heap-safe` と `cargo clippy --workspace --lib --tests --examples --no-default-features --features gc-mark-sweep,heap-safe`。先に dev-dependencies（`test-hooks`）なしでライブラリとバイナリを lint し、続いて src だけの変更でも tests と examples のコンパイルと lint を行う。benches は明示選択しない |
| lib_default | `cargo test --workspace --lib` |
| tests_related | 上記の関係する統合テスト。未指定のworkは全統合ターゲット |
| test_default_all | `cargo test --workspace --all-targets` |
| test_heap_all | `cargo test --workspace --all-targets --no-default-features --features gc-mark-sweep,heap-safe,heap-verify` |
| test_stress | `cargo test --workspace --lib --tests --no-default-features --features gc-mark-sweep,heap-safe,heap-verify,gc-stress` |
| doc_default | `cargo test --workspace --doc` |
| lint_heap | `cargo clippy --workspace --all-targets --no-default-features --features gc-mark-sweep,heap-safe,heap-verify,alloc-stats` |
| source_rules | `crates/*/src/` の仮置きの許可・unsafeの許可位置と、`benitoite-vm` 以外のクレートの根の `#![forbid(unsafe_code)]`、`unsafe` を書かないヒープの層の根の禁止の検査 |
| crate_deps | `cargo tree --offline --locked -e normal -p benitoite-core --target all --prefix none --format '{p}'` で禁止した依存（`wasmtime`・`mio`・`signal-hook`・`ureq`・`rustls`・`rustix` と `wasmtime-`・`signal-hook-`・`ureq-`・`rustls-`・`rustix-` で始まるパッケージ）がないこと、`cargo tree --offline --locked -e normal,features -p benitoite-cli` で通常の CLI ビルドに `test-hooks` が有効にならないこと、および `cargo tree --offline --locked -e normal,dev,features -p benitoite-bench` で `benitoite-bench` に `test-hooks` が有効にならないことを照合する |
| skill_generated | gen_skillによる既存の再生成照合 |
| builtin_catalog_generated | 組み込みの関数の宣言の表を gen_builtin_catalog で再生成し、前後のファイルの内容のハッシュを照合する。内容が変わったら失敗とする |
| spec_tally | 既存のspec-coverageの自己検査と集計 |
| heading_refs | `python3 -B scripts/check/check_headings.py --include-lean`。`crates/`・`scripts/`・`tools/`・`fuzz/` の見出し参照と仕様印を英語版の設計書と照合する。共有の写しを含め、処理系のリポジトリにある Lean ファイルも対象とする。ビルドの生成物と凍結した構文測定の入力は対象外とする |
| spec_examples / reference_examples / skill_docs | 対応する既存の統合テスト |
| python_syntax | 現役のtools/のPython構文検査 |
| migrate_selftests | source-migrateの自己検査、`cargo build -p benitoite-cli --example try_actions_inventory`、try-actions-migrateの自己検査。保管した旧移行道具と専用helperは対象外 |
| skill_eval_selftest / licenses | 現行のskill-eval自己検査／許諾の検査。LLMを呼ぶ評価は含めない |
| advisories | `python3 -B scripts/check/advisories.py`。ルートとfuzzの二manifestへ共通のdeny.tomlと`--locked`を指定して勧告を照合・表示する。取得不能と照合済み0件を区別する |
| long_only | heap-verify と heap-verify+gc-stress の構成ごとに一括実行し、形式化の書き出しを除外。成功件数は 1 以上 |
| heap_local / stress_local | `--test` で名指しした統合テストだけをheap-verify／heap-verify+gc-stressで実行 |
| heap_checks | `scripts/check-heap.sh` |
| formal_exchange | 通常と同じ Cargo の出力先を使い、`cargo clippy --workspace --features formal-exchange --all-targets -- -D warnings`、`-p benitoite-cli --features formal-exchange` で `answer_proof_queries` の example のテストと `cli_process` のうち `formal_check::` のテスト、`desugar_export` の試験の対象の全体、`interval_inventory` を実行する。Lean は使わない |
| release_stack | 名前の前置きで測定済みスタックの対象を release で一括実行。成功件数はちょうど 10 |
| policy_selftest | `python3 -B scripts/check/test_policy.py`。中で `check.sh`・`check-heap.sh`・`fuzz-seed.sh`・`release/licenses.sh` に `bash -n` も行う |

heap_local・stress_localは `--test` を必須とする。局所のlibテストは、`cargo test --workspace --lib --no-default-features --features gc-mark-sweep,heap-safe,heap-verify <フィルタ>` と、機能に gc-stress を加えた構成で直接走らせる。一つのクレートに限るとき、これらの機能を `--workspace` の代わりに受け付けるのは `-p benitoite-vm` だけである。`benitoite-vm` に依存するほかのライブラリのクレートは `heap-safe` を定めないので、`heap-safe` を選ぶ既定の機能を残し、`benitoite-vm` の機能を名指しする（例: `cargo test -p benitoite-std --lib --features benitoite-vm/heap-verify <フィルタ>`）。gc-stress の構成は、そのクレートの機能 `gc-stress` を加え、持たないクレートでは `benitoite-vm/gc-stress` を加える。`BenitoiteFormal` の `scripts/check-formal.sh` の全体も、`check.sh` の外で直接走らせる。処理系（language implementation）の作業ツリーの場所は `BENITOITE_REPO` で渡し、既定は `BenitoiteFormal` と並ぶ `../Benitoite` である。

| 水準 | `--only` で許す検査名 |
|---|---|
| work | fmt、lint_default、lint_heap、doc_default、lib_default、tests_related、source_rules、crate_deps、skill_generated、builtin_catalog_generated、spec_tally、heading_refs、spec_examples、reference_examples、skill_docs、python_syntax、migrate_selftests、skill_eval_selftest、licenses、policy_selftest、heap_local、stress_local、heap_checks、formal_exchange、release_stack、advisories |
| stage | tests_related、heap_local、stress_local、policy_selftest、advisories |
| change | fmt、lint_default、lint_heap、test_default_all、test_heap_all、test_stress、doc_default、source_rules、crate_deps、skill_generated、builtin_catalog_generated、spec_tally、heading_refs、spec_examples、reference_examples、skill_docs、python_syntax、migrate_selftests、skill_eval_selftest、licenses、policy_selftest、long_only、heap_checks、formal_exchange、release_stack、advisories |
| release | formal_exchange、release_stack、advisories |

同じコマンド・構成・対象は一回だけ実行する。test_default_allはlib_defaultと単独のspec_examples・reference_examples・skill_docsを包含する。workのtests_relatedが全統合ターゲット、または同じ文書例ターゲットを含む場合も文書例を重ねない。省いた理由を表示し、異なるgc-stress構成は包含しない。

既存のファイル分類から水準への対応は次のとおりである。複数の種類は和集合を取り、上の包含を適用する。

| 既存の種類 | workの自動選択 | changeの自動選択 |
|---|---|---|
| rust | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、builtin_catalog_generated、spec_tally | fmt、lint_default、lint_heap、test_default_all、test_heap_all、test_stress、doc_default、source_rules、skill_generated、builtin_catalog_generated、spec_tally、long_only |
| default_lib | lib_default | test_default_all |
| long | 自動追加なし。安全点（safepoint）を越える値等を変えるなら、計画に局所の特殊構成を加える | long_only |
| heap | lint_heap、doc_default、heap_checks。局所の二構成は計画に直接のCargoコマンドを書くか、対象付きのheap_local・stress_localで行う | heap_checks |
| Rust の書き出し層と区間の観測の経路、共有入力 | 通常の Rust の検査に加えて formal_exchange | formal_exchange を常に選ぶ |
| licenses | licenses | licenses |
| crate_deps | `Cargo.toml`・`crates/*/Cargo.toml`・`Cargo.lock` を変えた場合に選択 | `Cargo.toml`・`crates/*/Cargo.toml`・`Cargo.lock` を変えた場合に選択 |
| advisories | 依存のmanifest・二lock・deny.tomlを変えた場合に選択 | 差分の有無にかかわらず選択 |
| python | python_syntax、migrate_selftests | python_syntax、migrate_selftests |
| skill_eval | skill_eval_selftest | skill_eval_selftest |
| spec_examples | spec_examples | spec_examples |
| reference_examples | reference_examples | reference_examples |
| skill | skill_generated、skill_docs | skill_generated、skill_docs |
| spec_coverage | spec_tally | spec_tally |
| heading_refs | heading_refs | heading_refs |
| release_stack | 自動分類では出現しない。必要な計画が名指しする | 自動選択しない。公開しない改造の計画が名指しする |
| policy_selftest | policy_selftest | policy_selftest |
| full（分類不能の印） | 実行前に停止 | 実行前に停止 |

`Cargo.toml`・`crates/*/Cargo.toml`・`Cargo.lock`はrust・licenses・advisories・crate_depsへ分類する。`deny.toml`はrust・licenses・advisoriesへ分類する。`fuzz/Cargo.toml`・`fuzz/Cargo.lock`はrust・advisoriesへ分類する。deny.tomlの既存のrust・licensesの選択も保つ。advisoriesは全水準で名指しでき、stageでも`--test`を要求しない。advisoriesとcrate_depsは水準なしの旧only/fullの集合には加えない。

`work` と `change` では、`heading_refs` の表にある参照元ディレクトリ、または英語版の設計書の目次・番号付きの章を変更すると、他の検査に加えて `heading_refs` を選ぶ。

Rustのworkは生成元やspec印のパスを別に調べず、skill_generated、builtin_catalog_generated、spec_tally を常に選ぶ。構文の章の変更はskill_generated・skill_docs・spec_examples・spec_tallyを選ぶ。lint_heapはheap/のworkで自動追加するが、他のパスでもheap-verify側の条件付きコードや構成を変えるなら計画で名指しする。

`work` では、`crates/benitoite-cli/src/cli/formal_check*`、example の `answer_proof_queries` と `binding_relation_inventory`、`crates/benitoite-cli/tests/desugar_export*`、`crates/benitoite-cli/tests/coverage_export.rs`、`crates/benitoite-cli/tests/interval_inventory.rs`、`crates/benitoite-cli/tests/cli_process/formal_check*`、`crates/benitoite-cli/tests/fixtures/formal-check/*`、`crates/benitoite-cli/formal-shared/`、`crates/benitoite-core/src/typeck/interval/*`、`crates/benitoite-core/src/typeck/decls.rs`、`crates/benitoite-core/src/typeck/mod.rs`、または `crates/*/Cargo.toml` の `[features]` 表を変更すると `formal_exchange` を選ぶ。

`check.sh` と `scripts/check/` の自己検査・実行器・一覧・固定記録を `policy_selftest` へ分類する。`scripts/check-heap.sh` は `heap_checks` と `policy_selftest`、`scripts/fuzz-seed.sh` は `rust` と `policy_selftest`、`scripts/release/licenses.sh` は `licenses` と `policy_selftest` へ分類する。未知のスクリプトとツールチェーンの設定は分類不能である。旧 `formal/` 以下や `BenitoiteFormal` への移設前のパスに、作業ツリーで変更されたファイルが残れば、同じく分類不能である。説明だけの変更は自動で判別しない。計画で説明だけと判断した変更は、例えば `--only policy_selftest` を名指しする。

`crates/benitoite-cli/build.rs` はcrates/*としてrustへ分類し、専用の検査名を増やさない。`crates/benitoite-cli/tests/build_info.rs` の独立した実ビルドとGit状態の検査は長いテストとしてignoreしている。ビルド情報の変更では必要な長い対象を計画で名指しし、changeではlong_onlyで実行する。changeのlint_heapはall-targetsを含む。

【決定】advisoriesは二対象を順に試し、一方の検出・取得不能・設定の誤りで他方を省かない。対象別に「ADVISORIES FOUND」（勧告あり）・「CHECKED: 0 advisories」（照合済み・検出0件）・「UNVERIFIED」（取得不能・照合不能）の見出しと、生の終了状態（exit status）、観測した件数とIDを表示する。勧告のID・クレートと版・一次資料、およびcargo-denyが出力した修正の案内を診断（diagnostic）とともに表示する。JSONの完了要約・診断（diagnostic）・生の終了状態（exit status）を照合できない場合は未照合とし、全体の検出0件は両対象の照合が完了して検出0件だった場合に限る。`--locked` による lock の更新の拒否は入力の誤りとして「ERROR」と理由「lock needs update (--locked)」を表示し、設定の誤り・実行器の不具合と同じく終了1にする。理由: 勧告の検出と照合の失敗を区別し、取得不能を安全性の確認として扱わないためである。

【決定】ルートのdeny.tomlの`[advisories]`にはRustSecの`db-urls`と空の`ignore`を明記する。ignoreの例外運用とsources検査は追加しない。既定の設定では、ワークスペースのメンバーが該当するクレートに直接依存するときに限り、`unsound`と`unmaintained`の勧告を報告する。設定・報告範囲・JSONの診断（diagnostic）・完了要約・終了状態（exit status）はcargo-deny 0.22.3のソースで確認した（[設定](https://github.com/EmbarkStudios/cargo-deny/blob/0.22.3/src/advisories/cfg.rs)・[報告](https://github.com/EmbarkStudios/cargo-deny/blob/0.22.3/src/advisories.rs)・[診断](https://github.com/EmbarkStudios/cargo-deny/blob/0.22.3/src/diag/grapher.rs)・[完了要約と終了状態](https://github.com/EmbarkStudios/cargo-deny/blob/0.22.3/src/cargo-deny/stats.rs)、2026-12-04）。

実行器は毎回`target/check-advisories/`内の新しいディレクトリへ、stdout/stderr、道具の版、共通設定とSHA-256、二lockの前後のSHA-256、対象別の開始・終了日時、DBのURL・コミット・取得日時、検出IDと依存グラフ（dependency graph）、生の終了と単位の終了を保存する。照合とDBのコミットの取得を終えた後、保存するstdout/stderr・設定の写し・report.jsonの中のリポジトリの根を`<repo>`、ホームを`<home>`、一時ディレクトリを`<tmp>`へ置き換える。パス以外の出力のバイトと生の終了状態（exit status）は保つ。report.jsonの`path_redaction`に置換した旨と、設定のSHA-256は置換前の実際の入力に対する値であることを記す。端末への表示と実行に使う設定は元のパスを使う。端末の記録を results.md の隣へ保存するときも、リポジトリの根・ホーム・一時ディレクトリを同じ規則で置換する。理由: 手元の絶対パスを公開の記録に残さず、照合の入力と結果を識別できるようにするためである。

対象構成と機能の指定は保存した共通設定とコマンドで識別する。DBの情報は実ログから取得し、取得できない値はnullまたは空の列として未取得を表す。結果を改造の記録へ残すときは、一時的なtargetのファイルだけを参照せず、当該results.mdの隣へ出力の記録とreport.json・設定を保存する。

DBの既定の保存先へ書けない環境では`BENITOITE_ADVISORY_DB_PATH`、または補助実行器の`--db-path`へ書き込み可能な領域を指定できる。その場合だけ共通設定の写しへdb-pathを加え、二対象とも同じ写しを使う。原本は変更せず、差分と使用した設定を記録する。dry-runは二コマンドと指定されたDBの差し替えを表示し、道具もネットワークも呼ばない。

【決定】change/releaseで新しい勧告が出た場合は、表示と結果への記録を行う。検出を検査の不合格条件や受け入れの停止条件にしない。勧告の有無によって他の検査の失敗を成功へ変えない。

#### 長い対象と方針の自己検査

【方針】大きさそのもので確かめるテスト（百万規模の構造や深い入れ子で、Rustの再帰を使わないこと・空間が一定であることを確かめるテスト）には `#[ignore = "long: ..."]` を付ける。Miriでだけ縮めて走らせるヒープのテストは `#[cfg_attr(not(miri), ignore = "long: ...")]` とする。大きさを縮めて通常のテストへ戻すことや、環境変数で飛ばして成功に見せることはしない。

【決定】長い対象の一覧は作らない。`long_only` は heap-verify と heap-verify+gc-stress の構成ごとに、`cargo test --workspace <構成> --lib --tests -- --ignored --skip export_coverage --skip export_desugar_corpus` を一回実行する。二つの `--skip` は形式化の書き出しを除き、その実行は check-formal に任せる。libtest の並列実行を使い、各ターゲットの要約の成功件数の合計が 0 なら失敗にする。長いテストを足すときはソースに前述の ignore 属性を付けるだけでよく、別の一覧への登録は要らない。

`release_stack` は `cargo test --release -p benitoite-core --lib -- pipeline::tests::stages_fit_the_measured_stack_ --include-ignored` で選び、成功件数がちょうど 10 であることを求める。テストの属性・名前・期待値は変えない。再帰の形・枠・最適化やビルド設定を変える作業では関係する release_stack を名指しし、公開しない改造なら change へ、公開するなら最終候補の構成へ対応する成功を割り当てる。

`scripts/check/run_ignored.py` はこの一括実行と要約の件数確認だけを担う。入口は `python3 -B scripts/check/run_ignored.py --kind long|release-stack --configuration heap|stress|release` とし、long は heap/stress、release-stack は release の組み合わせだけを許す。cargo metadata とターゲットごとの列挙は呼ばない。要約の欠落、失敗・無視・測定の混入、Cargo の失敗を成功にしない。ビルドの進捗を含む標準エラーと、標準出力を逐次表示する。

水準なしの旧 `long`・`full` は従来の `include-ignored` を保ち、`formal:` の印が付いた書き出しのテストも実行する。これを `check-formal` 全体の成功とは数えない。旧 `full` は `heap`・`formal_exchange`・`check-formal` 全体や二構成の all-targets を追加せず、`release` の別名にもならない。

検査方針の自己検査は `scripts/check/test_policy.py` で、本物のcheck.shの入口から選択・実行・停止・失敗伝播と、実行器の選別・件数を確かめる。check.shの選択の検査では、一時Gitリポジトリに本物のスクリプトを写し、代用は `cargo` と `check-heap.sh` だけとする。GitとPythonは本物を使う。旧指定の基準は `fixtures/legacy-commands.json` に固定し、後の実装から期待値を作り直さない。`check.sh`・`check-heap.sh`・`fuzz-seed.sh`・`release/licenses.sh` の `bash -n` もこの自己検査内で行う。構成ごとの一括実行、形式化の書き出しの除外、成功件数と失敗伝播を確かめる。advisoriesの選択、二対象への共通設定とlock不変の指定、三状態の表示、設定・実行器の失敗も外部cargoのダブルで確かめ、自己検査からネットワークを呼ばない。

全比較の自己検査は、`BenitoiteFormal` の `scripts/check/test_formal_policy.py` に置く。入口の接続を検査するために、本物の `check-formal.sh` を一時領域へ写し、外部の Cargo・Lake・Python をダブルへ置き換えて確かめる。既存六入口・独立交換・区間の四書き出し・10系統・VM 比較・manifest の呼び出しと、途中の失敗が伝わることを確認する。別の検査では本物の `formal_interval.py` と実ファイルを使い、出力先の衝突・古い出力・入力と報告の改変や欠落を拒否することを確かめる。この自己検査を Lean/Rust の実データでの全比較の成功へ数えない。

#### 結果の保存と引用

【決定】複数機の全比較の計画（版 2）は、部分・依存・道具・設定・期待だけを持ち、部分を走らせる機械を固定しない。操作者は `run-worker` に機械の名前（ふつうはホスト名）・同時数・部分を渡す。ビルドは段ごとに一つ置き、機械ごとに走らせて出力先の `machines/<機械の名前>/` に置く。ビルド以外の部分は依存にビルドを書かず、要るビルドを段から求めて同じ機械のビルドを使う。要るビルドは、段の道具の実行ファイルを作るビルドと、すべての段に共通の `lean-build` である。`lean-build`（既定のターゲットの `lake build`）は七つの Lean の実行ファイルを作り、その SHA-256 を記録する。段の台本が起動する実行ファイルは段の道具として宣言し、方針の自己検査が台本の中の参照と宣言を突き合わせる。理由: 宣言から漏れた実行ファイルも、同じ機械の今のビルドのものであることを `lean-build` の記録で照合できるようにするためである。`run-worker` は、要るビルドが無ければ先に走らせ、あれば今の実行ファイルの SHA-256 を記録と比べて使う。同じ出力先を二つの `run-worker` が同時に使わないよう、出力先に錠（`run-worker.lock`）を排他で作り、終わると消す。出力先に止めの印（`stop`）を置くと、走っている部分の終わりを待ち、起動しなかった部分を記録して終わる。`collect` は各機の出力先を一つの置き場へ重ね、中身の違う同じ名前の部分を断り、走らせ直した部分の試行の連鎖を、操作者が渡す原因と修正とともに記す。`collect` はすべての照合を写す前に元の場所で行い、断ったときは置き場を変えない。錠の残る出力先は集めない。ビルドの試行の連鎖には、同じ機械の名前と node の失敗の試行だけを付ける。機械を替えた走らせ直しは資源の失敗に限らず、原因の記録があれば判定の失敗の後の試行も採る。失敗の試行と原因は連鎖に残る。合成の結果の `attemptP1Violations` は、失敗の試行の P1 の違反の行（Rust が受理し、必要な交換を完了した Lean が拒否した program の行）を部分と試行ごとに記し、`merge` と `compare-results` がその数を表示する。走らせ直しを採っても、違反が合成の要約から消えないようにするためである。理由: その時点の各機の作業の状況に応じて、部分を走らせる機械を変えられるようにするためである。

比較用 CLI のビルドは、通常の Cargo の出力先の下の `formal-cli/` を使う。応答器のビルドと専用の Rust の証明・検査の段（`proof-rust-build`・`proof-rust-clippy`・`proof-rust-test`・`formal-check-test`）は `formal-exchange/` を使う。書き出しの 6 段（`desugar-export`・`desugar-export-programs`・`interval-export-identity`・`interval-export-manifest`・`interval-export-range`・`interval-export-vm`。いずれも `--features formal-exchange` を付けて走らせる）は通常の Cargo の出力先を使う。理由: テストと書き出しの実行順によって比較用の `benitoite` が張り替わると、部分が使う実行ファイルの SHA-256 がビルドの記録と一致しなくなるためである。

合成は次を照合する。ビルド以外の部分は計画の各 ID がちょうど一つあり、計画の SHA-256 と HEAD が一致する。各部分が使うビルドは同じ機械の名前の下にあって段の判定を通り、node が部分と同じで、使った実行ファイルの SHA-256 がビルドの記録と一致する。同じ機械の名前の部分は、同じ道具に一つの SHA-256 だけを使う。部分の OS・CPU は証拠として記録し、照合しない。どの部分も使わなかったビルドも記録として受け入れる。理由: 行と件数は合成のときに生の報告から作り直し、判定を左右する実行ファイルと入力はそれぞれ SHA-256 で照合するので、部分が走った機械は判定の計算の入力にならないためである。`compare-results` は、片側の機械にしか無いビルドを差に数えず、一覧として報告する。

【決定】全比較の実行器は、応答器（`answer_proof_queries`）と Lean の比較の七つの実行ファイルを、計画の設定 `memoryLimits` のメモリの上限（応答器 2 GiB、Lean 8 GiB）を付けて起動する。段の道具に応答器か Lean の比較の実行ファイルを宣言した Python の台本の段（`record-projection`・`entry-acceptance`・`named-final` など）は、台本と子孫の全体に 10 GiB（Lean と応答器の和）の上限を付ける。Linux では `systemd-run --user --scope -p MemoryMax=<上限> -p MemorySwapMax=0 -p OOMPolicy=stop` の scope の下で起動し、子と子孫の合計が上限を超えると cgroup の内側の OOM killer がプロセスを止め、`OOMPolicy=stop` で systemd が scope の残りのプロセスも止める（[systemd.resource-control(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.resource-control.html)・[systemd.scope(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.scope.html)）。止めたかどうかは、子が 0 以外で終わったときの scope の `Result` が `oom-kill` であるかで決め、失敗の状態で残る scope は `reset-failed` で消す。scope の中から別の scope は作らない。台本が全比較の実行器を読んで起動する子は、外の scope の中に残したまま、自分の上限を下の見張りで守る。上限を付ける子を起動する部分は、出力を作る前にこの起動ができることを確かめ、できなければ部分を走らせずに断る。Linux 以外（macOS）では、子と子孫（別のセッションへ出た子孫を含む）の常駐量の和を 0.25 秒ごとに `ps` で読み、上限を超えたら子孫ごと SIGKILL で止める。圧縮メモリとスワップに移った頁は見ない。読む間隔の間に上限を越えて確保した分は止めるまで許すので、止めた子の常駐量が上限を上回ることがあり、その値を記録に書く。macOS は `ulimit -v`・`ulimit -m`（`RLIMIT_AS`・`RLIMIT_RSS`）の設定を EINVAL で断るので、これらは使わない。上限で止めた子は signal の終了（見張りと cgroup の OOM killer は 9、scope の残りの停止は 15）であり、子のログの末尾に止めた理由を書き、証明の交換の失敗の理由と段の失敗の理由にも添える。上限で止めた子の終了を成功に読み替える処理は無い。`ps` が失敗して子がまだ稼働している場合も、停止・回収して実行環境の失敗とし、子のログに理由を書く。上限超過には数えない。Lake と Cargo、応答器と Lean を起動しない台本の子には上限を付けない。Lean のビルドと `lake env lean` は計画の `leanArgs`（`-M 12288`）で抑え、上限の外に置く。理由: 上限は機械を守る歯止めであり、超えた子を止めて理由の分かる失敗にし、同じ機械で並行に走る他の部分と作業がメモリ不足で止まらないようにするためである。上限は判定の条件ではないので、上限の内で成功した子の結果は上限の値によらない。

Linux の `environment.peakRssBytes` は、子の起動ごとに作る scope の cgroup v2 の `memory.peak` をバイトのまま記録する。子を待ってから scope が空になる前に読み、記録するプロセスも停止した場合は外側から scope が残っている間に読む。scope が無い子、または値を読めない子の値は `null` とし、`wait4` の値で補わない。cgroup の OOM で直接起動した子が止まり、scope の値を読めないときは `null` のままとし、台本を介した起動で台本の scope の値を読めたときはその実測値を書く。台本の scope では台本と子孫の全体が計測対象であり、単一プロセスの常駐量ではない。理由: `wait4` の `ru_maxrss` には子が `execve` する前の常駐量も残るため、比較部分のメモリ使用量と実行器の常駐量を区別できない。一方、`memory.peak` はその cgroup と子孫に課金されたメモリの最大値であり、上限が適用される範囲と一致する。出典は [getrusage(2)](https://man7.org/linux/man-pages/man2/getrusage.2.html)、[wait4(2)](https://man7.org/linux/man-pages/man2/wait4.2.html)、[Linux カーネルの cgroup v2 文書](https://docs.kernel.org/admin-guide/cgroup-v2.html#memory-interface-files)である。

macOS の `peakRssBytes` は従来どおり `wait4` の `ru_maxrss`（待った子孫を含む最大の一つの常駐量、単位はバイト）である。見張りが用いる子孫の常駐量の和とは異なる。どちらの OS でも、部分は読めた子の値のうち最大値と、その子に付けた上限を `peakRssBytes` と `memoryLimitBytes` の一組で記録する。同じ最大値の子が複数あれば上限が大きい方を採る。どの子の値も読めない場合、最大値は `null` とし、子に上限を付けたならその最大の上限だけを書く。子を起動しなかった部分と、前回の結果から写した子は数えない。上限の値は計画の設定にあり、計画の SHA-256 と比較の起動の SHA-256（`_MEMORY_LIMITS`）に入る。上限の値を変えた計画は前回の結果を写さない。`memoryLimits` を持たない前回の計画は `reuse-plan` が断る。理由: 部分 JSON の形を変えず、測れた値と設定した上限を区別して残すためである。

【決定】全比較（`BenitoiteFormal` の `scripts/check-formal.sh`）は、`reuse-plan` に前回の計画と部分結果を渡したときに限り、鍵の一致した表層の入力と段について、Lean の比較を走らせずに前回の成功した部分の生の証拠を写す。指定しなければ、全部分を今の計画で走らせる。全件の書き出し（`prepare`）、ビルド、Rust で走る段は再利用せず毎回走らせる。理由: Rust の一部を直すたびに全部分をやり直すと複数機で約1時間かかり、交換の資料と Lean の実行ファイルが同じ入力の判定は前回と変わらないためである。

【決定】`--final` を付けた合成と再読は、再利用の一覧の指定と、写した部分・入力を含む結果を断る。理由: 途中の修正の後の比較の時間を減らし、最終の状態では全件をそのとき走らせた証拠を残すためである。

| 対象 | 鍵の要素 |
|---|---|
| 表層の比較の入力 | 入力ごとに切り出した交換の三文書の SHA-256、その入力の行の鍵と承認済みの期待、計画の設定の全体、`surfaceCheck` と `surfaceCheckAll` の実行ファイルの SHA-256、比較の起動の SHA-256 |
| 段（`budget-whole-inner` を含む） | 段が読む束の資料の一覧と SHA-256、段の鍵・行・期待、依存する段の種類、計画の設定、追跡ファイルの SHA-256 の一覧、前回の部分が記録した道具と、前回の部分と同じ機械の名前のビルドの部分が記録した Lean の七つの実行ファイルの SHA-256 |

比較の起動の SHA-256 は、`BenitoiteFormal` の `scripts/check/formal_plan.py` の全体から、再利用の判断と写し、合成と再読の照合、結果の比較、自己検査の関数と定数を除いて求める。関数とクラスは装飾子の行から含める。除く関数と定数は台本の `_REUSE_DRIVER_EXCLUDED` に列挙し、比較の起動・入力の切り出し・段の実行・判定の読み取りに関わる関数は加えない。理由: 起動に関わる関数を数え上げると、呼び出し先や定数の変更を見落とすためである。追跡ファイルの SHA-256 の一覧は、Rust のソース（`.rs`）、`Cargo.toml`、`Cargo.lock`、`docs/`、`.md` を除く追跡ファイルの blob の ID と、未コミット差分・未追跡入力の内容から作る。理由: Rust の変更は交換の資料の SHA-256 で捉え、文書の変更で段の再利用を止めないためである。再利用できる段の台本（段の作業の場所から解決した Python と、`lake env lean` が読む `.lean`）がこれらのファイルを読まないことは、全比較の自己検査（`BenitoiteFormal` の `scripts/check/test_formal_policy.py`）が台本の文字列で確かめる。

前回の部分が前々回の結果から写した入力は、前回の写す判断の定義の SHA-256 と再利用の版（`_REUSE_VERSION`）が今と同じときだけ、続けて写す。定義の SHA-256 は、起動の SHA-256 で除いた側の関数と定数（`_REUSE_DRIVER_EXCLUDED`）のソースから装飾子を含めて求め、表層の部分の報告と段の写しの記録に残す。理由: 写しを続けると各回の比較はその回の定義で行われ、定義を広げた後は最初の証拠と今の版の違いを誰も比べないためである。前回に自分で走らせた入力は、走らせた証拠が写す判断の論理に依らないので、起動の SHA-256 だけで決める。前回の実行が写した段は、前々回の計画で読み直せないので写さない。読むようになったら、除外を改める。

表層の入力では、写す前に、前回の照会に今の応答器（`answer_proof_queries`）で回答し直し、保存した応答とバイト列で一致することも求める。応答器は Rust の道具であり、変わると Lean の再検査の入力が変わるためである。次の場合は再利用せず、その入力や段を今の計画で走らせる。

- 前回の部分が無い、前回の計画で読み直すと失敗する、または入力の元の入口・束の入口の比較が理由付きで終わっていた。
- 前回の部分か入力に、打切りの子の起動か、打切り・未収束の理由の行（`budgetWholeInnerTimeout` など）がある。打切りは同じ入力でも結果が変わりうるためである。
- 部分の中の入力の位置が違う。前回の部分の機械の名前の下に Lean の七つのビルドの記録がそろわない。前回の部分の依存の記録（`dependencies.json`）が指すビルドの SHA-256 が、その機械の前回のビルドの部分と違う。
- 前回の部分が写した入力で、写す判断の定義の SHA-256 か再利用の版が今と違う。前回の実行が写した段である。
- 段がビルド、Cargo、実 CLI や応答器を使う段、束の全体を読む段（`named-final`・`p1-scope`）、名前付きの単独入力、`batch-profile-*`、区間と範囲の段である。
- 今の計画で走らせる段と依存でつながっている。依存でつながる段は組ごとに写すか走らせる。
- 写すときに、実行ファイル・前回の資料・回答し直した応答のどれかが記録と違う。段の組は、鍵に入れた Lean の道具の今の機械のビルドが済んでから実行ファイルを測る。
- 前回の計画の未コミット差分が `formal_plan.py` を含み、その差分が渡されない。前回の比較の起動の SHA-256 を求められないので、表層の入力をすべて走らせる。

次の場合は、`reuse-plan` が再利用の一覧を作らずに断る。前回の計画が担当の割り当て（版 1 の `workers`）を持つ。前回と今の計画の種類（単機の版 1 と複数機の版 2）が違う。前回のビルドが `machines/<機械の名前>/<ID>/` の外にあるか、記録の機械の名前がその置き場所の名前と違う。理由: どれも前回の結果の形の誤りであり、写す入力と段を一つずつ選び直しても正しい引用にならないためである。

合成（`merge --reuse`）は、写した入力を今の読者で読み直して行を作り、前回の部分の行・生の資料・子の起動の記録と一致すること、鍵の各要素を両方の計画から計算し直して記録と一致すること、引用した前回の部分の SHA-256 を照合する。写した段は前回の計画で読み直し、写した機械の名前の下のビルドの部分と道具の SHA-256 が一致することを求める。再読（`verify`）は合成の出力の `reuse/` にある再利用の一覧（manifest）・前回の計画・前回の部分の記録から同じ照合を行い、引用元や鍵の改ざんを拒否する。再読は前回の計画の HEAD を Git から読むので、その HEAD を含む履歴を残す。引用の欄と記録の対応は次のとおりである。

| 引用の欄 | 記録する場所 |
|---|---|
| 対象の状態 | 今の HEAD と差分は計画、前回の HEAD・未コミット差分・未追跡入力は再利用の一覧の `previous` と合成の出力の `reuse/` |
| 検査の入力 | 入力と段ごとの鍵の要素（再利用の一覧、表層の部分の報告の `reused`） |
| 実行 | 写した段の `reuse-adoption.json` の機械と道具の SHA-256、表層の部分の報告の応答の出し直しの起動と終了 |
| 引用 | 元の結果の場所は前回の計画の SHA-256・部分の ID・部分の SHA-256。影響しない理由は鍵の各要素の一致。合成の判断の欄は既定で `merge` であり、人の判断者を表さない |
| 修正 | 写せずに走らせた入力・段と理由（表層の部分の報告の `reuseFallbacks`、別機の出力の `worker-<機械の名前>-reuse-fallbacks.json`） |

使い方の手順は [`BenitoiteFormal` の README-ja.md「前回の結果の再利用」](https://github.com/tecogonaz0439/BenitoiteFormal/blob/v0.0.15/README-ja.md#前回の結果の再利用)に置く。`compare-results --strict-raw` は行・件数・生の資料を比べる。比べないのは、ログ、子の起動の記録（`surface-report.json`）、依存の照合値（`dependencies.json`）、段の失敗の記録（`stage-failure.json`）、再利用の記録と、経過時間と最大常駐量の欄（名前が `Nanos` で終わる欄と、`seconds`・`outerSeconds`・`elapsed_seconds`・`maxRssBytesAuxiliary`・`peakRssBytes`。生の資料に現れた場合）である。部分の記録（`part.json`）は生の資料に入らないので、その `environment`（`memoryLimitBytes`・`peakRssBytes`・機械の名前など）は比べない。上限の値は計画の設定にあり、計画の SHA-256 の比較で同じになる。標準出力の欄（`stdout`）は、JSON として開いて経過時間の欄だけを除く。置き場のパスを `<results>` に替えるのは、パスの欄（起動の引数 `argv`・`command`、区間の manifest の `directories`、資料の参照の `path`）の文字列のうち、部分の ID の前が、その部分の実際の置き場（部分の起動の `--output` の親と、子の起動の記録の絶対パス）であるものだけである。それ以外の文字列は書き換えない。生の JSON の中の資料の参照は、大きさと SHA-256 とパスの末尾が一致する資料を部分の資料から引き、参照先を比べる資料なら参照先の部分とパスを比べ、比べない資料なら比べずにその数（`excludedReferences`）を報告する。参照先が見つからない参照は、大きさと SHA-256 をそのまま比べる。理由: 置き場の違いだけを除き、照会・証明書（proof certificate）・入力の文字列や参照先の違いを隠さないためである。

【方針】全比較の計画・部分・合成・再読（`verify`）・再利用が使う識別は、`BenitoiteFormal` の作業ツリーの状態だけを照合する。照合するのは、計画と部分に記す `HEAD`・未コミット差分・未追跡入力、`reuse-plan` が作る再利用の鍵の追跡ファイルの SHA-256 の一覧、計画の版である。交換の資料の SHA-256 は処理系（language implementation）の書き出しの中身を反映するが、処理系（language implementation）の `HEAD`・未コミット差分・未追跡入力は記録も照合もしない。このため、この識別を両方のリポジトリを照合する形に作り直すまで（docs/todo の TODO-377・TODO-382）、全比較の結果を受け入れに使わない。すなわち、引用せず、途中の区切りでも最終の関係状態でも全比較の成功と数えない。理由: 処理系（language implementation）だけが変わった状態に、`BenitoiteFormal` の状態が一致することを理由に結果を引用できてしまうためである。

範囲の交換の比較では、比較前に固定した実ソース・手書きの期待値・SHA-256 の一覧と、実際の書き出し・報告・全入力の一覧を分けて保存する。期待値を Rust または Lean の出力から生成しない。不一致の後に期待値だけを差し替えず、初稿・失敗・入力の訂正と理由を残す。補助の観測値に関する期待の誤りも隠さず、必須判定の鍵・添字・拒否理由など、実際に一致した契約と区別する。群ごとの非 Top 件数は書き出しの候補の欄を除いて照合し、候補だけ非 Top で本体が全 Top へ退行した場合を成功にしない。

| 検査 | 道具 | 確かめること |
|---|---|---|
| 書式 | `cargo fmt --check` | ソースが rustfmt の書式に従っている。書き換えずに確かめる（[rustfmt](https://github.com/rust-lang/rustfmt)） |
| lint | Clippy。警告を誤りとして扱う | 下の表の lint と、Clippy の既定の lint に違反しない |
| テスト | `cargo test`（ゴールデンテスト（golden test）は、ケースを並べて走らせる） | 本章のテストが通る。テストを加える・変えた作業では、`test-audit` の作成時の関門を通している（前述の「テストの設計の原則」） |
| 言語仕様の例 | `benitoite-cli` の `tests/spec_examples.rs`（後述の「言語仕様の例の検査」） | 言語仕様の例が、初回リリース版（first release）の文法の全体で読める |
| 仕様の項目の集計 | `tools/spec-coverage/` の自己テストと本番の集計 | ゴールデンテスト（golden test）と仕様の節の対応を集計する道具（後述の「受け入れ例と仕様の項目の対応」）が正しく動き、テストの印が実在する節を指し、完了条件の索引に欠けがない |
| 回収の強制 | `cargo test` を機能 `gc-stress` で実行する（後述の「ヒープとランタイムの確かめ方（初回リリース版）」） | 安全点（safepoint）ごとに必ず回収する設定でも、テストが通る |
| 既定の構成の lint | 新水準の `lint_default` と互換指定の `rust` の両方: `cargo clippy --workspace --lib --bins --no-default-features --features gc-mark-sweep,heap-safe` と `cargo clippy --workspace --lib --tests --examples --no-default-features --features gc-mark-sweep,heap-safe` | `heap-verify` のない側のコードにも lint を掛ける。先に `test-hooks` なしでライブラリとバイナリを確かめ、続いて tests と examples のコンパイルと lint を行う |
| 既定の構成のライブラリのテスト | `lib_default`: `cargo test --workspace --lib`。互換の `default_lib`: `cargo test --workspace --lib --no-default-features --features gc-mark-sweep,heap-safe` | 既定の構成（機能 `gc-mark-sweep` と `heap-safe`）でも、ライブラリのテストが通る。Rust の work では `lib_default`、change では `test_default_all` に含める。旧名 `default_lib` は互換の only/full で保持し、長いテストは含めない |
| 仮置きの許可の残り | `scripts/check.sh` の中の検査 | `crates/*/src/` の `todo!()` のないファイルに、`AGENTS.md` の `todo!()` の仮置きのための許可が残っていない |
| `unsafe_code` の語の場所 | `scripts/check.sh` の `check_unsafe_allows` | `source_rules`（互換指定では `rust`）で、二種類の場所を分けて確かめる。禁止の行のほかにこの語を書いてよいファイル（許可の例外）は、`crates/benitoite-vm/src/runtime/heap/core.rs`・`crates/benitoite-vm/src/runtime/heap/core/` の直下の Rust ファイル・`crates/benitoite-cli/tests/call_allocations.rs` に限る。`#![forbid(unsafe_code)]` の行を書くファイルは、`benitoite-vm` 以外のクレートの根（`crates/*/src/lib.rs` と `crates/benitoite-cli/src/main.rs`）と、`unsafe` を書かないヒープの層（`crates/benitoite-vm/src/runtime/heap/safe/`。機能 `heap-safe` で選ぶ既定のヒープ）である。クレートの根には、その行が 1 行あり、この語を含むほかの行が無いことを求める。ヒープの層は許可の例外に含まない。根の `mod.rs` には、空行とコメント（行コメントと、入れ子を含むブロックコメント。ブロックコメントを閉じた行の残りは空白だけとし、同じ行に二つ目のコメントを書いても失敗になる）の後の最初の行として、ちょうど `#![forbid(unsafe_code)]` の行が要り、層の下でこの語を含む行は `#![forbid(unsafe_code)]` の行だけを認めるので、禁止を緩める属性（`allow`・`expect` など）は失敗になる。VM のヒープのモジュールがある木で層が欠けたときも失敗にする。欠落や外れたファイルと当たった行番号を示す。語を単語として探すので、これらのファイルの外ではコメントにもこの語を書かない。子のモジュール（module）への属性の継承や、`#[path]` で指定した子のファイルの場所は確かめない。確かめは文字列の検索で行い、Rust の構文を解析しない |
| Skill の生成物 | `cargo run -p benitoite-cli --example gen_skill` | 同梱の Agent Skill の生成物が、構文の章・標準ライブラリのソース（standard library source）・診断（diagnostic）の表から作り直したものと一致する |
| 組み込みの関数の宣言の表の生成物 | `cargo run -p benitoite-std --example gen_builtin_catalog` | 宣言の表は `PARTS` の順に、番号に対応する名前・権限・引数の数を記録する。再生成してもファイルの内容が変わらない |
| 依存のライセンス | cargo-deny の licenses の検査と許可する一覧の比較 | `scripts/release/about.toml` の `accepted` が `deny.toml` の `[licenses]` の `allow` と同じ並びであることと、依存するクレートのライセンスが、許可したライセンスの一覧に入っている（[cargo-deny](https://embarkstudios.github.io/cargo-deny/checks/licenses/index.html)） |

【方針】警告を誤りとして扱う指定は、リポジトリの `.cargo/config.toml` に `[build] warnings = "deny"` と書く（Clippy が勧める `CARGO_BUILD_WARNINGS=deny` と同じ設定を、ファイルに置いたもの。[Clippy の README](https://github.com/rust-lang/rust-clippy/blob/master/README.md)）。コマンドの引数（`cargo clippy -- -D warnings`）に頼らないので、検査のコマンドを変えても警告は誤りのまま残る。

【方針】lint の水準は、コマンドの引数ではなくワークスペースの `Cargo.toml` の `[workspace.lints]` の表に書き、クレートの `Cargo.toml` の `[lints]` で引き継ぐ（[The Cargo Book: lints](https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section)）。実装 LLM（implementation LLM） がコマンドの引数を変えて検査を緩められないようにするためである。次の lint を誤りの水準にする。Clippy の lint の意味は [Clippy の lint の一覧](https://rust-lang.github.io/rust-clippy/stable/index.html)による。

| lint | 検出するもの | 誤りにする理由 |
|---|---|---|
| `unsafe_code`（rustc。`deny` にする） | `unsafe` のブロックなど | 水準を `deny` にし、`benitoite-vm` 以外のクレートの根（`lib.rs` と CLI の `main.rs`）には `#![forbid(unsafe_code)]` を書く。処理系（language implementation）の本体では、機能 `heap-safe` を外した構成のヒープの内部の層（`crates/benitoite-vm/src/runtime/heap/core.rs` と `crates/benitoite-vm/src/runtime/heap/core/` の直下の Rust ファイル）でだけ `#[allow(unsafe_code)]` を書く。テストでは、確保を数える確保器（`crates/benitoite-cli/tests/call_allocations.rs`）にだけ書く。許す箇所は `AGENTS.md` の `#[allow]` を書いてよい箇所の表に載せる。`unsafe` を書かないヒープの層（`crates/benitoite-vm/src/runtime/heap/safe/`。機能 `heap-safe` の既定のヒープ）は許す箇所ではなく、根の `mod.rs` に `#![forbid(unsafe_code)]` を書き、層の下では禁止を緩める属性を書かない。`scripts/check.sh` は `unsafe_code` の語を書いたファイルの場所と、`benitoite-vm` 以外のクレートの根の `#![forbid(unsafe_code)]` の有無を確かめる。振り分けのループで範囲の確かめを省くための `unsafe` は許さない（[仮想機械](../02-impl/02-08-vm.md)） |
| `wildcard_enum_match_arm` | 列挙型の `match` での `_` の分岐 | 構文木・値・命令の種類を加えたときに、処理の漏れを型の検査で見つけるため（[実装言語の比較](../08-appendix/08-01-implementation-language-comparison.md)） |
| `unwrap_used`・`expect_used` | `Option`・`Result` の `unwrap`・`expect` | 失敗を panic にせず、`Result` で扱うため |
| `panic`・`todo`・`unimplemented` | `panic!`・`todo!`・`unimplemented!` | panic は処理系の不具合（internal error）に限る（[ランタイム](../02-impl/02-09-runtime.md)の「panic 境界」）。作りかけの箇所を残さない |
| `dbg_macro` | `dbg!` | デバッグの出力を残さない |
| `indexing_slicing` | panic しうる添字と範囲の指定 | 添字の誤りを panic にせず、`get` などで扱うため |
| `arithmetic_side_effects` | 溢れうる算術の演算 | 溢れを見落とさないため。言語の `Integer` の演算は、溢れを検査して実行時エラー（runtime error）にする（[基本型](../01-spec/01-04-types-basic.md)） |
| `let_underscore_must_use` | `#[must_use]` の値を `let _ =` で捨てること | 失敗しうる呼び出しの結果を、黙って捨てないため（下の `unused_must_use` の抜け道を塞ぐ） |
| `clone_on_ref_ptr` | 参照カウント（reference counting）のポインタへの `.clone()` | 参照カウント（reference counting）の複製を `Rc::clone(&x)` の形で明示し、値の複製と見分けるため |
| `undocumented_unsafe_blocks` | 直前に `// SAFETY:` のコメントのない `unsafe` のブロック | `unsafe` の操作が前提とする不変条件と、それが成り立つ理由を書き残すため |
| `multiple_unsafe_ops_per_block` | `unsafe` の操作を二つ以上含むブロック | 操作ごとに前提を書くため |

`Result` は `#[must_use]` を付けた型であり（[core::result のソース](https://github.com/rust-lang/rust/blob/master/library/core/src/result.rs)）、値を使わずに捨てると rustc の lint `unused_must_use` が警告する（[rustc の lint の一覧](https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html#unused-must-use)）。警告を誤りとして扱うので、`Result` を捨てたコードはビルドが通らない。

これらの lint を個別に許す指定（`#[allow(...)]`）を書いてよい箇所と、許す lint は、リポジトリの AGENTS.md の「実装の規約」の表に定める。その箇所にも、許す理由をコメントで書く。テストのコードでは、`panic`・`unwrap_used`・`expect_used` などを許してよい。

【決定】ワークスペースのクレートをまたぐテストが使うテスト専用の補助（欄・分岐・関数・補助モジュール）は、`#[cfg(any(test, feature = "test-hooks"))]` で限定し、`#[doc(hidden)] pub` を付ける。機能 `test-hooks` は `[dev-dependencies]`（下流のクレート、または自身の統合テストのための自身への依存）からだけ有効にし、リリースのビルド・通常の `benitoite-cli` のビルド・`benitoite-bench` のビルドには含めない。この非混入は前述の `crate_deps` で確かめる。`benitoite-cli` のテストのビルド（`cargo test --workspace` を含む）では、機能の統合により CLI の実行ファイルにも `test-hooks` が入るが、記録や差し替えの経路はテストが明示して有効にしない限り働かない。理由: クレートをまたぐ統合テストで内部の不変条件を検証しつつ、リリース用の実行ファイルとベンチマーク（benchmark）のビルドにテスト専用の仕組みが入るのを防ぐためである。

【決定】形式化の交換だけが使う内部の入口と記録の経路（`benitoite-core` の区間解析の観測など）は、`#[cfg(feature = "formal-exchange")]` で限定し、`#[doc(hidden)] pub` を付ける。`test-hooks` とは別の機能で限る。機能 `formal-exchange` は形式化の交換の検査とテストだけが有効にし、既定のビルド・リリースのビルド・ベンチマークのビルドには含めない。理由: 交換だけが使う記録の経路を既定のビルドから外しつつ、テスト専用の仕組みに変えたり、それを使う検査を弱めたりしないためである。

【方針】リリースのビルドでも、整数の溢れの検査（Cargo のプロファイルの `overflow-checks`）を有効にする。既定では、dev のビルドでは有効、release のビルドでは無効である（[The Cargo Book: profiles](https://doc.rust-lang.org/cargo/reference/profiles.html#overflow-checks)）。有効にすると溢れで panic するので、処理系（language implementation）の内部の溢れは処理系の不具合（internal error）として報告される。言語の `Integer` の溢れは、この検査に頼らず、演算の関数が検査して実行時エラー（runtime error）にする。

【決定】ワークスペースの `Cargo.toml` の `[profile.dev.package]` で Cranelift・Wasmtime と関連する解析クレートの `opt-level` を 2 にする。理由: debug のビルドでも大きな WASM コンポーネント（component）の検査を短時間で終えるためである。

【方針】道具では確かめにくい規約は、AGENTS.md の「実装の規約」に書く。

- 言語の値は、ランタイムのヒープの公開の層の関数を通して作る（[ランタイム](../02-impl/02-09-runtime.md)の「メモリの管理」）。
- 利用者のプログラムの大きさや深さに比例して、処理系（language implementation）の再帰を深くしない。構文解析器の入れ子の深さの上限（[字句解析器と構文解析器](../02-impl/02-03-frontend.md)の「入れ子の深さ」）の内側で再帰するか、明示の積み重ねを使う（[仮想機械](../02-impl/02-08-vm.md)）。
- 外部のコードを写さない。使う場合は出典とライセンスを記録する。

【方針】命名、コメント、モジュール（module）の分け方など、型と道具とテストで決めにくい書き方の規約は、リポジトリの AGENTS.md の「実装の規約」の節に書く。会話ごとのプロンプトに頼らず、どの LLM とハーネス（harness）も同じ規約を読むようにするためである。

### ヒープとランタイムの確かめ方（初回リリース版）

【決定】ヒープのモジュール（module）の `unsafe` と、タスク（task）とリソース（resource）の状態の扱いは、次のテストで確かめる。検査時期は前述の四水準と例外の表に従う。ヒープの不変条件の変更は、局所の既定・heap-verify・gc-stress と必要な長い対象・`scripts/check-heap.sh` を通す。VM 等で安全点（safepoint）を越える値を変える場合も局所の特殊構成を加える。nightly の Miri と到達可能性の長い比較は `check-heap.sh` に置く。heap/ のパスからは work/change の `heap_checks` を自動で選ぶが、コメントだけの変更は明示して絞れる。最後の関係状態への成功を引用できれば反復しない。GitHub Actions は使わない。`scripts/check.sh` のヒープの構成（既定の構成の lint とライブラリのテスト、`lint_heap`、`test_heap_all`、`test_stress`、`heap_local`、`stress_local`）は、既定のヒープ（機能 `heap-safe`）を試す。`heap-safe` を外して建てる `unsafe` を使う内部の層は、`scripts/check-heap.sh` の三つの検査（mark-sweep の Miri、対象ごとの確保の Miri、到達可能性の長い比較）だけで試す。三つとも `-p benitoite-vm --no-default-features` で走らせる。

| 確かめること | テストの種類 |
|---|---|
| ヒープのモジュール（module）と小さな VM のプログラムに未定義動作がない | ヒープの単体テスト（`runtime::heap::`）と代表的な VM の Miri テスト（`crates/benitoite-vm/tests/miri.rs` の `miri_tests::`）を Miri で実行する（`-p benitoite-vm --lib --test miri -- runtime::heap:: miri_tests::`）。Miri で動かせないテストは理由を添えて除く。VM のテストは、ヒープの `unsafe` のコードを VM の使い方で通す代表の形を選んだものだけを走らせ、別のスクリプトの全体を 10 分以内に収める |
| 根（root）の数え漏れがない | 回収の強制。安全点（safepoint）ごとに必ず回収する設定で、ゴールデンテスト（golden test）と差分テスト（differential testing）を走らせる。長さに比例した生きている構造を持ち、安全点（safepoint）ごとに辿ると二次の時間になって終わらないケース（5 万要素のリストなど）は、実行器の中の一覧に名前で書いて回収の強制のビルドでだけ除き、除いた名前を示す |
| ヒープの形が壊れていない | 両方の層の、機能 `heap-verify` の構成でのヒープの検証器。回収の前と後に、生きている対象の種類と長さが確保したときと合うこと、生きている対象の課金の合計が今のヒープの量と等しいこと、根と生きている対象からの参照が生きている対象を指すことを確かめる。`unsafe` を使う層では、`heap-verify` がさらに、解放した領域を毒で埋め、値に確保の世代を持たせて参照を作る前に生存を確かめ、文字列の対象を借りるときに UTF-8 として正しいかを確かめる。既定の層（`heap-safe`）は、どの構成でも読み出しのたびに確保の世代を照合し、`heap-verify` を加えても値を 16 バイトに保ち、文字列の中身を `Box<str>` に持ち、解放した対象を毒で埋めない |
| 既定の構成でもライブラリのテストが通る | 既定の機能 `gc-mark-sweep` と `heap-safe`（`heap-verify` なし）のライブラリのテスト。work の `lib_default`、change の `test_default_all` で走らせる。水準なしの互換指定では `default_lib` を保つ |
| 回収しない区間の外へ値を持ち出せない。別の実行のヒープの値を混ぜられない。作業用のスレッド（worker thread）へ値を渡せない | work の heap は doc_default でコンパイルの失敗のテストも行う。根（root）の保存領域を通して別のヒープの値を混ぜる誤りは、保存した値のヒープの番号の比較（すべてのビルド）の単体テスト |
| 回収が、到達できる対象を残し、到達できない対象を除く | 確保・参照の書き換え・根（root）の追加と削除を無作為に組み合わせ、独立に計算した到達可能性と比べるテスト |
| タスク（task）の状態とリソース（resource）の状態の組み合わせごとの遷移（[ランタイム](../02-impl/02-09-runtime.md)の「リソースの追跡」） | 段ごとの単体テスト（VM のスケジューラ（scheduler）とランタイム）。取り消しと完了の順序を入れ替えて、返却と解放（release）が一度ずつ行われることを確かめる |

### 受け入れ例と仕様の項目の対応

【方針】ロードマップの完了条件（[ロードマップ](../00-overview/00-03-roadmap.md)の「完了条件」）のうち処理系のテストで確かめる行に、`benitoite-cli` の `testdata/acceptance/` のゴールデンテスト（golden test）を一つ以上対応させる。対応は、完了条件の行ごとに、テストの名前を並べた一覧として、テストのディレクトリに置く。

【方針】仕様の各章（`01-spec/`）の節ごとに、それを確かめるテストがあるかを、テストの先頭のコメント（前述の `// spec:`）から集計できるようにする。確かめるテストのない節は、一覧として出力する。

【方針】ロードマップの完了条件の各行は、次のように確かめる。前述の一覧には、処理系のテストで確かめる行だけを載せる。

| 完了条件の行 | 確かめ方 |
|---|---|
| 同梱の Agent Skill だけを与えた LLM が、JSON ファイルを読んで集計するスクリプトを書く | LLM を動かす試行は処理系のテストに含めず、完了の判定のときに別に行う。試行で得たスクリプトを、`acceptance` の `run` のテストとして残す |
| `Process.run` と `Process.shell` のスクリプト | `acceptance` の `run` のテスト。テストは外部コマンドを実際に起動する |
| 影響の大きい操作をテストのコードのハンドラ（handler）で差し替えて `test` を実行する | `acceptance` の `test` の方式のテスト |
| コメントを含むスクリプトに `fmt` を適用する | `acceptance` の `fmt` の方式のテストと、前述のフォーマッタ（formatter）の性質の確認 |

【方針】仕様の節の集計の対象には、見出しに「（初回リリース版）」を付けた節も含める。集計の道具は `tools/spec-coverage/` にある。

### 言語仕様の例の検査

【方針】言語仕様（`01-spec/`）に載せたコードの例が、[構文](../01-spec/01-02-syntax.md)の「初回リリース版の文法の全体」で読めるかと、局所の束縛の規則に合うかを、処理系（language implementation）で確かめる。構文の章や例を変えたときに、例が文法と食い違ったまま残ることを防ぐためである。

- 検査は、`benitoite-cli` の `tests/spec_examples.rs` が、初回リリース版（first release）の構文解析器と名前解決で行う。例を取り出し、プログラム・文の並び・型・パターンのいずれかとして読み、局所の束縛の規則の診断（diagnostic）を確かめる。利用者のモジュール（module）を import する例は、そのモジュール（module）に空のソースを当てて名前解決まで進める。依存の記述（dependency）を持つ例では、指定したパスにパッケージ（package）の設定と空のモジュール（module）を補い、依存の解決も本物の読み込みを通す。依存の読み込みに失敗した例を、名前解決を通ったものとして数えない。
- 文法で読めなくて正しい例と、局所の束縛の規則に反して正しい例（字句（token）の一覧、誤りの例、本体を省略した宣言など）は、Rust のテストの中の一覧に登録する。テストは、一覧の例が今も読めないか規則に反することを確かめる。
- 付録の[関数型言語の構文の比較](../08-appendix/08-04-fp-syntax-comparison.md)の Benitoite の例（`text` のコードブロック）も、同じテストで確かめる。付録は、その例が初回リリース版（first release）の文法で読めることを前提に書いてあるからである。
- 言語仕様の例は、非公式のモジュール（unofficial module）も標準に加えた後の名前で import を書く（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「標準ライブラリの名前空間と prelude（初回リリース版）」）。処理系（language implementation）で例を検査するときは、非公式のモジュール（unofficial module）の import の宣言を、取り込みの名前（`import Benitoite.Unofficial.IO.Console`）に置き換えてから検査する。
