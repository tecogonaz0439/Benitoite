# RV-R50.20h のレビュー

対象: 作業木のコミット `1a85ef995adc3895a7e61a763cdc71289871a4c4`（`m014/r50.20f` の先頭。親は merge `ec7862e5d`）。リポジトリは変えていない。Rust・Lean はビルドしていない。

## 受け入れ

**可**。確かめる点 1〜5 に、偽の合格か承認の範囲を超えた除外を招く欠陥は見つからなかった。指摘は軽 5 件と情報 5 件で、受け入れを止めるものはない。

## 自分で走らせたもの

- 写し（`git archive 1a85ef995 scripts formal/tests crates/benitoite/tests/desugar_export`。自己検査がカタログを読むので `formal/Benitoite/Exchange/standard` も同じコミットから足した）で `formal_plan.py --self-test` を `python3 -I` で走らせた（`-I` は台本のディレクトリを探索先から外すので、`sys.path` に `scripts/check` を足して `runpy` で起動した）。終了 0、約 27 秒。`P1 scope of the program stages: surface judgment shared; 5 changes refused` が出た。
- `_test_program_scope` だけを単独で走らせ、変異を一つ試した（`scoped_documents` が coverage の文書から入力を除かないようにした）。自己検査は**通った**（軽-1）。
- 固定入力表 `exchange-manifest.json` を集計した。`p1Outside` を持つのは 24 入力（すべて golden）・42 定義で、名前ごとの数は results.md の表と一致した。`p1OutsideByGroup` は `{}` である。網羅性の件数は全体 22,531・除いた入力 13・残り 22,518、検査する入力は 1,414・除いた後 1,390、golden 832−24=808、全体 1,832−24=1,808 であり、results.md の `builtinCheck` 1,390、`coverageProgramDiff` 1,808 入力・22,518 件、desugar の golden 389+1+418=808 と合う。

## 指摘

| # | 重さ | 箇所 | 問題 | 修正案 |
|---|---|---|---|---|
| 1 | 軽 | `scripts/check/formal_plan.py` `_test_program_scope` | 除いた文書のうち、中身を確かめているのは corpus（入力と注釈の合計）だけである。builtins・stdlib・coverage から入力が除かれたかは確かめていない。`_check_program_scope` の作り直しの比較も同じ `scoped_documents` を通るので、この変異を捕まえられない。`scoped_documents` が coverage から除かない変異で、自己検査が通ることを確かめた。本番では `named-final` の `coverageProgramDiff` の件数照合が捕まえるが、その経路はまだ走っていない（情報-3） | 作った四文書すべてについて、入力の鍵が `keys[:1]` であることを確かめる |
| 2 | 軽 | `crates/benitoite/tests/desugar_export/check_named.py` `check_program_desugar` | `P1_SCOPE["expected_inputs"](programs)` を `by_group` なしで呼んでいる。`named_scope` と `_draft_surface_expectations` は `manifest["p1OutsideByGroup"]` を渡す。今は `{}` なので結果は同じだが、群の既定が入ると、承認済みの期待と表層の部分は既定を含み、この照合だけが含まない。ずれた場合は誤った不合格になる（偽の合格にはならない） | 群の既定を引数で受けるか、manifest を渡して同じ式で求める |
| 3 | 軽 | `formal/tests/p1_scope.py` `ScopeReport.add_exports` | 表層の部分の対象外の名前（`scope.rows[key]["outsideNames"]`。`check_programs` が `names == ...` で照合する）は、今も `sorted(self.names & references(...))` の書き下しで求めている。意味は `outside_references` と同じだが、「判定を一つの関数で共有する」という 07-04 の記述と results.md の説明からすると、ここにも同じ判定の写しが残っている | `outside_references(self.names, b[key], s[key])` に置き換える |
| 4 | 軽 | `formal/tests/p1_scope.py` `scoped_documents` の docstring | 根拠として 07-04「区間解析を含む全比較への接続」を挙げているが、この決定を書いたのは 07-04「道具と置き場所」（891 行）である。前者の節は区間解析の全比較の節で、この除外は書いていない | 「道具と置き場所」に直す（`check_named.py` の「（設計書 07-04）」も同じ節を名指しするとよい） |
| 5 | 軽 | `docs/design/07-quality/07-04-formal-semantics.md` 891 行「理由:」 | 「（J70-8）」は改造のディレクトリの判断の番号である。改造を保管した後は、設計書から辿れない（設計書の章は archive へリンクしない）。07-04 には R30・R50 の言及が先にあるので必須ではないが、この番号が指す規則（表 10 の読み手がカタログの対象外の名前を組み込みの鍵として拒否する）を、07-04 のほかの箇所は書いていない | 規則そのものを一文で書くか、規則を定めた節を引いて、番号を外す |

## 情報

1. `_program_documents` が除いた入力を `_scope` の判定と照らし合わせるのは、同じ `outside_references` を同じカタログの名前で呼ぶ照合である。食い違いは原理的に起きない。独立した支えになるのは、`_scope` のカタログの同一性の確かめと、承認済みの `outOfScope`（`_approved_outside`）と固定入力表の `p1Outside` との二つの照合である。この二つは十分に機能している。コメントの「照らし合わせる」は、実態より強く読める。
2. `_program_scope` は `_run_gate` の `try` より前で呼ばれる。順序や同一性の誤りは `stage-failure.json` に記録されず、例外として runner を止める。`_stage_inputs_copy` の照合の失敗も同じ扱いであり、既存の形と揃ってはいる。
3. 次の経路は、自己検査にも局所の実行にも入っていない。`named-final` の `check_programs(prepared=True)`（保存した除いた文書と一覧の作り直しの照合、`outside == removed`、`kept_matches` と `len(expected) - len(removed)` の件数）と、`_check_gate` の `program-desugar` が一覧を読んで `check_program_desugar` に渡す経路である。results.md の「残った懸念」に記録はある。全比較か計画の三段の実行で、一度通ることを確かめる必要がある。なお `program-desugar` の段は、`opaque-wrapper-equality.bnt` の不一致（R50.20i）が残る間は `code == 0` の条件で落ちる。
4. 合成と再読で作り直して照合するのは、三段それぞれの part の `p1-scope` である。`named-final` に重ねた `p1-scope` の写しを、再読で作り直す処理はない。実行時に `check_named` が全件の文書から作り直して照合し、合成は inventory のハッシュと依存の attempt の同一性で写しを結び付ける。これは重ねた報告一般に対する既存の信頼の形と同じである。
5. 除いた 24 入力は、脱糖・組み込みの検査だけでなく、網羅性の比較（13 件）からも外れる。網羅性は P1 とは別の性質である。設計者の決定（案 A）は `program-coverage` を明示して含めているので、承認と矛盾はしない。ただし 07-04 の「理由:」は P1 の扱いだけを述べている。`coverageProgramDiff` も表 10 の builtins を読むことを一言足すと、網羅性の比較が減る理由まで読み取れる。work 水準の検査が `random_differential` の時間の上限で終了 1 となった件は、このレビューの観点の外である。

## 問題なしを確かめた点

- **1. 判定の共有と範囲**: `outside_references(names, builtins, stdlib)` は `sorted(names & references(...))` であり、変更前の `_scope` の lambda と同じ意味である。`_surface_part`・`_program_documents`・`check_programs` は、すべて `outside_names(catalog)` と `references` の完全一致の集合の積で判定する。前方一致や部分一致などの緩い一致はない。群で分ける条件はなく、random も同じ判定を通る。そのため、生成入力が対象外の名前を参照すれば除かれる。ただしその場合は、段の終わりと合成の `_check_program_scope` が承認済みの `outOfScope` の鍵の集合（`surface-all` の `kind=program`・`notComparable`・`outOfScope` の行。`_draft_surface_expectations` が固定入力表の `p1Outside` から作る）と比べて止める。`program-desugar` の段と `named-final` の `check_program_desugar` も、固定入力表の `p1Outside` と名前まで比べて止める。範囲を超えた除外は、黙って通らない。
- **2. 文書の作り方**: `scoped_documents` は四文書の入力の順を corpus と照合し、各文書を `dict(document, inputs=[...])` で浅く写す。残す行のオブジェクトは変えない。corpus の `annotations` だけを残した定義から数え直す。この式は Rust の `program::annotations`（`tailMatch` を既定の 0 として、定義の注釈を足し合わせる）と `_selected_exchange` に一致する。Lean 側で corpus の合計を使うのは `surfaceCheckAll` の `tailMatch` だけであり、三段は形を検査するだけである（`validateAnnotations`）。比較の結果への混入は、次の照合が断る。builtins は報告の入力の列が `compared`（除いた入力を除く）と一致すること。網羅性は入力数と件数を除いた分だけ引いて照合すること。脱糖は数を足し戻して照合すること。脱糖について、自己検査の「removed input also compared」は、除いた入力を比較にも数えた報告を断る。足し戻す値は期待と観測の両側に同じ量が入る。そのため、照合は実質的に「報告の件数＝除いた入力を除いた期待」となり、対象外を一致に数えることはない。
- **3. 照合**: 段の終わり（`rebuild=False`）は、一覧の鍵が承認済みの集合と一致することを求める。合成と再読の `_part` は、それに加えて、束の資料と照合済みの段の入力（`saved_inputs` と `plan["artifacts"]` の一致）から一覧と四文書を作り直し、保存したものとの一致を求める。自己検査の 5 件の否定は、どれも本物の関数を通る。承認なしと一覧の名前の改ざんと除いていない corpus は `_check_program_scope`、除き漏れと二重の計上は `check_named.check_program_desugar` である。拒否の理由の文字列も照合している。三段の `_gate_inputs` は四文書をすべて写す。三段には重ねる報告がないので、`p1-scope` の作成と重ねる処理はぶつからない。
- **4. `check_named.py`**: `check_program_desugar` は `removed == fixed`（`p1Outside` から作る、名前を並べた表）を求める。除いた入力が Rust の拒否でないことも求める。除いた入力は入力 1・定義すべてを対象外として数え、表層の分類の検査を飛ばす（分類は `check_programs` が `scopes == entry["scopes"]` で別に照合する）。`check_programs` の prepared の側は、全件の文書から作り直した除いた文書と一覧が保存したものと一致すること、表層の部分の対象外（`proof_reports` の `outside`）が除いた入力と一致すること、`ScopeReport` の `outsideNames` と一致することを求める。報告の新しさは、従来どおり全件の文書と比べる。偽の合格になる経路は見当たらない。
- **5. P1 の論証と 07-04**: 24 入力は、承認済みの期待で `notComparable`/`outOfScope`（Rust は受理、Lean は `outOfScope`）であり、表層の部分でも入力ごとに Lean を起動しない。表 10 の読み手がカタログの対象外の名前を拒否する規則は変えていない。全プログラムの三段でもこれらを比べないことは、承認済みの扱いと矛盾しない。07-04 の新しい段落の記述（判定の関数、注釈の数え直し、`p1-scope/outside-inputs.json`、合成と再読の照合、最終読者の照合と計上）は、実装と一致する。差分の追加行に、ローカルの絶対パス、機械の名前（results.md は「別機 C」の符号だけ）、`private/`・`work/`・docs/todo への参照はない。`git diff --check` も通った。results.md の相対リンク（`../r50.20g/results.md#4-program-coverage-と残る原因-カタログ対象外の鍵`、`../../../design/07-quality/07-04-formal-semantics.md#道具と置き場所`）は、見出しと一致する。

## 処置（取りまとめ、2026-11-25）

軽1〜軽5 と、情報のうち網羅性への影響・失敗の記録・照らし合わせの書き方の三つを、作業者が `2f145c13381afa479c31d560a95db6b4e4cae7ae` で処置した。指摘ごとの表は [R50.20h の記録](../r50/r50.20h/results.md)にある。
