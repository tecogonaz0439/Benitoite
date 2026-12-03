# セキュリティの勧告の照合（改造の最初）

照合日: 2026-10-30（+0900）。担当: 取りまとめ。手順はスキル security-advisories に従った。

## 入力

| 項目 | 値 |
|---|---|
| 対象のコミット | `80e8127a4f7edff946529153b2002666cc35edc1`（san_benito。未コミットの差分なし） |
| `Cargo.lock` | `075ddfa31b648a04030efcbfb30365910dff6d8de62b0e903b57d28dc5e6324d`（照合の前後で同じ） |
| `fuzz/Cargo.lock` | `d38cf1d0837d41512c9bd5137cfe25fcd923d82fecb600bcef2c8e26c346330b`（照合の前後で同じ） |
| `deny.toml` | `be3a44ae7ba8be1804238592020094f8c49b5e9e9ed2fc0f625d6d72f5ab5d31`（有効な設定も同じ。DB の場所の指定なし） |
| `Cargo.toml` | `a5eaf5d181e3bfc169e2c8e632b56bd71b943c08366bb4e2bbc858ce40269dec` |
| `fuzz/Cargo.toml` | `d8045b5ce1533133739c8b3e53c09c7d88fb0f7ce8252f5640028a73d14a16e2` |

## ワークスペースと fuzz の依存

コマンド: `python3 -B scripts/check/advisories.py`（開始 2026-10-30T11:04:31+0900、終了 11:04:35+0900、単位の終了 0）。cargo-deny 0.20.2。DB は https://github.com/RustSec/advisory-db を照合時に取得し、コミットは `ee1a49a2769a24a596afc1c20cb33748d2769586`（2026-10-29T15:05:38+01:00）であった。

| 対象 | 状態 | 生の終了状態 | 検出 |
|---|---|---|---|
| workspace | CHECKED: 0 advisories | 0 | なし |
| fuzz | CHECKED: 0 advisories | 0 | なし |

両対象が照合済み・検出0件なので、依存全体で検出0件である。保存した記録: [advisories/20261030T020432Z/](advisories/20261030T020432Z/report.json)（パスは `<repo>`・`<home>`・`<tmp>` に置換済み）。

## Rust・Cargo・Lean・elan

候補の版は固定版と手元の実行版で確かめた。Lean と elan は、この改造ではまだ Lean 担当から候補の版を受け取っていないので、固定版と実行版で照合した。一次資料は 2026-10-30 11:05〜11:07 頃（+0900）に取得した。

| 対象 | 固定版 | 実行版 | 確かめた一次資料 | 結論 |
|---|---|---|---|---|
| Rust | `rust-toolchain.toml` の `1.98.1` | `rustc 1.98.1 (48a229cea 2026-09-01)` | [rust-lang/rust の勧告](https://github.com/rust-lang/rust/security/advisories)（6件、最新は 2025-10-01 の GHSA-rv9c-3mvf-cw9h。影響は 1.87.0 以上 1.89.0 未満の Cygwin の対象だけ）、[Rust の告知](https://blog.rust-lang.org/)（10-26 まで。10-01 以後の5件の題名に CVE・security の語はない） | 対象外 |
| Cargo | Rust に付属 | `cargo 1.98.1 (797e8a9bc 2026-08-05)` | [rust-lang/cargo の勧告](https://github.com/rust-lang/cargo/security/advisories)（7件、最新は 2026-05-25 の GHSA-p688-r7jv-fm6f・GHSA-jq42-7mfv-hm57。Rust 1.96.0 で修正） | 対象外 |
| Lean | `formal/lean-toolchain` の v4.34.1 | `formal/` で `Lean (version 4.34.1, … commit 5045d0056413266e57c625dcd7c365b10e377c52, Release)` | [leanprover/lean4 の勧告](https://github.com/leanprover/lean4/security/advisories)（公開の勧告なし）、[リリースの一覧](https://github.com/leanprover/lean4/releases)（最新 v4.36.0-rc2、安定版の最新 v4.35.0。一覧の説明に security・CVE・soundness・kernel の語はない） | 対象外 |
| elan | 固定ファイルなし | `elan 4.2.4 (227caca13 2026-08-25)` | [leanprover/elan の勧告](https://github.com/leanprover/elan/security/advisories)（公開の勧告なし）、[リリースの一覧](https://github.com/leanprover/elan/releases)（最新 v4.2.4） | 対象外 |

0.0.13 の公開候補の再照合（2026-10-30 06:10 頃）との差はない。既知の Lean の CVE-2026-72844・CVE-2026-72711 は、0.0.12 の照合が修正のコミットを v4.34.1 の祖先に確かめた。

未照合の範囲: fuzz と `check-heap.sh` が使う nightly の Rust と Miri、elan の Rust の依存、Lean の release notes の本文、CVE の記録の検索、Rust の告知の個別の本文、試作の Lean の検査に使う別の機械の Rust と Lean。

## 評価と設計者の判断

新しい勧告はなく、改造へ組み込む更新の候補はない。

設計者の判断（2026-10-30）: 組み込まない。依存とツールチェーンの更新をこの改造に加えず、改造の名前の TODO の番号も変えない。

## 改造の途中の照合（2026-11-30、D10 の取り込みの作業末の検査）

`scripts/check.sh --level work --only licenses,advisories`（m4macmini、`cargo-deny` 0.20.2、勧告の DB を取得）で、ルートの lock に新しい勧告が見つかった。改造の開始時の照合にはない。

| crate（版） | 勧告 | 勧告の示す修正版 |
|---|---|---|
| wasmtime 49.0.4 | RUSTSEC-2026-0422・0423・0424・0566・0567・0568・0569・0570・0571・0572・0573 | 49 系では 49.0.5 以上（0573 は 49.0.6 以上） |
| rustix 1.1.5（benitoite と wasmtime・memfd が使う） | RUSTSEC-2026-0486（unsound） | 1.1.6 以上 |

影響する機能・API と依存の経路の評価、fuzz の lock の照合結果の読み直し、更新を試すことはしていない。生の出力は D10 の作業木の `target/check-advisories/` に置いた（改造の外）。

設計者の判断（2026-11-30）: この版では更新せず、次の改造の最初の判断へ引き継ぐ。

## 公開候補の再照合（V10.08、2026-12-01）

対象候補は `5beeec48237a76ea28af6f566c295c8745fdfbb5` である。手元で実行した `scripts/check.sh --level release --base 80e8127a4f7edff946529153b2002666cc35edc1 --only advisories` の記録を再読し、候補の二 lock・設定と照合した。実行器の開始は2026-12-01T10:56:16.349835Z、終了は10:56:19.042320Z（日本時間19:56:16〜19）である。二つの lock と設定は候補 C の blob と一致する。

保存先は [release/report.json](advisories/v10/release/report.json)、[workspace stderr](advisories/v10/release/workspace.stderr)、[fuzz stderr](advisories/v10/release/fuzz.stderr)である。パスは `<repo>`・`<home>`・`<tmp>` に置換済みであり、入力・設定のSHA-256は置換前の実入力の値である。手動の静的照合と四ツールの根拠は [四ツールの照合](advisories/v10/toolchain-release.md)にも残す。

### 二 lock と設定

| 対象 | 状態 | 原終了 | 検出件数 |
|---|---|---:|---:|
| workspace | ADVISORIES FOUND | 1 | 12 |
| fuzz | ADVISORIES FOUND | 1 | 11 |

表示単位の終了は0である。これは照合済み・検出0件を表さない。cargo-denyは0.20.2であり、`deny.toml`の三つのtarget（aarch64-apple-darwin、x86_64-unknown-linux-musl、aarch64-unknown-linux-musl）、共通設定、`--locked`で二対象を別々に実行している。feature限定を加えていない。最小構成や別targetへ結論を広げない。

DB URLは https://github.com/RustSec/advisory-db 、両対象のコミットは`de4a3c7e9234de943aab02d2def9a317873c6dc4`である。workspaceの取得は10:56:17.246509Z、fuzzは10:56:18.921611Zである。

`Cargo.lock`は`31aec6efdf14b4aa1205082e560cb30e71b5242848ca5192bb495ac47cbfc286`、`fuzz/Cargo.lock`は`1b6372ad7b0aeeb30758c73e4a053b66e7ba3bb7d633f22643301cb7df16d9a3`であり、各実行の前後と候補のblobが一致した。原設定と有効な設定のSHA-256はいずれも`be3a44ae7ba8be1804238592020094f8c49b5e9e9ed2fc0f625d6d72f5ab5d31`である。二つの manifest と保存ファイルの指紋は[照合時の入力と生記録](advisories/v10/release-files.json)に示す。

### 前回との差と個別評価

[changeの二照合](advisories/v10/change/report.json)に対してDBは`8cfccd2c20916f01964332b40623bc7cb8e1f211`から更新され、検出IDの追加・削除は両対象とも0件だった。workspaceはwasmtime49.0.4とrustix1.1.5、fuzzはwasmtime49.0.4とrustix1.1.6を含む。fuzzで0486が検出されない理由は修正済みrustixの版がlockに入っているためである。

| 勧告 | 49系またはrustixの修正版 | 構成・APIと今回の評価 |
|---|---|---|
| [0422](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-3982-jqvv-277m) | wasmtime49.0.5 | core TypedFuncのI31/NoneRef。候補の型付き呼出しはcomponent::Funcであり、I31/NoneRefの直接使用は見つからない。依存内部の全経路は未評価 |
| [0423](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-qw58-7h65-crq2) | wasmtime49.0.5 | 複数EngineをまたぐStructTypeの親型。候補にStructTypeの構築は見つからない。依存内部の全経路は未評価 |
| [0424](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-6fr9-xmw9-5352) | wasmtime49.0.5 | component間のborrow resourceのhostメモリ。候補はcomponentとborrow/ownを使うため、対象機能を含む。正確な成立経路と利用量制限との関係は未評価 |
| [0486](https://rustsec.org/advisories/RUSTSEC-2026-0486.html) | rustix1.1.6 | 拡張属性を扱う API。workspaceのbenitoite、wasmtime、memfdから依存する。候補ソースにxattr系の直接呼出しは見つからない。依存内部は未評価。fuzzのrustix1.1.6は版の範囲外 |
| [0566](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-5m8g-xhq4-4h93) | wasmtime系49.0.6 | 上流の対象はwasmtime-wasi AsyncWriteStream。候補の二lockにwasmtime-wasiはなく、この構成では当該APIを含まない。cargo-denyの検出結果は残す |
| [0567](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-2674-w29h-wqvj) | wasmtime49.0.6 | threads featureなしでthreadsを再有効化する設定。候補はthreadsなしだが、engine_configにwasm_featuresによる再有効化はない。指定された発火条件は候補の設定に見つからない |
| [0568](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-43j2-gcp4-m22g) | wasmtime49.0.6 | hostから渡したGC参照へのtest/cast。候補の直接呼出しにGC参照APIは見つからない。componentやadapter内部を含む成立経路は未評価 |
| [0569](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-hj27-mpw9-ff4c) | wasmtime49.0.6 | Caller::get_module_export。候補の直接呼出しは見つからない。依存内部の全経路は未評価 |
| [0570](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-rc4p-x33f-vpr2) | wasmtime49.0.6 | 間接呼び出しに関するサービス拒否。候補のwasmtimeはdefault-features=false、runtime/component-model/std/craneliftでgcを含まず、公式勧告の構成条件に該当する。影響判定は構成の静的な照合に基づく |
| [0571](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-f8mm-ggr3-89wh) | wasmtime系49.0.6 | 上流の対象はwasmtime-wasi-http。二lockに同crateはなく、この構成では当該APIを含まない。cargo-denyの検出結果は残す |
| [0572](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-xrvr-8678-5wp8) | wasmtime49.0.6 | component間のstream/futureの非同期cancel。候補のwasmtime featureにcomponent-model-asyncはない。依存内部を含む完全な到達可能性は未評価 |
| [0573](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-wvgq-g5hf-6gm6) | wasmtime49.0.6 | 動かないGC heapの予約サイズとpage size。候補engine_configにgc_heap設定はない。別構成の全経路は未評価 |

この表は候補のmanifest、二lock、`external/mod.rs::engine_config`、`external/typed.rs`、候補の`crates/benitoite/src`のAPI名の検索と一次資料を根拠とする静的評価である。直接使用がないことと、依存内部を通じた到達可能性がないことは同一視しない。最初の記録の「0566〜0572は49.0.5以上」は、今回取得した一次資料では49.0.6以上と訂正する。

### 四ツールと申し送り

固定版Rust1.98.1、候補に付属するCargo、Lean4.34.1、elanの実版を別々に扱った。手元の実行版はRust/Cargo1.98.1、Lean4.34.1、elan4.2.4である。一次資料と未照合の範囲は[四ツールの照合](advisories/v10/toolchain-release.md)を参照する。三台とも Rust・Cargo 1.98.1 と Lean 4.34.1 を使用した。elan は m1macmini が 4.2.4、Linux の二台が 4.4.0 である。[別機の実測](advisories/v10/remote-tool-versions.json)

既知の依存勧告をこの版では更新せず次の改造へ引き継ぐ、2026-11-30の設計者の判断を維持する。新たに閲覧したLeanの#16279は、CVEや公開勧告の新規検出ではないが、影響未確認の修正として次の改造の最初の判断へ渡す。対応の要否は未判断であり、この記録から更新を始めない。

## 候補 C2 での再照合

2026 年 12 月 2 日、候補 `402196448c447c2a952fa4c4cf8ba919f45cec18`、木 `d60020d86ba5ed277fd3aa3ef9fcb061fd2255a2` のワークスペースと fuzz の lock を改造・公開の両水準で照合した。両水準とも workspace 12 件・fuzz 11 件を検出し、C1 からの勧告 ID、対象版、注記、依存経路の増減はなかった。はじめの改造水準の試行で fuzz の照合が完了しなかった経緯も原記録に残した。既知の依存勧告は次の改造へ引き継ぐ。[C2 の照合原本と判断](advisories/v10/c2-local/README.md)・[四ツールの対象・資料・未照合範囲](advisories/v10/c2-local/toolchain-assessment.json)
