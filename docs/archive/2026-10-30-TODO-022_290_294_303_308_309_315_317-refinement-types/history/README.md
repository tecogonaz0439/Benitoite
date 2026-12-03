# 0.0.14 の集約前の開発履歴

保管時の本線と設計書の翻訳に使った2ブランチを Git bundle に収めた。本線には `v0.0.13` のコミット `71512dfb96ecce562818b8e29f375417668124cc` から保管までの2,438コミットがある。収録範囲の末尾は改造を保管したコミット `7218e1d7f` である。

| 収録したブランチ | 保管時の先頭 |
|---|---|
| `san_benito` | `7218e1d7fb4383f694b2160c3f37614df6908d03` |
| `m014/d10-en` | `5e940a35c2f4a12e9855aca359be0ed2eda03fe5` |
| `m014/d10-en-gemini-b22-partial` | `3df4d51777cf2e9fc9117d5bdff80696a801e05a` |

## 分割ファイルからの復元

[parts/](parts/) に `part-00` から `part-09` までの10ファイルを収録した。最初の9個はそれぞれ48 MiB、最後の1個は10,184,854バイトである。番号順に連結すると、元の `Benitoite-before-v0.0.14-squash-2026-12-03.bundle`（463,169,686バイト）に戻る。各ファイルの指紋は [parts.sha256](parts.sha256) に記録した。

このディレクトリで次を実行すると、各部分と結合後のSHA-256を照合し、一時ディレクトリに3ブランチを復元できる。`git`、`cat`、`shasum` を使用する。GNU の `sha256sum` を使う場合は `shasum -a 256` を `sha256sum` に置き換える。

```sh
restore_dir=$(mktemp -d)
bundle_path="$restore_dir/Benitoite-before-v0.0.14-squash-2026-12-03.bundle"
history_dir="$restore_dir/benitoite.git"
bundle_sha256=5f65cc9922050c253e3297d0bc4b83b363a0485fe0f7aacf0a59b2e6f2629fa2
shasum -a 256 -c parts.sha256 &&
  cat parts/part-0[0-9] > "$bundle_path" &&
  printf '%s  %s\n' "$bundle_sha256" "$bundle_path" | shasum -a 256 -c - &&
  git clone --bare --branch san_benito "$bundle_path" "$history_dir" &&
  git -C "$history_dir" bundle verify "$bundle_path"
```

## 履歴の読み方

復元後、同じシェルで3ブランチの先頭と今回の改造のコミットを表示できる。

```sh
git -C "$history_dir" show-ref --heads
git -C "$history_dir" log --oneline 71512dfb96ecce562818b8e29f375417668124cc..san_benito
```

検査に使った製品C3は `b34f502269fa717c98150c05cc792f2a10e42012`、受け入れの根拠をまとめたコミットは `690486f5b875920a03653d79da2536376e11b861` である。個々の判断や変更は、[改造の記録](../README.md)や[保管の検証記録](../v10/archive-checks.md)にあるコミットIDを `git -C "$history_dir" show` に渡して調べられる。
