# V10.03 の版と互換の登録

2026-11-30。旧版は `v0.0.13`、作業の基準は `f035f2dd72ae5353812bc071dd5e1c2feb88ef6f`。互換の分類はソースと契約の照合に基づく。別機での実行とレビュー後の処置は末尾の追記に記す。公開候補の受け入れはまだ行っていない。

## 互換の分類

| 対象 | 旧版と現候補の差 | 登録・案内 |
|---|---|---|
| 入口の設定と依存 | 旧版の `modules/load.rs` はファイル指定を含む入口で `read_config` を呼び、入口と設定の依存を解決した。現候補はディレクトリ指定のプロジェクトの入口だけで設定を読み、単体の `dependency` は E0932 で拒否する | E0908 に登録する。設定または依存を使う場合はプロジェクトのディレクトリを指定する |
| `ScopeError` と At | 旧版の `Scope.bnt` は六構成子を持つ。現候補は `At(AtDetail)` を加えるため、その六つだけを尽くす `match` に腕が要る。従来の絶対形の API は旧構成子を返す。新しい At は明示した `PathBases` で解決し、成功値を絶対パスへ射影でき、失敗には At の詳細を格納する | 腕を足す案内を E0908 に登録する。相対形のための At と旧 API を区別し、従来の絶対形 API の動作変更とは書かない |
| `Range` の引数名 | 旧版と現候補の `Range.bnt` の公開署名を比較すると、`minimum` から `get` までの対象十関数は引数名が `value` から `checked` になった | 対象の名前付き呼び出しと、引数名が契約に入る関数型の書き換えを E0908 に登録する。対象関数は CHANGELOG に列挙する |
| `NonEmptyList` のソース | 旧版は不透明な名目型で、利用者が自分のモジュールに宣言した型クラスの対象にできた。現候補では展開後が `List` の篩型になり、実装の対象にすると E0479 になる | この形を E0908 に登録する。型クラスは `List` に実装し、非空の条件は別に扱う。独立した実装が要るときは利用者が別の型を定義する |
| `NonEmptyList` の表示 | 旧版の Assert の失敗表示は `first` と `rest` を含み、標準の `Trait.Show` はなかった。現候補の表示は `List` と同じである | CHANGELOG に別記する。旧版で拒否していた外部の構築・アクセサを「書き換えが要る旧ソース」としては登録しない |
| 交換・報告・derive | 交換の読者は古い形式を拒否する。製品の検査報告には任意欄を足し、実行前報告は新設する。derive の意味ハッシュは inventory とともに 4 から 5 へ変わる | E0908 とは別の契約である。[版の表](versions.md)に記す。package の内容ハッシュは版番号を持たず、依存の設定を編集すれば同じ計算法でも変わる |

現候補の受理拡大と維持する制約は、[O070 の固定票](../cli-expectations.md#o070)の五区分に分ける。局所段で以前に拒否したという記録を、旧公開版での拒否とはみなさない。

| 区分 | 受理する形と比較の根拠 | 維持する制約 |
|---|---|---|
| F3 | 篩を含む高階の引数・戻り値の部分型適合を受理する。旧公開版の型の文法では、固定票の篩付きの対照例を書けなかった | 名前と順、適合の向き、Fail の型の不変性は変えない |
| 組込みの変性 | List・Option の共変位置で篩を持つ値の適合を使える | Map の鍵・Set の要素・Reference の位置は不変 |
| data の推論 | 反変の `Sink` の対照では `Integer` を選ぶ。局所の負例の後に受理したものであり、旧公開版の拒否とは扱わない | 不変位置や反変の逆向きの不正な適合は拒否する |
| U1 | 正の長さが分かる `List.append` の結果を `NonEmptyList.head` に直接渡せる。旧公開版では名目型の引数に一般のリストが適合しなかった | 空になりうる `tail` の結果や任意の `List` を非空とは認めない |
| 範囲パラメータ | 関数が宣言し上限を与えた範囲パラメータを使える。旧公開版の `FnTypeParam` には `range` がない | 同じ変数は同じ値を持つ必要がある。広い値を狭い型に注釈しても受理しない |

根拠は、旧版の `modules/load.rs`、`prelude/stdlib/{Scope,Range,NonEmptyList}.bnt` と型の文法、および現候補の [設定と互換表](../../../../../docs/design/06-tooling/06-09-packages.md#settings-file-checking)、[Scope](../../../../../docs/design/03-interop/03-06-stdlib.md#scope)、[NonEmptyList](../../../../../docs/design/03-interop/03-06-stdlib.md#nonemptylist)、[E0479](../../../../../crates/benitoite/src/diag/codes.rs) である。

`v0.0.13` とレビュー処置前の `257faf71ce` を比較した。変更された既存の `testdata/` の `.bnt` 735 件のうち、`package.bnt` 47 件を除く 688 件の差は、コメントまたは `language` の行に限られる。変更された既存の診断期待 `.diag.json` 390 件では、診断符号の列が変わったものは 0 件だった。これはファイルの比較であり、旧版の入力をすべて実行した結果ではない。ゴールデンが覆わなかった重-1・中-1〜中-3 は [別機で再現](review-repro.md)した。最終候補でも .08 の対照で受理・拒否と移行後の形を確かめる。

## U04

証明の手数の既定値は一つの問い合わせにつき 100,000 のままである。[11 月 28 日の決定](../../README.md#設計者の決定)は、[測定](../../r70/r70.24/results.md)の 25,000〜400,000 の各点で受理が変わらず、問い合わせのある実スクリプトが 2 本に限られ、その一問い合わせの最大が 20,621 だったことを踏まえ、既定値を下げないとした。現候補の [`DEFAULT_PROOF_STEPS`](../../../../../crates/benitoite/src/proof/query.rs) も 100,000 である。旧公開版には同じ証明の手数の設定や報告の欄がなかった。既存の上限を引き下げた変更としては登録しない。

## テストと引き継ぎ

既存の版の表に現行・直前・未来の行を足し、過去の複数の案内と順序を保った。既存の package CLI の試験に、古い言語の版では更新できず、版を直しても旧内容ハッシュでは読み込めず、`package update` 後に検査を通る対照を加えた。固定値は旧値との一致を確認してから、ファイルのバイト列の SHA-256 の一覧を独立に作って再計算した。

篩型を対象とする実装の表には `NonEmptyList` の E0479 と `List` の受理対照を加えた。derive の移行試験では古い依存の意味ハッシュを記録に残しつつ、確認用の出力と適用後の記録に現行の計算結果が入ることを検査する。テスト専用の本番の入口は増やしていない。

ゴールデンの診断は下の五つが変わった。版を書き換えた時点では比較の期待台帳は未更新だった。台帳の処置は[追記](#追記-台帳の指紋と位置の照合)に記す。下の値は作業木のファイルを読んだ値であり、別機の実行出力ではない。

| `testdata/packages/` の診断ファイル | バイト数 | SHA-256 |
|---|---:|---|
| `dependency-settings.diag.json` | 1,221 | `7971e55e312d6c944bfc70ad9d7f9a6e342e322bafc099ed67bd67e2c3e892f2` |
| `hash-mismatch.diag.json` | 562 | `7fcb4449899a959742b2b0a6cea4b7e057330881a81bc6ccbac55e1185604df8` |
| `newer-config.diag.json` | 330 | `639d0cb1b36a6dcb8d6b54b881f471d67006277b906ac5f867472b1432bf877a` |
| `newer-language.diag.json` | 331 | `3264f58f6dc06c5deb0b897b88c7fa2ddfc70315a54b288205f34829a71fd854` |
| `older-language.diag.json` | 6,106 | `648ad67e8df8ccb26114b776edbc349ee0974fa11374613efdd243cb760d85a5` |

版を書き換えた時点では、二つの lock、Lean、台本、期待台帳、候補 CLI の固定票、生成 Skill は変更しなかった。その後の lock の同期と検査は[追記](#追記-lock-の同期と作業末の検査)に記す。

## 追記 台帳の指紋と位置の照合

台帳の更新前の基準は `git rev-parse HEAD` が返した `f035f2dd72ae5353812bc071dd5e1c2feb88ef6f` である。更新後の入力はコミットではなく、版の書き換え直後の作業木を使った。基準に対して変更した追跡済みの 89 ファイルをパス順に並べ、各行を `SHA-256<TAB>バイト数<TAB>パス<LF>` とした目録の SHA-256 は `e7dc8c2960ea1de05346df614b9f1ee038853617f52b94175a65b1b51554dd2a` である。新規の報告書と、以下の台帳の更新はこの識別子に含めない。

[D10 の位置の照合](../../d10/en/batches/B-category.md#k10-の取り込み時に台帳の位置を揃える)と [J-R60-11 の案 A](../../r60/detail.md#j-r60-11-ゴールデンの文言の変更で変わる比較の期待の証拠をどう再固定するか)に従い、元の台帳とは別に案を作ってから比較した。位置の既存の道具はコメントだけの変更を対象とするため、今回は `HEAD` のバイト列と作業木のバイト列を直接読んだ。位置の参照先では同長の版文字列の置換しかなく、範囲が指す字句にも差がなかった。`_draft_surface_expectations` は独立資料の不足が 0 件で、523 行の鍵・判定・符号・位置・理由が候補台帳と一致した。残る `budget-whole-inner` は別承認の行であり、元の行と完全に一致した。適用後にも同じ照合を行い、台帳に載るすべての証拠について実ファイルの大きさと SHA-256 を確認した。

| 台帳 | 更新前 → 更新後の行数 | 更新した行 | SHA-256 の変更 | バイト数の変更 | 位置の変更 | 全行比較 |
|---|---:|---:|---:|---:|---:|---|
| [formal-surface-expectations.json](../../../../../scripts/check/fixtures/formal-surface-expectations.json) | 524 → 524 | 5 | 5 | 1 | 0 | 鍵と順序、比較区分、Rust・Lean の判定と符号・位置、バッチ、理由、承認、証拠のパスと順序がすべて同一 |
| [formal-fragment-rejections.json](../../../../../scripts/check/fixtures/formal-fragment-rejections.json) | 32 → 32 | 0 | 0 | 0 | 0 | 変更ファイルへの参照は 0 件。ファイル全体が同一 |
| [候補 CLI の sha256.tsv](../cli-inputs/sha256.tsv) | 716 → 716 | 14 | 14 | 5 | 該当なし | 見出し、パスと順序が同一。716 行の大きさと SHA-256 が作業木と一致 |

### 形式比較の該当行

行番号は JSON 配列の先頭を 1 として数える。鍵はすべて `group=golden`、`kind=program`、`name=null` である。表のパスは `testdata/packages/` からの相対パスである。

| 行 | 鍵の `input` の末尾 | 変更した参照先 | 処置 |
|---:|---|---|---|
| 144 | `config-declaration` | `config-declaration/package.bnt` | 位置 [18,41) の `import Benitoite.String` は不変 |
| 146 | `dependency-config-declaration` | `dependency-config-declaration/deps/textkit/package.bnt` | 位置 [46,59) の `import Helper` は不変 |
| 152 | `dependency-settings` | `dependency-settings.diag.json` | SHA-256 を更新 |
| 153 | `hash-mismatch` | `hash-mismatch.diag.json` | SHA-256 を更新 |
| 154 | `header-overlap` | `header-overlap/main.bnt` | 位置 [84,92) の `language` は不変 |
| 156 | `newer-config` | `newer-config.diag.json` | SHA-256 を更新 |
| 157 | `newer-language` | `newer-language.diag.json` | SHA-256 を更新 |
| 158 | `older-language` | `older-language.diag.json` | SHA-256 とバイト数を更新 |
| 159 | `package-dependencies` | `package-dependencies/package.bnt` | 位置 [18,28) の `dependency` は不変 |

### 候補 CLI の該当行

TSV では、見出しを含めた行番号 452、470、474、517、658、659、661、669、680、681、702、714、716、717 だけを更新した。固定票の表の鍵と順序は変更していない。次の表は、影響を受けたケースと、更新したファイルを根拠として引く節を区別する。

| [固定票](../cli-expectations.md)の箇所 | 差と処置 |
|---|---|
| [O120](../cli-expectations.md#o120) の `language-0.0.13`、`language-99.0.0`、`language-0.0.4` | 診断本文・注記・修正案の期待を更新し、各行に「V10.03 で更新」と明記した。判定・符号・主位置は同じ。診断本文の根拠は形式比較台帳でも指紋を確認したゴールデンを参照する |
| O120 の `language-0.0.14`、`version`、`version-text` | 既存の 0.0.14 の受理・版表示の期待を維持した。Skill 三章の指紋は .04 に残す |
| [O100](../cli-expectations.md#o100) の `both-project` と同じ入力を使う五つの対照 | 保存入力はすでに 0.0.14 である。`both-project` の三ファイルは現行の原本と同じバイト列であり、行の位置の説明だけを更新した。六対照の判定・符号・位置は同じ |
| [O095](../cli-expectations.md#o095) の `entry`・`add`・`unchanged`・`update` と [O109](../cli-expectations.md#o109) の編集・更新の対照 | 保存入力からハッシュを再計算し、表の値は維持した。根拠の Rust 入力も 0.0.14 となったため、旧ハッシュとの差の説明を直した。O095 と違い、O109 のハッシュは現行の Rust 入力の固定値とも一致する |
| O082、O083、O085、O099、O101、O103、O104、O106、O107、O108、O115、O146〜O153、O155、O158、O161〜O164、DET-L05、DET-L13、DET-L14、DET-L23、DET-L24、DET-L28、DET-R07、DET-R12、DET-R14、DET-R15 | 期待の根拠として、指紋を更新した仕様・リファレンス・Rust テスト等を参照する節である。保存入力、当該の仕様、判定・符号・位置・期待本文は変わらないため、期待行は更新しない |

### 他の固定記録

`rg` で変更パスと旧 SHA-256・blob SHA-1 を、現行の V10 文書、`tools/` の manifest、テストの期待表、検査用の台帳から探した。今回更新した二つの指紋台帳と、候補 CLI の説明を除き、現行の固定記録に更新の必要な箇所はなかった。パスを参照する仕様例の実行器や比較の入力表は、対象の指紋を固定していない。

R10a〜K10 の記録と V10.02 の監査は当時の証拠であり、書き換えない。V10.01 の [H06 の採取記録](../performance/h06/results.md)にも当時の依存設定のハッシュがあるが、`controls.tsv` と `collect/` はその採取と対をなす記録なので残す。再採取に使う目録の照合は採取時に行い、保存した結果の指紋は置き換えない。

この追記の作業は Python によるファイルと控えの照合、および `git diff --check` に限る。ビルド・テスト・git の書き込みは行っていない。

## 追記 lock の同期と作業末の検査

`3cb1519b5` で二つの lock を同期した。両 lock の前後を比較し、パス依存 `benitoite` の版が `0.0.13` から `0.0.14` に変わった 1 行ずつだけであることを確認した。[別機での同期手順](checks-to-run.md#2-二つの-lock-の同期)は `cargo update --offline -p benitoite` と `cargo update --offline --manifest-path fuzz/Cargo.toml -p benitoite` を指定する。保存した別機 mpgz690edgew の作業末のログは、同期済みのコミットから始まる。同期コマンド自体の実行ログは保存されていない。

1 回目の検査で、`declarations.rs` の `inventory_json_preserves_resolved_types_order_spans_and_input_hashes` が失敗した。版を書き換えた際、package CLI の内容ハッシュは再計算したが、inventory 試験が別に持つ `deps/toolkit/package.bnt` のバイト列の SHA-256 は棚卸しから漏れていた。`03538e606` でその期待値を実際の値に直し、2 回目の検査が通った。

| 回 | コミット | 作業末の検査 | derive の旧記録からの移行試験 |
|---|---|---|---|
| [1 回目](logs/v10-03w-out-1/status) | `3cb1519b5` | 終了 1、346 秒。統合テスト `declarations` の古い SHA-256 で失敗。[作業ログ](logs/v10-03w-out-1/work.log) | 終了 0、32 秒。[ログ](logs/v10-03w-out-1/derive.log) |
| [2 回目](logs/v10-03w-out/status) | `03538e606` | 終了 0、883 秒。既定の lib 全件、指定した統合テスト 43 ターゲット、整形・Clippy・文書と生成物などの指定検査が成功。[作業ログ](logs/v10-03w-out/work.log) | 終了 0、34 秒。[ログ](logs/v10-03w-out/derive.log) |

許諾と二つの lock の勧告は手元で別に確認した。許諾は成功した。勧告は既知の 12 件を検出し、ワークスペースが 12 件、fuzz がそのうちの 11 件だった。両方の照合の原終了は 1、結果を表示する検査単位の終了は 0 であり、勧告なしを意味しない。既知の勧告は設計者の決定どおり次の改造へ引き継ぐ。今回のログは四ツールの照合結果ではない。[許諾・勧告のログ](logs/deny.log)、[勧告の判断](../../security-advisories.md)。

## 追記 レビューの処置

[旧版と候補の実 CLI の再現](review-repro.md)で、重-1 の E0454、中-1 の E0474、中-2 の E0478、中-3 の W0405 による `--deny-warnings` での不合格を確認した。CHANGELOG、E0908、06-09 と利用者向けリファレンスの両言語版に移行の案内を加えた。重-1 は引数に型を注釈したラムダか引数名が `value` の補助の関数を案内し、E0474 になった注釈なしの形は載せない。中-1 は `Reference` と `Set` の型注釈、中-2 は引数に型を注釈したラムダを案内する。中-3 は W0405 の案内に従い IPv4 の形への書き換えを示す。書き換え後の中-3 の入力は再現時には実行していない。

候補 CLI の [sha256.tsv](../cli-inputs/sha256.tsv) は、lock の同期と inventory 試験の修正を反映して 2 行目の `Cargo.lock` と 661 行目の `crates/benitoite/tests/declarations.rs` を更新した。今回変えた英語版 06-09 と英語・日本語のリファレンスに対応する 714・716・717 行目も更新した。パスと順序は変えず、見出しを除く 716 行のバイト数と SHA-256 を作業木と再照合した。

E0908 の案内に合わせて既存の Rust テストの文字列と [older-language.diag.json](../../../../../crates/benitoite/testdata/packages/older-language.diag.json) を更新した。ゴールデンは 6,614 バイト、SHA-256 は `1731166320ab0f54d619cafe567e90d1e28b5d4faee8ed9579f2c10ce730234e` である。形式比較の期待台帳は今回の範囲外なので変更していない。.06 の準備では [formal-surface-expectations.json](../../../../../scripts/check/fixtures/formal-surface-expectations.json) の `testdata/packages/older-language` の証拠のバイト数と SHA-256 を取りまとめが同期する。判定・診断符号・位置は変えない。

.04 では、同梱 Skill が参照する `blob/v0.0.13/` のリンクを `v0.0.14` に揃えるか、生成器が参照する版を確かめる。手で書く `SKILL.md` と `references/common-mistakes.md`・`idioms.md`・`inspection.md`・`language-comparison.md` が対象で、生成物は生成元を確かめて作り直す。今回の処置では Skill を変更していない。

指摘ごとの処置は [レビューの処置記録](../../reviews/RV-V10.03-handling.md)に記す。今回の処置後はファイルの静的な照合だけを行った。上の作業末の検査の 2 回はレビュー処置前の記録である。別機では E0908 の Rust テストとゴールデンを含む関係する検査を再実行し、.08 で O120 と移行の対照を最終候補で確認する。

## 追記 レビューの処置の後の作業末の検査（取りまとめ）

レビューの処置（`e93f7d1107c53bc90a41ad29dfc7aae9fb0730f6`）で `older-language.diag.json` が再び変わったので、取りまとめが期待台帳のその証拠の指紋（1 行）を同じ形の書式で揃えた。前後の全 524 行を、証拠の `bytes`・`sha256` を除いて比べ、同一であることを確かめた。

| 検査 | 版 | コマンド | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| 作業末 | `e93f7d1107c53bc90a41ad29dfc7aae9fb0730f6` | `scripts/check.sh --level work --base 257faf71ce2baf0051309fb14cc6b897cdc04181`（自動の選択、先に `--dry-run`） | 0 | 836 秒 |

選ばれたのは fmt、既定の clippy、既定の lib 全件（2,211 件）、統合テストの全ターゲット、規約、同梱 Skill の生成物、仕様の印、見出しの参照、検査方針の自己検査である。lock は変えていないので、許諾と勧告は選ばれない。記録は [logs/v10-03x-out/](logs/v10-03x-out/)。
