# V10.03 の版と移行の案内のレビュー

担当は Claude（Opus 5.5 のサブエージェント）。2026-11-30。対象は `f035f2dd72ae5353812bc071dd5e1c2feb88ef6f..3cb1519b510398f13a5940d3dec41545b23811d2` と記録 `v10/v10.03/`（results.md・versions.md・checks-to-run.md）である。旧版は `v0.0.13` のタグと比べた。読むことと git の読み取り、作業木のファイルの SHA-256 の照合（Python）だけを行い、ビルド・試験・ネットワーク・ssh は使っていない。以下の「再現が要る」は、机上で導いた反例であり、実行して確かめてはいない。

## 判定

条件付きで可とする。重-1 を直し、中-1〜中-3 を再現して登録するか登録しない理由を記録し、中-4 の指紋を直すことが条件である。登録した四項目の内容、文言の置き場所、テストの期待の作り方、期待台帳の更新、版の表は、確かめた範囲で正しい。

## 確かめたこと（問題がなかった点）

- **入口の設定と依存**: `v0.0.13` の `modules/load.rs` は `pending.kind == ModuleKind::Entry` なら入口の形にかかわらず `read_config` を呼んでいた。今の木は `entry_form == Some(EntryForm::Project)` のときだけ呼ぶ。単体の入口の `dependency` は `check_header_at` が E0932 にする。登録の内容と一致する。
- **`ScopeError`**: 旧版の構成子は `InvalidPattern`・`InvalidTarget`・`InvalidPortRange`・`InvalidPort`・`OutsideScope`・`PortOutsideScope` の六つで、今は `At(AtDetail)` が加わり七つである。`Scope.checkPathIn` の実行時の処理は、範囲の種類の取り出しが `RangeExpr::Absolute` に変わった以外は同じで、失敗は従来の `checked_scope::Failure` から作る。「従来の絶対形の API の動作は変わらない」という記述は実装と合う。`AtDetail` の欄に `Float` はなく、`ScopeError` は等値型・鍵の型のままである。
- **`Range` の引数名**: 旧版と今の `Range.bnt` の公開署名を比べると、引数名が `value` から `checked` に変わった関数は `minimum`・`maximum`・`value`・`lengthMinimum`・`lengthMaximum`・`checkedLength`・`lengthValues`・`indexValue`・`indexValues`・`get` の 10 個で、登録・CHANGELOG・06-09 の列挙と数も名前も一致する。ほかの標準ライブラリの公開関数（Bytes・List・Map・Set・String・NonEmptyList・Property・Process など）で引数名が変わったものはない。
- **`NonEmptyList`**: 旧版の `@opaque public record NonEmptyList[T]` が `public type NonEmptyList[T] = List[T]{xs | 0 < List.length(xs)}` になった。01-06 の規則で利用者は標準の型クラスを標準の型に実装できないので、旧版で書けた実装は利用者定義の型クラスに限られる。登録の範囲はこれと一致する。表示・等値・鍵の順・変性の変化は CHANGELOG の「Refined standard signatures and checks」に別記してあり、設計者の答え 1 に沿う。
- **旧版の例の受理**: `v0.0.13` から今までに変わった `testdata/` の `.bnt`（`package.bnt` を除く）は、コメントと言語の版の行だけが変わっていた。変わった `.diag.json` で診断の符号が変わったものはない。旧版のゴールデンの範囲では、登録の外で旧ソースの判定が変わった形は見つからなかった。
- **文言の置き場所**: 要約と案内は `modules/text.rs` の `REFINEMENT_RELEASE_CHANGE`・`REFINEMENT_RELEASE_MIGRATION` にあり、`BREAKING_CHANGES` はそれを引くだけである。06-09 の表の 0.0.14 の行は、登録の文言の内容（五つの手順と CHANGELOG の参照）をすべて含む。
- **CHANGELOG の規約**: 0.0.14 の節に性能の増減はない。保証については「静的な上限であり、実行時の権限制御もファイルシステムの隔離も行わない」と書き、未実装の保証を約束していない。内部交換の版と package の互換は別の段落に分けてある。
- **テストの期待**: `modules/package.rs` と `modules/tests.rs` の注記と案内の期待は、`text::` の定数を引かずに文字列リテラルで書いてある。現行版の受理、0.0.13 の E0908（注記と案内が 0.0.14 の一件だけ）、`99.0.0` の E0907、それより前の版で古い順に並ぶ案内を、本番の `BREAKING_CHANGES` に対して確かめている。`package_command.rs` の移行の対照（旧版では E0908 で更新を断る、版を直すと E0919、`package update` の後に `check .` が通る）のハッシュもリテラルである。
- **期待台帳**: `formal-surface-expectations.json` の前後 524 行を、`evidence` の `bytes`・`sha256` と `location` の `start`・`end` を除いて比べると、全行が一致した。変わった行は 152・153・156・157・158 の 5 行で、位置の変更はない。この 5 行の証拠の大きさと SHA-256 は作業木のファイルと一致した。results.md の表（更新 5、SHA-256 5、バイト数 1、位置 0）と合う。
- **lock**: 二つの lock の差は、パス依存 `benitoite` の `version` が `0.0.13` から `0.0.14` になった 1 行ずつだけである。
- **日本語版**: 01-02 と 06-09 の訳の元の blob SHA-1 は、`3cb1519b5` の英語版の `d614551264c5a42bf10f7b2e9ec0ffcfbe3b4ec9` と `ee64cbedaa50a0f7a405b378021f149b11c73d92` に一致する。`#` で始まる行の数も両版で同じである（38 と 11）。06-09 の表の 0.0.14 の行と【決定】の段落の訳は英語版と対応している。
- **版の表**: versions.md の値は実装の定数と一致した。corpus 21（`exchange_version.rs`、Lean の `corpusVersion`）、table 10（`named.rs`）、coverage 8 と coverage-program 9（`coverage_export.rs`、Lean の `coverageVersion`・`coverageProgramVersion`）、区間 3・Surface 18（`interval.rs`、Lean の `exchangeVersion`・`embeddedSurfaceVersion`）、derive の inventory 5・意味ハッシュ 5・`3.2.0-refinement`（`derive.py`。旧版は 4・4・`3.1.0-syntax-batch5`）、CLI の `formats`（`version`・`diagnostics`・`checkReport`・`effectLimit`・`loaderEnvironment`・`skillList`・`skillDocument` が 1、`testResults`・`testCheckReport` が 1 と 2）、`DEFAULT_PROOF_STEPS` の 100,000 である。
- **一括置換**: 今の木に残る `0.0.13` は、過去の版の表と案内、テストの旧版の行、`package_command.rs` の旧版の対照、E0909 を確かめる二つの入力（`imported-header/Helper.bnt`・`package-header/deps/textkit/Slug.bnt`。取り込まれたモジュールでは版を検査しないので値は判定に効かない）、Skill の版を固定したリンク（軽-4）である。旧版の対照を壊した置換は見つからなかった。`doc_inherits_settings_observed_before_files_change` の未来版を `0.0.14` から `99.0.0` に変えたのも適切である。

## 重

### 重-1 `Range` の 10 関数を関数値として高階関数に渡す旧ソースの移行が、案内にない

- **場所**: `CHANGELOG.md` の「Incompatible changes and migration」の `Range` の行、`crates/benitoite/src/modules/text.rs` の `REFINEMENT_RELEASE_MIGRATION`、`docs/design/06-tooling/06-09-packages.md` の互換表の 0.0.14 の行と日本語版、`docs/reference/benitoite.md` の「Migrating to 0.0.14」と日本語版。
- **問題**: 01-06 は、関数型の等しさに各位置の引数名の一致を含め（「Function types are equal when ...」の段落）、高階の呼び出しに渡す関数の引数名が要求する関数型と一致することを求める（「Regardless of positional vs. named call style ...」の【決定】）。0.0.14 の CHANGELOG も、引数名と順序が受理を制約し続けると書いている。`List.map` の `f` は `function(value: T) -> U` なので、0.0.13 では `List.map(xs: checks, f: Range.value)` のように引数名が `value` の Range の関数をそのまま渡せた。0.0.14 では引数名が `checked` になるので、この呼び出しは型の不一致になる。今の案内が扱うのは「名前付きの呼び出し」と「利用者が書いた関数型の注釈」だけである。この場合に書き換えるのは標準の高階関数の型ではなく、渡す側を lambda で包むことであり、案内からは導けない。`Option.map` や `Result.map` など、関数の引数名が `value` の標準の高階関数でも同じことが起きる。
- **修正案**: 三か所の文言に一文を加える。例えば CHANGELOG の行に「Passing one of these functions as a value where the expected function type names its parameter `value`, such as `List.map(xs: checks, f: Range.value)`, needs a lambda: `f: lambda(value) return Range.value(checked: value) end lambda`.」と書く。E0908 の案内にも「wrap affected Range functions passed as function values in a lambda」に相当する句を足す。登録の前に、別機の .08 の候補 CLI で、旧候補が受理し現候補が拒否すること（符号を記録する）と、案内の lambda で現候補が受理することを確かめる。lambda の結果型が lambda の引数を参照する依存型になるので、包んだ形が `U` の推論で通ることも同じ回で確かめる。

## 中

### 中-1 `NonEmptyList` の値を不変の位置の型引数へ推論で通すと、非空の事実が落ちる（再現が要る）

- **場所**: results.md「互換の分類」の `NonEmptyList` のソースの行、CHANGELOG の `NonEmptyList` の行。
- **問題**: 02-05 の【決定】（「Generic call type arguments not fixed by type-argument constraints ...」）は、注釈などで固定されない型引数が不変・負の位置に現れるとき、推論した頂上の篩を落として基の型にする。`NonEmptyList[T]` は頂上に篩を持つ別名になったので、注釈のない `bind r <- Reference.new(value: nel)` の型引数は `List[Integer]` になると読める。0.0.13 では名目型 `NonEmptyList[Integer]` のまま保たれたので、続く `NonEmptyList.head(value: Reference.get(reference: r))` は受理された。今は空でないことを示せず E0474 になるはずである。注釈なしで `Map` の鍵や `Set` の要素に入れ、`Map.keys` などで取り出して `NonEmptyList` の関数に渡す形も同じ類である。`typeck/tests/refinement.rs` の「partial stored in reference still defaults its argument」は、この既定化を穴のある部分適用で確かめている。ただし、その形は旧版でも拒否されたので、旧ソースの移行の根拠にはならない。
- **修正案**: .08 の候補 CLI に、旧候補で受理される `Reference.new(value: nel)` → `Reference.get` → `NonEmptyList.head` の対照と、`Set.fromList` を経る対照を加えて再現する。再現したら、E0908 と CHANGELOG の `NonEmptyList` の行に「不変の位置へ入れるときは `bind r: Reference[NonEmptyList.NonEmptyList[T]] <- ...` のように型を注釈する」という案内を加える。再現しなければ、その理由を results.md に記す。

### 中-2 `Property.integer` の境界の一方を固定した部分適用が E0478 になりうる（再現が要る）

- **場所**: `crates/benitoite/src/prelude/stdlib/Test/Property.bnt` の `integer`、results.md「互換の分類」。
- **問題**: `Property.integer` の結果型は、旧版の `Result[Gen[Integer], String]` から `Result[Gen[Integer{x | low <= x and x <= high}], String]` に変わった。`typeck/calls.rs` の `HoleTelescope::result` は、結果型の頂上の篩が固定した引数を読むときは篩を落として受理する。一方、型引数の内側の篩が固定した引数を読むときは `ty_mappable` が偽になり、`InnerResultReadsArgument`（E0478）を返す。したがって、0.0.13 で書けた `Property.integer(low: 0, high: _)` や `Property.integer(low: _, high: 10)` のような部分適用は、今は E0478 になると読める。0.0.13 に公開されていた関数で、型引数の内側に引数を読む篩を持つ結果型になったのは、標準ライブラリでは `Property.integer` だけである（`listOfLength`・`stringOfLength` は新設）。
- **修正案**: .08 で、旧候補が受理する一方を固定した部分適用と、パイプで直ちに適用する形（02-05 の例外に当たる）を対照にして再現する。再現したら、CHANGELOG と E0908 に「lambda で包む」案内を加える。再現しなければ、results.md に理由を記す。

### 中-3 新しい W0405 は `--deny-warnings` の旧ソースを不合格にしうるが、CHANGELOG にない

- **場所**: CHANGELOG の 0.0.14 の節。`crates/benitoite/src/types/scope/warnings.rs`、01-07「Closed scope arguments」の W0405 の【決定】、02-10 の W0405 の【決定】。
- **問題**: W0405（IPv4 射影の IPv6 だけを表す host の条件）は `v0.0.13` の後に加わった（`git log -S W0405 v0.0.13..` の最初は L50 群 K のコミット）。0.0.13 の CHANGELOG のとおり、こうした条件はパターンとしては受理されていた。今は、効果・型・別名の閉じた範囲の引数と、`Scope.checkHost`・`Scope.checkEndpoint`・`Http.checkRequestIn` の既知のパターンに対して警告が出る。同じソースが `--deny-warnings` では不合格になる。0.0.10 と 0.0.12 は、新しい警告を `--deny-warnings` の非互換として CHANGELOG の表と E0908 の案内に載せていた。0.0.14 の節には W0405 の記述が機能の追加としてもない。W0406 は新しい `checkPathInAt` だけに出るので、旧ソースには当たらない。
- **修正案**: CHANGELOG の非互換の表に「IPv4 射影の IPv6 だけを書いた host の条件が W0405 を出し、`--deny-warnings` では不合格になる。IPv4 の形で書き直す」の行を加える。E0908 の案内に含めるかは、0.0.12 の前例（警告を案内に含めた）と答え 1 の「書き換えが要ると確かめた形だけ」に照らして設計者に問う。

### 中-4 候補 CLI の指紋の台帳が、lock の同期と後の修正で古くなっている

- **場所**: `v10/cli-inputs/sha256.tsv` の 2 行目（`Cargo.lock`）と 661 行目（`crates/benitoite/tests/declarations.rs`）。results.md「追記 台帳の指紋と位置の照合」の表の「716 行の大きさと SHA-256 が作業木と一致」。
- **問題**: 2 行目の `075ddfa31b648a04…` は lock を同期する前の `Cargo.lock` の値である。対象の終わりの `3cb1519b5` では `31aec6efdf14b4aa…` になっており、一致しない。さらに対象の後の `03538e606`（inventory の試験の依存のハッシュの修正）で `declarations.rs` が変わったので、HEAD では 661 行目も一致しない。作業木で全 716 行を照合したところ、この 2 行だけが食い違った。cli-expectations.md の手順 1 はこの台帳の照合から始まるので、このままでは .08 が最初の段で止まる。results.md の「一致した」は版の書き換え直後の作業木についての記述で、今の木には当たらない。
- **修正案**: 二つの行を今の値に直す。results.md の追記に、lock の同期（`3cb1519b5`）と `03538e606` の後に再照合したこと、変えた行を記す。

## 軽

### 軽-1 ファイルを指定した入口では、旧プロジェクトに E0908 の案内が届かない場合がある

- **場所**: CHANGELOG の非互換の表の最初の行。
- **問題**: `language` と依存を `package.bnt` にだけ書いた旧プロジェクトを `benitoite run main.bnt` で動かすと、今は設定を読まないので、E0908 も E0932 も出ない。依存の取り込みは、プロジェクトの指定を示さない E0318（cannot find module）になる。隣の設定を読まないことに警告を出さないのは既決（O162）である。そのため、この場合の手掛かりは CHANGELOG の記述だけになる。
- **修正案**: 同じ行に「この場合は E0908 が出ず、依存の取り込みは E0318 になる。`package.bnt` のあるディレクトリでは `benitoite run .` を使う」という一文を加える。

### 軽-2 06-09 の案内の性質を述べる段落に 0.0.14 がない

- **場所**: `docs/design/06-tooling/06-09-packages.md` の互換表の直後の段落（「Guidance through 0.0.12 refers to CHANGELOG ...」）と、日本語版の同じ段落（「0.0.12 までの案内は CHANGELOG を参照する。…」）。
- **問題**: この段落は、案内ごとに CHANGELOG の節を名指すか、宣言とハッシュの更新を促すかを列挙している。0.0.13 までしか書かれておらず、0.0.14 の案内（節を名指し、宣言の更新と `package update` によるハッシュの再計算を促す）が抜けている。直後の【決定】は「移行の手順を示し、CHANGELOG の該当する節を参照する」としか書いておらず、宣言とハッシュの更新には触れていない。
- **修正案**: 両版の段落の末尾に「Guidance for 0.0.14 names its CHANGELOG section and prompts updating `language` declarations and recomputing dependency hashes with `benitoite package update` after reviewing source and dependencies.」と、その訳を加える。英語版の blob が変わるので、日本語版の訳の元の SHA-1 も更新する。

### 軽-3 results.md に lock の同期と対象の後の修正の記録がない

- **場所**: `v10/v10.03/results.md` の「テストと引き継ぎ」の最後の段落（「二つの lock … は変更しなかった。… lock の同期は別機で行う」）。
- **問題**: lock の同期は `3cb1519b5` で済んでいる。どの機械でどのコマンドを使ったか、前後の差の確認は記録されていない。`03538e606` で直した inventory の試験の依存のハッシュは、results.md の「固定値は旧値との一致を確認してから … 再計算した」の照合から漏れていた。その経緯も記録されていない。
- **修正案**: 同期の機械・コマンド・前後の差（`benitoite` の版の 1 行ずつ）と、`03538e606` の原因（どの固定値の棚卸しから漏れたか）と処置を追記する。

### 軽-4 同梱の Skill の版を固定したリンクが `v0.0.13` を指している（.04 への申し送り）

- **場所**: `crates/benitoite/skill/SKILL.md`（2 か所）、`references/common-mistakes.md`・`idioms.md`（2 か所）・`inspection.md`・`language-comparison.md` の `blob/v0.0.13/` のリンク。
- **問題**: Skill は一緒に配られた版だけを説明する。0.0.14 の実行ファイルに埋め込む文書が、0.0.13 のタグの reference を指している。単位表では Skill は .04 の担当で、.03 の範囲ではない。
- **修正案**: .04 で `v0.0.14` へ直すか、生成器の版の参照を確かめる。手で書く `SKILL.md` と生成物の両方を対象にする。

### 軽-5 旧版のゴールデンを根拠に使っていない

- **場所**: results.md「互換の分類」の根拠の段落。
- **問題**: 分類の根拠は旧版のソースと契約の読み取りだけである。「旧版の `testdata/` の全プログラムがコメント以外は変わらず、診断の符号も同じまま通る」ことは、登録の外に非互換がないことを支える証拠になるが、記録されていない。重-1、中-1〜中-3 は、このゴールデンが覆っていない形である。
- **修正案**: 根拠に、旧版のゴールデンの比較（変わったファイルの数と、符号の変化が 0 件であること）と、覆っていない形を .08 の対照で確かめることを加える。

## 数

重 1、中 4、軽 5。
