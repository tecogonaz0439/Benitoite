# 配布形態

> この文書は、[英語版](../../../design/05-platform/05-01-distribution.md)（`docs/design/05-platform/05-01-distribution.md`）の日本語の訳である。訳の元: 英語版 `docs/design/05-platform/05-01-distribution.md`（blob `025f7bd8bc45ee914e2ba16c0272381054a21483`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

処理系（language implementation）を利用者に配る形を定める。対象は、リリースの形と公開するリポジトリ、ソースからのビルド、配布物のライセンスと第三者の OSS の著作権表示、互換性の方針である。

初回リリース版（first release）の範囲を最初にリリースした版（`0.0.1`）は、ソースコードだけのリリースである。実行ファイルを配る形（対応環境ごとの実行ファイル、配布物の置き場所、導入の手順、リリースの試験）は、初回リリース版（first release）に含めない（docs/todo の TODO-073）。モバイルと処理系コアの WASM 化は、初回リリース版（first release）に含めない。

## 前提

バージョン（version）の付け方（メジャー・マイナー・パッチ、メジャーバージョンが 0 の間の扱い）は[ロードマップ](../00-overview/00-03-roadmap.md)の「バージョンとコードネーム」で定めた。本章の互換性の方針は、それに従って、メジャーバージョンが 0 の間の各版で変えてよいものを定める。

処理系（language implementation）・標準ライブラリ（standard library）・同梱の Agent Skill のライセンスは `MIT OR Apache-2.0` である。依存のクレートと、許可するライセンスは[ロードマップ](../00-overview/00-03-roadmap.md)の「利用する既存の OSS のライセンス」に従う。同梱の Agent Skill の中身と導入のサブコマンドは [Agent Skills 対応](../06-tooling/06-06-agent-skills.md)で定める。

## 仕様

### リリースの形と公開するリポジトリ

【決定】初回リリース（`0.0.1`）は、ソースコードだけのリリースとし、実行ファイルを配らない。git のタグは `v0.0.1` とする。以後のソースだけのリリースは `0.0.2`・`0.0.3`…とし、実行ファイルを配る最初のリリースを `0.1.0` とする（版の表は[ロードマップ](../00-overview/00-03-roadmap.md)の「バージョンとコードネーム」）。`0.0.x` のリリースで利用者が処理系（language implementation）を導入する手順は、後述の「ソースからのビルド」だけである。理由: 実行ファイルを配るには、環境ごとのビルドと試験を行うリリースのスクリプトが要り、それを初回リリースの後に回したからである。

【決定】このリポジトリは、初回リリース（`0.0.1`）のときに GitHub で公開した。設計メモとコミットのメールアドレスも公開する。公開するリポジトリの形は次のとおりとする。

- 公開するブランチは、当面 `san_benito` だけとする。
- 公開する履歴は集約した。最初の 5 本のコミットを残し、それより後のコミットを一つのコミットにまとめた。集約の前の履歴の写しは設計者の手元に残す。
- `san_benito` のコミットのメッセージは、原則として英語にする。タイトルは英語だけで書き、本文は、英語の箇条書き、タイトルの日本語の訳、日本語の箇条書きの順に書く。ほかのブランチには適用しない。

公開する前の文書が参照するコミットの番号とタグの多くは、集約で公開の履歴から消えた。これらの参照は書き換えずに残す。参照先は初回リリース前の開発の履歴にあり、その履歴は設計者の手元のリポジトリにだけ残る。

### 対応環境（初回リリース版）

【決定】処理系（language implementation）は、次の環境を対象とする。初回リリース版（first release）は、各環境の実行ファイルを配らず、各環境での確かめも行っていない（docs/todo の TODO-073）。

| 環境 | Rust のビルド先 | 実行ファイルの依存 |
|---|---|---|
| macOS（arm64） | `aarch64-apple-darwin` | OS のシステムライブラリだけ。macOS 11.0 以降 |
| Linux（x86_64） | `x86_64-unknown-linux-musl` | なし（musl を静的にリンクする） |
| Linux（arm64） | `aarch64-unknown-linux-musl` | なし（musl を静的にリンクする） |

- Windows は、WSL2 の中の Linux で、上の Linux 向けの実行ファイルを使う。Windows で直接動く実行ファイルは、初回リリース版（first release）では作らない。
- ビルドに使う Rust のツールチェーンの版は、リポジトリの `rust-toolchain.toml` で固定する。
- ソースからビルドした実行ファイルは、ビルドした機械の既定のビルド先（Linux では glibc）になる。処理系（language implementation）を開発するときの手元のビルドも、既定のビルド先でよい。

### ソースからのビルド

【決定】ソースからのビルドには、Rust のツールチェーンに加え C コンパイラを要する。macOS では Xcode のコマンドラインツール、Linux では `cc` を使う。理由: Wasmtime の機能 `runtime` が Unix で `helpers.c` をビルドするためである（[ライブラリの構成](../03-interop/03-01-library-structure.md)の「使う Rust のクレート」）。

【決定】ソースからビルドして導入する手順（`cargo install`）を、利用者向けの文書に書く。

- 同梱の Agent Skill の生成する文書（設計書の[構文](../01-spec/01-02-syntax.md)の章から作る文法など）は、生成の道具で作ってリポジトリに置いてある。処理系（language implementation）のビルドは、それを実行ファイルに埋め込むだけであり、設計書を読まない。生成物が古くないこと（いまの構文の章・標準ライブラリのソース（standard library source）・診断（diagnostic）の表から生成したものと一致すること）は、処理系のテストで確かめる。理由: ビルドの中に別の抽出器を書くと、標準ライブラリのソース（standard library source）と診断（diagnostic）の表の読み方を処理系（language implementation）と二重に持ち、両者が食い違うおそれがあるからである。
- 【方針】手順は、リポジトリを取得して、処理系（language implementation）のクレートのディレクトリを `cargo install --locked --path` に指定する形とする。crates.io への公開は初回リリース版（first release）では行わない。
- ソースからのビルドは、機能 `bundled-licenses` を付けないので、第三者のライセンスの一覧を埋め込まない（後述の「ライセンスの表示」）。

【決定】`crates/benitoite/build.rs` は、次の明示入力を検証し、commit・dirty・Cargo の `TARGET` と各値の由来を実行ファイルに埋め込む。[CLI](../06-tooling/06-01-cli.md) の `--version=json` はこの埋め込み値を返し、実行時の環境や Git は読まない。Git は commit の自動採取を行うビルド時だけに使い、実行時の依存にしない。

| 入力 | 受け付ける値 | 未指定時 |
|---|---|---|
| `BENITOITE_BUILD_COMMIT` | ASCII の十六進 40 桁または 64 桁（小文字へ正規化）、`unknown` | Git から採取。失敗なら null・由来 `unknown` |
| `BENITOITE_BUILD_DIRTY` | `true`・`false`・`unknown` | 自動採取せず null・由来 `notCollected` |

明示値の由来は欄ごとに `environment` とする。明示した `unknown` もこの由来で値を null とし、未指定と区別する。commit を明示した場合は Git を起動も監視もしない。空、前後の空白、短縮 ID、非 UTF-8、不正値は、入力名と許す構文をビルドの標準エラー出力に書いて終了状態（exit status） 1 でビルドを止める。Git の値で補わない。`TARGET` は空や改行を含まない UTF-8 文字列として検証し、ホストの情報から推測しない。

Git の採取元は `CARGO_MANIFEST_DIR` の二つ上のワークスペースに限る。直下に `.git`（ディレクトリまたは worktree のファイル）と `Cargo.toml` があり、その `crates/benitoite` の実パスがクレートと一致し、Git の示す根の実パスもワークスペースと一致することを確認する。別のリポジトリの下に展開したアーカイブから、親の commit を採取しない。Git の不在・失敗、HEAD の不在、根の不一致、出力の不正では commit を null・由来 `unknown` としてビルドを続け、dirty の明示値は保つ。

Git はシェルを介さず引数配列で起動する。子の環境から `GIT_DIR`・`GIT_WORK_TREE`・`GIT_COMMON_DIR`・`GIT_INDEX_FILE`・`GIT_OBJECT_DIRECTORY`・`GIT_ALTERNATE_OBJECT_DIRECTORIES` を除き、`--no-optional-locks` と `-c core.fsmonitor=false` を付ける。commit は `rev-parse --verify HEAD^{commit}` で得る。dirty の自動採取のために status や index は読まない。

【決定】ビルド情報の再採取は、build.rs 自体、二つの明示入力、commit を自動採取する場合の HEAD・参照中のブランチの ref・packed-refs・HEAD の reflog（`logs/HEAD`）の変更で行う。Git の管理場所は `rev-parse --git-dir`・`--git-common-dir`、symbolic HEAD の参照は `symbolic-ref -q HEAD`、ref の実際のパスは `rev-parse --git-path` で解決する。HEAD と `logs/HEAD` は `--git-dir` の側、packed-refs は共通の管理場所を使い、存在するファイルだけを監視する。detached HEAD ならブランチの ref は監視しない。index、作業ツリー、リポジトリ全体のディレクトリは監視しない。理由: 通常ファイルの編集や変更のないビルドで、毎回クレートを作り直すことを避けるためである。

HEAD の監視を登録できなければ commit は null・由来 `unknown` とする。symbolic HEAD では、ref のパスを解決できない場合、または ref と packed-refs のどちらの監視も登録できない場合も同じ扱いとする。管理場所を解決できない場合と、共通の管理場所に `reftable` がある場合も commit を採取しない。

この監視は、登録済みのファイルが変わらない Git 状態の変化を検知できない。HEAD の reflog がない状態で packed ref から loose ref が新設される場合、commit のないブランチに最初のコミットを作る場合、Git を導入した場合、アーカイブへ Git 管理を追加した場合などは、明示入力を変更するか、パッケージを clean build してから採取し直す。Rust ソースだけの変更による通常の再コンパイルでは、ビルド情報を再採取しない。commit はそのビルドで採取した自己申告であり、実行時の Git 状態やソース全体の同一性、実行ファイルの信頼の証明ではない。dirty の null を「変更なし」と読み替えない。

### ライセンスの表示

【決定】第三者のライセンスの表示 `THIRD_PARTY_LICENSES` は、次のように作り、示す。

- `THIRD_PARTY_LICENSES` は、開発機の上で cargo-about を使って生成する（`scripts/release/licenses.sh`）。依存のクレートはビルド先によって違いうるので、ビルド先ごとに生成する。
- 【方針】`THIRD_PARTY_LICENSES` には、実行ファイルに含む依存のクレートごとに、名前・版・ライセンス・著作権表示・ライセンス文を載せ、Apache-2.0 のものは NOTICE ファイルの内容も載せる（[ロードマップ](../00-overview/00-03-roadmap.md)の「利用する既存の OSS のライセンス」）。
- 【決定】配布物（crates.io のパッケージ）のライセンスの文に著作権の行がないクレートは、そのクレートの `Cargo.toml` の `authors` を著作者として添える。ライセンスのファイルがパッケージにないクレートは、そのライセンスの SPDX の標準の文を載せ、`authors` を添える。上流のリポジトリの文を取って補うことはせず、`THIRD_PARTY_LICENSES` はネットワークを使わずに、ロックファイルと取得済みのパッケージだけから生成できるようにする。理由: 生成の結果が、ネットワークの状態や上流のリポジトリの変化に左右されないようにするためである。
- 【決定】`authors` も空のクレートは、`Cargo.toml` の `repository` の URL を添える。ライセンスのファイルも `authors` もない graviola と rustls-graviola は、選べるライセンスのうち Apache-2.0 の SPDX の標準の文を載せ、repository の URL を添える。
- 機能 `bundled-licenses` を付けたビルドは、生成した `THIRD_PARTY_LICENSES` を処理系（language implementation）のクレートの `licenses/` に置いたうえで、実行ファイルに埋め込む。`benitoite --licenses` は、埋め込んだ一覧を標準出力に書く（[CLI](../06-tooling/06-01-cli.md)の「コマンドラインの形」）。生成したファイルはリポジトリで追跡しない。生成と埋め込みをまとめて行うリリースのスクリプトは初回リリース版（first release）に含めない（docs/todo の TODO-073）。
- 【方針】機能 `bundled-licenses` を付けないビルド（開発のビルドと、ソースからのビルド）の `--licenses` は、処理系（language implementation）自身のライセンスと、第三者のライセンスの一覧を含まないビルドであることを書く。
- 同梱の Agent Skill のディレクトリにも、Skill のライセンス文を置く（[Agent Skills 対応](../06-tooling/06-06-agent-skills.md)の「同梱の Agent Skill の構成」）。

【決定】処理系（language implementation）自身の著作権表示は、次のように書く。

- 著作権表示は `Copyright (c) 2026 tecogonaz and Benitoite contributors` とする。`LICENSE-MIT` と、リポジトリの README の著作権表示に使う。
- 初回リリース（`0.0.1`）の README は、処理系（language implementation）のコードの大部分を LLM が生成したことと、ライセンスが著作権で保護される部分に適用されることを書いていない（docs/todo の TODO-073）。

### 互換性の方針

【決定】`0.1.0` より前の `0.0.x` のリリースでは、どのリリースでも互換性を壊す変更をしてよい。`0.1.0` から `1.0.0` の前までの互換性は、次のとおりとする。

| 版 | 例 | 変えてよいもの |
|---|---|---|
| マイナーの版 | `0.1.0` から `0.2.0` | 言語・標準ライブラリ（standard library）・CLI・診断（diagnostic）の互換性を壊す変更を含めてよい |
| パッチの版 | `0.1.0` から `0.1.1` | 不具合の修正だけを含め、互換性を壊さない |

- パッチの版で直す不具合は、処理系（language implementation）が仕様と食い違う振る舞いである。仕様（言語・標準ライブラリ（standard library）・CLI・診断コード（diagnostic code）と JSON の形）は、パッチの版では変えない。仕様と食い違う振る舞いに頼っていたスクリプトは、パッチの版で動かなくなることがある。
- 【方針】診断（diagnostic）の文言と修正案（suggestion）の中身は、互換性の約束に含めない。パッチの版でも改めてよい。ハーネス（harness）は、診断（diagnostic）を文言ではなくコードと JSON の欄で見分ける。
- 互換性を壊す変更は、`CHANGELOG` に、移行の手順とともに記録する。
- 非公式のモジュール（unofficial module。[標準ライブラリ](../03-interop/03-06-stdlib.md)の「標準のモジュールと非公式のモジュール（初回リリース版）」）を標準に移すと、取り込みの名前が変わる。これは互換性を壊す変更であり、マイナーの版で行う。非公式のモジュール（unofficial module）も、パッチの版では変えない。
- 廃止した診断コード（diagnostic code）の番号は、別の意味で使い回さない。
- 【決定】処理系（language implementation）のリリース版と機械向けの形式の版は区別する。`--version=json` の `formats` は、その実行ファイルが提供する形式名と対応する整数を返す。ハーネス（harness）は必要なキーと理解する整数の両方を確認し、処理系（language implementation）の版の大小だけで能力を推測しない。形式の変更条件と提供する形式の一覧は [CLI](../06-tooling/06-01-cli.md#版と対応する形式の問い合わせ)で定める。
- 処理系（language implementation）はコンパイル済みプログラム（compiled program。バイトコード（bytecode））を保存も配布もしない（[パイプライン](../02-impl/02-01-pipeline.md)）ので、バイトコード（bytecode）は 0.x の間の互換性の対象にしない。
- 同梱の Agent Skill は、同じ版の処理系（language implementation）だけを対象にする。処理系（language implementation）を更新したときは、`benitoite skill install` を実行し直す。
