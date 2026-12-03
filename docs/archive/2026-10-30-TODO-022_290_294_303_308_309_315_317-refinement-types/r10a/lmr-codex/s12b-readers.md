# 段12bの開始読者目録

基準: `1b2fd636c`。記録時刻: 2026-11-13T16:18:25.061271+09:00。編集前に開始版を指定して検索した。

広い名前検索は86行・31ファイルである。構成子 `CallHeadTy.opRanges/methRanges` と `topRanges` の部分一致を含み、撤去対象の欄とは区別する。独立レビューの26ファイルは旧基準の数であり、今回の広い検索集合は31ファイルである。表層の同名構成子なども含むため、同じ意味の読者が5ファイル増えたと断定する比較ではない。直接集合を除くimportの下流は654モジュール、既定8入口の閉包外は0である。

| 読者の群 | 処置・供給源 |
|---|---|
| ProgramWellFormed / ProgramExtension | 暫定2欄を撤去。SignatureScopedRと宣言した深さを維持 |
| ProgramExtensionTransport / SafeCheckPreservation / SurfaceMain / SurfaceLibrary | 撤去した欄の合成・移送を除く。残る欄の形成・型付けは維持 |
| 構造体の具体構築点・模型・旧埋め込み | 空条件の証明を除く。残る形成は具体の宣言から供給 |
| HandlerCalls / LazyInversion / CloseApplication | 旧空列専用系。宣言についての明示的な空条件を受ける。一般の保存・進行から読まれないことを再検索 |
| TypeSubstCallSites | 旧節の選択の互換系に局所の空条件を明示。旧空列の呼出しの型付けから供給 |
| Surface/Theorems | 暫定欄の転記を除き、表層のSignatureScopedR・BodyTyRから形成を供給 |
| Surfaceのhkr | 旧空列の互換系とcheckerの局所空検査に限定。一般の脱糖の前提には追加しない |

全参照行は [名前の参照](s12b-reader-hits.tsv)・[hkrの参照](s12b-hkr-hits.tsv)、下流は [import目録](s12b-imports.json) に置く。型代入の新規則の腕は既に実際の前提による証明であり、暫定拒否の矛盾が再導入されていないことを最終監査で確認する。

対象buildは、形成と拡張→旧互換系と移送→表層の脱糖→具体例と根の順に実行し、成功ごとに新規ファイルも含め差分を控える。

補足: 名前付き欄だけでなく位置による構築も調べるため、同じ開始版の `Program.WellFormed/Additions` と分解の広い検索を [構築・分解の参照](s12b-construction-hits.tsv) に保存した（55行）。`ScopeDeclarations/LegacyProgramTyping/MainTheorems` の位置による構築も、この下流集合に含む。初期の名前検索に直接命中していたという扱いにはしない。

全既定buildで `Surface/Monad2Examples` の `types` の無名のconstructor構築の末尾2成分を検出した。名前付き欄の初期検索の直接読者ではなく、下流集合に含まれる。変数名に依らない `.WellFormed` の再検索を [位置構築の補足](s12b-construction-supplement.tsv) に保存した（同じ開始版、619行）。最初の目録が位置構築まで網羅していたとは扱わない。
