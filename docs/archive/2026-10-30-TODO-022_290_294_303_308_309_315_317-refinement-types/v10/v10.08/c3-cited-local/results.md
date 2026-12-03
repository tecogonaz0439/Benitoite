# C3で引用するC2の手元検査とshort

2026-12-02。C3 `b34f502269fa717c98150c05cc792f2a10e42012` / tree `498a7086df56c14e50801f92925781d4a398b79f` について、C2 `402196448c447c2a952fa4c4cf8ba919f45cec18` で実施した許諾・二lockの勧告、四ツールの確認、およびshortを引用する。C3で新しく実行・取得・測定した記録ではない。実CLI、形式化の全比較、C3本番、候補の受入は範囲外である。

| 対象 | C2の原結果 | 今回の引用判定 |
|---|---|---|
| changeのworkspace許諾 | 名指しlicenses単位・終了0。fuzz許諾は対象外 | 入力と設定・実行器不変のため引用可 |
| changeの二lock勧告 | workspace12件、fuzz11件。生cargo-deny各終了1、表示単位0 | 同日の固定DBと同じ入力について引用可 |
| releaseの二lock勧告 | workspace12件、fuzz11件。生cargo-deny各終了1、表示単位0 | changeとは別の原実行として引用可 |
| Rust/Cargo/Lean/elan | C2実版1.98.1/1.98.1/4.34.1/4.2.4、公式16本文とC1の11本文引用 | 保存済み版・資料の評価を限定して引用可。C3各機の実版の新観測ではない |
| short | B0対C2、94ケース、各版5標本、92達成/1退行疑い/1判定不能 | C2の実測として引用可。C3の標本やバイナリSHAとはしない |

[入力同一性](input-identity.json) は、C2/C3の固定blob、実行時12入力の前後、Rust crateと形式化と測定器の木、生成器20ファイル・probeの原指紋、および保存した全実入力と回収索引の再読を記録する。C3の手元HEADと清浄性も確認した。C2→C3の文書・測定資料以外の変更は監視修正の `scripts/check/formal_plan.py` だけであり、今回引用する名指し二単位とshortから起動されない。C3で必要な形式化の検査をこの引用で省略していない。

07-03の「Recording and citing results」の五欄は [検査の引用票](check-citations.json) と [shortの引用票](short-citation.json) にある。基準はB0 `80e8127a4f7edff946529153b2002666cc35edc1`、実行した候補はC2、引用先はC3である。コマンド・構成・対象件数・除外・終了状態・時間・制限、根拠・後続差分・適否確認担当・日付、初回失敗と修正を分けた。

依存の原票は [C2の許諾・勧告資料](../../../advisories/v10/c2-local/README.md)、[change](../../../advisories/v10/c2-local/change/summary.json)、[release](../../../advisories/v10/c2-local/release/summary.json) を参照する。RustSec DBは同日取得した `8b46c1ad6c00f8bf237b4b12a64652364eb3b2e8` であり、今回更新したDBによる再照合ではない。検出0件・解消済み・未検査構成への無影響には読み替えない。初回fuzz未照合も元資料に残り、再実行の最終二水準だけを採用する。

[四ツールの引用票](toolchain-citation.json) は、C2で得た実版、公式取得日時・URL・本文指紋、影響評価と未照合範囲を保持する。Lean #16279、elanの全依存・全変更、fuzz/Miri nightly、残るRust/Cargoの全個別本文、各C3ホストの実版接続は未確認の範囲を区別する。C1上流11本文はC2の新規取得へも読み替えない。既存の更新を次改造へ送る判断を引用し、新しい版判断はしない。

shortの原票は [C2の測定記録](../../../../../tools/bench/results/2026-12-02-40219644-v10-c2-vs-start/results.md)、[実行条件と限界](../c2-short.md)、[実体の来歴](../../../../../tools/bench/results/2026-12-02-40219644-v10-c2-vs-start/binary-provenance.json) を参照する。Intel i3-8100B、4論理CPU、Linux、Rust/Cargo1.98.1、Python3.15.2、direct IO、CARGO_BUILD_JOBS=3、CARGO_INCREMENTAL=0でのC2実測である。quick704秒・estimate0秒・short84秒を区別し、quickを正式5標本に加えていない。188状態の出力照合には意図した終了2の16状態を含む。resources=none/alloc=false、RSS/allocの追加実測はない。

既知Range256はC2回のB0比+56.8%であり、既存課題への引継ぎと公開準備続行の判断を維持する。C3との新しい性能差を推定しない。C3でのbuild info・版表示・配布物・実CLI・形式化の検査と設計者の最終受入は別の原記録が必要である。
