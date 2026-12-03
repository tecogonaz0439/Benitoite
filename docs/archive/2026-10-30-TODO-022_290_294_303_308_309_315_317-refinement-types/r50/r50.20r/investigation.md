# R50.20r 比較の入力 build-list-repeat-4-0-r64-concatenate の E0475 の調査

2026-11-26。基準は `51d57833c94b569f881bcf1bc38f9716534a0970`（`m014/r50.20r` の開始の版）である。ビルドと実行はすべて m1macmini（macOS arm64）で行い、全比較の担当の作業木とその `target/` は変えていない。処理系のコードは変えていない（調べるための一時の差分は別の作業木にだけ置き、コミットしていない）。

## 結論

E0475 は、比較の入力が今の篩の検査に合わないためではなく、型検査の誤った拒否（受理すべきプログラムの拒否）である。拒否の原因は、リストのリテラルの要素の義務の文脈を、別の呼び出しの引数の文脈へ付け替える処理（`prepare_list_destination_contexts`）の判定が、注釈の無い束縛の関係を足す処理（`finish_binding_values`）より前に行われることにある。付け替えた後の文脈には、要素の型が参照する局所の束縛が無いので、要素の型の篩が除かれ、篩の無い型から篩付きの行き先への義務になって証明できない。手数の上限を上げても受理にならない（E0475 が E0474 に変わるだけである）。

拒否は二段階で入った。R40.15（`706810b4b`）がリストのリテラルの引数を値の項にしたことで、この形の拒否が `List.append` と `List.length` などで起き始めた。R40.30（`ea1cdbdc3`）が `List.concatenate` に精密な結果型を与えたことで、比較の入力が同じ形に入った。0.0.13 と R40.15 の直前の版は受理する。

推す案は、検査の側で、付け替えの判定を束縛の関係を足した後の型でやり直し、局所が欠ける義務だけを元の文脈へ戻す案（案 B2）である。

## 入力と再現の手順

入力は `tools/bench/compare/scenarios/builders.py` の `repeated_source(kind='list', mode='repeat', n=4, copies=0, method='concatenate')` が作る。比較の族の表（`repeated_cases`）が、反復の回数 `r` ごとに同じ本文で `build-list-repeat-4-0-r64-concatenate` と `-r128-` の二つの比較の点を作る。生成器は 0.0.10 から変わっていない。

型検査に関わる部分は次のとおりである（全体は約 30 行で、SHA-256 は `5b27a2e4e51bde42873c85f8a66a6ec69b7d82b1afb270ddecd2f844b10635f3`）。

```text
function exercise(input: List[Integer]) -> List[List[Integer]] uses State
 bind x0: List[Integer] <- []
 bind x1 <- List.concatenate(xs: x0, ys: [0])
 bind x2 <- List.concatenate(xs: x1, ys: [1])
 bind x3 <- List.concatenate(xs: x2, ys: [2])
 bind x4 <- List.concatenate(xs: x3, ys: [3])
 bind final <- x4
 return [final]
end function
```

再現は、`tools/bench/compare` で生成器を呼んで本文を書き出し、release の CLI の `check` に渡す。

```text
python3 -c "import sys; sys.path.insert(0,'.'); from scenarios import builders; \
  print(builders.repeated_source('list','repeat',4,0,'concatenate'), end='')" > in.bnt
benitoite check in.bnt
```

診断の全文は次のとおりである（終了状態 2）。位置は `return [final]` の `final`（17 行 10 桁から 15 桁）である。

```text
error[E0475]: the refinement condition could not be decided within the proof steps
  --> list-repeat-4-concat.bnt:17:10
   |
17 |  return [final]
   |          ^^^^^
```

この入力は `--quick` の試走（全族を回す）と、targets・full で現れる。short（`--quick` なし）は節 16.5 から `n == 8` かつ反復の型でない点だけを選ぶ（`builders.short_point`）ので、この入力を含まない。

節 16.5 の全入力（349 の比較の点、本文の重複を除いて 205）を 0.0.13・基準・案 B1・案 B2 の CLI で `check` した結果は次のとおりである。

| 版 | 受理 | E0475 | E0208 |
|---|---|---|---|
| 0.0.13（`71512dfb9`） | 148 | 0 | 57 |
| 基準（`51d57833c`） | 146 | 2 | 57 |
| 案 B1 | 148 | 0 | 57 |
| 案 B2 | 148 | 0 | 57 |

基準の E0475 の二つは、`list-repeat-8-0-…-concatenate`（`n = 8`）と `list-repeat-128-0-…-concatenate`（`n = 128`）の本文である。`n = 4` は quick の格子にだけあり、上の全入力（quick でない格子）には含まれない。E0208（入れ子が深すぎる）の 57 は `n = 1024` の本文で、0.0.13 から同じであり、この調査の対象と別の制限である。

## 決まらない義務

### 手数の上限を変えた結果

既定の上限は 100,000 手（`DEFAULT_PROOF_STEPS`）である。関数に `@proofSteps` を付けて上限を変えた（`n = 4` の本文で `exercise` に付けた）。

| 上限 | 診断 |
|---|---|
| 100,000（既定） | E0475 |
| 200,000 | E0474 |
| 1,000,000 | E0474 |
| 10,000,000 | E0474 |
| 100,000,000 | E0474（`n = 8` でも同じ） |

上限を上げると、打ち切りは解消するが、篩を満たさない値の拒否（E0474）になる。義務は手数が足りないのではなく、与えた前提では成り立たない。

### 最小の形

束縛を一つにしても同じ拒否が起きる（`n = 1` から `n = 3` は E0474、`n ≧ 4` は E0475）。別名の束縛 `bind final <- x1` と、リストのリテラルの要素としての使用の両方が要る。

| 形 | 基準 |
|---|---|
| `bind x1 <- List.concatenate(xs: xs, ys: [0])`、`bind final <- x1`、`return [final]` | E0474 |
| 同じで `return [x1]`（別名なし） | 受理 |
| 同じで `bind final: List[Integer] <- x1`（注釈つき） | 受理 |
| 同じで `return final`（結果型 `List[Integer]`） | 受理 |
| 同じで `return Option.Some(final)` | 受理 |
| 引数を局所にする `bind ys <- [0]`、`List.concatenate(xs: xs, ys: ys)` | 受理 |
| 引数を空のリテラルにする `ys: []` | 受理 |
| `bind x1 <- List.append(xs: [0], x: 1)`、別名、`return [final]` | E0474 |
| `bind n <- List.length([0, 1])`、`bind m <- n`、`return [m]`（結果型 `List[Integer]`） | E0474 |

拒否には、空でないリストのリテラルを引数に持つ呼び出しの篩付きの結果、その結果の別名の束縛、リストのリテラルの要素での別名の使用、の三つが揃う必要がある。

### 義務の形

一時の差分で、型検査の義務の判定の前後の型と文脈を書き出した（`List.append` の形。`x1` は `BindingId(1467)`、`final` は `BindingId(1468)`、引数 `xs` は `BindingId(576)`、`append` の呼び出しは `NodeId(12)`）。

- 判定の前の義務（`[final]` の要素）: 出どころの型は `{r | List.length(r) = List.length([0]) + 1 and List.length(r) = List.length(x1)}`、行き先の型（リストの要素型として第二相が選んだ型）は `{r | List.length(r) = List.length([0]) + 1}` である。
- 判定に使った義務: 出どころの型は篩の無い `List[Integer]`、行き先の型は上と同じである。文脈は `[Arg{call 12, 1}, Arg{call 12, 0}, Binding xs, Fact(True)]` で、`x1` と `final` の束縛を含まない。
- 判定の結果は `Unproved`（候補不足、`UnsupportedKey`）、使った手数は 4,198 であり、E0474 になる。

`n ≧ 4` の `List.concatenate` の鎖では、付け替えた先の文脈（最後の呼び出しの引数の文脈）が前の束縛の篩の事実を多く含むので、反証の探索が既定の上限を使い切り、判定が `Unknown` になって E0475 になる。

## 原因

### 実行で確かめたこと

- 判定の前の出どころの型は `x1` を参照し、判定に使った出どころの型は篩を失っている。判定に使った文脈は `append` の呼び出しの引数の文脈であり、`x1` を含まない。
- 付け替えの判定を束縛の関係の後に移すと（案 B1）、または付け替えた後に局所が欠ける義務を元の文脈へ戻すと（案 B2）、上の表の拒否はすべて受理になる。

### 読めば確定すること

型検査の義務の判定の前の手順（`typeck/context.rs`）は、次の順で動く。

1. `prepare_list_destination_contexts` は、リストの要素型が一つの呼び出しの引数のスロットを読むとき、要素の義務の出どころの型が参照する局所がすべてその呼び出しの文脈にあれば、要素の義務の文脈をその呼び出しの文脈へ付け替える。この時点の `final` の出どころの型は `x1` の結果型と同じで、局所を参照しないので、付け替えが起きる。
2. `finish_slot_values` がスロットの関係を作る。
3. `finish_binding_values` は、注釈の無い束縛の局所の型に右辺の値の項との関係（Lean の `S.LetBindingSource.completeLetType`）を足し、出どころがその局所の型である義務の出どころを、関係を足した型に置き換える。ここで `[final]` の要素の義務の出どころが `List.length(r) = List.length(x1)` を含む。
4. 義務の判定の前に、文脈に無い局所を参照する型を `strip_absent_locals` で処理する。出どころ（共変の位置）は篩の層を除く（受理を狭める側）。`x1` は付け替えた文脈に無いので、出どころの篩がすべて除かれる。

手順 1 の判定が、手順 3 で出どころの型が変わる前の型を見ていることが原因である。R40.15 は、関数の呼び出しのリテラルのリストの引数を値の項 `ListValue` にした（`refine_value::argument_candidate`）。これで呼び出しの篩付きの結果型が局所を参照しない閉じた型になり、手順 1 の判定を通るようになったと見ている。R40.15 の直前の版で受理した仕組みは、実行では確かめていない。R40.30 は `List.concatenate` と `List.reverse` と `List.prepend` に篩付きの結果型を与えたので、比較の入力がこの形に入った。

## いつから拒否するか

`git log --first-parent` の、0.0.13（`71512dfb9`）から基準までの、`crates/benitoite/src` を変えた 176 の取り込みを二分探索した（7 回のビルド）。続いて、最初に拒否した取り込み（R40 の取り込み `00791ee7d`）の第二の親の線を調べた。

| 版 | 比較の入力（n = 4） | 最小の形（concatenate） | `append`・`length` の形 |
|---|---|---|---|
| 0.0.13 `71512dfb9` | 受理 | 受理 | 受理 |
| R30 の取り込み `922bfdd7b` | 受理 | 受理 | — |
| R40.14 の取り込み `0aaa0153a` | — | — | 受理 |
| R40.15 `706810b4b` | — | — | 拒否 |
| R40.36 `966f7783e`（R40.30 の直前） | 受理 | 受理 | 拒否 |
| R40.30 `ea1cdbdc3` | 拒否 | 拒否 | 拒否 |
| R40 の取り込み `00791ee7d` | 拒否 | 拒否 | — |
| 基準 `51d57833c` | 拒否 | 拒否 | 拒否 |

`append`・`length` の形の二分探索は、0.0.13 から `966f7783e` までの 180 の取り込みで行い、`0aaa0153a`（受理）と `706810b4b`（拒否）の間に絞った。R50.20n の基準の版（`00afbf01e`）は R40 の取り込みの後なので、R50.20n の記録のとおり既に拒否する。

## 直し方の案

### 案 A 比較の入力を直す

生成器の `repeated_source` の concatenate の本文を、別名を使わない形（`return [x{n}]`）か、注釈つきの別名（`bind final: List[Integer] <- x{n}`）に変える。どちらも基準で受理することを確かめた。

- 利用者への影響: 型検査の誤った拒否が残る。利用者が次の形を書けば、今と同じく拒否される。

  ```text
  bind xs <- List.concatenate(xs: input, ys: [0])
  bind result <- xs
  return [result]
  ```

- P1 への影響: 無い（処理系を変えない）。
- 作業量: 生成器の 1 行と、比較の試験の期待の確認。比較の点の本文が変わるので、過去の記録の同じ名前の点とは本文が異なる。
- 他の処理系の前例: 該当なし。

### 案 B1 付け替えの判定を束縛の関係の後に移す

`prepare_list_destination_contexts` の呼び出しを、`finish_binding_values` の後へ移す。

```text
         self.finish_slot_values(limit);
         self.finish_binding_values(limit);
+        self.prepare_list_destination_contexts();
```

（元の位置の呼び出しを消す。）一時の作業木で試した結果、節 16.5 の全入力は 0.0.13 と同じになり、最小の形はすべて受理し、`n = 128` も 0.08 秒で受理した。lib の全件（2,149 件）と統合試験 `refinement_domains`（80 件）は通った。`formal-check`（Rust の型付き入力を Lean の実入口 `surfaceCheck` で検査する）で、比較の入力（`n = 4`・`8`）と最小の形 9 本を Lean も受理した。

- 利用者への影響: 上の形を受理する。
- P1 への影響: `finish_slot_values` が読む要素の義務の文脈が、付け替える前の文脈に変わる。リストの要素のスロットの関係の作り方が変わるので、関係する義務の受理が変わりうる。試した範囲では Lean と一致したが、全比較（`check-formal.sh`）で確かめる必要がある。
- 作業量: 処理系の 2 行と、最小の形の回帰試験。全比較を一度要する。

### 案 B2 局所が欠ける義務だけ元の文脈へ戻す（推す案）

付け替えの位置は変えず、`prepare_list_destination_contexts` が付け替えた義務と元の文脈を返す。`finish_binding_values` の後に、付け替えた義務の出どころの型が参照する局所が付け替えた先の文脈に揃っていなければ、その義務だけ元の文脈へ戻す。差分は約 15 行である。

試した結果は案 B1 と同じである。節 16.5 の全入力は 0.0.13 と同じになり、最小の形はすべて受理し、lib の全件と `refinement_domains` は通った。`formal-check` で、比較の入力（`n = 4`・`8`）と最小の形 8 本を Lean も受理した。`n = 128` は Rust が受理し、Lean の側は交換の JSON の入れ子の上限（256）で道具の失敗になった（別の制限であり、判定の不一致ではない）。

- 利用者への影響: 上の形を受理する。案 B1 と同じである。
- P1 への影響: 付け替えを戻すのは、そのままでは出どころの篩が除かれて証明できない義務だけである。`finish_slot_values` が読む文脈は変わらず、ほかの義務の文脈も変わらない。戻した義務の文脈は要素の位置の文脈（その位置で見える束縛を全て含む）であり、試した範囲では Lean と一致した。全比較で確かめる必要があるのは案 B1 と同じだが、影響する義務の範囲は案 B1 より狭い。
- 作業量: 処理系の約 15 行と、最小の形の回帰試験（`List.concatenate`・`List.append`・`List.length` の三つの形と、`n ≧ 4` の E0475 の形）。全比較を一度要する。
- 残る形: 行き先の型が呼び出しの引数のスロットを読み、出どころの型が後の局所を読む義務は、どちらの文脈にも両方の前提が無いので、戻しても受理にならない可能性がある。この形の実例は作っていない。

### 案 C 手数の上限を上げる

上の表のとおり、上限を 100,000,000 まで上げても E0474 になる。拒否は解消しないので採らない。

### 他の処理系の前例

篩型の検査では、部分型の義務を、その使用の位置で見える束縛の篩をすべて前提に置いた環境で判定する。Jhala と Vazou の "Refinement Types: A Tutorial"（arXiv:2010.07763）は、`let` の本体を束縛を加えた環境で検査し（3.3.4 節 Checking の Chk-Let）、基底型の部分型を環境の各束縛の篩を前提とする含意へ帰着させ（3.3.2 節 Judgments の Ent-Ext）、変数の型に自身との等式を足す（4.3.2 節 Synthesis の Syn-Var、selfification）。2026-11-26 に arXiv の HTML 版（ar5iv）で確かめた。案 B1・B2 は、要素の義務を要素の位置で見える束縛を含む文脈で判定するので、この扱いに沿う。案 A は処理系を変えないので、前例の比較の対象ではない。

## 推す案と理由

案 B2 を推す。拒否は比較の入力の不備ではなく型検査の誤った拒否であり、同じ形を利用者が書けば拒否される。案 A では、比較の入力が見つけた不具合を入力の側で隠すことになる。案 B1 と案 B2 はどちらも試した範囲で拒否を解消し、Lean と一致したが、案 B2 は文脈を変える義務を、そのままでは証明できない義務だけに限るので、P1 の全比較で差が出る範囲が狭い。比較の入力は変えずに残し、回帰の検出に使う。

## 設計者に問う点

1. 案 A・B1・B2 のどれを採るか（推す案は B2）。
2. 案 B を採るなら、全比較（`check-formal.sh`）を一度走らせる時期（この改造の中で直すか、別の作業にするか）。
3. 節 16.5 の `n = 1024` の本文が 0.0.13 から E0208（入れ子が深すぎる）で拒否される件と、`formal-check` で `n = 128` の交換の JSON が入れ子の上限を超える件を、別に扱うか。

## 作ったもの

m1macmini に次を作った。消していない。

| 場所 | 中身 | 大きさ |
|---|---|---|
| `src/benitoite-m014/r50e-bisect`（git の作業木、detached） | 二分探索に使った作業木。最後の版は `51d57833c` | 746 MB |
| `src/benitoite-m014/r50e-target` | 上の作業木の `CARGO_TARGET_DIR` | 901 MB |
| `src/benitoite-m014/r50e-dbg`（git の作業木、detached、未コミットの差分あり） | 書き出しの一時の差分と案 B2 の差分を入れた作業木。案 B1 の差分は `r50e-inputs/b1-with-dump.diff`、案 B2 は `r50e-inputs/b2-with-dump.diff` | 781 MB |
| `src/benitoite-m014/r50e-target-dbg` | 上の作業木の `CARGO_TARGET_DIR` | 1.3 GB |
| `src/benitoite-m014/r50e-inputs` | 入力・変種・台本・二分探索の記録・各版の CLI の写し | 218 MB |

（場所はホームの下の相対の道である。）作業の後の空きは約 124 GB だった。
