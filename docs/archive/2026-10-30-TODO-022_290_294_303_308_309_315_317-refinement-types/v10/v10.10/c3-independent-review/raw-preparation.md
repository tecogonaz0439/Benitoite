# 正式old原票の受領前に行った全raw候補の帰属

この準備は全原partの目録を読むもので、正式rawの件数や意味差の未説明数を確定しない。時刻等の正規化で原比較器が同じとしたものは、正式原票のtimingOnlyへ後で結ぶ。ファイル名や大分類だけを根拠に、payloadの意味差なしとはしていない。

`attribute-raw-candidates.py --out <未作成ディレクトリ>` は、固定した旧/C3 resultsと全partを読み、rawの候補集合を作る。処理系・正式比較・通信を起動しない。固定C3 sourceから純粋な比較対象除外・build分類の定義だけをAST抽出する。原driver全体やmainをimportしていない。

| 目録の値 | 独立再集計 |
|---|---:|
| 共通part | 145 |
| 部分内で比べる行 | 89210 |
| 比較対象ファイル | 224450 |
| 同名・同じ元bytes/SHA | 62499 |
| 一方だけ | 124776 |
| 両側の指紋が違う | 37175 |
| 両側指紋差の元サイズの和 | 45758113615 B |
| 正式raw候補（一方だけ＋両側差） | 161951 |

`raw-preparation-04` が現在の版である。全候補はraw-candidates.jsonl.gz、左右の元入力・起動・証明の参照はold-artifact-bindings.jsonl.gz/c3-artifact-bindings.jsonl.gz、4877のproofディレクトリ役割群はproof-role-groups.jsonl.gzに保存した。元partのSHAとJSON pointerを保持する。表層input番号は実row/proof/childの入力keyとpart.keysで照合し、named-final内は旧1832/C31951のscope.key原本へ結ぶ。

候補の199126 endpointでは、同じ束縛入力/役割の元bytes/SHAが反対側の別配置に存在するもの85365、同じ入力/役割だがpayload差を未読とするもの111503、反対側に同じ役割がないもの2258であった。2258は全てC3側で、表層の119新入力に属する1392（通常696＋named内部696）と、固有unitの866に分かれる。この2258を旧側の欠落とはしない。866はP1 225、interval 176、interval-manifest 176、entry 26、named-finalの非表層263である。入力順の序数がずれただけのものを新入力へ加算しない。

全89152の部分内行差にも、グローバルな四欄行の対応先を付けた。89151は割当・証拠参照、既読の351診断位置/4上限数、2実装ID、228新行へ帰属する。残るbudget-wholeの一行は、非表層担当が診断data追加/説明文の変更を実原文から確認する範囲として引き渡す。原89152行の列挙と、意味上の行差を分ける。

named-finalの内部73525旧ファイルと74221 C3ファイル、計147746は、元表層partの同じ入力の元bytes/SHAへ全件一致する複写であった。これは固定_publish_surface_reportsのcopytree経路と両版の同じASTに戻って確認した。複写側を別個の新しいsolverの観測として数えず、元のproof入口・round・子役割を参照する。

named-programの番号は入力IDではない。旧1390/C31428の全別名を、first順の元part、原scope.original、元program finalへ結合した。C3全1428件は受領済み元finalを固定と同じjson.dumpsで再表現してtargetの元bytes/SHAまで再現した。旧は手元にある5件だけ再現し、それ以外は元final参照と固定生成器に束縛して、全文を再転送したとはしない。追加の末尾1390..1427は既存random-962..999の別名で、旧1352..1389に対応する。38新成功入力が増えたことと、末尾38ファイルの入力の意味は区別する。

named-final非表層の新263ファイルでは、225件が固定prepare入力コピーへ全bytes/SHA一致し、残38件が上の序数別名である。入力自身の意味はP1/alias-range等の既存の読解へ結び、コピーという種類だけで新入力の正当性を一括判断しない。interval/source-analysisの序数も非表層担当が実report.nameへ全件対応させる。

正式原票受領後は `bind-official-reports.py --intake <old受領束> --roles <帰属ディレクトリ> --out <未作成ディレクトリ>` を使う。全10/11欄と全配列要素を原SHA/JSON pointer付きで保管し、正式rawの左右サイズ/SHA・片側全件を候補集合へ結ぶ。未採用の候補は両側ありのものに限り、件数を原timingOnlyと照合する。その後、非表層担当の個別意味、provedの失/新/complete、proofUsage、D1、再配分などの全欄を実原本へ結ぶ。意味を未照合の欄はpendingのまま保持する。

数百MB以上のpayloadを無条件に新しい回収条件へ加えない。固定元key・proof/交換/終了・生成器の役割と、必要な原意味欄、具体的な実件数と再現手順を残す。未説明の代表は必要な元役割とサイズ・圧縮/抽出の可否を親へ返す。設計者の受入はfalseであり、正式出力・期待・候補・原partを変更していない。

同名・同指紋の62499 slotも入力ownerを別に全件照合した。12679は同じowner、49820は異なるownerで、後者は通常表層24910とそのnamed内複写24910であった。空のcertificate配列などは異なる入力でも同じバイトになる。したがって正式比較の同指紋による省略と、同じ入力の継続の判断は別に保持する。全62499対はsame-fingerprint-slots-01/same-fingerprint-slots.jsonl.gzへ元part指紋・両owner・配置アドレス付きで保存した。
