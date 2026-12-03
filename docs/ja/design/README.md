# 設計書

> この文書は、[英語版](../../design/README.md)（`docs/design/README.md`）の日本語の訳である。訳の元: 英語版 `docs/design/README.md`（blob `3476dfc0dd82e357c2e52ff43c0962a88edb29d3`）。英語版を正とし、食い違うときは英語版に従う。

関数型スクリプト言語 Benitoite（ベニトアイト）の設計書である。CLI のコマンドの名前は `benitoite`、スクリプトの拡張子は `.bnt` とする。処理系（language implementation）は Rust で実装する。

英語版（`docs/design/`）を正とする。日本語版は `docs/ja/design/` に置き（[英語版目次](../../design/README.md)）、二つが食い違うときは英語版に従う。

本設計書は、初回リリース版（first release。`0.0.1`）の処理系（language implementation）が実装した内容だけを書く。まだ実装していない機能、未解決の問い、確かめていない事実は、docs/todo の項目（`TODO-nnn`）にする。docs/todo は、設計者が手元に持つ非公開の別のリポジトリであり、公開のリポジトリには含めない。

## 構成と読み方

- `01-spec/` は言語仕様である。何が正しいプログラムで、それがどう動くかだけを定め、言語処理系（language implementation。以下、処理系）の実装方式には依存しない。
- `02-impl/` は処理系（language implementation）の設計である。`01-spec/` の定めをどう実装するかを扱う。
- 本文には現在の決定を書き、判断の理由を決定の直後に「理由: 〜。」として短く添える。検討した代替案と却下した理由は、改造ごとのディレクトリ（`docs/YYYY-MM-DD-TODO-nnn_nnn_…-<改造の名前>/`。名前の決まりは AGENTS.md の「改造の進め方」）に書き、改造を終えたら `docs/archive/` に保管する。
- 初回リリース版（first release）で加えた節は、見出しに「（初回リリース版）」と記す。処理系（language implementation）のコメント、テスト、道具がこの見出しを名前で参照している。
- 章の番号は詰めない。初回リリース版（first release）に含めない機能を扱っていた章（02-12、04 の部、05-02・05-03、06-02・06-05・06-07・06-08）の番号は欠番である。

## 凡例

- 【決定】合意済み
- 【方針】暫定の既定路線
- 関数一覧の表で `String.split(s, separator)` のように関数とパラメータを示す記法は、呼び出しのコードではない。通常の関数に複数の引数を渡すコードでは、宣言のパラメータ名を付けて `String.split(s: s, separator: separator)` のように名前付きで呼ぶ。

## 目次

### 概要（`00-overview/`）

| 章 | 範囲 |
|---|---|
| [目的と設計原則](00-overview/00-01-goals.md) | 目指す方向、保証の範囲、目的の優先順位、想定する利用者、設計原則、目的が衝突したときの判断基準 |
| [全体像](00-overview/00-02-architecture.md) | 言語仕様・処理系（language implementation）・ツールチェーン・配布の関係 |
| [ロードマップ](00-overview/00-03-roadmap.md) | バージョン（version）とコードネーム（codename）、初回リリース版（first release）で宣言する保証、初回リリース版（first release）の範囲と完了条件、自作と既存 OSS の区分、利用する既存 OSS のライセンス、形式検証（formal verification）の範囲、設計から実装までの分担と進め方 |
| [用語集](00-overview/00-04-glossary.md) | 本設計書で使う術語の定義 |

### 言語仕様（`01-spec/`）

| 章 | 範囲 |
|---|---|
| [字句構造](01-spec/01-01-lexical.md) | 文字集合、識別子（identifier）、キーワード、リテラル、コメント、空白・改行の扱い |
| [構文](01-spec/01-02-syntax.md) | EBNF、演算子の優先順位と結合性、式と文、ドット記法・パイプ（pipe）、名前付き引数と関数型、部分適用（partial application）のプレースホルダ（placeholder） |
| [名前・スコープ・モジュール](01-spec/01-03-names-modules.md) | 束縛、シャドーイング（shadowing）、可視性、モジュール（module）と import、ルートディレクトリ（root directory）、標準ライブラリ（standard library）の名前空間（namespace）、循環 import の可否、初期化順序 |
| [基本型の意味論](01-spec/01-04-types-basic.md) | 整数・浮動小数・10 進の小数・文字列・文字・真偽値・Unit の値域と演算 |
| [代数的データ型とパターンマッチ](01-spec/01-05-data-types.md) | ADT・レコードの定義と構築、prelude の Option・Result・List、パターンの種類、網羅性・選ばれない分岐（unreachable branch）の検査 |
| [型システム](01-spec/01-06-type-system.md) | 型推論、型注釈（type annotation）、契約名と保留した呼び出し、型クラス（type class）と一貫性、可変状態とlet多相（let-polymorphism） |
| [エフェクト](01-spec/01-07-effects.md) | エフェクト（effect）の注釈（`uses`）と検査、組み込みのエフェクト（built-in effect）、利用者が定義するエフェクト（effect）とハンドラ（handler）、各段階で有効な規則 |
| [評価意味論](01-spec/01-08-evaluation.md) | 式と関数の評価（関数の定義と適用、部分適用、再帰、条件分岐、局所束縛、エントリポイント）、実行時エラー（runtime error）による停止、正格評価（strict evaluation）、評価順序、明示遅延（explicit laziness）、末尾呼び出し（tail call）の保証 |
| [エラー処理](01-spec/01-09-errors.md) | Result/Option、例外の有無、外部のライブラリの誤りとの対応 |
| [リソース管理](01-spec/01-10-resources.md) | リソーススコープ（resource scope）構文、解放順序、エラー時の解放 |
| [並行処理](01-spec/01-11-concurrency.md) | 採用した並行操作の意味・保証・制限 |
| [コア計算と脱糖](01-spec/01-12-core-calculus.md) | 意味定義のためのコア言語と、表層構文からの脱糖（desugaring）の規則 |

### 処理系設計（`02-impl/`）

| 章 | 範囲 |
|---|---|
| [パイプライン](02-impl/02-01-pipeline.md) | 処理の段と段間で受け渡すデータ構造、検査報告の抽出と実行前の上限照合、VM の再入可能性（reentrancy）、実行方式の選定 |
| [ソース管理と位置情報](02-impl/02-02-source-and-spans.md) | ファイルID、検査報告のソース識別とハッシュ、span、合成ノード（synthetic node）の由来位置（origin span）、位置エンコーディングの変換 |
| [字句解析器と構文解析器](02-impl/02-03-frontend.md) | 解析器の実装方式、エラー回復、AST の構造、コメント・字句（token）の保持 |
| [名前解決とモジュール読込](02-impl/02-04-resolver.md) | モジュール（module）の識別と探索、依存グラフ（dependency graph）、循環検出、型検査（type checking）の単位、リンク、初期化、インクリメンタル処理 |
| [型検査器](02-impl/02-05-typechecker.md) | 制約生成と単一化（unification）、契約名・呼び出しの対応と保留、型クラス（type class）解決と辞書挿入、エフェクト（effect）検査 |
| [中間表現と脱糖](02-impl/02-06-ir-and-lowering.md) | 処理系（language implementation）のコアIR、脱糖（desugaring）、パターンマッチ（pattern matching）のコンパイル、初回リリース版（first release）で行う最適化 |
| [バイトコードとコード生成](02-impl/02-07-bytecode.md) | 命令セット、スタック型（stack-based）/レジスタ型（register-based）、定数表、クロージャ（closure）変換 |
| [仮想機械](02-impl/02-08-vm.md) | 値の表現、呼び出し規約、末尾呼び出し（tail call）、ハンドラ（handler）と継続（continuation）、タスク（task）の切り替え、IO の命令、参照インタプリタ（reference interpreter） |
| [ランタイム](02-impl/02-09-runtime.md) | メモリの管理、実行ごとの状態（per-run state）、組み込みの操作とハンドラ表（handler table）、IO 実行器（IO executor）、タスク（task）の待ちと取り消し、リソース（resource）の追跡、値の大きさの上限、出力のバッファ、中断の要求、panic 境界 |
| [診断エンジン](02-impl/02-10-diagnostics.md) | 診断（diagnostic）データモデル、エラーコード体系、各アダプタへの変換 |
| [スクリプト実行と埋め込み](02-impl/02-11-embedding.md) | 実行の状態の分け方、プログラムの読み込み、CLI の一回の実行、テストの実行、実行の入力と結果、資源の上限と中断 |

### 標準ライブラリ（`03-interop/`）

この部は、初回リリース版（first release）の標準ライブラリ（standard library）の構成と範囲を定める。

| 章 | 範囲 |
|---|---|
| [ライブラリの構成](03-interop/03-01-library-structure.md) | 標準ライブラリ（standard library）の作り方（言語で書く部分、組み込みの関数、クレートを包む関数）、IO 実行器（IO executor）を通す規則、使うクレートとライセンス、処理系（language implementation）が特別に扱う型と関数 |
| [標準ライブラリ](03-interop/03-06-stdlib.md) | 標準ライブラリ（standard library）の名前空間（namespace）と prelude の範囲、基本型とコレクションの関数、検査済みの長さ・添字・非空リスト、Log・SourceLocation、標準の型クラス（standard type class）、永続コレクションの API と実装設計 |
| [IO のモジュール](03-interop/03-07-io-modules.md) | `Benitoite.IO` の下のモジュール（Console・File・Process・Clock・Random）、外部コマンドとシェル、ファイルのリソース（resource）の型、IOErrorKind と関数の対応 |
| [テキストとデータの処理](03-interop/03-08-text-and-data.md) | Path・Json・Regex・Csv・Time・Encoding・Hash、再帰・多相（polymorphism）の外部生成、宣言情報・意味ハッシュ版4と版3記録 |
| [ネットワークのモジュール](03-interop/03-09-network.md) | `Benitoite.Network` の下のモジュール（Http）、HTTP のサーバとクライアント、失敗の種類、使うクレート |
| [外部の関数](03-interop/03-10-external-functions.md) | 外部の関数（external function）と外部の型（external type）の宣言、パスの基準、取り込みと型の照合、実行と上限と失敗、外部の型（external type）の値の解放 |

### 配布とプラットフォーム（`05-platform/`）

| 章 | 範囲 |
|---|---|
| [配布形態](05-platform/05-01-distribution.md) | リリースの形と公開するリポジトリ、対応環境、ソースからのビルド、ライセンスと第三者の OSS の表示、互換性の方針 |

### ツールチェーン（`06-tooling/`）

| 章 | 範囲 |
|---|---|
| [CLI](06-tooling/06-01-cli.md) | サブコマンド体系（run / check / test / fmt / skill / package）、版と対応形式の問い合わせ、非実行の検査報告、実行前のエフェクト上限の照合、ディレクトリの指定、シェバン、予約した名前、オプション、標準入出力、終了状態（exit status） |
| [フォーマッタ](06-tooling/06-03-formatter.md) | 正規形（canonical form。字句の間の空白、字下げ、コメント、空の行、行末と文字、複数行の文字列）、入力表現、整形後の検証、構文の誤りがあるファイルと標準ライブラリのソース（standard library source）の扱い、テスト |
| [利用者プログラムのテスト](06-tooling/06-04-test-runner.md) | テストの関数（test function）と `Assert`、組み込みの操作の差し替え、テストの実行と報告、非実行の検査と契約（contract）の報告、実行前のエフェクト上限の照合、純粋（pure）な生成・縮小と性質の試行 |
| [Agent Skills 対応](06-tooling/06-06-agent-skills.md) | 同梱する Agent Skill の構成と生成、`skill` による導入と同梱文書の取得、実行の前の確認の手順、Skill の評価、言語の文書と日本語の訳 |
| [パッケージ](06-tooling/06-09-packages.md) | `package.bnt`、言語の版、依存の解決、パッケージ（package）の構成、中身のハッシュ（content hash）、`benitoite package` |

### 品質と非機能要件（`07-quality/`）

| 章 | 範囲 |
|---|---|
| [セキュリティモデル](07-quality/07-01-security-model.md) | 脅威モデル（threat model）、エフェクト（effect）とハンドラ（handler）の保証範囲、保証が成り立つ条件、ハーネス側サンドボックス（sandbox）との分担 |
| [性能](07-quality/07-02-performance.md) | 性能の見込み、ベンチマーク集合、比較対象、測る項目、測定の環境と記録、性能の関門、初回リリース版（first release）の完了時の測定 |
| [処理系のテスト戦略](07-quality/07-03-compiler-testing.md) | テストの設計の原則、ゴールデンテスト（golden test）、型検査器・VM のテスト、参照インタプリタ（reference interpreter）と VM の差分テスト（differential testing）、fuzzing、言語仕様の例の検査、実装の規約と静的な検査、受け入れ例と仕様項目の対応 |
| [形式意味論と検証](07-quality/07-04-formal-semantics.md) | 形式検証（formal verification）の段階 2 の対象（コア計算の進行と保存、エフェクトの健全性）、進め方、道具（Lean 4）、形式化の仮定、コア計算（core calculus）と脱糖（desugaring）との対応、レビュー |

### 付録（`08-appendix/`）

| 章 | 範囲 |
|---|---|
| [実装言語の比較](08-appendix/08-01-implementation-language-comparison.md) | 処理系（language implementation）の実装言語に Rust を選んだ根拠となる比較（Go・Zig・Swift・Haskell） |
| [先行事例索引](08-appendix/08-02-prior-art.md) | 参考にした言語・処理系（language implementation）と参考にした理由（精神的な影響、言語設計の参考、処理系・基盤の先行事例） |
| [他の言語の調査記録](08-appendix/08-03-language-surveys.md) | 構文と意味の判断のために他の言語を調べた結果（一次資料で確かめた事実と、確かめられなかった事項） |
| [関数型言語の構文の比較](08-appendix/08-04-fp-syntax-comparison.md) | Benitoite の基本の構文と、OCaml・F#・Haskell・Elm・Gleam・Rust・Flix・Scala 3・Roc の構文の対照（言語ごとのコード例つき） |
