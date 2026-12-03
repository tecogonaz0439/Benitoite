# R30.10a 実装と検査の結果

2026-11-17。値と環境を閉じた項へ写す処理、および篩の検査の評価を実装した。本書末尾の検査表に、実際の実行結果を示す。通常のビルドでの呼び出しは後続単位で接続するため、新しいモジュールは `#[cfg(test)]` の下に置いた。

## 基準と変更したファイル

- B_WORK: `9a908acb27c7bba4ad39d2e7199a1223e8ebb044`。
- 開始時の `git log -1 --format='%H %s'`: `9a908acb27c7bba4ad39d2e7199a1223e8ebb044 R30.10: record the checks and the stack measurements`。
- 作業位置は `<repo>`。`private/AGENTS.md` は存在しなかった。git の書き込み操作、ネットワークの利用、依存の取得は行っていない。

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/runtime/refine_check.rs`（新規） | 第8.4節の固定署名の `value_term`・`environment`・`accepts` を実装した。値と具体化の鎖を Vec で辿り、観測しない位置を None の slot に保つ |
| `crates/benitoite/src/runtime/refine_check/tests.rs`（新規） | 指定の10試験を置いた。鍵の等しさ、閉じた評価、環境、再帰型、record 全体と欄の篩、深い値の走査と後始末を公開の入口で検査する |
| `crates/benitoite/src/runtime/mod.rs` | `#[cfg(test)] pub mod refine_check;` を追加した |
| `r30/r30.10a/results.md`（本書、新規） | 対応の根拠、試験の行、検査の実行結果、申し送りを記録した |

型検査の規則、標準の署名、signatures.md の固定署名、Lean の定義は変えていない。読者の追随の許可を使って別のソースを直す必要はなかった。

## 手順 (0): Map の鍵・Set の要素の照合

照合は **同じ静的な鍵の型を持つ値どうし** を対象とする。異なる幅の整数や異なる ADT の値どうしの比較は、型付きの Map・Set の鍵の比較には現れない。Lean が各幅を同じ integer の sort へ写すことは、この条件下の等しさを変えない。

Lean 側の根拠は [Observation.lean](../../../../../formal/Benitoite/Release/Refinement/Observation.lean) の `Observation.keyCode?`・`decimalNormal`・`keySlotCodes`・`keyMapCodes`・`keySetCodes`・`mapKeys`・`Observation.measure` である。処理系側は [keys.rs](../../../../../crates/benitoite/src/runtime/map/keys.rs) の `atom`・`ctor`・`compare`、[prim.rs](../../../../../crates/benitoite/src/base/prim.rs) の `cmp_key_atom`、[decimal.rs](../../../../../crates/benitoite/src/base/decimal.rs) の `Decimal::cmp_num`、[map.rs](../../../../../crates/benitoite/src/runtime/map.rs) と `map/tree.rs` の挿入・走査を読んだ。

| 型・値 | 処理系の鍵の等しさ | Lean の符号化と、その存在 | 判定 |
|---|---|---|---|
| 整数の各幅・Byte | 同じ幅の数値が等しい | `integer` の符号と絶対値。全ての値に some | 一致 |
| Character・Boolean・Unit | 文字のスカラー値・真偽・単位の等しさ | 型を示す先頭と値。全て some | 一致 |
| String・Bytes | 文字列またはバイト列が等しい | `textCode` またはバイト列。Rust の Bytes は u8 なので ≤255。全て some | 一致 |
| Decimal | `cmp_num` は尺度によらず数の等しさを比べる。桁合わせは Wide の範囲内 | `decimalNormal` は末尾の10の因子を除く。0は尺度0まで除く。同じ有理数が同じ係数・尺度になる。全て some | 一致 |
| List[K] | 長さと全成分が等しい | `keySlotCodes` を順に pack。帰納的に全成分が some なので全体も some | 一致 |
| data・record | 同じ宣言内のタグ・欄の数・全成分が等しい | タグに対応する宣言された構成子名と欄の符号を pack。`CtorShape.name` は宣言の束縛から作るので、同じ宣言内のタグとの対応が一意。有限の値の各欄に some | 一致 |
| Map[K,V] を鍵に含む場合 | 正規の木を鍵順に走査し、鍵と値を成分ごとに比べる。木の形には依存しない。同じ鍵への挿入では元の鍵と後の値を保つ | `keyMapCodes` / `insertKey` も元の鍵と後の値を保ち、組の符号を整列する。順序の方式は異なっても、同じ対応であることの判定は同じ。鍵・値の双方が Key なら全て some | 一致 |
| Set[K] を鍵に含む場合 | 正規の木の異なる要素を成分ごとに比べる | `keySetCodes` は同じ鍵を一つにし、符号を整列する。要素が Key なら全て some | 一致 |
| Float・Float32 | Key として受理しない | `keyCode?` は none | 除外が一致 |
| 対象・関数・資源・外部の handle・PathBases など | Key として受理しない | 対象は `keyCode?` が none、項にできない値は `Val.toTerm?` が none | 除外が一致 |

Key の判定は [solve.rs](../../../../../crates/benitoite/src/typeck/solve.rs) の制約の解決と `bound_failure`（E0423）、[decls.rs](../../../../../crates/benitoite/src/typeck/decls.rs) の `summaries`・`summary` を読んだ。組込みの Opaque・Resource と外部型・関数は等値の条件で除外され、Key では Float・Float32 も除外される。コレクションの引数は全て検査される。ADT では `eq_summary` と `key_summary` を固定点まで計算し、問題の欄と、値に現れる型引数への依存を制約へ戻す。篩付きの型は基の型の制約に従う。したがって、Key を満たす同じ型の有限の値について、処理系の等しさと `keyCode?` の等しさが一致し、符号化は存在する。この判断は定義を辿った構造に関する確認であり、新しい Lean の一般定理を追加したものではない。

実行による照合は `counted_keys_match_lean_size` に置いた。整数・整数の欄を持つ data、Decimal の `1.0`・`1.00`・`1.01`、Decimal を List・data の欄・Map の値・Set の要素に入れた鍵を、処理系の `map::compare_keys` と挿入で調べる。前二つは同じ鍵、三つ目は別の鍵となる。重複を残した元の閉じた項に対する `mapSize`・`setSize` の評価、実際のコレクションを Full で写した評価、Counted で写した評価が、全て2を返すことを確かめる。誤った件数3は同じ表で拒む。これは全ての鍵の型を総当たりした試験ではなく、上の構造の確認に加え、指定された尺度の正規化と入れ子の接続を実行で確かめるものである。

条件 (ii)(iii) の不一致は見つからなかったため、Counted を実装した。型の中に Unobserved を含み Opaque を含まない場合だけを対象とする。宣言の Param は `Data.args` の文脈で解決してから分類し、具体化が Opaque の場合は Full に戻す。試験の `generic` の3行は、この点を具体型・Unobserved・Opaque で確かめる。

## 処置の確認の新2: 根の Unobserved と篩付きの具体化

`T{x | p}` の T を `Pos := Integer{y | 0 < y}` で具体化すると、Lean の [Context.lean](../../../../../formal/Benitoite/Release/Refinement/Context.lean) の `Ty.rawBind` は基の型を Pos へ置き換える。[Normalize.lean](../../../../../formal/Benitoite/Release/Refinement/Normalize.lean) の `Ty.norm` と [RefinementNormalForm.lean](../../../../../formal/Benitoite/Release/Refinement/RefinementNormalForm.lean) の `refineNorm`・`refinementPredicates`・`packRefinements` は、その型を整数を芯として内側の `0 < y` と p を連言にした一つの層へまとめる。内側の述語が消えるわけではない。

一方、処理系のこの計画の入口には T 型の値を渡す。T を Pos で具体化した場合、値は既に Pos 型を持つので、内側の `0 < y` は真である。Lean でも [TypedMeaning.lean](../../../../../formal/Benitoite/Release/Refinement/TypedMeaning.lean) の `typed_value_meaning_closed` と `ValueMeaning.refined_iff` が、閉じた型付きの値で篩の意味が真であることを与える。ただし、二値の意味が真であることだけでは閉じた評価の成功までは言えないため、次の観測の条件も確認した。

表層から作られ、型付きの値と環境を閉じて代入した述語では、整数・Character・Float・Decimal・Boolean・Unit・String・Bytes の観測は値の種類から得られる。整数の和・符号反転・定数倍は数学の整数の演算である。欄の観測は record の Field 束縛を `TermContext::field` が宣言の欄と具体化後の sort に照合するため、型変数の読めない欄や異なる構成子の欄を表層から選ばない。List の長さは slot の数だけを読む。Map・Set の大きさは上の Key の照合により鍵の符号を得られる。文字列の範囲の判定は解析の失敗を偽として評価し、検査済みの対象では整形式の対象・範囲と有効な閉じた環境を使う。未解決の範囲や値の変数は、ここでいう閉じた入力には含めない。この表層の範囲では原子が必要な観測を得られ、連言・選言・否定も評価できる。

この条件は [ClosedEvaluation.lean](../../../../../formal/Benitoite/Release/Refinement/ClosedEvaluation.lean) の `Pred.ClosedObservable` と `Pred.evalClosed_complete` に対応する。したがって、型から持ち越された内側の述語は閉じた評価でも some true となり、`refineNorm` が連言へ入れた内側の述語と p の閉じた評価は p 単独の評価と一致する。静的な T は sort が無いので p 自身は self を読めず、`accepts` は `p.closedTrue` に従って環境だけで評価してよい。T の具体化が関数型など sort の無い型の場合も、値を読む観測は追加されない。

この根拠は表層の型付きの入力についてのものであり、任意の内部の Pred や壊れた計画が評価できるという主張ではない。値を持つことを理由に値から項への変換の失敗を真へ変える分岐は置いていない。内部の欠けた欄・sort 違い・自由変数の欠落は、別の表の行で評価不能から偽になることを確かめる。

`none_sort_layer_follows_closed_true` では、Opaque と Unobserved の根で異なる種類の値を渡しても、環境だけで真・偽が変わることを検査した。さらに `build` と `Ty::refined` を実際に使い、静的な `T{x | 4 < n}` の計画と、`T := Pos` で正規化した計画が、T 型の入力である1と4について、n=5で真・n=3で偽を返すことを確かめた。

## 実装の対応と誤りの扱い

- `value_term` は後続の組立てを Vec に積み、子の結果を slot の順に集める。data は宣言の行でタグと欄数を照合し、構成子の名前を保つ。Param の解決もループと、番号で参照する具体化の arena を使う。親の Rc の鎖を持たないので、具体化の後始末も再帰しない。
- Unobserved と Opaque は None の slot にし、コレクション全体を None にしない。Counted の鍵には項目順の互いに異なる整数を置く。検査で Map・Set の中を辿るときは、代わりの鍵を使わず、元の値と宣言の層を検査する。
- `environment` は values と EnvSlot の件数が一致することを確かめ、EnvSlot の順に変換する。欠落・余分な値・根が項にならない不整合は Stop::Internal とする。EnvSource の番号から値を集める処理は後続単位の担当である。
- `accepts` は内側を先に検査し、sort がある層だけ self を写す。sort が無い層は環境の代入だけを使う。外側だけの検査では、構造の内側の層を評価しない。`eval_pred_with` に u64::MAX のメーターを渡し、some true だけを成功とする。None は偽、ProofStop は Stop::Internal である。
- 未知のタグ、欄の数の不一致、不正な節点・宣言・型パラメータの参照、値の種類の不一致を Stop::Internal として返す。Scalar は整数の各幅の共通 sort と、ほかの scalar の sort を照合する。
- Target は現在の PathIn の1欄と RequestIn の3欄から対象を読む。PathIn の新しい起点付きの表現や snapshot の項は本単位で先取りしない。想定外の欄数・種類は Stop::Internal で止め、空の対象や起点の既定値で補わない。起点付きの値と snapshot の接続は後続の .14a の担当である。

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   固定署名の変換・環境・検査評価という新しい境界で、Lean の Val.toTerm?・accepts・externalCheck と対応する観測結果と拒否を守る。鍵の試験は、処理系の重複除去と閉じた評価の件数という二つの独立した契約を照合する。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   slot の欠落で件数を減らす、Decimal の尺度だけで別の鍵にする、data の構成子をタグだけから推測する、Param の呼出し側を失う、record の全体または欄の層を落とす、環境を固定する、None を真にする、長い値や具体化の解放で Rust の再帰を使う、という退行で失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の check_plan の試験は計画の構築までを検査し、実行時の値の読み出しと閉じた評価を接続していない。本単位の10試験はこのランタイムの公開の入口を主な境界とする。似た型の行、受理と拒否、Decimal の入れ子は同じ表に集めた。heap_test・plan・layer・data・measured は準備と独立した評価の共有に限り、テストダブルは使っていない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   不要な公開口・フラグ・ラッパー・注入の引数は追加していない。三つの公開関数は計画の固定署名そのものである。通常の実行への接続が後続単位なのでモジュール全体に cfg(test) を付けた。テストのためだけの本番の公開範囲の拡大はない。

既存の試験の削除・期待の変更・ignore の追加はない。追加した受理の表には拒否または異形の対照を入れ、Lean の定義名をコメントに置いた。長い List は通常100,000・gc-stressで1,000、深い data は通常10,000・gc-stressで100にした。新しい試験は10秒未満で終わったため、長い試験としての ignore は付けていない。

## 完了条件の表の行

| 試験名の末尾 | 行と観測する結果 |
|---|---|
| `value_term_follows_lean_to_term` | integer・integer8・integer16・integer32・byte・uint16・uint32・uint64、character・float64（NaNの元のビット）・float32（負の0）・decimal（元の係数と尺度）・boolean・unit・string・bytes、list・map・set・data・path、empty_list・empty_map・empty_set・nullary_dataを期待した項へ写す。function・resourceはNone。wrong_scalar・wrong_list・wrong_map・wrong_set・unknown_tag・wrong_fields・wrong_path・不正な節点番号はInternal |
| `environment_changes_the_result` | 値4・同じ計画でn=5は真、n=3は偽。環境の欠落は偽。EnvSlotとvaluesの件数の不足・過剰はInternal |
| `unobserved_slots_keep_counts` | List(Unobserved)とList(Opaque)はNoneを3個保つ。Fullと同じく長さ3を受け、2を拒む |
| `counted_keys_match_lean_size` | integer・data_integer・decimal_scale・list_decimal_scale・data_decimal_scale・map_decimal_scale・set_decimal_scale。各3入力から実際のSetとMapを構築し、元の項・Full・Countedの大きさ2が一致し、3を拒む。genericの具体化がUnobserved・Integerなら大きさ1、Opaqueなら評価不能 |
| `none_sort_layer_follows_closed_true` | 根Opaque・Unobserved × 資源・Boolean・整数 × 環境n=5/3で真/偽、環境の欠落は偽。buildによるTの静的な計画とT:=Posの正規化した計画でも、正の値1/4と静的なn=5/3で結果が一致 |
| `environment_data_collection_is_converted` | 環境のxsに二つのShapeを写し、宣言された名前と欄を保つ。2要素・正しい構成子・x=1は真、異なる構成子またはx=2は偽 |
| `recursive_values_follow_lean` | Treeの受理・欄の負値の拒否・全体の条件の拒否。Nest[Pos]の受理・Nest[List[Pos]]の負値の拒否・全体の構成子条件の拒否。項は具体化したListの欄と構成子名を保つ。Tree/Nestを欄に持つrecordでは全体の条件と欄の条件を別々に拒否。深いTreeの走査と項の解放。未知のタグ・欄数・Param番号の不整合はInternal |
| `outer_only_ignores_inner_layers` | 内側の負値は全入れ子では偽、外側だけなら長さ1の条件で真、外側の長さ不一致は偽 |
| `unevaluable_predicate_is_false` | missing_variable・wrong_sort・missing_fieldは偽。true_predicateは真、false_predicateは偽 |
| `deep_list_does_not_grow_the_stack` | 全要素が正の長いListを全入れ子で受理し、写した項の長さは実際の長さに一致、0は拒む |

## 共通指示9の grep と新しいファイルの監査

指定のコマンドを実行した。

```sh
git diff 9a908acb27c7bba4ad39d2e7199a1223e8ebb044 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力なし、grep の終了状態1（該当なし）。git の書き込みを禁止されているため、新規のファイルは git diff に入らない。この結果だけを新しい実装の監査の根拠にはせず、同じパターンを rg で新規ファイルにも適用した。

```sh
rg -n '\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b' crates/benitoite/src/runtime/refine_check.rs
```

出力なし、終了状態1。試験の外の該当行は0件である。試験のファイルでの該当行を以下へ写す。全て `#[cfg(test)] mod tests;` の中であり、AGENTS.mdの試験用の許可に従う。asによる数値の変換とexpectの追加はない。

```text
69:    .unwrap()
159:                list::from_values(ctx, &[Value::Int(2), Value::Int(3)], "test").unwrap(),
169:                    .unwrap(),
178:                map::set_insert(ctx, Value::EmptySet, Value::Int(2), "test").unwrap(),
185:                    .unwrap(),
194:                    &[ctx.alloc_str("/tmp/input", "test").unwrap()],
196:                .unwrap(),
199:                    Path::parse("/tmp/input").unwrap(),
205:                ctx.alloc_fields(FieldsKind::Func, 0, &[]).unwrap(),
212:            let id = u32::try_from(p.nodes.len()).unwrap();
237:            ctx.alloc_decimal(Decimal::new(-1200, 3).unwrap()),
253:            ctx.alloc_str("界🙂", "test").unwrap(),
259:            ctx.alloc_bytes(&[0, 255], "test").unwrap(),
265:                value_term(ctx, value, &p, CheckId(node)).unwrap(),
291:                value_term(ctx, value, &p, CheckId(node)).unwrap(),
343:            let env = environment(ctx, &p, &[Value::Int(n)]).unwrap();
345:                accepts(ctx, Value::Int(4), &p, &env).unwrap(),
351:        assert!(!accepts(ctx, Value::Int(4), &p, &[]).unwrap());
364:            list::from_values(ctx, &[Value::Int(1), Value::Int(2), Value::Int(3)], "test").unwrap();
376:        let full = value_term(ctx, values, &p, CheckId(3)).unwrap().unwrap();
379:            let partial = value_term(ctx, values, &p, CheckId(node)).unwrap().unwrap();
392:        let d = |n, s| ctx.alloc_decimal(Decimal::new(n, s).unwrap());
399:        let list_value = |v| list::from_values(ctx, &[v], "test").unwrap();
400:        let record_value = |v| ctx.alloc_fields(FieldsKind::Ctor, 0, &[v]).unwrap();
430:            |v| map::map_insert(ctx, Value::EmptyMap, Value::Int(1), v, "test").unwrap();
431:        let nested_set = |v| map::set_insert(ctx, Value::EmptySet, v, "test").unwrap();
539:                map::compare_keys(ctx, keys[0], keys[1]).unwrap(),
544:                map::compare_keys(ctx, keys[0], keys[2]).unwrap(),
551:                set = map::set_insert(ctx, set, key, "test").unwrap();
552:                map_value = map::map_insert(ctx, map_value, key, Value::Int(9), "test").unwrap();
554:            assert_eq!(map::set_len(ctx, set).unwrap(), 2, "{name}");
555:            assert_eq!(map::map_len(ctx, map_value).unwrap(), 2, "{name}");
587:                    let id = CheckId(u32::try_from(p.nodes.len()).unwrap());
589:                    let term = value_term(ctx, value, &p, id).unwrap().unwrap();
626:        let set = map::set_insert(ctx, Value::EmptySet, Value::Int(7), "test").unwrap();
627:        let wrapper = ctx.alloc_fields(FieldsKind::Ctor, 0, &[set]).unwrap();
630:                .unwrap()
631:                .unwrap();
676:                    let env = environment(ctx, &p, &[Value::Int(n)]).unwrap();
677:                    assert_eq!(accepts(ctx, value, &p, &env).unwrap(), expected);
679:                assert!(!accepts(ctx, value, &p, &[]).unwrap());
708:            .unwrap()
709:            .unwrap();
717:            .unwrap()
718:            .unwrap();
721:                    accepts(ctx, Value::Int(positive), &unknown, &[]).unwrap(),
725:                    accepts(ctx, Value::Int(positive), &concrete, &[]).unwrap(),
792:            .unwrap();
794:        let xs = list::from_values(ctx, &[first, second], "test").unwrap();
797:            let env = environment(ctx, &p, &[xs, shape]).unwrap();
809:            assert_eq!(accepts(ctx, Value::Int(x), &p, &env).unwrap(), expected);
857:                .unwrap()
865:            assert_eq!(accepts(ctx, value, &tree, &[]).unwrap(), expected, "{name}");
877:        assert!(accepts(ctx, deep, &tree, &[]).unwrap());
878:        let term = value_term(ctx, deep, &tree, CheckId(2)).unwrap().unwrap();
922:        let one = list::from_values(ctx, &[Value::Int(2)], "test").unwrap();
923:        let negative = list::from_values(ctx, &[Value::Int(-2)], "test").unwrap();
929:                    ctx.alloc_fields(FieldsKind::Ctor, 0, &[one, leaf]).unwrap(),
938:                        .unwrap(),
944:            assert_eq!(accepts(ctx, value, &nest, &[]).unwrap(), expected, "{name}");
948:            ctx.alloc_fields(FieldsKind::Ctor, 0, &[one, leaf]).unwrap(),
951:            value_term(ctx, value, &nest, CheckId(5)).unwrap(),
985:            let decl = DeclId(u32::try_from(p.decls.len()).unwrap());
994:            let base = u32::try_from(p.nodes.len()).unwrap();
996:            p.root = CheckId(u32::try_from(p.nodes.len()).unwrap());
1018:                    .unwrap();
1020:                    accepts(ctx, record, p, &[]).unwrap(),
1062:        let negative = list::from_values(ctx, &[Value::Int(-1)], "test").unwrap();
1064:        assert!(!accepts(ctx, negative, &p, &[]).unwrap());
1066:        assert!(accepts(ctx, negative, &p, &[]).unwrap());
1067:        assert!(!accepts(ctx, Value::EmptyList, &p, &[]).unwrap());
1111:                accepts(ctx, Value::Int(4), &p, &[]).unwrap(),
1128:        let list = list::from_values(ctx, &values, "test").unwrap();
1139:                        Term::Integer(i128::try_from(length).unwrap()),
1146:        assert!(accepts(ctx, list, &p, &[]).unwrap());
1147:        let term = value_term(ctx, list, &p, CheckId(2)).unwrap().unwrap();
1151:            i128::try_from(length).unwrap()
```

## 計画からのずれと申し送り

- 依頼文の写しと、detail.md 第5.0節・units.md の当該節に、実装の停止を要する新しい食い違いはなかった。signatures.md 第8.0節の Opaque もCountedにする記述は、取りまとめの補足を優先し、Unobservedを含みOpaqueを含まない場合だけにした。既存の計画の分類とも一致する。文書本体は変更していない。
- `runtime::refine_check` のモジュール全体（三つの固定署名の関数と非公開の補助）を `runtime/mod.rs` の `#[cfg(test)]` の下に置いた。通常の実行への本番の呼び出し元ができる .23 で外し、.26 では外部の結果にも接続する。このため、本単位では `types::check_plan` と `typeck::check_plan_view` の既存のcfg(test)を外していない。typesの計画と宣言の読み口も、実際の本番の接続と同時に外す。allow(dead_code)は追加していない。
- Countedの代わりの鍵を写す処理と、元の鍵の内側の篩を検査する処理は別である。後続の接続でもこの区別を保つこと。valuesはEnvSlot順であり、隠れた範囲の値の位置から推測しないこと。
- .14aでPathInの値・項に起点のsnapshotを加える際は、targetの厳密な欄数の照合と、閉じた評価の対象の表現を合わせて更新すること。現在は新しい形を既定値に落とさず止める。
- 初回の途中のコンパイルでは、試験のMeasureを二度渡した箇所がE0382となった。試験のMeasureをcloneして直した。初回のclippyではwildcard_enum_match_armが4箇所で出た。今後の構成子を黙って受ける形にしないよう、明示の構成子の列とif letへ直した。期待結果・拒否の行・既存の試験は弱めていない。
- 完了条件のrecord全体を明示に検査するため、初回の検査後に、再帰型をrecordの欄に包む受理・拒否の行を同じ試験へ足した。変更した試験の完全名・機能別の10試験・局所の検査とlib全件を更新後に再実行した。変更していない他の完全名の成功は同じ実装への実行である。
- 共通のwork・release_stack・stack_probeは取りまとめが行うという補足に従い、本担当では未実施である。Leanのビルドや新しい定理の証明も実施していない。指定された局所の検査と値の境界の試験で確認した範囲を、末尾の実行結果に示す。

## 完了条件の実行結果

各コマンドは `<repo>` で実行した。完全名の試験は全て成功1件であり、フィルタだけに頼った成功0件はない。実行の時間はコマンド全体の実測、出力行の時間は試験本体の実測である。

| 実行したコマンド | 終了状態 | 出力の行 | コマンド全体 |
|---|---:|---|---:|
| `cargo test -p benitoite --lib -- --exact runtime::refine_check::tests::value_term_follows_lean_to_term` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2047 filtered out; finished in 0.01s` | 15.72秒 |
| `cargo test -p benitoite --lib -- --exact runtime::refine_check::tests::environment_changes_the_result` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2047 filtered out; finished in 0.00s` | 0.15秒 |
| `cargo test -p benitoite --lib -- --exact runtime::refine_check::tests::unobserved_slots_keep_counts` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2047 filtered out; finished in 0.00s` | 0.14秒 |
| `cargo test -p benitoite --lib -- --exact runtime::refine_check::tests::counted_keys_match_lean_size` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2047 filtered out; finished in 0.00s` | 0.15秒 |
| `cargo test -p benitoite --lib -- --exact runtime::refine_check::tests::none_sort_layer_follows_closed_true` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2047 filtered out; finished in 0.00s` | 0.14秒 |
| `cargo test -p benitoite --lib -- --exact runtime::refine_check::tests::environment_data_collection_is_converted` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2047 filtered out; finished in 0.00s` | 0.15秒 |
| `cargo test -p benitoite --lib -- --exact runtime::refine_check::tests::recursive_values_follow_lean` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2047 filtered out; finished in 0.10s` | 0.26秒 |
| `cargo test -p benitoite --lib -- --exact runtime::refine_check::tests::outer_only_ignores_inner_layers` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2047 filtered out; finished in 0.00s` | 0.13秒 |
| `cargo test -p benitoite --lib -- --exact runtime::refine_check::tests::unevaluable_predicate_is_false` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2047 filtered out; finished in 0.00s` | 0.15秒 |
| `cargo test -p benitoite --lib -- --exact runtime::refine_check::tests::deep_list_does_not_grow_the_stack` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2047 filtered out; finished in 0.66s` | 0.81秒 |

## 局所の検査と最後のlib全件

| 実行したコマンド | 結果・終了状態 | 出力の行 | コマンド全体 |
|---|---|---|---:|
| `cargo test -p benitoite --features heap-verify --lib runtime::refine_check` | 成功・0 | `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 2045 filtered out; finished in 0.83s` | 14.86秒 |
| `cargo test -p benitoite --features gc-stress --lib runtime::refine_check` | 成功・0 | `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 2038 filtered out; finished in 0.02s` | 14.05秒 |
| `cargo build -p benitoite --all-targets` | 成功・0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s` | 0.2秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 成功・0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.59s` | 4.72秒 |
| `cargo fmt --all -- --check` | 成功・0 | `出力なし` | 3.65秒 |
| `cargo test -p benitoite --lib runtime::refine_check` | 成功・0 | `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 2038 filtered out; finished in 0.68s` | 0.87秒 |
| `cargo test -p benitoite --lib` | sandbox の既知の失敗・101 | `test result: FAILED. 2009 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 94.77s` | 94.91秒 |

最後のlib全件の6件の失敗は、全て次の **sandbox の既知の失敗** である。失敗の箇所はソケットの作成・待受けであり、エラーは `Operation not permitted (os error 1)` または `PermissionDenied` だった。新しい試験の失敗や、その他の失敗は0件である。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

「lib全件の失敗0」はsandboxの外では未確認である。取りまとめはこの6件をsandboxの外で確かめる必要がある。試験を除外したlibの再実行で失敗0を作ることはしていない。

最後の局所の10試験の出力行は次のとおりである。

```text
test runtime::refine_check::tests::unevaluable_predicate_is_false ... ok
test runtime::refine_check::tests::unobserved_slots_keep_counts ... ok
test runtime::refine_check::tests::environment_changes_the_result ... ok
test runtime::refine_check::tests::environment_data_collection_is_converted ... ok
test runtime::refine_check::tests::outer_only_ignores_inner_layers ... ok
test runtime::refine_check::tests::value_term_follows_lean_to_term ... ok
test runtime::refine_check::tests::none_sort_layer_follows_closed_true ... ok
test runtime::refine_check::tests::counted_keys_match_lean_size ... ok
test runtime::refine_check::tests::recursive_values_follow_lean ... ok
test runtime::refine_check::tests::deep_list_does_not_grow_the_stack ... ok
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 2038 filtered out; finished in 0.68s
```

heap-verifyでは同じ10試験が0.83秒、gc-stressでは0.02秒で完了した。したがって、gc-stressで追加した一件が数十秒を超えることはなかった。通常の長いListの完全名の試験は0.66秒、深いTreeを含む試験は0.10秒で完了した。新しい試験にignoreを付ける必要はなかった。各コマンドは1200秒で停止する監視の下で実行し、20分を超えたものはない。

途中の `cargo test -p benitoite --lib runtime::refine_check` も、初回成功時は `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 2038 filtered out; finished in 0.69s`、具体化と深いdataの行を追加した後は同じ10件が0.68秒で成功した。初回のlib全件は `test result: FAILED. 2009 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 94.36s` であり、最後の再実行でも既知の6件以外の失敗はなかった。

実装部分の行数は新規評価器534行とモジュール宣言3行の計537行増、試験は1155行増、削除はそれぞれ0行である。全ての追加項目は後続の本番の接続までcfg(test)の下にある。

記録を仕上げた後、`git diff --check` は出力なし・終了状態0、新規の評価器・試験・本書への `git diff --no-index --check -- /dev/null <ファイル>` は全て出力なし・終了状態1（新規の差分あり、空白の問題なし）だった。本書の相対リンクは全て存在し、手元の絶対パス・一時ディレクトリへのリンクは含まない。

## 取りまとめの確かめと work

取りまとめ（Claude）が、手順 (0) の鍵の等しさの対応表（Decimal は処理系の `cmp_num` と Lean の `decimalNormal` が同じ数を同じに扱う、Float・対象・関数・資源は両方で Key から除かれる）と、条件 (ii)(iii) が成り立つという結論を読んだ。sandbox の外で次を走らせた（基準 `9a908acb27c7bba4ad39d2e7199a1223e8ebb044`）。評価器は `#[cfg(test)]` で置いてあり、最適化したビルドの本番のコードは変わらないので、stack_probe は測らない。

| 検査 | 結果 |
|---|---|
| work（自動の選択。統合テストの全て） | 終了 0、外側 592 秒 |
| 最適化したビルドでの深い再帰のテスト（`--only release_stack`） | 終了 0、10 件成功、外側 99 秒 |
