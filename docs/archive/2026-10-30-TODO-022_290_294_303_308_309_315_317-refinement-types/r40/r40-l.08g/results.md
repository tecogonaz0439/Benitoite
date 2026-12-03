# R40-L.08g 局所を挟む List.map の実入口の確かめ（Lean）

2026-11-20。基準 B_WORK は `0dd4775162484194d4e6e9666b2ae7e931a90338`（枝 `m014/r40-lean-merge`）、作業末の HEAD も同じである（git の書き込み操作はしていない）。担当は Claude（Opus 5.5 のサブエージェント）。群 B のレビュー RV-R40.B の軽-2（処理系が受理する形に、同じ入力の Lean の実入口の `#guard` が無い）を閉じる。

## 1. 結論

注釈の無い `bind ys <- List.map(xs: xs, f: f)` の後に `return ys` とする形を、Lean の実入口 `CheckAccept.checkProgramAccepted` は**証明書なしで受理**し、証明書を載せても受理する。処理系の受理と一致する。結果を `List.length(r) = List.length(xs) + 1` と主張する対照は、証明書の有無によらず型付けの段（`typing`・`kind = rejected`）で拒否する。

受理する入力では問い合わせが一つも出ない。let の型（List.map の署名の篩を引数で置き換えたもの）と、return の位置の期待の型（結果型）が構文的に一致するからである。R40-L.11e の `lengthMapLocalJson`（`List.length` の結果を挟む形）と違い、線形の推移を要さない。

## 2. 入力と判断

| 入力（Lean の定義） | BNT の字面 | `logicCertificates` | Lean の判断 |
|---|---|---|---|
| `mapReturnLocalJson` | 下の「入力」 | 空 | **受理**（`#guard accepted`） |
| `mapReturnLocalCertJson` | 下の「入力」 | 1件（鍵 `[0,0,1,1,0]`・`index 0`、`use 0`） | **受理**（`#guard accepted`） |
| `mapReturnLocalBeyondJson` | 下の「対照」 | 空 | 拒否（`#guard rejected`。型付け） |
| `mapReturnLocalBeyondCertJson` | 下の「対照」 | 1件（同上） | 拒否（`#guard rejected`。型付け） |

入力（依頼の形そのもの）:

```benitoite
function probe(xs: List[Integer], f: function(value: Integer) -> Integer) -> List[Integer]{r | List.length(r) = List.length(xs)}
  bind ys <- List.map(xs: xs, f: f)
  return ys
end function
```

対照（結果型だけを変える）:

```benitoite
function probe(xs: List[Integer], f: function(value: Integer) -> Integer) -> List[Integer]{r | List.length(r) = List.length(xs) + 1}
  bind ys <- List.map(xs: xs, f: f)
  return ys
end function
```

交換の入力の形は次のとおりである。

- 字面は `lengthMapLocalJson` を元にし、二つの header の `ret` を `List[Integer]{v | L(v) = L(xs)}`（`var 0` と `var 2`）に、本体の `rest` を `{"last":{"expr":{"local":{"index":0}}}}`（`return ys`）に替え、使わない `List.length` の組込みを除いた。List.map は `mapJson` と同じ `fn:103` の宣言を使う。
- 注釈の無い束縛の let の型は、書き出す型（値の引数の呼び出しを推論した型）である。`List[Integer]{v | L(v) = L(xs)}` が `Check.checkExpr` の推論した型と `rawTyEq` で一致することを `#guard` で確かめた（R40-L.11e の `lengthMapJson` と `tailAppendLocalJson` の guard と同じ方法）。
- 対照は、`"ret":` で始まる二つの欄（surface と core の header）だけを置き換えて作った。let の `"ty"` は同じ字面なので、鍵を含めて置き換えた。
- 証明書付きの二つは、`"logicCertificates":[]` を `{"path":[0,0,1,1,0],"index":0,"certificate":{"use":{"index":0}},"actions":[]}` に置き換えたものである。`[0,0,1,1,0]` は対照で return の位置に出る唯一の問い合わせの鍵であり、`use 0` はその前提の0番（`L(ys) = L(xs)`）を使う証明書である。

### 問い合わせ（[diagnostics.log](diagnostics.log)）

| 入力 | 問い合わせ | 位置 | 前提 | ゴール | 判定 |
|---|---:|---|---|---|---|
| 入力 | 0 | — | — | — | 受理 |
| 対照 | 1 | `[0,0,1,1,0]` | `L(var0) = L(var2)` | `L(var0) = L(var2) + 1` | `rejected`（自動の候補も、係数1の線形結合の探索も反証を見つけない） |

番号は問い合わせの文脈の de Bruijn の番号である（var0 = 返す値、var2 = `xs`）。両方の入力で、復号と準備が成功し、`outside` は空、構成子・record・実装名は真、未知の組込みは無かった。対照の実入口の出力は `EntryError.typing { path := [0, 0, 1], reason := "type or certificate check failed", kind := rejected }` である。

証明書付きの受理（`mapReturnLocalCertJson`）は、問い合わせが無いので証明書の表を引かない。この guard が確かめるのは、return の位置に前提をそのまま使う証明書を書き出す生成器があっても受理が変わらないことである。証明書付きの拒否（`mapReturnLocalBeyondCertJson`）は、鍵の合う証明書を引いても `use 0` がゴールと一致しないので、核の検査が断ることを確かめる。

## 3. 変更したファイル

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Exchange/UserRefinedEntryExamples.lean` | 入力の字面 `mapReturnLocalJson` と、置き換えで作る3件（`mapReturnLocalBeyondJson`・`mapReturnLocalCertJson`・`mapReturnLocalBeyondCertJson`）、`#guard` 5件（受理2・拒否2・let の型の一致1）。既存のモジュールに足したので `formal/Benitoite.lean` の import は変えていない |
| [diagnostics.lean](diagnostics.lean)・[diagnostics.log](diagnostics.log) | R40-L.11e の台本を写し、二つの入力の段ごとの評価と問い合わせを表示する |
| 本書 | 新規 |

公理・信頼条件・主な言明・既存の定理・既存の `#guard` の期待は変えていない。新しい公開の定義・補題は無い（非公開の字面と `#guard` だけである）。A-L は、例が使う実入口・準備・証明書の検査器が R40-L.11e の [axioms.lean](../r40-l.11e/axioms.lean) と同じで、今回は定義を加えていないので走らせていない。

逆の期待（受理と拒否の4件を否定し、let の型の guard の期待を篩の無い `List[Integer]` にしたもの）を作業木の外の写しに置いて単独検査し、5件とも `#guard` の失敗になることを確かめた。

## 4. test-audit の作成時の関門

1. 守る契約: 注釈の無い束縛で List.map の結果を局所に置いて返す形で、署名の篩が let の型に残り、結果型の長さの等号が問い合わせなしで閉じること。長さの合わない主張は、前提を使う証明書があっても断ること。
2. 失敗させる退行: 値の引数の呼び出しの結果の篩を let の型から落とす変更（受理の guard と let の型の guard）、return の位置の検査を省く変更（拒否の guard）、鍵の合う証明書の検査を弱める変更（証明書付きの拒否の guard）。
3. 既存の検査で捕まらない理由: `mapJson` は List.map の呼び出しを本体の最後の式に直接置き、局所を挟まない。`lengthMapLocalJson`・`lengthMapLocalCertJson` は局所を挟むが、`List.length` の結果を返す形で、問い合わせが線形の推移になる。局所の List をそのまま返す形は無かった。同じ補助（`prepared`・`ready`・`accepted`・`rejected`）を使い、準備の処理は増やしていない。
4. 差し込み口: 要しない。本番のコード・規則は変えていない。

## 5. 検査の記録

全ての lake は `LAKE_LOCK_DIR=<共有のロック> <main-repo>/private/tools/lean/remote-lake.sh claude <引数>` を formal/ で実行した（推論サーバ）。待ちはすべて0〜1秒だった。

| 検査 | コマンドの引数 | 終了 | 走った時間 |
|---|---|---|---|
| 段ごとの評価 | `env lean -M 12288 ../<改造>/r40/r40-l.08g/diagnostics.lean` | 0 | 2秒 |
| 例の単独検査 | `env lean -M 12288 Benitoite/Exchange/UserRefinedEntryExamples.lean` | 0 | 2秒 |
| 逆の期待の写しの単独検査 | `env lean -M 12288 <作業木の外の写し>` | 1（期待どおり5件の失敗） | 2秒 |
| 既定の build | `build` | 0 | 3秒（`Build completed successfully (2578 jobs).`、`Built Benitoite.Exchange.UserRefinedEntryExamples (1.8s)`） |

build の生の記録は 354,659 バイト、SHA-256 は `b65a93e938a522fb4f809d9001cd9cacb0b19690ad3694b6fe99aada7870deae` である。サーバ側の最大常駐量は測っていない。全比較は走らせていない。

## 6. 処理系への申し送り

- 処理系は現在 `logicCertificates` を交換しない（`tests/desugar_export/exchange.rs` が空の欄を補う）。この形は問い合わせを作らないので、証明書なしの書き出しのまま Lean と処理系の判断は一致する。
- 処理系が実際に書き出す JSON をこの実入口で確かめることは、この単位では行っていない。
