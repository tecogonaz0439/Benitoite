# V10.08 の四ツールの一次資料の照合

照合日: 2026-12-01（日本時間22〜23時台）。対象候補は `5beeec48237a76ea28af6f566c295c8745fdfbb5` である。外部の参照は公式リポジトリ、公式の告知・リリースノート、CVE Program の公式記録に限った。リンクの内容はこの時点の閲覧結果であり、取得できなかった範囲を下に残す。

## 固定版と四機の実行版

手元で勧告を照合し、別機三台で候補 C と木の ID を確かめて各コマンドを実行した。別機の採取日時は 2026-12-01 23:08:54 JST である。[手元の版照会](local-tool-versions.json)、[別機三台の版照会](remote-tool-versions.json)

| 対象 | 候補の固定 | m4macmini・m1macmini | intelmacmini・mpgz690edgew |
|---|---|---|---|
| Rust | 1.98.1 | 1.98.1、`48a229cea`、aarch64-apple-darwin | 1.98.1、`48a229cea`、x86_64-unknown-linux-gnu |
| Cargo | Rust に付属 | 1.98.1、`797e8a9bc` | 1.98.1、`797e8a9bc` |
| Lean | v4.34.1 | 4.34.1、`5045d0056` | 4.34.1、`5045d0056` |
| elan | 固定なし | 4.2.4、`227caca13` | 4.4.0、`3cc76985a` |

## Rust と Cargo

[Rust の公開勧告一覧](https://github.com/rust-lang/rust/security/advisories)は6件、[Cargo の公開勧告一覧](https://github.com/rust-lang/cargo/security/advisories)は7件であり、改造の開始時の記録から一覧の件数と最新の ID に差はなかった。

Rust の最新の [GHSA-rv9c-3mvf-cw9h](https://github.com/rust-lang/rust/security/advisories/GHSA-rv9c-3mvf-cw9h) は Cygwin のパス区切りの検出に関するもので、影響範囲は 1.87.0 以上1.89.0未満、修正版は1.89.0である。候補の1.98.1はこの範囲外である。

Cargo の最新の [GHSA-p688-r7jv-fm6f](https://github.com/rust-lang/cargo/security/advisories/GHSA-p688-r7jv-fm6f) と [GHSA-jq42-7mfv-hm57](https://github.com/rust-lang/cargo/security/advisories/GHSA-jq42-7mfv-hm57) は、第三者レジストリ間の資格情報とキャッシュの分離に関するものである。上流の crate 版の影響範囲は0.97.0未満、修正版は0.97.0である。両勧告本文はRust1.96.0同梱のCargoで修正すると説明しており、改造開始時と同じく、手元の Cargo 1.98.1 は修正を含む版として扱う。別機三台とも同じ版を使用した。

[Rust の公式告知](https://blog.rust-lang.org/)は2026-11-27の1.100.1まで確認した。開始時の2026-10-26より後の新しい告知は、1.100.1、nightly の並列 frontend、1.100.0、GSoC の結果、rustup 1.29.3である。[1.100.1 の本文](https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/)は Iterator 実装の推論の回帰を修正する説明であった。[1.100.0 の本文](https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/)には Cargo のキャッシュ構成変更などがあるが、閲覧範囲で1.98.1を対象とする新しい勧告を見つけなかった。すべての告知の個別本文や全修正の依存を評価した結果ではない。

## Lean

[Lean の公開勧告一覧](https://github.com/leanprover/lean4/security/advisories)には公開勧告がない。一覧だけで無影響とは判定せず、次の個別記録も確認した。

| 記録 | 影響範囲・修正の根拠 | v4.34.1 への評価 |
|---|---|---|
| CVE-2026-72844 | [CVE Program のJSON](https://raw.githubusercontent.com/CVEProject/cvelistV5/main/cves/2026/72xxx/CVE-2026-72844.json)は4.32.2未満と4.33.0-rc1を影響ありとし、4.32.2を修正済みとする。構造体の射影と入れ子の帰納型の検査が対象。[公式の修正コミット](https://github.com/leanprover/lean4/commit/a39eab69e1eee9ad38f4efe507907b1026a77808)を取得した | 公表された版の範囲外。今回、修正コミットの祖先判定は実行していない |
| CVE-2026-72711 | [CVE Program のJSON](https://raw.githubusercontent.com/CVEProject/cvelistV5/main/cves/2026/72xxx/CVE-2026-72711.json)は4.32.2未満を影響ありとする。opaque 宣言の自由変数の検査が対象。[公式の修正PR](https://github.com/leanprover/lean4/pull/14498)を取得した | 公表された版の範囲外。今回、修正コミットの祖先判定は実行していない |
| runtime の参照カウント | [4.35.0 のリリースノート](https://lean-lang.org/doc/reference/latest/releases/v4.35.0/)は #15241・#15289・#15288 の修正を4.34.1にも移植したと明記する。極端に大きな入力と、スレッド間で共有するオブジェクトが対象 | 固定版4.34.1に修正を含むことを公式記録から確認 |
| kernel の count/index の32bit切り詰め | [4.37.0-rc1 のリリースノート](https://lean-lang.org/doc/reference/latest/releases/v4.37.0/)と[公式PR #16279](https://github.com/leanprover/lean4/pull/16279)。kernel の整数欄の切り詰めを修正した（2026-11-05取り込み） | 新規に確認した未評価の修正。固定版への影響範囲と、この形式化で使う経路への影響は未確認。CVEや公開勧告の新規検出としては数えない |

[リリース一覧](https://github.com/leanprover/lean4/releases)の安定版は4.36.0、候補版は4.37.0-rc1であった。[4.36.0 の本文](https://lean-lang.org/doc/reference/latest/releases/v4.36.0/)も確認した。kernel が拒否する生成証明の修正と、kernel が不正な宣言を受理する修正は区別する。#16279から、現在の証明結果が不正であるとは判断していない。対応の要否は次の改造の最初の照合で判断する。

## elan

[elan の公開勧告一覧](https://github.com/leanprover/elan/security/advisories)には公開勧告がない。[4.2.4 のリリース](https://github.com/leanprover/elan/releases/tag/v4.2.4)のcommitは`227caca`であり、手元の版と対応した。[リリース一覧](https://github.com/leanprover/elan/releases)は4.5.0（2026-11-30）、4.4.0、4.3.0、4.2.4を示す。Linux 二台の実行版のコミットは [elan 4.4.0 のタグ](https://github.com/leanprover/elan/releases/tag/v4.4.0)に一致する。4.2.4から4.5.0までのcompareとcommitsのページは取得不能であり、変更全体の勧告との対応を照合済みとはしない。

## 取得不能と範囲の限界

- cve.org の個別ページは JavaScript を必要とするため本文を取得できなかった。cveawg.mitre.org APIも取得不能であった。両 CVE の本文は、代わりに取得できた公式CVEProject/cvelistV5のJSONを根拠とした。
- elan の版間の変更全体、elan 自身の Rust 依存、fuzz と Miri が使う nightly、Rust告知の全個別本文は未照合である。
- 勧告や未確認を新たな受け入れ停止条件にしない。2026-11-30の依存更新を次へ引き継ぐ判断を保つ。#16279の対応の要否は今回判断されていない。
