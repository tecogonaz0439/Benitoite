# R70.A-fix の結果

2026-11-27。作業の基準 `B_WORK` は `4a378e016eab5b3ef700f0c679a978455aaf56e4`。比較した開始版は `6bb207274fdf4302982bb3c5d21e5b4db018cc83`。開始版は `git archive` で指定の一時領域へ展開した。ブランチは `m014/r70.a-fix` で、Git の書き込み操作は行っていない。所見ごとの一覧は [レビューの処置](../../reviews/RV-R70.A-handling.md) に置いた。

## M1 — 別名の外にある上限の誤り

開始版が終了 2 で拒否した入力を、修正前の作業版では `add` と `update` が終了 0 で受理し、依存の記述を書き換えた。別名なしで更新対象がない場合も、修正前には終了 0 になった。

各試行で、新しいディレクトリに `main.bnt` と必要であれば `package.bnt` を置く。入口の本体は次の内容で、表のヘッダはこの本体の前へ置く。

```benitoite
function main() -> Unit
  ()
end function
```

既存の依存は次の内容とする。`deps/existing`、`deps/other`、`deps/fresh` にそれぞれ `language "0.0.13"` と、名前が `Existing`、`Other`、`Fresh` の空の `package` ブロックからなる `package.bnt` を置く。いずれの依存にも `hash` は記録しない。

```benitoite
dependency Existing
path "deps/existing"
end dependency
```

各行には独立した初期状態から、`benitoite package add Fresh --path=deps/fresh --diagnostics=json`、`benitoite package update Existing --diagnostics=json`、`benitoite package update --diagnostics=json` を与えた。表の「既存」は上に挙げた `Existing` のブロックを指す。`\n` は改行である。

| 入力 | 入口のヘッダ | `package.bnt` |
|---|---|---|
| 別の依存 | `dependency Other\npath "deps/other"\nproof-steps "1"\nend dependency\n` に続けて既存 | なし |
| 入口の `limits` | `limits\nend limits\n` に続けて既存 | なし |
| 範囲外（編集先） | なし | `limits\nproof-steps "0"\nend limits\n` に続けて既存 |
| 範囲外（編集先の外） | 既存 | `limits\nproof-steps "0"\nend limits\n` |
| 未知の鍵 | なし | `limits\nproof-step "1"\nend limits\n` に続けて既存 |
| 重複した鍵 | なし | `limits\nproof-steps "1"\nproof-steps "2"\nend limits\n` に続けて既存 |
| 対照（有効な値） | なし | `limits\nproof-steps "1"\nend limits\n` に続けて既存 |

| 入力 | 開始版（3 コマンドとも） | 修正前（3 コマンドとも） | 修正後（3 コマンドとも） |
|---|---|---|---|
| 別の依存 | 拒否 2、E0201（入口 3:6） | 受理 0、診断なし | 拒否 2、E0931（入口の鍵） |
| 入口の `limits` | 拒否 2、E0201（入口 1:1） | 受理 0、診断なし | 拒否 2、E0931（入口の開きの語） |
| 範囲外（編集先） | 拒否 2、E0201（設定 1:1） | 受理 0、診断なし | 拒否 2、E0930（設定の値） |
| 範囲外（編集先の外） | 拒否 2、E0201（設定 1:1） | 受理 0、診断なし | 拒否 2、E0930（設定の値） |
| 未知の鍵 | 拒否 2、E0201（設定 1:1） | 受理 0、診断なし | 拒否 2、E0901（設定の鍵） |
| 重複した鍵 | 拒否 2、E0201（設定 1:1） | 受理 0、診断なし | 拒否 2、E0902（設定の二つ目の鍵） |
| 対照（有効な値） | 拒否 2、E0201（設定 1:1） | 受理 0、診断なし | 受理 0、診断なし |

有効な `limits` の受理と診断符号の変化は [S28〜S31](../signatures.md#診断) の構文・読み込みの分担による。修正後は不正な 18 試行のすべてで入口と設定のバイト列が変わらず、存在しなかった設定ファイルも作られなかった。編集に先立つ仮の整形で鍵や値が字下げされる場合、診断の列は仮の内容に対する位置である。

`validate` は、入口とその設定にある E0930・E0931 と、`limits` 内の E0901・E0902 を、編集する別名とは独立に報告する。編集先と別のファイルにある診断も、読み込んだモジュールの種別で識別する。更新対象がないときも同じ検査を呼ぶ。対象外の import や依存パッケージ自身の設定の扱いは変えていない。新しい構文や診断を定義せず、読み込みが返す診断を使う。

## M2・M3・L4 — テストの処置

| 所見 | テストが守る契約と確認 |
|---|---|
| M2 | 単体指定の `EntrySpec.root` を、入口名を一つだけ指定したときと同じ `.` に戻した。実行の Root はリンク先の親であり、この入力では両者が異なる。直接指定の対照も `root` を継承する。実行の Root に正規化した `entry.root` を使う一時変更では子プロセスの Root が `cwd` になり、期待する `scripts` と一致せずに失敗した。一時変更を戻した |
| M3 | `limits` を含む `package.bnt` をディレクトリ指定で整形した後、`fmt --check .` が終了 0 でファイルを変えないことを確かめる。二度目の実整形でバイト列が変わらない検査も残した。修正前の CLI でも `fmt --check .` は終了 0 で、検査を外す理由になる挙動は再現しなかった |
| L4 | 既存の診断表に `helps` の期待を追加した。入口の設定の `proof-steps` と `wasm-memory`、依存の設定の `proof-steps` には移す案内がある。依存の設定の `wasm-memory` と、入口の設定ファイルではない `main.bnt` の `proof-steps` にはない。案内はソースの置換を伴わない |

M1 の既存テストは、別名の外にある上限の診断を落としても失敗しなかった。M2 は旧テストの根が期待する場所と同じだった。M3 は実整形の冪等性だけでは非書き込みの検査モードの終了状態を確認できなかった。L4 は既存の表が符号と位置だけを確かめ、別のテストが案内の不在を確認するのは `limits` 内の別の分岐だった。各テストは実 CLI または公開の `run_input` を使い、本番に試験専用の差し込み口を加えていない。

## 申し送りと変更ファイル

L1 は .20・.21、L2 は .06、L3 は .13・.15、L5 は .25 の行に記した。I1〜I6 は変更していない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/cli/tools/package/mod.rs` | M1 の診断の選択と、更新対象がない場合の検査 |
| `crates/benitoite/tests/package_command.rs` | 別名の外の不正な上限を拒否し、書かないことの対照 |
| `crates/benitoite/src/runtime/run.rs` | M2 の単体指定のテスト入力 |
| `crates/benitoite/tests/fmt_command.rs` | M3 の `fmt --check` の復元 |
| `crates/benitoite/tests/cli_process/limit_reports.rs` | L4 の修正案の対照 |
| [単位の割り当て](../units.md) | 後続単位への申し送り 6 行 |
| この記録、[レビューの処置](../../reviews/RV-R70.A-handling.md) | 再現・検査の結果と所見ごとの処置 |

署名、公開の型、既存の `*.diag.json`、設計書本体は変えていない。

テストの削除・無効化はない。本番の Rust は 29 行追加・2 行削除、テストは 132 行追加・11 行削除である。

## 局所の検査

Cargo は既定の機能を使い、依存をローカルのキャッシュから読んだ（`CARGO_NET_OFFLINE=true`）。各 Cargo コマンドの上限は 20 分である。表の時間はコマンドの外側で測った。

| コマンドまたは操作 | 終了・結果 | 外側の時間 |
|---|---|---:|
| `cargo build -p benitoite --bin benitoite`（開始版と修正前の作業版） | いずれも 0。開始版は別名なしの試行を含めるため再ビルドした | 開始版 81 秒、再ビルド 29.54 秒。作業版 28.56 秒 |
| 上の表の実 CLI での比較 | 開始版・修正前・修正後それぞれ 21 試行。診断符号、終了状態、書き換えの有無を照合 | 未採取 |
| `cargo test -p benitoite --test package_command package_edits_reject_project_limit_errors_outside_the_target_alias` | 修正前は 101。期待した終了 2 に対し、最初の `add` が終了 0 で失敗。修正の初回は `ModuleId` の取り込み元が誤っており E0603。取り込み元を `base` に直した後は 0、1 件成功（表の不正な 18 試行を含む） | 52.74 秒、1.74 秒、11.55 秒 |
| `cargo test -p benitoite --lib runtime::run::tests::path_env_is_fixed_once_from_entry -- --exact` | Root の取得を変えた一時版は 101、変更を戻した後は 0 で 1 件成功 | 54.53 秒、15.07 秒 |
| `cargo test -p benitoite --test package_command --test fmt_command --test cli_process` | 0。順に 17・23・63 件、計 103 件成功。失敗、ignored ともに 0 | 28.13 秒 |
| `cargo fmt --all -- --check` | 初回は行の折り返しの差分で 1。修正後は 0、整形の差分なし | 5.04 秒、5.21 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットのビルド成功 | 33.86 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。全ターゲットで警告なし | 45.16 秒 |
| `git diff --check` と新規文書の確認 | 0。差分の空白、相対リンク、処置表 14 行、申し送りの 6 か所を確認 | 各 1 秒未満 |

20 分で中止したコマンドはない。指定どおり、既定 lib の全件と作業末の `work` はここでは実行せず、取りまとめが別機で行う。

## 処置の確認の後の N1〜N3

2026-11-27。[処置の確認](../../reviews/RV-R70.A.md#処置の確認f8f532e5a) を加えた `30af09b262f3c0c04dda88d5aca6e0ee77b67e3f` を `B_WORK` とした。開始版 `6bb207274fdf4302982bb3c5d21e5b4db018cc83` は、前回 `git archive` で展開した作業木の外のコピーから再ビルドした。Git の書き込み操作は行っていない。

| 所見 | 処置 | 検査する振る舞い |
|---|---|---|
| N1 | 修正 | `move` は仮に合成した設定の、構文解析で得た上限の重複とヘッダの診断を先に検査する。誤りがなければ、通常の設定読み込みと同じ `parse_config_limits` に入口の役割を渡す。いずれかで拒否した場合は入口にも設定にも書かない |
| N2 | 修正 | 更新対象なしの `update` は、最初に読んだ入口と設定だけで上限を検査する。根を列挙せず、依存や import を読まない。列挙できない根でも、有効な入力は終了 0 で、既知の設定に範囲外の値があれば E0930 で終了 2 になる |
| N3 | テストを追加 | M1 の表に有効な設定を足した。独立した初期状態で `add` と別名指定の `update` が依存とハッシュを書き、`limits` のバイト列を保つことを確かめる。別名なしで更新対象がない `update` は終了 0 で両ファイルを保つ |

N1 の再現には、上の M1 と同じ `main.bnt` の本体を使った。次表の「入口」は本体の前に置くヘッダである。各行を独立に用意し、`benitoite package move main.bnt --diagnostics=json` を実行した。「空の区画」は `limits\nend limits\n` を表す。

| 入力 | 開始版 | 修正前 | 修正後 |
|---|---|---|---|
| 入口に `limits\nproof-steps "0"\nend limits\n`、設定なし | 2、E0201 | 0、両ファイルに変更 | 2、E0930 |
| 入口に `limits\nproof-steps "1"\nproof-steps "2"\nend limits\n`、設定なし | 2、E0201 | 0、両ファイルに変更 | 2、E0902 |
| 入口と設定に空の区画を一つずつ | 2、E0201 | 0、両ファイルに変更 | 2、E0902 |
| 入口に空の区画、設定に `language "0.0.13"` と空の区画（レビューの案） | 2、E0201 | 2、E0926 | 2、E0926 |
| 入口に `limits\nproof-steps "1"\nend limits\n`、設定なし（対照） | 2、E0201 | 0、両ファイルに変更 | 0、両ファイルに変更 |

レビューの案では、既存の設定に `language` があるため、合成より先に E0926 が出る。`language` を除くとブロックの重複を再現できたので、その入力をテストにした。修正後の E0930 と E0902 は仮に合成した `package.bnt` を指す。E0902 は最初の鍵または区画を補助位置に示す。終了 2 の試行では、入口と既存の設定のバイト列が変わらず、設定がなければ作成されない。

N2 では根のモードを `0111` にした。既知のファイル名には到達できるが根の項目は列挙できない。入口は M1 と同じ本体で、依存を書かない。`check --diagnostics=json main.bnt` は三版とも主位置のない E0101 で終了 2 になり、列挙できないことを確認した。

| `package update --diagnostics=json` の設定 | 開始版 | 修正前 | 修正後 |
|---|---|---|---|
| `// settings` だけ | 0、更新対象なし | 2、主位置のない E0101 | 0、更新対象なし |
| `limits\nproof-steps "0"\nend limits\n` | 2、E0201 | 2、主位置のない E0101 | 2、設定の値を指す E0930 |

N2 の各試行では入口も設定も変わらない。通常の `add` と更新対象がある `update` の読み込みと、そこでの主位置のない診断の扱いは変えていない。

処理系の変更は `crates/benitoite/src/cli/tools/package/mod.rs`、テストは `crates/benitoite/tests/package_command.rs` に限る。書き込み前の拒否と正しい値を保持する書き換えは、実 CLI の終了状態、診断、ファイルの内容で確かめた。従来のテストは上限を含む移動と列挙できない根での更新を扱っておらず、M1 の表は拒否の行だけだった。試験専用の差し込み口は加えていない。署名と公開の型、診断符号の定義は変更していない。

### 追加の局所検査

各 Cargo コマンドには前回と同じオフライン設定と 20 分の上限を使った。

| コマンドまたは操作 | 終了・結果 | 外側の時間 |
|---|---|---:|
| `cargo build -p benitoite --bin benitoite`（修正前と開始版） | ともに 0。三版の CLI を上の表の入力で比較した | 修正前 44.60 秒、開始版 26.01 秒。比較は順に 0.13 秒、1.24 秒、修正後 0.07 秒 |
| `cargo test -p benitoite --test package_command`（修正前） | 101。17 件成功。N1 は最初の入力を受理して終了 0、N2 は根の列挙に失敗して E0101 を返したため、意図どおり 2 件失敗。N3 の対照は成功 | 3.20 秒 |
| 同じコマンド（修正後） | 0。19 件成功 | 17.26 秒 |
| `cargo fmt --all -- --check` | 途中は折り返しの差分で 1、調整後は 0 | 4.89 秒、4.31 秒、最終 5.19 秒 |
| `cargo test -p benitoite --test package_command --test fmt_command --test cli_process` | 0。順に 19・23・63 件、計 105 件成功。失敗、ignored ともに 0 | 40.23 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットのビルド成功 | 48.12 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。全ターゲットで警告なし | 8.38 秒 |
| `git diff --check` と追記した表の確認 | 0。空白、相対リンク、両文書の N1〜N3 の行を確認 | 各 1 秒未満 |

20 分で中止したコマンドはない。テストの削除・無効化はない。本番の Rust は 84 行追加・35 行削除、テストは 118 行追加・33 行削除である。既定 lib の全件と作業末の `work` は前回と同じく取りまとめが別機で行う。

## 取りまとめの作業末の検査

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 作業末の work（mpgz690edgew、M1〜M3・L4 の `f8f532e5a`） | `bash scripts/check.sh --level work --base 4a378e016eab5b3ef700f0c679a978455aaf56e4` | 0（7 単位。試験は計 2,893 件成功、失敗 0） | 810 秒 |
| 作業末の work（mpgz690edgew、N1〜N3 を含む `07897d502`） | 同上 | 0（7 単位。試験は計 2,895 件成功、失敗 0） | 819 秒 |
