# O097 の構成子の等号と回帰テスト

2026-12-02 に、実装担当とは別の担当が組み込みの値の生成と統合テストの差分を読み、採用可と判定した。指摘は 0 件である。両ファイルの修正前後の大きさと SHA-256 は[実装の記録](../v10/v10.08/c1-ticket/evidence/implementation-source.json)に記す。

## 値の生成

候補 C の `Scope.AtDetail.failure(detail)` は、ソースに同じ構成子 `DynamicCondition` を書いても等号が偽になった。`patternBase(detail)` と `Some(Root)` の比較でも同じ違いが現れた。組み込みが引数のない構成子をヒープに確保し、ソースから評価した場合は即値のタグを返すことが原因である。パターン照合と JSON への変換は双方を同じ構成子として観測する。[候補 C の CLI の観測](../v10/cli-results.md)

修正した `allocate` は、子を評価した後、引数のない `Tree::Con` を `Value::Tag` にする。引数付きの構成子には、従来どおり評価済みの各フィールドを渡す。レビューでは子と兄弟の値の範囲を確認し、引数付きの構成子をこの分岐に入れる経路がないことを確かめた。

## 回帰テストと修正前の再現

`scoped_calls` の `at_dynamic_failure_details_equal_source_constructors` は、実際のコンパイラと VM を通し、Direct と Request の両方で診断と結果を読む。元のパターン、元の対象、解決したパターン、解決した対象を確認してから、失敗理由と基点をソースから作った値と等号で比較する。異なる構成子 `StaticIndex` と `Some(Cwd)` についても偽を要求する。統合テストは絶対パス `/other/a` で失敗を起こす。固定 CLI 入力では従来の相対パス `other/a` を使う。[固定票と入力](../v10/v10.08/c1-ticket/README.md)

候補 C `5beeec48237a76ea28af6f566c295c8745fdfbb5` に回帰テストだけを加え、mpgz690edgew で 09:21:54 から 09:21:57 JST に次を実行した。メモリ上限は 24 GiB、swap 上限は 0 である。

```sh
cargo test --locked -p benitoite --test scoped_calls at_dynamic_failure_details_equal_source_constructors -- --exact
```

1 件を実行し、Direct の結果が期待した `equal` に対して `both-details-not-equal` だったために失敗した。これは他の四条件と異なる構成子の負例が通り、対象の二つの等号がともに偽になった場合の値である。Cargo の終了値は 101、除外は 71 件。最初の表明で停止したので、このログから修正前の Request の結果は判定できない。テスト差分の SHA-256 は `ccae64dc7ddbd8bda3e0cbc50c749bbb468e4ce84a71260ab3abdbf89d8bd4af`、実行ログは 1,389 バイト、SHA-256 は `b60fbafaf077ea98284af12d17751b20091b47b50d07ccf5286f17b74a050178` だった。
