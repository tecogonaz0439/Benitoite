# C3の子のOS終了・監視結果の全件再読

候補 `b34f502269fa717c98150c05cc792f2a10e42012` の正式close原束を受領し、16,147ファイル、1,033,304,451 bytesの集合・長さ・SHAを再照合した。157選択partは149計画単位をすべて含む。余分な8選択は、Lean・Rust応答器・surfaceCheck・surfaceCheckAllの4ビルドを各三機で行った分である。各partの実候補、計画、原指紋と終了0も確認した。

保存されたoutcome全12,863出現を原commandExitsと部内の原帳に結んだ。OS終了と監視終了の相違、監視理由、signal、timeout、未分類の終了、不足原本はいずれも0である。これは保存されたoutcomeと原帳の全件再読であり、機械上の全OSプロセスや自己検査内の一時プロセスの個別記録を得たという意味ではない。全件の最終受け入れは取りまとめと設計者が別に判断する。

| 記録の範囲 | 出現数 | 扱い |
|---|---:|---|
| partの直接commandExitsに結ぶoutcome | 6451 | 正常0が6429、契約に沿う1が22 |
| 部内proof-report原帳に結ぶ追加の実子 | 26 | 全てOS・監視とも0 |
| named-finalへコピーした本番の既存記録 | 6362 | 元outcomeと全バイト一致。追加起動に数えない |
| 事前固定束のexport-logsからのコピー | 24 | 固定12記録の2コピー。新しい本番起動に数えない |

直接子と部内の追加子を合わせると6477記録である。named-finalコピーには非0の21出現が含まれ、元のproduction判定21件と同じ内容である。原outcomeの本文は正常0と正常に記録された終了1の二種類だけなので、元のSHAを鍵にして本文を共有した。全出現の原相対名とSHA、直接子・コピー・準備由来の区分を読解票へ残している。

非0の22実子を次表に示す。このproduction入口は形式化比較用のLean `surfaceCheck` を指す。21件のproduction入口には証明書を渡しておらず、`--proof-steps 100000`での結果は `ok=false`、理由は `type or certificate check failed` であった。原stdout logはJSON一件と末尾空白だけで、argvの出力先へ書いたproduction JSONとも全構造が一致した。この入口は固定C3台本のproduction-result契約が終了1と拒否JSONを許す。後続の同じ入力のprogram原報告では証明交換がcomplete、証明書のusedが正、未解決・拒否証明書が0で、再検査JSONはok=true、関連する全比較行はmatchedかつRust/Lean acceptedだった。productionの拒否を消したり、最終の比較結果と同一視したりしていない。

残るbudget-whole-innerは、実行前の固定計画にある設計者承認済みのexpectedRejection/E0519/budgetExceededである。実Rust/Leanはともに拒否し、Leanのcoverはfn:43 / surfacePreorder 82481 / budgetExceeded、OS・監視はともに1だった。今回の実出力から期待を作り直していない。

| 部分 / 入力 | OS / 監視の終了 | 根拠別の判断 |
|---|---|---|
| budget-whole-inner-0000 / `budget-whole-inner` | 1 / 1 | 固定したbudgetExceeded拒否 |
| surface-all-0023 / `testdata/types/binding-constructor-record.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0023 / `testdata/types/binding-method-project` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0023 / `testdata/types/binding-nested.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0023 / `testdata/types/binding-return-argument.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0024 / `testdata/types/function-proof-steps-accepted.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0024 / `testdata/types/method-proof-steps-owned.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0024 / `testdata/types/method-proof-steps-project` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0025 / `testdata/types/refinement-list-value-length-binding-annotation.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0025 / `testdata/types/refinement-list-value-length-bytes-from-list.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0025 / `testdata/types/refinement-list-value-length-closed-binding.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0025 / `testdata/types/refinement-list-value-length-contravariant-bound.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0025 / `testdata/types/refinement-list-value-length-dependent-result.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0025 / `testdata/types/refinement-list-value-length-from-characters.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0025 / `testdata/types/refinement-list-value-length-length-equal.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0025 / `testdata/types/refinement-list-value-length-list-at.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0025 / `testdata/types/refinement-list-value-length-nonempty-head.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0026 / `testdata/types/refinement-list-value-length-positive-length.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0026 / `testdata/types/refinement-list-value-length-return-type.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0026 / `testdata/types/refinement-list-value-length-sum-with-variable.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0026 / `testdata/types/refinement-list-value-length-upper-bound.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |
| surface-all-0027 / `testdata/warnings/width-arithmetic.bnt` | 1 / 1 | 証明書なしのproduction判定は拒否、証明書付き再検査は受理 |

固定timeoutやsignalを理由に読み飛ばした行はない。保存された全outcomeにはその観測がなかった。固定台本には0/7/SIGTERMを作るchild-exit対照と、RSS観測失敗時のSIGKILLを作る対照があるが、自己検査内の一時記録を今回の全outcome母数へ足していない。その原契約の抜粋をtools/contract-index.json、productionと固定拒否の契約をtools/production-contract-index.jsonへ保存した。signalだけをOOMと推定することや、partの終了0だけを個々の非0の正当化に使うことはしていない。

[要約](summary.json)、[原本から公開物への参照](references.json)、[派生読解票の原・正規化・圧縮指紋](reading-index.json)、[原束と台本の由来](origin.json)を保存した。157part、計画、results、受領manifestと既存のlogは、隣の[同じC3の確定結果](../current-readback-b34f50226/source-index.json)を参照し、二重収録していない。各参照は元のbytes/SHAと公開gzip/展開後のbytes/SHAを別々に記す。派生票のargvは重ねず原partまたはproof原帳のcommand pointerでたどれる。元記録に個人の絶対パスがある場合は公開コピーだけで正規化し、原SHAを正規化版のSHAとして扱わない。

`python3 -B verify.py .` は、隣接する確定結果も含む公開物だけを読み、全157part、6451直接子、26部内子、6362コピー、24準備由来、22非0契約を再検証する。製品・SSHを起動しない。原束を持つ場合は、tools/audit.pyへ --received・--manifest-sha256・新規--outputを渡して全bytes/SHAを再照合し、tools/read-actual.pyへ同じ--received、--auditにその出力、--requestsにtools、補足の--objects、別の新規--outputを渡せば原票から再読できる。原束の場所を公開資料に固定していない。

公開検証器は、要約の件数変更、直接子の欠落、同じ正常0内容への誤ったコピー参照、非0の正常0への改称、全件受け入れへの範囲拡大、候補の差替えの6負例をすべて拒否した。[対照結果](negative-controls.json)とtools/check-public-negative.pyを保存した。共有原本を変えず新規コピーだけで試し、製品・SSHは起動していない。

| 読解票 | 原argv・出力をたどる方法 |
|---|---|
| [直接子](reading/direct-records.json.gz) | machine/partでresultsの選択を求め、原partのcommandExits[command_index]へ進む |
| [非0の契約](reading/nonzero-contracts.json.gz) | 同じ子のlog・判定JSON・後続proof_run・関連全行をevidenceでたどる |
| [部内の実子](reading/nested-records.json.gz) | ledgerのproof-report内のcommandExits[command_index]へ進む |
| [本番コピー](reading/copied-records.json.gz) | same_asで直接子の原outcomeへ進む |
| [準備由来](reading/prepared-records.json.gz) | p1-scopeのexport-logs/exits.json配列のcommand_indexへ進む |

共有側のgzipは論理名を保ったtarのmemberとして保存する場合がある。共有のartifact_access.pyを指紋で固定して利用し、tar全体のSHAとmember集合、memberのgzip SHA、展開後SHAを検証する。個別gzipと束化後で原本・gzip・展開後の三指紋は変わらない。
