# RV-L-R10b.A1: Lean の先行作業 L-R10b.a の段 A1 の早期レビュー（Opus）

- 依頼: 2026-11-14、取りまとめ。段 A1（値の束縛の観測関係、開いた項の反射性と自動の有限証明書、値の項だけの置換と持ち上げの補題）の定義・言明・仮定を、後の段へ進む前に Claude Opus 5.5 のサブエージェントに確かめてもらった。
- 対象: 枝 `m014/r10b-lean` の `968c3a900`（段 A1 の開始版は `7917665f8`）。担当はリポジトリと git に書き込まず、リポジトリの外に置いた一時の検査ファイルを作業木の `formal` で `lake env lean -M 12288` により一度だけ検査した（終了 0、13 秒。主な補題の `#print axioms`、閉じた項での反射性（NaN の payload あり・−0・Float32 の NaN）、異なる項の関係の拒否、`valueBindingType` の正規形の印刷）。
- 以下は担当の報告の要旨と所見の全文である。処置は末尾の「処置」の節に書く。

## 結論

健全性の問題は見つからなかった。

- 観測関係: 対象は 13 の sort。全置換・全解釈での反射性（`valueBindingRelation_refl_sound_at`）は、部分評価の成功を仮定せずに証明されている。Float の NaN は「IEEE 等号、または両辺 NaN」の枝で真になり、±0 は六分類の同値で区別される。String は比較等号と二つの長さ、容器は対応する測度、data は渡した構成子列の判定同値。target・sort のない型・構成子列が空の data には関係を作らない。
- 自動の葉: 新しい葉が出す候補は `fieldRelation s cs none u u` の一つだけで、その健全性は全 ν・全 η で証明済み。偽の事実を通す経路はない。異なる項 u′ を主張する案内は、`p.open (実際の項)` との構文の不一致で拒否される。公理・`Builtins.*Assumptions`・信頼条件の追加はない（新しい節は仮定ではなく、証明した補題として `candidates_sound_at` に入っている）。
- 十の言明: 宣言的規則・Assumptions・十の言明は、展開先を含めてファイル全体が開始版と同一である。checker が受理する範囲は広がるが、その健全性は証明で支えられている。
- 計画の要件: R の正規形は `Ty.refineNorm a rel` の一層の連言。入れ子の E_Refine から `E_Sub`・`LeCertificate.convert` で一層へ移す経路も計画どおりで、`bindingNormCertificate_check` が有限支持から証明されている。値の項の置換は `rawSubstV` の再利用で、像を全域な `Nat → Term` に限るので未知のスロットを整数 0 にしない。
- Rust との形の一致: Lean の `refineNorm`（core、内側の層から順の連言、truth の除去、右の入れ子、空なら core）は Rust の `Ty::refined` と同じ形である。

段 A2 へ進むのは条件付き可。A2 への着手を妨げる所見はない。条件: 所見1 と所見3 は処理系の .15・.15L の依頼の前に plan.md 第7.2節で決める。所見2 は A2 の完了条件に入れる。所見4〜6 は A2 の最初の変更とともに直す。

## 所見

1. **【中】Rust の `BuiltinLemma` の写しが申し送りから抜けている。** 場所: plan.md 第7.2節、`crates/benitoite/src/proof/certificate.rs` L101（「Lean の `BuiltinLemma` と同じ 14 構成子を持つ」）と `builtin_lemma_rank`。Lean は 15 構成子になったが、第7.2節には Rust の証明の検査器へ `ValueBindingRefl` を写すかどうかが書かれていない。A1 を san_benito へ取り込んだ時点で、Rust 側の「一対一」の注記が偽になる。将来 R50 で証明書を交換するときには JSON のタグと rank の対応も問題になる。修正案: .15 の依頼の前に、(a) Rust にも `ValueBindingRefl { sort, constructors }` を加え rank 14 と Lean の導出 JSON と同じ符号化にするか、(b) R の導入は構成上真なので Rust は証明書を作らないと明記し、certificate.rs の注記を直す単位を決めるかを第7.2節で決める。あわせて .15 は既存の `proof::builtin::field::field_relation`（measure=None。Lean と同じ順で、試験済み）を再利用すると書く。確度: 読んで確定。
2. **【軽】案内と型の一貫性が例でしか確かめられていない。** 場所: `Surface/CheckValueBinding.lean` の `bindingValueGuide?` と `ValueBindingRelation.lean` の `valueBindingType`。有効化の判定（`a.sort?.bind … bindingRelationEnabled`）が二つの関数に重複し、「案内が none であることと、型を強化しないこと」の対応を示す補題がない。子が受理され Sorted・WF・Declared が成り立つときに案内全体が `checkExprAt` を通るという一般の定理もなく、受理は `cbv` の例（CheckInfer の側だけ）で確かめている。修正案: A2 で型と案内を一つの関数で返す形にするか `isSome` の一致の補題を加える。旧受理を保つ証明に要るなら案内の受理の一般の補題も加える。CheckOpenInfer 側の例も A2 の完了条件に入れる。確度: 読んで確定（影響は完全性の側で、健全性ではない）。
3. **【軽】data の構成子列 cs の順と範囲が申し送りで固定されていない。** R は構文の木であり、cs の順が変わると連言の並びが変わり、`rawTyEq`・正規形の比較と R50 の全比較に影響する（`#reduce` で確認）。修正案: 「cs は所有元の `dataConstructors` を宣言順のまま全件」と、Lean（A2）と Rust（.15・.15L）の両方に書く。確度: 読んで確定。
4. **【軽】計画の本文が実装の決定と食い違っている。** plan.md 第3.1節は「整数・測度は既存の葉を優先し、追加するのは既存候補で閉じられない反射性の節だけとする」とするが、実装は 13 の sort すべてで新しい葉を使う（results.md にはずれとして記録）。修正案: 第3.1節（または第7.2節）を実装の決定に合わせる。確度: 読んで確定。
5. **【軽】07-04 の新しい段落に将来の予定が入っている。** `docs/design/07-quality/07-04-formal-semantics.md` の新しい【決定】段落の末文「…切り替えと全比較はR50で行う」は、AGENTS.md の「設計書は今実装している内容だけ・後で何をするかは書かない」に反する。修正案: 「現在は両推論器と Rust の型検査へ接続していない」までにとどめ、R50 の記述を削る。確度: 読んで確定。
6. **【軽】受理の記録の `lean_source_inventory` が候補の版を表していない。** `r10b/lean/audit-acceptance.py` は `git show BASE:<path>` を常に読むので、A1-acceptance.json の一覧は開始版のハッシュの再掲である（実際の同一性は audit-signatures.py が担保しているので主張自体は成り立つ）。修正案: 候補の側は作業木を読むか、欄名と results.md の説明を「開始版の一覧」と明示する。確度: 読んで確定。
7. **【情報】batch3 の `unsupported exchange field: refs` は開始版と同じ意図した拒否である。** baseline-acceptance.json に同じ入力のハッシュ・終了 2・同じ文言がある。文言を出すのは `formal/Benitoite/Exchange/Version.lean` L220 の `rejectFields ["refs","newRef","getRef","setRef"]` で、このファイルと corpus は A1 の差分に含まれない。`formal/tests/test_batch3_exchange.py` L63〜72 はこの拒否を旧の構築器の欄に対する期待どおりの拒否として assert している。修正案: results.md に後の二点を添え、「失敗」ではなく「意図した拒否の試料」と分類する。
8. **【情報】R の大きさ。** `refineNorm` は重複を除かない（Rust も同じ）。Float の束縛は一回ごとに 7 つの連言を加え、同じ u で二度強化すると等号が重複する（`#reduce` で確認）。正しさの問題ではないが、A2L で let が連鎖するときの証明の予算・大きさの見積もりで考慮する。
9. **【情報】記録の証拠は results.md の主張を支えている。** 公理の印刷は 739/739 で許可した三つの公理だけ。監査の台本は名前の順と件数を照合し、cbv の例も対象に入っている。最終 build は終了 0、2483 jobs。写しは既存の text ブロックを変えず、新しい部分は lean ブロックで書かれている。

## 処置

| 所見 | 処置 |
|---|---|
| 1【中】Rustの葉 | 案(b)を採り、Rustでは生成・検査しない、.15で注記を訂正、field_relation（measure=None）を再利用、R50でRustの交換証明書に葉がないことを確認すると第7.2節へ明記した |
| 2【軽】型と案内 | A2でbindingValue?が型と案内を組で返す形、isSomeと型の一致の補題、旧候補の受理保持の一般補題、CheckOpenInferの実入口の例を実装し、全既定buildと公理監査で確認した。results.mdの段A2に記録した |
| 3【軽】構成子列 | aの設計と.15/.15Lへ、所有元のdataConstructorsを宣言順のまま全件使うと固定した |
| 4【軽】実装との食い違い | 第3.1節を対象13sortすべてで新しい反射性の葉を使う実装の決定へ合わせた |
| 5【軽】設計書の予定 | 07-04の新しい段落からR50の予定の文を削り、現在の未接続の範囲までとした |
| 6【軽】一覧の読み方 | 欄名をbaseline_lean_source_inventoryへ改め、開始版の一覧であることと候補の確認を担う監査をresults.mdへ明記した |
| 7【情報】意図した拒否 | results.mdで意図した拒否の試料と分類し、Version.leanのrejectFieldsとtest_legacy_builder_fields_are_rejectedの期待値を根拠として添えた |
| 8【情報】Rの大きさ | A2Lの見込みへFloatの7連言と重複、letの連鎖による証拠・操作列の大きさと予算を短い試行で測る一行を加えた |
| 9【情報】証拠 | A1のbuild・739対象の公理監査・写しの証拠を維持し、A2でも同じ対象を削らず監査する |
