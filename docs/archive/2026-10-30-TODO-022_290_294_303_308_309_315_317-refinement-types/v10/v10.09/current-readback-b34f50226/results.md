# C3 全比較の現在側の独立読解

C3 の現在側について、正式 close・局所対照・report・独立 S10 の原結果を読み、追加で必要な原実体へ戻って照合した。現在側の必要証拠に欠落・未承認差はない。旧左右の全差、子の OS と監視、最終の独立レビューは別記録へ結ぶため、本書だけで V10.09／V10.10 の受け入れを認定しない。

対象は `b34f502269fa717c98150c05cc792f2a10e42012`、木 `498a7086df56c14e50801f92925781d4a398b79f`、run `f-final-c3-20261202` である。実計画の SHA-256 は `ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f`、本番の親署名原票は `e4946094b07a4ce16de725e6e4d39e2b304804e33d5ef16c25e88f58b595c676` である。設計者の選択は全件を一回実施し、異常時は停止して調べること、再試行は `none` であった。

## 固定期待と採用の全件

[事前期待](expectations.json)は、結果到着前の実 prepare と C3 の Git 原本から固定した。旧候補の成功を採らず、結果から期待を作り直していない。三機の pilot は同じ C3・構成・入力の比較を各一回だけ本番へ採用した。

| 母数 | 結果 |
|---|---:|
| 計画 unit | 149＝比較 139＋build ID 10 |
| 機械別 build 実体 | 18＝中央 10＋M1 4＋Intel 4 |
| 合成で採った原 part | 157＝比較 139＋機械別 build 18 |
| 各原 part の試行 | 初回一件が採用一件。再試行 0、再利用台帳は空 |
| worker の比較 | 138＝main／parallel／serial 135＋採用済み pilot 3 |
| 合成前の追加比較 | named-final 1。合計 139 |
| 表層 | 68 部分、golden 951＋random 1,000＝1,951 入力 |
| named-final の固定目録 | 1,951 入力、74,127 定義、22,535 coverage |

157 原 part の SHA・配置・実機・入力順・四欄の行キー・固定差の全欄・件数を照合した。初回と採用の指紋、機械別ツールの指紋も一致した。管理観測 289 回×三機＝867 原票を全件再ハッシュし、全終了と割当を照合した。公開には全指紋索引と最初・最後の六観測を残した。

三 manifest は脱糖 186,763・網羅性 63・区間 16,074、計 202,900 参照である。計画の 2,919 入力参照と結果の 199,981 出力参照から全区画の内容を再構成して一致した。元の `verify --final` は全原実体を検証して終了 0 であった。本独立読解と公開版は、その全実体を一律に複写・再ハッシュしたものではない。下記の主張に必要な原結果・原実体を選び、内容を読んだ範囲を分けている。

## 実行終端と資源

| 機械・段 | 比較部分 | 開始→終了（UTC、2026-12-02） | 経過秒 | 終了 |
|---|---:|---|---:|---:|
| M1 main | 9 | 11:11:13.645632→11:45:29.817207 | 2,056.197 | 0 |
| Intel main | 9 | 11:11:14.203307→12:02:00.096049 | 3,045.893 | 0 |
| 中央 parallel | 100 | 11:11:14.047717→12:25:45.324504 | 4,471.277 | 0 |
| 中央 serial | 17 | 12:25:45.350868→12:52:33.411841 | 1,608.061 | 0 |
| 中央 named-final | 1 | 12:56:44.712118→13:10:49.688074 | 844.976 | 0 |
| 中央 merge --final | ― | 13:10:49.713701→13:50:14.217564 | 2,364.504 | 0 |
| 中央 verify --final | ― | 13:50:14.242500→14:08:55.893022 | 1,121.650 | 0 |

全 157 part の Lean 引数は `-M 12288`、toolchain は `leanprover/lean4:v4.34.1` と一致した。外側の RSS は `getrusage(RUSAGE_CHILDREN).ru_maxrss` による記録であり、同時実行したプロセスの常駐量の和ではない。cgroup の scope 値とは別欄である。

| 対象 | RSS（bytesへ換算） | scope peak（B） | scope max／swap max（B） | RSS の原単位 |
|---|---:|---:|---|---|
| M1 main | 8,392,146,944 | 未取得 | memory はキー不在、status は null | bytes |
| Intel main | 6,369,902,592 | 未取得 | memory はキー不在、status は null | KiB |
| 中央 parallel | 27,956,854,784 | 40,699,289,600 | 68,719,476,736／0 | KiB |
| 中央 serial | 8,271,851,520 | 21,061,849,088 | 同上 | KiB |
| 中央 named-final | 11,612,082,176 | 13,038,768,128 | 同上 | KiB |
| 中央 merge | 16,965,890,048 | 56,504,954,880 | 同上 | KiB |
| 中央 verify | 16,840,904,704 | 20,296,962,048 | 同上 | KiB |

part 内の子監視による最大値は外側の値と分ける。M1 の 14 part は全件に値があり最大 364,658,688 B、Intel は四つの build が null で残る十比較の最大は 429,297,664 B、中央の 129 part は全件 null であった。中央の null を 0 や外側 scope の値に補っていない。part 内の `memoryLimitBytes` は中央が 10 GiB の 43 件・8 GiB の 54 件・null の 32 件、両 mini は各 8 GiB の十比較・null の四 build であった。この値、Lean の `-M`、外側 scope の制約を区分する。子の OS 終了と監視の全件の結論は [OS・監視の独立記録](../c3-os-outcomes/README.md)に委ねる。

## 固定行、製品倍率と証明交換

合成の行分類は matched 53,399、expectedRejection 1、notComparable 24、excluded 499 である。mismatched／notReached／preparationFailed は各 0。両側一致の accepted は 53,399、rejected は特別な E0519 の一件であり、Rust の固定拒否 499 を両側一致の rejected に加えていない。

全表層 1,951 入力の scope と原交換三種、初期／最終 strict 報告、倍率 1 の production、batch 原行を結合した。Rust 固定除外 499、固定標準カタログの対象外 24 を分け、比較する 1,428 入力の production と最終の証明交換を確認した。batch の matched は golden 1,193、random 50,778 で固定目録と一致した。

| 比較時点 | 両方受理 | 比較だけ受理 | 製品だけ受理 | 両方未受理 |
|---|---:|---:|---:|---:|
| 初期 strict 対 製品倍率 1 | 1,407 | 0 | 0 | 21 |
| 再検査終端 対 製品倍率 1 | 1,407 | 21 | 0 | 0 |

53,399 proofRuns が指す最終原報告は 2,856 実体である。全終端を読み、used 4,140・unused 2,278・undetermined 0・拒否証明書 0 と part の評価を照合した。製品上限超過は、事前固定の `json-wasm-same`、`todo-handler`、`function-proof-steps-accepted.bnt`、`method-proof-steps-owned.bnt`、`method-proof-steps-project` の五入力・56 照会である。

`comparisonLimitExceeded` の四照会は `json-wasm-same` の原報告に残る。採用候補と同じ候補値だが、発行時の義務は全件 `branchFact` であった。原応答は証明書なし・actions 空、usedOperations＝comparisonLimit＝1,000,000、理由 `comparisonStepsExhausted` である。既存規則の optional 義務の停止に該当し、最終 strict は受理、assessment は complete である。非採用候補の停止と説明せず、未承認の不一致や本番 part の再試行にも数えない。

## 通常、名前付き、独立交換と既存の境界

通常脱糖の比較定義は golden 1,307・random 72,778、非 Top は 127。表層 batch の非 Top も 127 である。独立した named 十入力は固定 62 定義・52 表層検査・coverage 9、`named-declarations` の元 bind 型の `tree[data]` と非 Top 17 を元交換から照合した。通常と独立交換の非 Top を合算しない。

通常の builtinCheck は 1,428 入力・85,531 primitive 行であり、未変換・欠落・型クラス除外・summary 不一致・非収束は 0 だった。`File.closeReader`／`File.closeWriter` の State を pure として表す既存の境界は原報告のまま保持する。programCoverageDiff の実比較は 1,927 入力・22,522 項目であり、named-final の全固定目録 22,535 との差 13 項目はカタログ対象外の 24 入力側である。

通常の外部正例 33 入力、独立 named、元定義と区間の別本体を確認した。区間は 18 入力＝検査成功 17＋予定された invalid 一入力、固定除外は三定義・四本体である。外部を含む 11 根定義から 14 本体の型付き資料・別本体の観測を照合した。手書き交換の二つの guard も C3 原本と終了票へ結んだ。外部型／外部関数を理由とする旧除外は各 0 であり、固定カタログの対象外とは区分する。

非表層の原 stdout 69 件・99,851 B・861 行を読み、原指紋と構造化された件数・キーを保存した。六入口、区間 identity／manifest／range／VM、証明の負例、資源の三 trace／15 行と 23 変異拒否等を含む。公理監査は全 208,804 constants の記録で project axioms が空、CertificateScan の 2,561 宣言も予期しない公理・sorryAx はなかった。

固定対照には、plain 脱糖の五 matched＋消去差一件、名指しの E0711／leanStringPrecision の二除外、range-budget の補助停止点の旧初稿 6→訂正値 4 の保持、内部 fuel 探索が含まれる。range-source の拒否対照は Required の独立期待照合二件・同一入力直接比較 0、Rust 拒否／Lean 受理一件を区分する。全入力・全理由の同一性へ拡張していない。負例の期待非 0、証明交換のラウンド、内部探索と、本番 part の初回・再試行は別の母数である。

## 独立 S10、C16 と E0519

独立期待は 1,951 入力、52,014 宣言（通常関数 41,990・実装メソッド 10,024）である。継承の出どころは既定 52,002、入口 package 6、関数属性 4、依存 package 2 であり、属性・読んだ設定・既定値の規則へ戻って確認した。

原 S10 結果は whole-budget を加えた 1,952 行である。全期待と全結果を一対一に結び、bundle 観測 52,014 本体、割当済みの原交換 51,972 本体と所有者・属性・継承値、10,703 user 照会 context の位置・候補・入力条件・製品上限・比較上限を照合した。照会がない 49,501 本体も本体の照合へ含めた。欠落・重複・所有者不明・値の差・Lean 未完は各 0 である。

カタログ対象外 24 入力の 42 宣言は、元の S10 `bundleBodies` 観測を独立期待へ結んだ。計画上存在しない worker 個別交換を補っていない。独立 Rust 入口の `preparationFailed` 三件は固定の NoMainFile（`modules/c11-no-main`、`test/check_error`、`test/directory`）であり、正式 part の準備失敗 0 とは分ける。通常 C16 499 行と whole-budget 一行を合わせて 500 行、未結合は 0 である。

whole-budget の Rust 主位置は元 UTF-8 の `[1429447,1429464)`、文字列 `Scope.pathInValue` である。元定義 `.sample` を両 corpus の `fn:43` へ、`surfacePreorder=82481` へ結び、`headPreorder=82482` と区別した。両 corpus は各二本体を独立期待と照合した。legacy の wholeOperations 49,159・停止なし、At の 65,536・whole operations 停止が一致し、Lean の `budgetExceeded`・終了 1 が固定期待と一致した。

## 義務行と受け渡し

[obligations.json](obligations.json) は固有八義務 O118／O120／O121／O123／O157／O165／O167／O168 と、CLI 引継ぎ三件 O084／O086／O157 を別配列にする。O157 を共用するので ID は十種類である。各行の現在側の根拠と、取りまとめが結合する旧差・OS／監視・既存判断の境界を記録した。

O084 の TODO-250 の今回の例外と主定理の判断は、実行の成功だけで一般化しない。[既存の判断](../../detail.md)・レビュー、[CLI の結果](../../cli-results.md)へ戻って結ぶ。旧左右の意味差と最終の独立読解は [C3 独立レビュー](../../v10.10/c3-independent-review/results.md)、OS と監視は [独立記録](../c3-os-outcomes/README.md)を参照する。

## 原参照、公開形式と実読した範囲

[summary.json](summary.json) と [source-index.json](source-index.json) に結果と全公開索引を置く。[独立読解票の索引](reading/index.json)には、原結果の内容読解、資源、非表層の全 stdout、四照会の停止理由、自己確認の個別結果を保存する。原 bytes／SHA-256、正規化して展開した bytes／SHA-256、gzip member の bytes／SHA-256、tar 全体の bytes／SHA-256 を分けた。ホーム・実機の識別・cgroup は公開版で正規化し、元の part が指す SHA を公開 SHA に書き換えない。tar の論理 member 名と gzip バイトは束化前後で不変である。保存束は辞書順の六 tar、計 312,227,840 B とし、最初の五束は 54.2〜56.0 MiB、最後は 20.4 MiB、最大 58,716,160 B である。全 member を同じ規則で再生成して tar 全体の一致を確認した。

原ハッシュの読取りは 30,648 回、登録した元相対名は 34,057、元内容の SHA 集合は 15,622 である。同じ元内容を複数の相対名・複数の段で参照するので分ける。途中の読解票の `raw_files_rehashed=31516` は相対名登録数の表記だった。最終票ではこれら三母数を分離した。分割後の公開内容の再読は元参照 270,163 件を照合した。原票で数えた 283,026 件との差 12,863 件は、OS 担当へ分けた outcome の出現数である。分割の前後の公開内容読解票は全バイト一致した。元の保管束のサイズ・SHA は [original-archives.json](original-archives.json)、全採用と追加原実体の元相対名は各 phase の `original-reference-index.json.gz` にある。

全出力の中央受領と、本独立読解で手元へ戻した範囲を混同しない。全 202,900 manifest 参照を内容から照合したが、全元実体を公開へ複写してはいない。主張の再読に必要な採用 part・最終報告・scope／production／交換／照会・独立対照・S10 を収録し、全 outcome 本文は OS 担当と共用する。[mini の封印と受領](../mini-handoff-b34f50226/results.md)、[事前検査](../../f-final/preflight-b34f50226/results.md)、[採用 pilot](../../f-final/pilots-b34f50226/results.md)へ相対リンクで結ぶ。

## オフラインの再読

公開索引の全 gzip／tar と原→公開対応を `python3 -B verify-public.py` で確認する。`python3 -B verify-archives.py` は同じ辞書順・PAX 規則で保存束をメモリへ全保持せず再生成し、六 tar の全バイト一致を確認する。公開内容を固定期待へ結び直すには、公開ディレクトリで `python3 -B verify-current.py --public . --out <未作成の出力.json>` を実行する。元の private なパスや元バイトを復元せず、正規化内容と元指紋の連鎖を検査する。製品・正式比較・別機を起動しない。

`artifact_access.py` の `Objects(root,index).get(logical_path)` は、tar と member の集合・gzip SHA・展開後 SHA を検証して内容を返す。原 SHA から読む場合は `source-index.json` の `files[].original.sha256` を引き、`path` を渡す。読後は `close()` する。共有読出し台本は gzip 原バイトを返す `packed()` を追加した 2,230 B／SHA-256 `ff695aa88e4609b16886480c16446a7e62307fb31ca52192c575953358b39ee3` で固定する。追加前の 2,086 B／`b0997bbb92febbf7942e01a2d48630d1a77197e7d130f2e45bcd22689481f255` とコードの指紋は異なる。既存 `get()` の三指紋検査を保持し、共用 236 参照の元・正規化・gzip の指紋は変えていない。これにより全 gzip を個別の Git ファイルにせず、原相対名の索引から個別再読できる。

限定した自己確認は固定行の負例十件、proof 終端の負例五件、S10 所有者／属性／値／照会上限等の負例七件を拒否した。tar は辞書順・mtime／uid／gid が 0・mode 0644 の PAX に固定し、全バイトの再生成一致も確認する。これらの自己確認を本番の成功件数へ足していない。最終の受け入れは、現在側の本記録と他担当の根拠を取りまとめが結合して判断する。
