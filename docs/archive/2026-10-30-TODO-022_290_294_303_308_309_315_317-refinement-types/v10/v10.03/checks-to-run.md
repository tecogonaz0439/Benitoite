# V10.03 の別機での検査

リポジトリの根で行う。`B_WORK` は本単位の差分を適用する直前の取り込みの完全 ID とする。下の `--dry-run` の出力は実行前に保存し、選ばれた対象と分類不能を [work .03 の割り当て](../checks.md#四水準の割り当て)と照合する。実行は各単位一回であり、同じ検査を直接実行と重ねない。

## 1. 選択の事前確認

```sh
scripts/check.sh --level work --base "$B_WORK" --dry-run
```

lock を同期すると自動選択が変わりうるため、同期後にも名指しする回の `--dry-run` を行う。

## 2. 二つの lock の同期

```sh
git diff "$B_WORK" -- Cargo.lock fuzz/Cargo.lock
cargo update --offline -p benitoite
cargo update --offline --manifest-path fuzz/Cargo.toml -p benitoite
git diff --check "$B_WORK" -- Cargo.lock fuzz/Cargo.lock
git diff "$B_WORK" -- Cargo.lock fuzz/Cargo.lock
```

前後を比較し、両方でパス依存 `benitoite` の版だけが `0.0.13` から `0.0.14` に変わったことを確認する。他の依存の版・ソース・チェックサムを変えない。キャッシュ不足なら不足した依存を確認し、対象を絞った同じコマンドで同期する。一括更新はしない。

## 3. work .03 の名指し

下は Bash での例である。既定の lib 全件、整形、既定 clippy、ソースの規約、変更した統合テスト、仕様印、仕様と reference の例、同梱 Skill の文書例と生成物を確認する。`golden`・`declarations`・`test_command`・`desugar_export` も、それぞれ現行版に追随した入力の読者なので指定する。自動選択に不足があれば、同じ回の名指しに加えてから走らせる。

```bash
rust_checks=fmt,lint_default,lib_default,tests_related,source_rules,spec_tally,spec_examples,reference_examples,skill_docs,skill_generated,python_syntax,migrate_selftests
work_tests=(--test package_command --test cli_process --test build_info
            --test golden --test declarations --test test_command --test desugar_export)
scripts/check.sh --level work --base "$B_WORK" --only "$rust_checks" "${work_tests[@]}" --dry-run
scripts/check.sh --level work --base "$B_WORK" --only "$rust_checks" "${work_tests[@]}"
```

`skill_generated` は生成を走らせて前後の差を調べる。差が出た場合は .04 の担当と出力を照合する。版・仕様例のために生成物を手で直さない。

許諾と二つの lock の勧告は、同期済みの同じ入力に対して `cargo-deny` のある機械で一回行う。Rust 側と同じ機械で行える場合は上の `--only` に加える。分担する場合は次のとおり。

```sh
scripts/check.sh --level work --base "$B_WORK" --only licenses,advisories --dry-run
scripts/check.sh --level work --base "$B_WORK" --only licenses,advisories
```

既存の `migrate_selftests` は derive を走らせない。変更した意味ハッシュの移行試験だけを別に実行する。

```sh
cargo build --offline -p benitoite --bin benitoite --example derive_inventory
python3 -B tools/derive/test_derive.py Management.test_older_inventory_record_requires_new_review_and_protects_old_body
```

## 4. 版表と比較への引き継ぎ

```sh
target/debug/benitoite --version
target/debug/benitoite --version=json
```

処理系と報告の版を [版の表](versions.md)と照合する。CLI の各形式の版を 0.0.14 へ一括更新していないことと、コミット・dirty・target の欄を確認する。同じ版の境界の実 CLI は [O120](../cli-expectations.md#o120) の候補の確認も参照する。交換の実際の読み戻しはこの回に重ねず、割り当て済みの全比較で行う。[ゴールデン診断の指紋](results.md#テストと引き継ぎ)は、その全比較の準備で期待台帳との照合に使う。ここでは台帳を更新しない。

| 残る手順 | 所要の見込み |
|---|---|
| 検査の選択と lock の同期・差の確認 | キャッシュが揃っていれば数分。不足時は不明 |
| 既定のビルドとテスト、文書例・生成物、許諾・勧告、derive の移行試験 | `--dry-run` 後に別機で見積もる |
| CLI の版表と差分の照合・レビュー | 不明 |
| .04 以降の候補の照合と受け入れ | [V10 の割り当て](../checks.md#四水準の割り当て)による |
