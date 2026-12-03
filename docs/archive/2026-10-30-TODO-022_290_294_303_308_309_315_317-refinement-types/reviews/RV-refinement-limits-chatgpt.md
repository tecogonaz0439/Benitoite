# 篩型検査器・SMT検証系における探索上限の調査

**調査日：2026年11月21日（日本時間）**  
**主対象：Liquid Haskell、F*、Dafny、Flux**  
**補足対象：Stainless / Inox**

## 0. 結論

ご計画の「含意の条件ごとに、機械の速さに依存しない操作数の予算を与える」という方向は、再現性を重視する設計として合理的です。ただし、**既定値100,000を他処理系の数値から正当化することはできません**。F*の`z3rlimit`、DafnyのRU、展開用のfuel、自作決定手続きのstepsは、それぞれ数えるものと適用範囲が異なります。[F2][F3][D2][D4]

現段階で優先して仕様に加えるとよいのは、次の5点です。これらは調査結果に基づく**本報告の提案**であり、各処理系が共通して採用する仕様という意味ではありません。

1. **予算不足と反例を分ける。** 必須の含意を制限内に示せなかった場合は不受理にしますが、「命題が偽と分かった」とは表示しません。
2. **何に対して100,000なのかを固定する。** 一つの条件を複数の問い合わせに分割した場合、再試行した場合、補助解析を行った場合の課金範囲を定義します。
3. **依存の検査と、依存を使う側の検査を分ける。** 依存パッケージ自身の義務は依存の予算、入口パッケージの義務は入口の予算、と所有関係で決めるのが明確です。
4. **実効値と設定元を診断に出す。** 上限、消費量、条件の位置、パッケージ、設定の出所を記録します。
5. **固定された内部解析上限にも、意味を持たせる。** 健全な近似に退避して続行できる場合と、必要な判定が未完了になる場合を区別します。

関数ごとの数値指定は初版から必須ではありません。ただしF*やDafnyには局所的に予算・展開を調整する手段があり、パッケージ全体の上限を上げずに済む利点があります。将来追加できるよう、義務や定義の識別子を先に用意することを勧めます。[F6][F8][D4]

### 0.1 調査方法と「未確認」の意味

公式手引き、公式リポジトリの設定定義と処理コード、公式回帰テストの期待出力、作者の論文・ブログ・Issue/PRを照合しました。タグやコミットを固定したソースは、実際に本文を取得して確認しています。**本調査では各処理系をビルド・実行する実験は行っていません。** コマンド例は確認した構文から組み立てた指定例であり、実行済みログではありません。

手引きと同じ版の実装が食い違う場合は、その違いを明記して実装側を優先しました。診断を公式テストから引用する場合は「期待出力」と記します。「未確認」は、今回の一次資料では裏付けられなかったという意味であり、その機能があらゆる版・拡張で存在しないという断定ではありません。末尾に版とURLを持つ出典一覧を収録しています。

### 0.2 確認した版

| 処理系 | 調査の基準 | バックエンドなど |
| --- | --- | --- |
| Liquid Haskell | `v0.9.14.1`、コミット`1c2a820d84f58d67eeb25aef9de26043d8cb55d6` | タグが固定するliquid-fixpointは`6712420a2bd55429a8f0fa0e9afd0be1d9be1491`、cabal上の版`0.9.6.3.6`。[L1][L1b] |
| F* | `v2026.11.15`、コミット`b92b0f87ce325a6ed0fd78086390fbaf2fc629a1` | `--z3version`の既定は`5.3.0`。[F1][F2] |
| Dafny | `v4.11.0`、コミット`fcb2042d6d043a2634f0854338c08feeaaaf4ae2` | Boogie `3.5.5`、既定Z3 `4.12.1`。[D1][D3][D25] |
| Flux | `main`のコミット`ac24831e4f3dc570ad991751ff65bea0826ed446`（2026-11-19 UTC） | パッケージの`0.1.0`表記では変更を識別できないためコミットで固定。通常は外部`fixpoint`とZ3/cvc5を使う。[X0][X3][X6] |
| Stainless / Inox（補足） | Stainlessの開発コミット`31d1fb47e62ae6d71631ad45bc67b6011c804205`（2026-11-20 UTC）と、gitlinkのInox `7d887b1c3e5354a8222a1f8c9fb7821f2ae23f8a` | 資源制限の追加は`v0.10.4`公開後。公開サイトの版見出しだけを見てリリース版の機能と解釈しない。[S0][S1][S2] |

これは**対象を再確認できるようにするための版指定**です。すべてを調査時点の最新安定版として揃えた比較ではありません。

## 1. 横断比較

### 1.1 解き手の予算

| 処理系 | 利用者向けの主な指定 | 単位・既定値 | 予算を与える範囲 |
| --- | --- | --- | --- |
| Liquid Haskell | `--smttimeout=N` | ミリ秒。既定は未設定。確認した実装ではZ3/Z3memに適用 | 個々のSMT問い合わせ。関数やモジュールの合計ではない。[L2][L3] |
| F* | `--z3rlimit N`、`--z3rlimit_factor N` | 既定`5`と`1`。既定Z3に渡す資源数は`5 × 1 × 500,000 = 2,500,000` | 個々の末端の証明義務の各試行。fuelを変えた再試行は別の割当。[F2][F3] |
| Dafny新CLI | `--verification-time-limit N`、`--resource-limit N` | 既定`30`秒、`0` RU。各`0`はそれぞれ制限なし | assertion batchごと。分割方法によって一つの定義に使える合計が変わる。[D2][D5] |
| Flux通常バックエンド | `-Ffixpoint-timeout=N` | 秒。既定は無指定・上限なし | 外部Fixpointタスクの待機。内部に複数のSMT問い合わせを含み得る。[X3][X6] |
| Stainless開発版 | `--timeout=t`、`--z3-rlimit=n`、`--cvc5-rlimit=n` | 秒の上限と、100万資源単位刻みの上限を別指定。未指定時は上限を追加しない | timeoutは一つのVCを解く試行、資源制限は個々のソルバ問い合わせ。細かな既定表記は第6節参照。[S3][S4][S5] |

**数値は横に比べられません。** 例えば自作処理系の100,000 stepsがF*の既定2,500,000 Z3資源単位の25分の1の作業を表す、という関係はありません。

### 1.2 展開用の制限と局所指定

| 処理系 | 展開に関する主な機構 | 局所的な数値変更 |
| --- | --- | --- |
| Liquid Haskell | PLEの`--fuel`は既定無制限。`--max-case-expand`は既定2 | モジュールpragmaは確認。定義ごとの数値変更・push/popは未確認。`--ple-local`は適用対象の選択。[L2][L4][L5][L8] |
| F* | 関数展開fuelは初期2・最大8、帰納型の逆転用ifuelは初期1・最大2 | `#push-options`／`#pop-options`、定義の`check_with`機構。[F2][F6][F8] |
| Dafny | `{:fuel}`は既定1,2。`opaque`／`reveal`、VC分割設定もある | `{:resource_limit}`、`{:timeLimit}`、fuel属性で定義・スコープ単位に調整。[D4][D17] |
| Flux | 定義の`hide`／`reveal`。仕様関数の循環定義は不可 | timeoutを局所`opts`へ指定する機構は対象ソースで確認できない。[X4][X5] |
| Stainless開発版 | `--unroll-bound`は既定`-1`、無制限 | 関数ごとの数値予算注釈は未確認。[S6] |

## 2. Liquid Haskell

### 2.1 SMTの時間上限

正確なLH側の綴りは**`--smttimeout=INT`**です。`--smt-timeout`ではありません。単位はミリ秒、設定の初期値は`Nothing`です。LHからliquid-fixpointに渡され、確認したliquid-fixpointはZ3/Z3memに`(set-option :timeout N)`を送ります。他のソルバにも同じ上限が効くとは確認できません。[L2][L2b][L3][L3b][L6c]

問い合わせは、最後の含意判定だけでなく、qualifier候補やPLEのガードの確認でも生じます。したがって5,000ミリ秒を指定しても、関数やファイル全体を5秒に抑えるという意味ではありません。LHの公開設定としてのSMT資源数・手数の制限は**未確認**です。[L3]

指定例：

```haskell
{-@ LIQUID "--smttimeout=5000" @-}
```

```sh
ghc -fplugin=LiquidHaskell -fplugin-opt=LiquidHaskell:--smttimeout=5000 Example.hs
```

Cabalの`ghc-options`にも同じplugin optionを記述できます。単体の下位`fixpoint`にあるオプションの表記を、LH前面の表記と取り違えないことが必要です。[L2][L8]

### 2.2 PLEと場合分け

**`--fuel=INT`**はPLE（Proof by Logical Evaluation）の展開カウントを制限します。既定は`Nothing`、すなわち無制限です。実装は関数記号をキーにカウントを持つため、「共通の数値上限を関数記号ごとに適用する」という意味です。利用者が各関数へ別々の数値を注釈できるという意味ではありません。[L2b][L4]

これは再帰深さやSMT推論の総手数そのものではありません。また、実装の境界判定はカウントと指定値の`<=`比較で、加算は展開後に行われます。「指定Nなら、すべての状況で厳密にN回だけ展開」とする契約までは裏付けられません。`--ple-fuel`という綴りは対象版では**未確認**です。[L4]

**`--max-case-expand=INT`**はDEFAULT分岐を展開するネスト深さで、既定は**2**です。SMT探索のすべての場合分けを数えるものではありません。残るconstructorが一つだけのときには、深さ制限によらず展開する例外もあります。[L2][L5]

`--ple-local`と`automatic-instances f`は、PLEを適用する証明関数を選ぶ手段です。数値予算の局所指定とは区別してください。包括的な書き換え回数上限は**未確認**です。[L8]

### 2.3 適用範囲・優先順・依存

対象ソースのスカラー設定は、**モジュールpragma ＞ CLI／plugin option ＞ `LIQUIDHASKELL_OPTS` ＞ 既定値**の順になります。環境設定を基に引数を読み、その結果にモジュールのpragmaを適用するためです。リストの結合やすべてのbooleanの取消しまで一律にこの説明が当てはまる、という主張ではありません。[L2]

pragmaはモジュール全体から収集されます。F*のように記述位置で設定をpush/popする機構、`smtTimeout`やfuelを一つの定義だけ変更する注釈は**未確認**です。[L2][L6]

依存モジュールについては、GHCの`.hi`に含まれる`LiquidLib`／`LiftedSpec`の注釈を読みます。**importのたびに依存ソースを呼出元の予算で再検証する方式ではありません。** 依存をビルドし直すときの設定と、依存の反映された関数を呼出元のPLEで展開するときの設定は別です。後者には現在のモジュールの設定が使われます。依存ごとのpackage設定だけで予算を隔離する方針は確認できません。[L6][L6b][L6c]

### 2.4 上限到達時の扱い

SMTの`unknown`は証明成功にはなりません。ただし、補助問い合わせが一回`unknown`になっただけで即座に全体を失敗させるとは限りません。最終的に必要な制約を示せなければ`Unsafe`となります。`Unsafe`という名称を、常に反例が見つかったという意味で読んではいけません。[L3][L4b]

確認した利用者向けの短い診断例は`LIQUID: UNSAFE`、`Liquid Type Mismatch`です。SMTログには`; SMT Says: Unknown`を出す経路があります。タイムアウト理由を必ず専用の利用者診断にする仕組みは**未確認**です。[L2][L3][L11]

PLEのfuelに達すると該当する展開を行わず、得られた事実で後続の含意判定を続けます。caseの深さ制限も原則DEFAULT分岐を残して続行し、既定値のときは未展開の警告と`--max-case-expand`の案内を出す経路があります。**展開上限への到達自体と、最終的な型検査失敗は同一ではありません。** [L4][L5]

### 2.5 再現性

`--savequery`（既定false）は、Horn制約の`.fq`／`.bfq`、SMTコマンドと応答コメントの`.smt2`などを保存します。liquid-fixpointには`.fq`／`.bfq`を読み直して解く処理があります。ただし、記録からすべての設定が自動復元されるという契約は**未確認**です。[L2][L7][L7b]

LH利用者向けの乱数seed設定、機械非依存のSMT資源制限、検証結果を完全に再現する契約は**未確認**です。保存した問い合わせと併せて、LH・liquid-fixpoint・SMTソルバの版、オプション、入力の順序も保存することを勧めます。対象版では並列数`--cores`の既定は1です。[L2][L3][L10]

### 2.6 作者の設計議論

POPL 2018の論文 *Refinement Reflection: Complete Verification with SMT* は、fuelで展開を切ると不完全になり、利用者が必要な深さを判断しにくい点を論じ、PLEを提案しています。ただし停止性の定理にはtransparencyなどの前提があります。任意の入力・実装で実用時間内の終了を無条件に保証する主張ではありません。[L9]

また、2025年のIssue #2562／PR #2564では、測定された性能と予測のしにくさを理由に`cores=1`を既定にしつつ、特定用途や将来の改善のため変更オプションを残す議論が確認できます。これは既定を測定で選び、必要な例外を残す実例です。timeout未設定、fuel無制限、case深さ2という各選択の定量的な決定根拠は**未確認**です。[L10][L10b]

## 3. F*

### 3.1 資源上限と追加の時間上限

| オプション | 既定値 | 意味 |
| --- | --- | --- |
| `--z3rlimit N` | `5` | F*側の資源単位。秒ではない |
| `--z3rlimit_factor N` | `1` | 資源上限の倍率 |
| `--z3version V` | `5.3.0` | 使用するZ3の版 |
| `--z3seed N` | `0` | Z3のSMT乱数seed |

これらは対象タグのオプション定義で確認しました。[F2]

Z3が4.12.3以上の場合、渡す資源上限は**`500000 × z3rlimit × z3rlimit_factor`**で、最終値を`4294967295`に飽和させます。古いZ3への換算係数は`544656`です。既定構成は2,500,000資源単位になります。各末端の証明義務の`check-sat`直前に設定し、終了後は0に戻すため、一つの定義やF*全体の合計予算ではありません。[F3]

`--z3rlimit 0`は、helpの引数名が`positive_integer`である一方、対象実装では受理され、Z3の`rlimit=0`、すなわち資源制限なしになります。これはソースで確認した挙動であり、helpが0を明示的に推奨するという意味ではありません。[F2][F3][Z1][Z2]

時間の上限も、Z3設定を渡す機構を使って追加できます。[F4][F12][Z3][Z4]

```sh
fstar.exe --z3rlimit 10 --z3cliopt 'timeout=1000' Example.fst
```

ここで`1000`は**各check-satのミリ秒**です。`--z3smtopt '(set-option :timeout 1000)'`も対応する指定です。追加してもF*の資源制限は有効で、どちらかが先に働き得ます。Z3側のtimeout既定は無制限扱いの`4294967295`で、0も無制限扱いです。F*独自の専用`--timeout`は**未確認**です。[F4][Z1][Z3][Z4][Z5]

なお、Z3の`-T:10`は秒による**プロセス全体**の制限です。上記の問い合わせ単位のtimeoutと同じ意味ではありません。[Z6]

### 3.2 fuel・ifuelと再試行

| 指定 | 既定 | 対象 |
| --- | --- | --- |
| `--initial_fuel N` | `2` | 再帰関数の展開深さの初期値 |
| `--max_fuel N` | `8` | 同じ深さの最大値 |
| `--initial_ifuel N` | `1` | 帰納データ型の型付け事実を逆転して利用する深さの初期値 |
| `--max_ifuel N` | `2` | 同じ深さの最大値 |
| `--fuel N`／`--fuel N,M` | 独立の既定値なし | 初期・最大をN、またはNとMに設定する略記 |
| `--ifuel N`／`--ifuel N,M` | 独立の既定値なし | ifuelについて同様の略記 |

既定の再試行列は`(fuel, ifuel) = (2,1), (2,2), (4,2), (8,2)`です。前の試行で証明できた義務は除き、残りを再試行します。各試行に資源予算が再び与えられるので、一つの義務に消費する合計を`z3rlimit`だけでは表せません。[F2][F3]

ifuelは、例えば「この値がlistである」という事実からnil／consなどの構造を取り出す際の深さです。フロントエンド全体の正規化回数、すべての場合分けの総数、すべての書き換えの回数を制限する値ではありません。そうした包括的な公開上限は**未確認**です。[F9]

### 3.3 局所指定と依存

一つの定義だけ上限を変えて元へ戻す、明確な手段があります。[F6]

```fstar
#push-options "--z3rlimit 20 --fuel 4 --ifuel 1"

// この範囲に検証したい定義を置く

#pop-options
```

`#set-options`はその後の設定を変更し、`#reset-options`はCLI解析後の設定へ戻します。したがって、**CLIが常にファイル内指定より強いという規則ではありません**。`check_with`で一つの宣言へ検査設定を適用し、終了後に復元する実装も確認できます。[F6][F8]

`--z3cliopt`／`--z3smtopt`もpragmaから変更できます。SMT設定の変更を検出してソルバを再起動する処理があるため、単にF*側の値だけ戻してソルバ側へ古い値が残る構造ではありません。ただし専用のpackage設定ファイルとパッケージ間継承規則は**未確認**です。[F2][F3]

依存については、**読み込みと本検証を区別する必要があります**。CLIの検証対象に含まれないモジュールは原則laxな検査の経路に入り、有効な`.checked`を利用するときは証明を再実行しません。依存自身を検証対象にした実行では、その呼出しのCLIが基線となり、そのファイルのpragmaが変更します。モジュール処理後はCLI設定へ復元します。「依存パッケージは必ず自身のpackage予算で再検証する」というご計画と同じ仕様ではありません。[F2][F7][F8]

### 3.4 上限超過・診断・例外

通常の`unknown`、timeout、資源不足で残った義務は`Error_Z3SolverError`になり、証明成功として受理しません。確認した短い診断例は次のとおりです。[F3]

> The SMT query timed out, you might want to increase the rlimit

この文面は資源不足や`canceled`もまとめて表す経路があるため、必ずしも時計の制限が満了したことを意味しません。fuel不足も常に専用の「燃料切れ」診断になるわけではありません。[F3]

**明示的な例外は`--proof_recovery`**です。既定false、CLIだけで指定でき、通常失敗後に最終fuel設定で予算を×2、×4、×8、ソルバ再起動後×8の順に試します。実際に証明できた場合に限り`Warning_ProofRecovery`付きで成功します。未証明のまま警告だけで通す機能ではありません。helpの「3回増量」は、実装では増量3段階に再起動後の追加試行がある、と読む必要があります。[F2][F3]

### 3.5 再現性と現行版の変更

`--log_queries`、`--log_failing_queries`、`--query_stats`はいずれも既定falseです。既定で有効な`keep_query_captions`を維持した場合、SMT2ログにはF*版・コミット・Z3版が記録されます。統計では使用資源、fuel、ifuelなどを確認できます。公式教材にはSMT2をZ3へ直接渡して調べる方法もあります。[F2][F3][F4][F9][F12]

`--z3refresh`は既定falseで、ソルバの履歴への依存を減らす再起動手段です。対象実装の再起動位置は問い合わせのラウンド開始であり、各末端のcheck-sat直前に必ず別プロセスを作る、とは限りません。`#restart-solver`もあります。`--quake N/M`は複数回の成否を調べて証明の不安定さを検出する機能です。[F2][F3][F6]

**対象版では旧`.hints`関連のオプションと`--split_queries`が削除済みです。** 旧教材にある`--record_hints`／`--use_hints`を、そのまま現行の再現性対策として勧めるべきではありません。現行の末端義務ごとの検証、失敗だけの再試行、SMT2保存と区別してください。[F5]

### 3.6 作者の設計議論

ソースコメントは、資源と時間の対応は粗いものであることを前提に、換算係数を旧`544656`から読みやすい`500000`へ変更した経緯を説明します。`z3rlimit`を秒と同一視しないための直接的な根拠になります。[F3]

公式教材は、fuelを増やすと探索空間が大きくなるため、時間を要する証明では証明の構成自体も見直すよう勧めています。変更履歴は、末端義務を個別に解く方式による診断の改善と、兄弟義務に現れる項へ偶然依存していた証明への影響、unsat core生成の費用などを理由とするhintsの削除を説明しています。[F5][F9]

一方、`z3rlimit=5`、fuelの2／8、ifuelの1／2をどの統計から最適値として選んだか、という定量的な選定根拠は**未確認**です。

## 4. Dafny

### 4.1 時間・資源上限と単位変更

| 正確な指定 | 単位・既定値・適用 |
| --- | --- |
| `--verification-time-limit N` | 新CLIの既定**30秒**。`0`は無制限。assertion batchごと |
| `--resource-limit N` | 既定**0＝資源上限なし**。指定値NをZ3のRUとして直接渡す |
| `{:timeLimit N}` | 一つの定義の秒上限 |
| `{:resource_limit N}` | 一つの定義の数値上限。N RUを直接指定。分割時は各batchに適用 |
| `{:rlimit N}` | 旧属性・非推奨。**N×1000 RU** |

新CLIの時間オプションは`--time-limit`ではなく、**`--verification-time-limit`**です。資源属性は**アンダースコアを含む`resource_limit`**、CLIはハイフンの`resource-limit`です。[D2][D4][D14b]

**v4.5.0からCLIの資源数の単位が変更されています。** 対象版の`--resource-limit N`と旧CLIの`/rlimit:N`はNを直接渡しますが、旧属性`{:rlimit N}`は1000倍を保持しています。古い記事・設定をそのまま流用すると、予算が3桁変わり得ます。時間の旧CLIは`/timeLimit:N`ですが、上表の30秒は新CLIの既定であり、旧CLIの既定と混同しません。[D13][D15]

`{:timeLimitMultiplier X}`もあります。ただし対象実装には、資源上限が正ならそちらを乗算する分岐、時間上限が0なら10秒を基線にする分岐があります。正確な予算を明示したい場合は`{:timeLimit}`と`{:resource_limit}`を直接指定する方が分かりやすいでしょう。後半は本報告の提案です。[D16]

### 4.2 問い合わせの分割とfuel

通常、同じ定義の複数の証明義務は一つのassertion batchにまとまります。`--isolate-assertions`または`{:isolate_assertions}`を指定すると、暗黙の安全性条件を含む各assertionを分けて検証します。**一つの定義にN RUと、分割後の各batchにN RUでは、使える合計が変わります。** [D5]

再帰関数のfuelの既定は**low=1、high=2**です。関数自身には`{:fuel 3,4}`、その関数Fを使うスコープには`{:fuel F,3,4}`と書けます。highを省略するとlow+1になります。おおむね仮定側にはlow、assertion側にはhighを使う符号化で、再帰展開と量化子のmatching loopを制御します。RU上限とは別の機構です。[D4][D17]

fuelはmodule、定義、`assert`などの範囲で調整できますが、同一スコープ内で自由に上下できる一般オプションスタックではありません。公式回帰テストには次の期待診断があります。[D19]

> Fuel can only increase within a given scope.

関数を`opaque`にして必要な場所で`reveal`する方法もあります。これは関数本体をいつ利用可能にするかの制御であり、総探索量の上限とは異なります。[D4][D17]

assertion batchの分割には、以下の設定もあります。いずれもすべての場合分けやデータ型の展開回数を一括で数えるものではありません。[D4][D13]

| 属性／旧CLI | 既定 | 意味 |
| --- | --- | --- |
| `{:vcs_max_splits N}`／`/vcsMaxSplits:N` | `1` | 最初に分割するbatch数の上限 |
| `{:vcs_max_keep_going_splits N}`／`/vcsMaxKeepGoingSplits:N` | `1` | timeout後の追加分割。1より大きいと有効 |
| `{:vcs_max_cost N}`／`/vcsMaxCost:N` | `2000.0` | 分割を行うコスト見積りの閾値 |
| `/vcsKeepGoingTimeout:N` | `1`秒 | keep-going時の追加試行の時間 |
| `/vcsFinalAssertTimeout:N` | `30`秒 | 最終assertionの追加試行の時間 |

`isolate_assertions`を使う場合は上記の分割制御の意味が変わり、手引きは分割用属性が意味を持たないと説明します。F*のifuelと一対一に対応する公開上限や、一般的な書き換え総数上限は**未確認**です。[D4]

**資料差：** fuelを`0,0`にした際のliteral引数の特例は、v4.11.0手引きと同じタグの回帰テストで記述が一致しません。本報告ではその特例を現行の保証として採用せず、一般的なfuelの意味と既定1,2を確認事項とします。[D4][D19][D19b]

### 4.3 設定ファイル・定義・依存

`dfyconfig.toml`の`[options]`にCLI名から先頭の`--`を取って指定できます。例えば次は新CLI向けの設定例です。[D1][D6]

```toml
[options]
resource-limit = 100000
verification-time-limit = 30
isolate-assertions = true
```

入口プロジェクトの優先順は**CLI明示値 ＞ project設定 ＞ 新CLI既定値**です。`base`で設定を継承し、派生側で上書きできます。CLIはprojectファイルを明示するか`--find-project`で探します。IDEにはproject設定をserver起動設定より優先する規則があり、CLIと全く同じ優先関係ではありません。[D1][D6]

定義の`{:resource_limit}`／`{:timeLimit}`で一つだけ予算を変えられます。F*型の一般的なpush/popは**未確認**です。moduleの`{:options ...}`には許可されるオプションの範囲があり、時間・資源上限は`OptionScope.Cli`のため、任意のCLIオプションをそこへ書けるとは解釈できません。[D2][D4][D7]

依存は、次の四つの経路を分ける必要があります。[D1][D6][D8][D9]

| 依存の指定 | 検証の扱い |
| --- | --- |
| 通常の`include` | 既定ではCLIまたはprojectで入口として指定したファイルを検証。`--verify-included-files`でincludeも対象にできる |
| `--library dep.dfy` | 依存ソースを検証・コンパイルの対象外として扱う。未検証やオプション非互換の可能性を警告する経路がある |
| `--library dep.doo` | 別途作った成果物を読み、版や重要オプションの互換性を検査する。全証明を再実行するわけではない |
| `--library dep/dfyconfig.toml` | 依存projectをビルド・検証できる。`--dont-verify-dependencies`でその処理を省略できる |

最後の経路でも、予算を依存の設定から必ず独立採用するわけではありません。対象実装は呼出側オプションをコピーし、Global／Module分類のオプションだけを依存側設定で上書きします。時間・資源上限はCli分類なので、**この経路では呼出側の予算が残る**と読めます。これはソースの制御フローからの確認であり、実行試験はしていません。[D2][D6][D9][D10]

### 4.4 上限超過と診断

時間超過、資源不足、判定不能は別の結果として保持され、検証成功にはなりません。公式回帰テストの期待出力からの例は以下です。[D11][D21][D22]

- 時間：`Verification of 'Foo' timed out after <redacted> seconds.`
- 資源：`Error: Verification out of resource (L)`

資源不足が集計末尾で`0 errors, 2 out of resource`と表示されても成功ではありません。通常の反例エラーとは別欄で数えているだけで、検証エラーの終了になります。fuel不足は通常の`assertion might not hold`などに現れることもあり、専用のfuel超過診断が常に出るわけではありません。[D11][D12][D19][D22]

RUの制限を「厳密にN回で必ず止まる自作の操作カウンタ」と同一視することもできません。手引きにはZ3が設定値を数千RU超える例があり、Boogieにも実測ResourceCountを使って資源不足へ分類する処理があります。[D1][D14]

### 4.5 再現性

公式の最適化ガイドがRUの決定性について述べる条件は、**同じZ3 build・同じplatform**です。全版・全機種で同じ数値になるという保証ではありません。資源上限を指定しても既定30秒の時間上限を残せば、遅い機械で時間側が先に働く可能性は残ります。[D5]

資源数を中心に再現性を評価するとき、`--verification-time-limit 0`と資源上限を明示することは有用です。ただしこれは本報告の運用上の提案で、Dafnyの既定ではありません。

証明の脆さを測る`measure-complexity`について、v4.11.0ソース上の綴りは以下です。[D23]

```sh
dafny measure-complexity --mutations 10 --random-seed 0 Example.dfy
```

`--mutations`の既定は1、`--random-seed`の既定は0です。宣言順や名前など、意味を変えないSMT入力の変更と乱数seedの変更に対する頑健さを調べます。**手引きや旧ブログの`--iterations`とは綴りが一致しないため、ここでは対象タグの実装を採用します。** また、通常の`verify`に同じ`--random-seed`が直接ある、通常のseedが必ず0である、とまでは一般化しません。Boogieへの`/randomSeed`指定経路とは別です。[D13][D23]

`--log-format csv`は時間やRUなどの記録、`--solver-log FILE`はSMT入力の記録に使えます。後者は対象版ではhiddenオプションです。旧`/proverLog:FILE`の経路もあります。入力の記録と、成功結果を再利用する証明キャッシュは区別します。完全な証明リプレイの専用契約は**未確認**です。[D2][D5][D13]

### 4.6 作者の設計議論

*Computing with an SMT Solver*（Amin、Leino、Rompf、TAP 2014）は、fuelによるmatching loopの抑制と、少量の展開による帰納的証明、計算を過剰に行うと探索を圧迫する問題を説明します。これはfuelの設計目的の根拠であり、現行の30秒を選んだ根拠ではありません。[D18]

Aaron TombとJean-Baptiste Tristanの公式ブログ（2023-12-01）は、経験上の目安として約**200K RU／定義**を挙げ、小さな補題、`opaque`、局所的な中間証明で資源消費とばらつきを減らすことを勧めています。これは既定値ではありません。記事中の`resource-limit = 200`は旧CLIの1000倍単位で、現行CLIへ移すなら同じ桁は200000です。[D20][D15]

30秒やfuelの1,2を、特定のベンチマークで最適化して選定したという定量的な記録は**未確認**です。

## 5. Flux

### 5.1 時間制限はFixpointタスク単位

通常の外部`fixpoint`経路では、**`-Ffixpoint-timeout=N`**を指定できます。単位は秒、既定値は`None`、無指定ではこの上限を付けません。公式設定例の`timeout = 30`は例示値であり、既定30秒ではありません。[X1][X3]

```sh
flux -Ffixpoint-timeout=30 example.rs
```

`cargo flux`では、例えば`.flux/config.toml`に次のように書けます。[X1]

```toml
[fixpoint]
timeout = 30

[package.my-dependency]
fixpoint.timeout = 120
```

適用箇所は、**一つのTaskを外部fixpointへ送信した後の完了待ち**です。個々のSMT `check-sat`、関数の型検査全体、Flux実行全体の時間上限ではありません。プロセス起動・Taskの整形・標準入力への送信はこの待機より前にあり、JSONの解析や診断候補の生成などの後続処理も別です。[X6][X7][X9]

`0`は`Some(0)`として保持されるため、DafnyやZ3のように「0なら無制限」と案内してはいけません。0秒を下位ライブラリへ渡した場合の厳密な境界挙動は**未確認**です。無制限として確認できる設定状態は無指定の`None`です。[X3][X4][X6]

**バックエンドによる重要な限定：** 同じコミットの実験的な`rust-fixpoint` featureの経路は、引数`_timeout`を使わず、コメントにも時間上限を無視すると明記しています。通常のworkspace依存ではこのfeatureは有効になっていません。したがって「どのFluxビルドでもこの設定で必ず止まる」とは言えません。[X6][X6b]

Fluxの公開設定として、SMTの資源数・手数上限を指定するオプションは**未確認**です。[X3][X4]

### 5.2 展開・場合分け

対象版の仕様関数`defs`には循環依存を認めないという制約があります。単相の仕様関数は通常SMTの`define-fun`へ送り、多相関数はインライン展開します。`hide`／`reveal`で定義を見せる場所を制御できます。これはF*のfuelのような数値の再帰展開予算ではありません。[X5]

数値のfuel、データ型展開の深さ、一般的な場合分け・書き換え回数の利用者向け上限は、確認した公開設定では**未確認**です。Rustの再帰関数を契約で扱うことと、仕様関数を無制限に展開することも混同しません。[X3][X4][X5]

### 5.3 設定階層と依存

`.flux/config.toml`は起動ディレクトリから親へ探索し、さらにFlux homeの設定を読みます。数値や文字列は起動ディレクトリに近い値が優先されます。packageごとの上書きには、名前、名前と版、workspace外の全packageを表す`"*"`を使えます。優先関係は**特定package ＞ 外部package用`*` ＞ 最上位の設定**です。[X1]

一方、各packageの`Cargo.toml`の`[package.metadata.flux]`には、検証対象やsolverなど、crateの性質に関する設定を置きます。これは依存も自身のmanifestから読みます。**timeoutはそのmanifestではなく実行設定側です。** 依存ディレクトリの`.flux/config.toml`を、依存を検証するたびにその依存専用の設定として自動採用する方式とは確認できません。[X1][X2]

さらに`FLUXFLAGS`や`FLUX_ENCODED_FLAGS`は、検査する各packageに渡されるグローバル設定です。manifest、構成ファイル、package別flagsより後に適用され、CLIで追加されるflagsはさらに後になります。環境変数が設定されていると`build.fluxflags`を使わないなど、複数ソースを単純にすべて連結する規則ではありません。[X1]

局所推論設定の`InferOpts`／`PartialInferOpts`にはsolverなどの項目がありますが、timeoutやrlimitはありません。数値上限を一つの関数だけ変える注釈、push/popは**未確認**です。ソルバの選択を局所化できることと、予算を局所化できることは別です。[X4]

### 5.4 超過と診断

通常の外部fixpoint経路で時間切れになるとプロセスを終了させ、`FixpointError::Timeout`を返し、対象itemにエラーを出します。実装の短い診断は以下です。[X6][X7]

> fixpoint query timed out

設定秒数と`-Ffixpoint-timeout`も注記します。通常の検証失敗と異なり、時間上限が原因だと分かる設計です。SMTソルバ自体が返すすべての`unknown`理由を、Fluxが必ず個別表示するかは**未確認**です。[X7]

### 5.5 再現性・記録・キャッシュ

`-Fdump-constraint`で関数等の制約を保存できます。実装は拡張子`smt2`を用いますが、保存するものはFixpoint Taskの形式です。拡張子だけからZ3へ直接渡せる生のSMT-LIBと判断しないでください。専用の完全なリプレイ契約や、利用者向けの乱数seed設定は**未確認**です。[X3][X7][X8]

構成ファイルの`cache.enabled`は既定falseです。キャッシュが有効でTaskのハッシュ等が一致すると、過去の結果を返して`task.run(timeout)`を呼びません。timeoutはTask本体のフィールドではなく実行時の引数なので、**同じTaskに対して時間上限を下げても、既存のキャッシュがあれば再計算を省略する経路があります**。これは論理的な検証結果の再利用と、同じ予算で再計算できることが別である具体例です。[X1][X7]

診断候補の生成には別のZ3経路もあり、そこに固定の処理上限を置く部分があります。`fixpoint-timeout`がその経路をすべて覆うわけではありません。Flux全体を機械非依存の手数で制限する公的な方式は**未確認**です。[X9]

### 5.6 作者の設計議論

PR #1796（2026-10-02にマージ）は、fixpointが停止せずCIやエージェントによる実行が止まった問題を動機としています。名前を単なるtimeoutにしない理由として、一回のfixpoint呼出しの制限と実行全体の制限の混同を避けたいという議論があります。PRでは一般利用の既定は上限なし、CIでは10秒を設定すると説明しています。**CI用10秒は一般の既定値ではありません。** [X10]

この議論から、上限の名前と診断には「対象」を含める価値が読み取れます。一方、一般利用の最適な秒数や手数を統計的に選定した根拠は**未確認**です。

## 6. 補足：Stainless / Inox

StainlessはScala向けの検証系で、論理的な篩型も公式にサポートしています。この節は、公開版`v0.10.4`そのものではなく、表0.2に示した**開発コミットと、そのInox依存**を対象とします。資源制限を前面へ出したPR #1911のマージは2026-11-12で、v0.10.4の公開後です。[S0][S0b][S1][S2][S14]

### 6.1 確認した制限

| オプション | 単位・既定・範囲 |
| --- | --- |
| `--timeout=t` | 秒、小数可。外側のVC検証試行に適用。**未指定ならタイマーなし** |
| `--z3-rlimit=n` | 100万Z3資源単位。実装の既定は**−1＝指定を省略**。個々のsolver問い合わせに適用 |
| `--cvc5-rlimit=n` | 100万cvc5資源単位。実装の既定は**−1＝指定を省略**。現行実装は`--rlimit-per`を使う |
| `--unroll-bound=n` | 展開バッチの回数。既定**−1＝無制限** |
| `--unroll-factor=n` | 一つの展開バッチで展開を進める回数。既定**1** |

上記はオプション定義と呼出し箇所で確認しました。Z3側は`min(n × 1000000, 4294967295)`へ変換します。4294は飽和せずに指定できる最大の整数で、それ以上は32bit符号なし最大値に飽和します。[S4][S5][S6][S7][S8][S9]

**未指定と0を区別する必要があります。** 時間について、`OptionDef`上の既定表記は0秒ですが、検証器はオプションの存在を調べるため、未指定ならタイマーを作りません。明示的な`--timeout=0`では0秒のタイマーを作り、直ちに割り込み得ます。「0で無制限」とは案内できません。[S7][S8][S9][S10]

### 6.2 資料差、超過、設定範囲

公開文書は資源制限の既定を0と説明しますが、ソースの既定値は−1です。またPR #1911本文にはcvc5の上限がVC全体という説明が残っていますが、確認した現行実装は`--rlimit-per`です。**歴史的なPR説明を現行仕様へそのまま転記してはいけない例**です。[S2][S3][S4][S5]

ソルバから資源不足が報告されると`resource limit reached`、追加展開が必要なのに上限へ達すると`unroll bound reached`として分類します。どちらも未証明で、反例が出た結果とは分けられます。`--unroll-bound=0`でも初期状態で証明できるものは成功し、追加展開が必要なときに打ち切ります。[S6][S7][S15]

CLIとHOCONの`stainless.conf`／`.stainless.conf`、明示的な`--config-file=FILE`を確認しました。CLIが設定ファイルを上書きします。関数ごとの数値予算注釈、push/pop、依存ごとの独立した予算の保証は**未確認**です。設定ファイルの探索は現在ディレクトリから親へ行い、最初に見つかったものを使う説明です。[S3][S11][S12][S13]

設計上特に参考になるのは、**各SMT問い合わせを制限しても、問い合わせ数まで制限しなければ、VC全体の作業が有限に抑えられるとは限らない**と公式文書が明言している点です。そこで資源上限と`--unroll-bound`を組み合わせる、あるいは時計のtimeoutを追加するという説明になっています。各数値の最適な既定値を決めた定量的な根拠、利用者向けseed固定・完全な再生契約の詳細は今回**未確認**です。[S3]

## 7. ご計画への設計提案

**この節は調査者の判断・提案です。** 先行処理系の確認済み仕様は前節までに記載しました。以下はそれを自作の関数型言語へ取り入れる際の考察であり、既存処理系の実装事実として引用するものではありません。

### 7.1 現在の計画をどう扱うか

| 現在の計画 | 推奨する扱い | 理由・比較材料 |
| --- | --- | --- |
| 含意ごとの操作数上限、仮の既定100,000 | **方向を維持。数値は仮値として測定する** | 資源数は秒より機械負荷の影響を減らせる。ただしF*・Dafnyなどの数値とは単位が違う。[F3][D5] |
| 入口はCLI ＞ 入口設定 ＞ 既定値 | **維持し、実効値と出所を表示する** | Dafnyの入口CLIにも近い規則がある。一方LH・F*ではpragmaがCLIを変えられる。唯一の標準規則はない。[L2][F6][D6] |
| 依存は自分のpackage設定で検査 | **維持し、義務の所有packageで適用範囲を定義する** | 依存の検証、成果物の読込み、依存の定義を使う入口の証明は別の処理。[L6b][F7][D9][X2] |
| 関数ごとの上限変更は当面なし | **初版では許容。後で局所指定を追加できる構造にする** | 一つの難しい定義のためにpackage全体を増額する費用がある。F*・Dafnyは局所指定を提供。[F6][D4] |
| 内部解析の予算は固定で非公開 | **一律に否定しない。ただし到達時の意味と診断を決める** | 補助的な展開を止めても健全に続行できる場合がある。必要な証明を省略することとは違う。[L4][L5] |

### 7.2 「一つの含意」を先に定義する

例えば、型付けから得た一つの条件を前処理で4つに分割し、それぞれ3回試すとします。各回に100,000を与えるなら、元の条件に最大1,200,000を使い得ます。これは設計として間違いではありませんが、「一つの含意あたり100,000」という説明とは一致しません。

初版には、**元の論理的義務に予算を一つ持たせ、その義務から派生する補助問い合わせ・分割・再試行は共有予算から消費する**方式を勧めます。別の設計を選ぶ場合も、「物理的な問い合わせごとの上限」と明記し、義務全体の合計を別に記録するとよいでしょう。F*の末端義務化、Dafnyのbatch分割、Stainlessの展開ループは、粒度が総作業量を変える具体例です。[F3][F5][D5][S3]

ただし、内部解析がすべてこの予算へ入る必要はありません。例えば型の構築・範囲解析・区間解析を別枠にするなら、`proof-steps`が制限するのは**含意を証明する過程**だと明記します。構文解析や型の構築まで含むコンパイラ全体の実行量を制限する値、と誤解されない説明が必要です。

### 7.3 手数と再現性の契約

「操作数なので機械の速さに依らない」という説明には、少なくとも次の条件を添えることを勧めます。

- 同じ処理系・決定手続き・計数方式の版であること。
- 正規化、含意生成、分岐、候補列挙、ハッシュ表の走査などの順序が再現可能であること。
- 乱数seed、並列化、過去の問い合わせによる状態の影響を固定するか、再生情報に含めること。
- 一つの高価な処理が、手数カウンタを更新せずに長時間走らないこと。

特に巨大整数演算や巨大な式のコピーを一括で「1操作」に数えると、step数と時間・メモリ使用量は大きく乖離します。固定操作数は、時計上限の完全な代替ではありません。Z3の歴史的な資源上限導入の議論にも、前処理などすべての時間を消費する部分へカウンタを行き渡らせる難しさが現れています。[Z7]

値域の規則も初めに決めてください。**0、負数、無制限、最大値、加算・乗算のoverflow、ちょうど上限に達した時点**の扱いです。F*、Flux、Stainlessでは、同じ0でも実装上の意味が異なります。未文書化の特別値を作らず、必要なら無制限を数値とは別の明示的な値として扱う方が説明しやすいでしょう。[F2][X3][S8][S9]

### 7.4 超過時は「示せなかった」として不受理にする

必要な含意について、結果を少なくとも次のように分けることを勧めます。

| 結果 | 型検査器としての扱い | 利用者への意味 |
| --- | --- | --- |
| 証明できた | その義務を受理 | 必要条件を示した |
| 検証可能な反例が得られた | 不受理 | 条件が破れる具体例がある |
| 予算内に示せなかった | 不受理 | 命題の真偽は、この実行から確定していない |
| 処理系・外部プロセス・入出力が失敗 | 検査を未完了として終了 | 証明の難しさとは別の実行上の失敗 |

反例のない未証明を「型が誤っていると証明された」と表示しないことが要点です。逆に、必須の義務が未証明のまま警告だけで受理するべきではありません。追加予算で実際に証明できた場合の警告付き成功は別であり、F*の`proof_recovery`はその例です。[F3]

診断は例えば次のようにできます。**これは新言語向けの提案例で、既存処理系の実際のメッセージではありません。**

```text
error[E-PROOF-BUDGET]: 制限内に含意を証明できませんでした
  定義: Example.lookup
  条件: 添字が配列の範囲内であること
  使用手数: 100000
  上限: 100000
  設定元: この条件を所有するパッケージの設定
  再現情報: 検査器の版、計数方式の版、義務ID、入力ハッシュ
```

対処として上限の変更を案内するだけでなく、中間補題、明示的な場合分け、不変条件、不要な定義の非展開などを選べるようにすると有用です。予算増量は証明構成の改善を代替するとは限りません。[F9][D20]

### 7.5 固定の内部解析予算は、解析ごとに安全な終了を決める

内部のすべてのつまみを公開すると、設定の相互作用と互換性の維持が難しくなります。初版で固定にする方針には妥当性があります。ただし、次の区別は必要です。

| 解析・処理 | 上限到達時に考えられる方針 | 禁じたい扱い |
| --- | --- | --- |
| 範囲・区間解析 | 値集合を広げる、事実を弱めるなどの健全な近似で続行し、後段に必要な義務を残す | 範囲が不明なのに安全な範囲内だと仮定する |
| 補助的な展開・書き換え | 未展開の項を残し、得られた事実だけで証明を試す | 必要な等式・条件を検査済み扱いで消す |
| 網羅性判定 | 未確認部分を残し、証明できなければ専用の未完了理由で不受理 | 探索を打ち切った残りを「ケースなし」とみなす |
| 型の大きさ・正規化・型等価の判定 | 必要な判定を完了できなければ実装上限として停止。健全性を示した代替手段がある場合だけ続行 | 未計算部分を等しいと仮定して通す |

LHのcase展開やPLEでは展開不足自体は即エラーではありませんが、それを他の解析へ無条件に一般化してはいけません。**健全な近似の方向は解析ごとに異なります。** 少なくとも診断コードと統計を分け、`proof-steps`を増やしても解決しない固定上限に当たった場合は、そのことを表示するのがよい設計です。[L4][L5]

### 7.6 依存の予算とCLIの作用範囲

ご計画を明文化するなら、次の規則が分かりやすいと考えます。

1. 入口packageの義務は、入口へのCLI指定、入口設定、既定値の順で予算を決める。
2. 依存package自身の義務は、その依存の設定、既定値の順で決める。
3. 入口の証明中に依存の定義・補題を利用するときは、**入口の義務の予算**を使う。依存に高い値が書かれていても呼出側へ暗黙に移さない。
4. 依存を別途検証してある成果物から読む場合は、再検証したときの予算と区別して記録する。

これは既存の各処理系を忠実にまねる規則ではなく、利用者が追いやすい仕様を選ぶ提案です。将来CLIで依存を変更できるようにする場合も、既存の入口用指定の意味を拡張して全依存へ広げず、**対象packageを明示する別の指定**にすると互換性を保ちやすくなります。

### 7.7 キャッシュと再生を最初から区別する

高い予算で証明した結果を低い予算で再利用しても、必要な同一性条件を満たしていれば、命題の正しさを損なうとは限りません。しかし、その事実から**低い予算で最初から再計算しても通る**とは言えません。Fluxはtimeoutを変えてもTaskのキャッシュを使う実装例を持ちます。[X7]

したがって、次のどちらを保証するのか決めてください。

- **検証結果の再利用を重視する：** 正しい入力・環境の証明済み結果なら、元の予算も記録した上で再利用する。
- **指定予算での再計算可能性も重視する：** 予算を含む条件をキャッシュ同一性に入れる、またはキャッシュを使わない検査モードを設ける。

失敗・`unknown`のキャッシュは特に注意が必要です。予算を増やして再試行するのに、低予算での未証明結果を確定した失敗として再利用してはいけません。

再生用の記録には、ソースと依存のハッシュ、生成した義務、検査器・ソルバ・計数方式の版、実効設定と設定元、探索順に関係する情報、消費手数、終了理由を含めることを勧めます。SMT入力を保存すること、成功結果をキャッシュすること、独立に証明証跡を検査することは別の機能です。

### 7.8 100,000の決め方と運用上限

初期値100,000を維持して、代表例から次を測るのがよいと考えます。

- 通るべき通常プログラムと、正しいが難しい証明の消費手数。
- 反例のある条件と、示せない条件に費やす手数。
- 上限付近の件数と、入力の順序・名前などの小さな変更への感度。
- 解析ごとの時間、ピークメモリ、義務数、分割数、再試行回数。

例えば25,000、50,000、100,000、200,000、400,000で受理率とコストを比較するのは一つの実験計画です。**これは本調査で測定した結果ではなく、今後の校正案です。** 既定値を引き上げる前に、少数の高コスト例を局所的な証明改善で解消できるかも調べます。

外部プロセスのハングや巨大な入力に対しては、手数とは別の時計・メモリ・実行全体の上限を持つ余地があります。ただし時計の監視による中断は、依然として機械負荷に左右されます。保証を「手数予算に関する検査の再現性」とし、「どんな機械でもビルド成功・中断まで完全に同じ」とは約束しない方が正確です。

## 8. 未確認事項と、取り違えを避けるための記録

### 8.1 今回裏付けられなかった点

| 対象 | 未確認事項 |
| --- | --- |
| Liquid Haskell | 公開SMT資源数上限、利用者向けseed、数値予算の定義別注釈、push/pop、timeout理由を必ず表示する専用診断 |
| F* | 本体のpackage設定ファイルによる独立予算ポリシー、全正規化・書き換え・場合分けをまとめて数える公開上限 |
| Dafny | F*型の一般的push/pop、ifuel相当の包括的データ型展開上限、完全な証明リプレイの専用契約 |
| Flux | 公開SMT資源数上限、数値fuel、関数別timeout注釈、利用者向けseed、完全なリプレイ契約、timeout=0の下位ライブラリ境界挙動 |
| Stainless補足 | 定義ごとの数値予算注釈、依存ごとの独立予算保証、seed・完全再生の詳細 |
| 各処理系共通 | 本文に示した多くの既定値を、どのベンチマーク分布から最適値として選んだかという定量的根拠 |

### 8.2 文書・履歴だけでは誤りやすかった点

- **LH：** 文書に残る`--no-case-expand`と対象版の設定定義を混同せず、確認した`--max-case-expand`を記載した。[L2][L8]
- **F*：** 旧教材の`.hints`と`--split_queries`を、現行版の機能として記載しなかった。[F5]
- **Dafny：** 新旧の資源単位、`--iterations`と実装の`--mutations`、fuel=0のliteral特例の資料差を分けた。[D15][D19][D23]
- **Flux：** 設定例の30秒、CI用10秒、一般の既定上限なしを分けた。実験的Rustバックエンドのtimeout無視も明記した。[X1][X6][X10]
- **Stainless：** サイトの版表示と開発コミット、文書の既定0と実装の−1、PRのcvc5説明と現行`rlimit-per`を分けた。[S1][S2][S3][S4][S5]

これらは、公開する設定名・単位・既定値・上限の対象を、同じ定義からhelpと文書へ出力する設計の有用性を示しています。自作処理系では、**設定の計数方式に版を持たせ、単位を変える場合は明示的に移行する**ことを勧めます。

## 9. 出典一覧

以下はすべて一次資料です。GitHubの`blob` URLはタグまたはコミットに固定しています。版のない公開手引きは閲覧日を添えました。動的なIssue/PRは、本文で示した当時の議論として扱います。

### 9.1 Liquid Haskell / liquid-fixpoint

- **[L1]** リリース v0.9.14.1。版の確認。
- **[L1b]** 固定liquid-fixpointのcabal定義。版0.9.6.3.6。
- **[L2]** LHのCLI・既定値・環境とpragmaの適用順。`defConfig`, `getOpts`, `withPragmas`, `resDocs`。
- **[L2b]** LHの設定型とfuelの説明。
- **[L3]** SMT初期化、timeout、check-sat、Unknownの扱い、ログ。`smtPreamble`, `smtCheckUnsat`, `respSat`。
- **[L3b]** 下位Fixpointの設定・既定値。
- **[L4]** PLEの関数記号別カウントと展開制御。`checkFuel`, `useFuel`。
- **[L4b]** 最終制約の判定とUnsafe。
- **[L5]** case展開、深さ上限、警告。`expandDefault`, `expandMessage`。
- **[L6]** GHC pluginと依存の読込み。
- **[L6b]** GHC interface annotationからの仕様取得。
- **[L6c]** LHからFixpointへ設定を渡す`fixConfig`。
- **[L7]** 保存したfq/bfqの再実行。`solveFQ`, `readFInfo`。
- **[L7b]** 制約の保存形式と設定の出力。`saveQuery`, `saveTextQuery`。
- **[L8]** 公式Flag Referenceの対象タグ版。設定手段、PLE局所化、case展開。
- **[L9]** Vazouほか『Refinement Reflection: Complete Verification with SMT』、POPL 2018、§2.4・§6.3。DOI: 10.1145/3158141。
- **[L10]** PR #2564（2025年）。cores既定の変更。
- **[L10b]** Issue #2562（2025年）。並列数と性能の測定・作者間の議論。
- **[L11]** 型不一致の診断文字列。`ErrSubType`, `ErrSubTypeModel`。

### 9.2 F*

- **[F1]** リリース v2026.11.15。
- **[F2]** オプションの綴り、既定値、pragma設定可能性、検証対象の判定。
- **[F3]** rlimit換算、再試行、診断、proof_recovery、solver設定の変更検出。
- **[F4]** Z3起動オプション、seed、ログ。
- **[F5]** 対象版の変更履歴。末端義務の個別検証、hints削除とその理由。
- **[F6]** set/push/pop/reset/restart pragmaの実装。
- **[F7]** モジュール処理後のCLI設定復元とchecked読込み。
- **[F8]** check_with属性、非対象モジュールのlax検査。
- **[F9]** 公式教材『Understanding how F* uses Z3』。版なし、2026-11-21閲覧。概念・設計の説明に使用し、現行オプションの有無は固定ソースを優先。
- **[F12]** 追加SMTオプションとCaptionの出力。

### 9.3 Dafny / Boogie

- **[D1]** Dafny Reference Manual、v4.11.0 release snapshot。
- **[D2]** 新CLIのtime/resource/solver-log定義、既定値、OptionScope登録。
- **[D3]** 既定Z3版と資源数のパーサ。
- **[D4]** 公式手引き属性章のv4.11.0ソース。fuel、時間、資源、VC分割。
- **[D5]** Verification Optimization、v4.11.0。batch、RU、再現性の条件。
- **[D6]** CLIとproject設定の構築、依存project処理。
- **[D7]** CLI/Global/Moduleのオプション分類。
- **[D8]** libraryソース、project、dooの扱い。
- **[D9]** 依存のオプション互換性と継承。`CheckAndGetLibraryOptions`。
- **[D10]** 依存コンパイルの実行経路。
- **[D11]** timeout/resource/inconclusiveから診断への変換。
- **[D12]** 検証結果と終了コード。
- **[D13]** Boogie v3.5.5の設定定義。既定値、旧CLI、分割制御、randomSeed。
- **[D14]** Boogie v3.5.5の資源不足判定。実測ResourceCountによる分類。
- **[D14b]** Boogie v3.5.5のtime/rlimit送信。
- **[D15]** v4.11.0に含まれるリリース履歴。v4.5.0節の資源単位変更。
- **[D16]** timeLimitMultiplierの書き換え。
- **[D17]** Boogieへの符号化、low/high fuelの説明。
- **[D18]** Amin / Leino / Rompf『Computing with an SMT Solver』、TAP 2014。取得原稿KRML237、2014-03-18。
- **[D19]** fuel回帰テストの期待出力。対象処理系を今回実行したログではない。
- **[D19b]** fuel回帰テストの入力・コメント。literalの場合の挙動の照合。
- **[D20]** Aaron Tomb / Jean-Baptiste Tristan『Avoiding verification brittleness in Dafny』、2023-12-01。旧単位の設定例に注意。
- **[D21]** 新CLIの既定時間制限の回帰テスト期待出力。
- **[D22]** 資源不足とassertion分離の回帰テスト期待出力。
- **[D23]** measure-complexityの実装。mutations/random-seedの登録と既定値。
- **[D25]** Boogie.ExecutionEngine 3.5.5への参照。

### 9.4 Flux

- **[X0]** 調査対象コミット ac24831e4f3dc570ad991751ff65bea0826ed446。
- **[X1]** The Flux Bookの設定章、対象コミット版。階層、package override、timeout、cache。
- **[X2]** The Flux Bookのmanifest章、対象コミット版。crateの性質と依存manifest。
- **[X3]** flagsの綴り、既定値、整数値の解析。
- **[X4]** Duration変換と局所推論設定のフィールド。
- **[X5]** 仕様関数の循環禁止、hide/revealなどの公式説明、対象コミット版。
- **[X6]** Task.run、外部fixpointの待機・打切りとRust featureでのtimeout無視。
- **[X6b]** liquid-fixpoint Rustライブラリのfeature定義。defaultは空。
- **[X7]** Task生成、cache、timeoutエラーの診断。
- **[X8]** Taskの出力形式。
- **[X9]** 検証後の診断候補生成に使う別Z3経路。
- **[X10]** PR #1796『Add flag to put a timeout on fixpoint queries』。2026-10-02マージ。名前・CI停止・既定とCI用設定の議論。

### 9.5 Stainless / Inox

- **[S0]** Stainless調査対象コミット31d1fb47e62ae6d71631ad45bc67b6011c804205。
- **[S0b]** 同コミットの公式Git tree API。Inox gitlinkの固定先を確認。
- **[S1]** 公開版v0.10.4、2026-11-09公開。開発版と区別するための版資料。
- **[S2]** PR #1911『Support for rlimit options of cvc5 and z3』、2026-11-12マージ。歴史的説明と現行実装の差に注意。
- **[S3]** 対象Stainlessコミットの公式オプション文書ソース。
- **[S4]** 固定InoxのZ3資源上限、既定−1、倍率・飽和。
- **[S5]** 固定Inoxのcvc5資源上限。既定−1、rlimit-perへの変換。
- **[S6]** 展開上限、unroll-factor、カウンタとUnknown。
- **[S7]** StainlessのVC単位の実行、timeoutの有無、資源不足・展開不足の分類。
- **[S8]** Inoxのtimeoutの型・既定表記・秒のパーサ。
- **[S9]** タイマーの未指定と明示指定の違い。
- **[S10]** 時計上限と割込みの実装。
- **[S11]** CLI優先の設定合成。
- **[S12]** 設定ファイルの読込み。
- **[S13]** 標準annotation一覧。局所予算機構の調査範囲。
- **[S14]** 公式Refinement Types説明。版なしの公開ページ、2026-11-21閲覧。
- **[S15]** SMTのUnknown理由とresourceLimitReachedの判定。

### 9.6 Z3の共通事項

- **[Z1]** Online Z3 Guide — Parameters。版なし、2026-11-21閲覧。固定5.3.0ソースと併用。
- **[Z2]** Z3 5.3.0のrlimit/timeoutパラメータ説明。
- **[Z3]** Z3 5.3.0のcontextの既定値。
- **[Z4]** 各check-satにtimeout/rlimitを適用する経路。
- **[Z5]** timeoutの0とUINT_MAXを無制限扱いする実装。
- **[Z6]** Z3 CLIの-T/-tとparameter assignment。
- **[Z7]** Issue #56『resource limit in addition to time limit』、2015年。資源上限の動機と計数の難しさに関する歴史的議論。

[L1]: https://github.com/ucsd-progsys/liquidhaskell/releases/tag/v0.9.14.1
[L1b]: https://github.com/ucsd-progsys/liquid-fixpoint/blob/6712420a2bd55429a8f0fa0e9afd0be1d9be1491/liquid-fixpoint.cabal
[L2]: https://github.com/ucsd-progsys/liquidhaskell/blob/1c2a820d84f58d67eeb25aef9de26043d8cb55d6/liquidhaskell-boot/src/Language/Haskell/Liquid/UX/CmdLine.hs
[L2b]: https://github.com/ucsd-progsys/liquidhaskell/blob/1c2a820d84f58d67eeb25aef9de26043d8cb55d6/liquidhaskell-boot/src/Language/Haskell/Liquid/UX/Config.hs
[L3]: https://github.com/ucsd-progsys/liquid-fixpoint/blob/6712420a2bd55429a8f0fa0e9afd0be1d9be1491/src/Language/Fixpoint/Smt/Interface.hs
[L3b]: https://github.com/ucsd-progsys/liquid-fixpoint/blob/6712420a2bd55429a8f0fa0e9afd0be1d9be1491/src/Language/Fixpoint/Types/Config.hs
[L4]: https://github.com/ucsd-progsys/liquid-fixpoint/blob/6712420a2bd55429a8f0fa0e9afd0be1d9be1491/src/Language/Fixpoint/Solver/PLE.hs
[L4b]: https://github.com/ucsd-progsys/liquid-fixpoint/blob/6712420a2bd55429a8f0fa0e9afd0be1d9be1491/src/Language/Fixpoint/Solver/Solve.hs
[L5]: https://github.com/ucsd-progsys/liquidhaskell/blob/1c2a820d84f58d67eeb25aef9de26043d8cb55d6/liquidhaskell-boot/src/Language/Haskell/Liquid/Transforms/ANF.hs
[L6]: https://github.com/ucsd-progsys/liquidhaskell/blob/1c2a820d84f58d67eeb25aef9de26043d8cb55d6/liquidhaskell-boot/src/Language/Haskell/Liquid/GHC/Plugin.hs
[L6b]: https://github.com/ucsd-progsys/liquidhaskell/blob/1c2a820d84f58d67eeb25aef9de26043d8cb55d6/liquidhaskell-boot/src/Language/Haskell/Liquid/GHC/Plugin/SpecFinder.hs
[L6c]: https://github.com/ucsd-progsys/liquidhaskell/blob/1c2a820d84f58d67eeb25aef9de26043d8cb55d6/liquidhaskell-boot/src/Language/Haskell/Liquid/Constraint/ToFixpoint.hs
[L7]: https://github.com/ucsd-progsys/liquid-fixpoint/blob/6712420a2bd55429a8f0fa0e9afd0be1d9be1491/src/Language/Fixpoint/Solver.hs
[L7b]: https://github.com/ucsd-progsys/liquid-fixpoint/blob/6712420a2bd55429a8f0fa0e9afd0be1d9be1491/src/Language/Fixpoint/Types/Constraints.hs
[L8]: https://github.com/ucsd-progsys/liquidhaskell/blob/1c2a820d84f58d67eeb25aef9de26043d8cb55d6/docs/mkDocs/docs/options.md
[L9]: https://ranjitjhala.github.io/static/refinement_reflection.pdf
[L10]: https://github.com/ucsd-progsys/liquidhaskell/pull/2564
[L10b]: https://github.com/ucsd-progsys/liquidhaskell/issues/2562
[L11]: https://github.com/ucsd-progsys/liquidhaskell/blob/1c2a820d84f58d67eeb25aef9de26043d8cb55d6/liquidhaskell-boot/src/Language/Haskell/Liquid/Types/Errors.hs
[F1]: https://github.com/FStarLang/FStar/releases/tag/v2026.11.15
[F2]: https://github.com/FStarLang/FStar/blob/v2026.11.15/src/basic/FStarC.Options.fst
[F3]: https://github.com/FStarLang/FStar/blob/v2026.11.15/src/smtencoding/FStarC.SMTEncoding.Solver.fst
[F4]: https://github.com/FStarLang/FStar/blob/v2026.11.15/src/smtencoding/FStarC.SMTEncoding.Z3.fst
[F5]: https://github.com/FStarLang/FStar/blob/v2026.11.15/CHANGES.md
[F6]: https://github.com/FStarLang/FStar/blob/v2026.11.15/src/syntax/FStarC.Syntax.Util.fst
[F7]: https://github.com/FStarLang/FStar/blob/v2026.11.15/src/fstar/FStarC.Universal.fst
[F8]: https://github.com/FStarLang/FStar/blob/v2026.11.15/src/typechecker/FStarC.TypeChecker.Tc.fst
[F9]: https://fstar-lang.org/tutorial/book/under_the_hood/uth_smt.html
[F12]: https://github.com/FStarLang/FStar/blob/v2026.11.15/src/smtencoding/FStarC.SMTEncoding.Term.fst
[D1]: https://dafny.org/v4.11.0/DafnyRef/DafnyRef
[D2]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/DafnyCore/Options/BoogieOptionBag.cs
[D3]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/DafnyCore/DafnyOptions.cs
[D4]: https://github.com/dafny-lang/dafny/blob/v4.11.0/docs/DafnyRef/Attributes.md
[D5]: https://dafny.org/v4.11.0/VerificationOptimization/VerificationOptimization
[D6]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/DafnyDriver/DafnyNewCli.cs
[D7]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/DafnyCore/Options/OptionRegistry.cs
[D8]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/DafnyCore/DafnyFile.cs
[D9]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/DafnyCore/DooFile.cs
[D10]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/DafnyDriver/Legacy/SynchronousCliCompilation.cs
[D11]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/DafnyCore/Pipeline/Compilation.cs
[D12]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/DafnyDriver/CliCompilation.cs
[D13]: https://github.com/boogie-org/boogie/blob/v3.5.5/Source/ExecutionEngine/CommandLineOptions.cs
[D14]: https://github.com/boogie-org/boogie/blob/v3.5.5/Source/Provers/SMTLib/SMTLibInteractiveTheoremProver.cs
[D14b]: https://github.com/boogie-org/boogie/blob/v3.5.5/Source/Provers/SMTLib/SMTLibProcessTheoremProver.cs
[D15]: https://github.com/dafny-lang/dafny/blob/v4.11.0/RELEASE_NOTES.md
[D16]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/DafnyCore/Rewriters/TimeLimitRewriter.cs
[D17]: https://github.com/dafny-lang/dafny/blob/v4.11.0/docs/Compilation/Boogie.md
[D18]: https://www.microsoft.com/en-us/research/wp-content/uploads/2016/12/krml237.pdf
[D19]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/IntegrationTests/TestFiles/LitTests/LitTest/dafny0/Fuel.dfy.expect
[D19b]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/IntegrationTests/TestFiles/LitTests/LitTest/dafny0/Fuel.dfy
[D20]: https://dafny.org/blog/2023/12/01/avoiding-verification-brittleness/
[D21]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/IntegrationTests/TestFiles/LitTests/LitTest/cli/defaultTimeLimit.dfy.expect
[D22]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/IntegrationTests/TestFiles/LitTests/LitTest/verification/outOfResourceAndIsolateAssertions.dfy.expect
[D23]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/DafnyDriver/Commands/MeasureComplexityCommand.cs
[D25]: https://github.com/dafny-lang/dafny/blob/v4.11.0/Source/DafnyCore/DafnyCore.csproj
[X0]: https://github.com/flux-rs/flux/commit/ac24831e4f3dc570ad991751ff65bea0826ed446
[X1]: https://github.com/flux-rs/flux/blob/ac24831e4f3dc570ad991751ff65bea0826ed446/book/src/reference/config.md
[X2]: https://github.com/flux-rs/flux/blob/ac24831e4f3dc570ad991751ff65bea0826ed446/book/src/reference/manifest.md
[X3]: https://github.com/flux-rs/flux/blob/ac24831e4f3dc570ad991751ff65bea0826ed446/crates/flux-config/src/flags.rs
[X4]: https://github.com/flux-rs/flux/blob/ac24831e4f3dc570ad991751ff65bea0826ed446/crates/flux-config/src/lib.rs
[X5]: https://github.com/flux-rs/flux/blob/ac24831e4f3dc570ad991751ff65bea0826ed446/book/src/guide/specifications.md
[X6]: https://github.com/flux-rs/flux/blob/ac24831e4f3dc570ad991751ff65bea0826ed446/lib/liquid-fixpoint/src/lib.rs
[X6b]: https://github.com/flux-rs/flux/blob/ac24831e4f3dc570ad991751ff65bea0826ed446/lib/liquid-fixpoint/Cargo.toml
[X7]: https://github.com/flux-rs/flux/blob/ac24831e4f3dc570ad991751ff65bea0826ed446/crates/flux-infer/src/fixpoint_encoding.rs
[X8]: https://github.com/flux-rs/flux/blob/ac24831e4f3dc570ad991751ff65bea0826ed446/lib/liquid-fixpoint/src/format.rs
[X9]: https://github.com/flux-rs/flux/blob/ac24831e4f3dc570ad991751ff65bea0826ed446/lib/liquid-fixpoint/src/suggestion_solver.rs
[X10]: https://github.com/flux-rs/flux/pull/1796
[S0]: https://github.com/epfl-lara/stainless/commit/31d1fb47e62ae6d71631ad45bc67b6011c804205
[S0b]: https://api.github.com/repos/epfl-lara/stainless/git/trees/31d1fb47e62ae6d71631ad45bc67b6011c804205?recursive=1
[S1]: https://github.com/epfl-lara/stainless/releases/tag/v0.10.4
[S2]: https://github.com/epfl-lara/stainless/pull/1911
[S3]: https://github.com/epfl-lara/stainless/blob/31d1fb47e62ae6d71631ad45bc67b6011c804205/core/src/sphinx/options.rst
[S4]: https://github.com/epfl-lara/inox/blob/7d887b1c3e5354a8222a1f8c9fb7821f2ae23f8a/src/main/scala/inox/solvers/smtlib/Z3Target.scala
[S5]: https://github.com/epfl-lara/inox/blob/7d887b1c3e5354a8222a1f8c9fb7821f2ae23f8a/src/main/scala/inox/solvers/smtlib/CVC5Solver.scala
[S6]: https://github.com/epfl-lara/inox/blob/7d887b1c3e5354a8222a1f8c9fb7821f2ae23f8a/src/main/scala/inox/solvers/unrolling/UnrollingSolver.scala
[S7]: https://github.com/epfl-lara/stainless/blob/31d1fb47e62ae6d71631ad45bc67b6011c804205/core/src/main/scala/stainless/verification/VerificationChecker.scala
[S8]: https://github.com/epfl-lara/inox/blob/7d887b1c3e5354a8222a1f8c9fb7821f2ae23f8a/src/main/scala/inox/Options.scala
[S9]: https://github.com/epfl-lara/inox/blob/7d887b1c3e5354a8222a1f8c9fb7821f2ae23f8a/src/main/scala/inox/solvers/combinators/TimeoutSolver.scala
[S10]: https://github.com/epfl-lara/inox/blob/7d887b1c3e5354a8222a1f8c9fb7821f2ae23f8a/src/main/scala/inox/utils/TimeoutFor.scala
[S11]: https://github.com/epfl-lara/stainless/blob/31d1fb47e62ae6d71631ad45bc67b6011c804205/core/src/main/scala/stainless/MainHelpers.scala
[S12]: https://github.com/epfl-lara/stainless/blob/31d1fb47e62ae6d71631ad45bc67b6011c804205/core/src/main/scala/stainless/Configuration.scala
[S13]: https://github.com/epfl-lara/stainless/blob/31d1fb47e62ae6d71631ad45bc67b6011c804205/frontends/library/stainless/annotation/annotations.scala
[S14]: https://epfl-lara.github.io/stainless/refinementtypes.html
[S15]: https://github.com/epfl-lara/inox/blob/7d887b1c3e5354a8222a1f8c9fb7821f2ae23f8a/src/main/scala/inox/solvers/smtlib/SMTLIBSolver.scala
[Z1]: https://microsoft.github.io/z3guide/programming/Parameters/
[Z2]: https://github.com/Z3Prover/z3/blob/z3-5.3.0/src/util/params.cpp
[Z3]: https://github.com/Z3Prover/z3/blob/z3-5.3.0/src/params/context_params.h
[Z4]: https://github.com/Z3Prover/z3/blob/z3-5.3.0/src/cmd_context/cmd_context.cpp
[Z5]: https://github.com/Z3Prover/z3/blob/z3-5.3.0/src/util/scoped_timer.cpp
[Z6]: https://github.com/Z3Prover/z3/blob/z3-5.3.0/src/shell/main.cpp
[Z7]: https://github.com/Z3Prover/z3/issues/56




