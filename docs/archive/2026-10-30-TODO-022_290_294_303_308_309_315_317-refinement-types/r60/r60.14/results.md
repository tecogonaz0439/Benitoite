# R60.14 の結果

基準 B_WORK は `579f48db8cb92c7b83a91e217b541fd487023690`（R60 の統合の枝 `m014/r60-int` の先頭。群 A・群 A の直し・R60.09・R60.10・R60.13 を取り込み済み）、作業ブランチは `m014/r60.14` である。単位の定義は [units.md](../units.md) の R60.14 の行、欄の形は [signatures.md](../signatures.md) 第2.2節、出す範囲は [detail.md](../detail.md) の J-R60-1（案 A）と J-R60-4（案 A）に従った。ビルドと試験は intelmacmini の作業木 `~/src/benitoite-m014/r614`（`r613` の target を写して使った）で行い、手元（m4macmini）では走らせていない。

## 1. 変えたこと

`check --report=json` の `targets[0].main` に、`effects` と並べて任意の欄 `contracts`（版 1）を置いた。`bounds`・`expanded`・`aggregateEffects`・`schemaVersion`・`--version=json` の `formats`・受理と拒否・`--allow-effects` の照合（`effect_limit::check` は `FunctionContract.effects` の名前だけを読む）は変えていない。

| ファイル | 追加 | 削除 | 関数・項目 |
|---|---:|---:|---|
| `crates/benitoite/src/cli/inspection.rs` | 183 | 4 | `ContractAtom`・`AtomOrigin`・`OriginKind`（追加）、`FunctionContract.atoms`（追加）、`function_contract`（原子の集め方）、`contract_atom`・`io_all_expansion`・`declared_references`・`written_scope`・`contract_scope_value`・`base_name`（追加。`contract_scope_value` 以外は非公開） |
| `crates/benitoite/src/cli/check_report.rs` | 120 | 8 | `CheckObservation`（追加。`observe`）、`contracts_value`・`observed_value`・`location_value`（追加）、`main_value`・`value`・`prepare_value`・`run_check`（観測を一度だけ作って渡す） |
| `crates/benitoite/tests/cli_process/scoped_reports.rs` | 275 | 0 | 第4節 |
| `crates/benitoite/tests/cli_process.rs` | 4 | 0 | `report_without_interval_extension`（旧受け手の形の照合で `contracts` も除く） |

### 1.1 原子と出どころの作り方

- 原子は、宣言上限（`decl_types` の Scheme の効果）の構造上異なる `(名前, RangeExpr)` ごとに一つで、名前・範囲の順に並べる。`bounds` と違い、起点付きを all に写さず、写した後の同じ原子をまとめることもしない。
- 出どころは、型検査が残した `effective_effects` の `origins`（関数の `uses` を先、ファイル単位の宣言を後に並べた元宣言の列）から、その原子を加えた宣言を全て集める。種類は、元宣言が `IO.All` の展開なら `ioAll`、ファイル単位の宣言なら `file`、それ以外は `uses` とする。`IO.All` の判定は、一つの参照が複数の原子を加えるのは `IO.All` の展開だけであることを使い、加えた原子が全て `in_io_all` の組み込みであるかで見る（import の書き方で変わる修飾名の綴りを読まない）。位置は元宣言の位置（効果の参照の全体。`IO.All` は `IO.All` を書いた位置）である。
- 出どころの無い原子は、検査済みの表の不整合として `InternalError` にする（型表の原子は元宣言の和であり、型検査を通ったプログラムでは起きない）。
- 字面 `written` は、出どころの位置と解決した範囲（`resolved.scopes`）が一致する効果の参照を、入口の関数の `uses` とそのファイルの単位の `uses` から引き、その原子の要素（群の略記なら原子ごとの要素）の値を書いた順にコンマと空白で区切る。範囲引数の無い原子と `IO.All` の展開は null である。複数の出どころがあるときは、最初に字面を持つ出どころ（関数の `uses` が先）の字面を使う。

### 1.2 観測

`CheckObservation::observe` は、`run` が実行の入力を作る `runtime::run::run_input` を、check の入口と CLI の作業ディレクトリ（`CliEnv.working_directory`。`run` と同じ値）で一度だけ呼び、その `PathEnv` を持つ。check のための別の解決の規則は作っていない（root は入口ファイルを canonicalize した親、cwd は canonicalize した作業ディレクトリ、home は HOME を canonicalize した値か未束縛。02-09「パスの起点の固定と実行の準備」）。大域の可変状態は足していない。

| 範囲 | `observed` |
|---|---|
| 絶対の範囲・all | null |
| `root`・`cwd`・`home` で解決できた | `{"at": "check", "path": <起点の語の後に幹をつないだ絶対パス>}`（木は幹。06-01 の `pathTree` の `path` と同じく `/**` を付けない） |
| `work`・`tmp`（`run_input` が登録しない） | `{"at": "check", "unresolved": "notRegistered"}` |
| `secrets`（`run_input` が登録しない） | `{"at": "check", "unresolved": "notRegistered"}`。登録された σ を受けたら不整合として `InternalError` |
| `home` が未束縛（HOME の未設定・解決不能）、または root・cwd の解決に失敗して `run_input` が失敗した | `{"at": "check", "unresolved": "unavailable"}` |

## 2. `contracts` の形と signatures.md 第2.2節の例との対応

例と同じ入力（ファイル単位の `uses Console.Write` と `function main() -> Unit uses File.Read["data/**"]`。試験の `example` の行）の出力は次の形である。キーの順は serde_json の出力順（辞書順）、パスは試験の一時ディレクトリを `/tmp/…/project` と略した。

```json
{"version": 1, "basis": "declaredUpperBound", "atoms": [
  {"name": "Console.Write", "written": null, "scope": {"kind": "all"}, "observed": null,
   "origins": [{"kind": "file", "location": {"file": "…/example.bnt", "start": {"line": 4, "column": 6, "offset": …}, "end": {"line": 4, "column": 19, "offset": …}, "label": ""}}]},
  {"name": "File.Read", "written": "data/**", "scope": {"kind": "basedPathTree", "base": "root", "path": "data"},
   "observed": {"at": "check", "path": "/tmp/…/project/data"},
   "origins": [{"kind": "uses", "location": {"file": "…/example.bnt", "start": {"line": 5, "column": 30, "offset": …}, "end": {"line": 5, "column": 50, "offset": …}, "label": ""}}]}
]}
```

| 例の欄 | 実装 | 違い |
|---|---|---|
| `version`・`basis`・`atoms` | 同じ | なし |
| `name`・`written`・`scope`・`observed`・`origins[].kind`・`origins[].location` | 同じ欄と値の種類 | 原子の順は名前の順（例は `File.Read` を先に書いた）。位置は効果の参照の全体で、終わりは `]` の直後（例の `end` の offset 48 は `]` の前で、1 少ない） |
| `scope.kind` の七種 | `all`・`pathExact`・`pathTree`・`endpoint`（bounds と同じ形）と `basedPathExact`・`basedPathTree`（`base`・`path`。`.` は空文字列）・`secrets` | なし |

## 3. 推す案で進めた点と計画からのずれ

- `written` の値: 解析の段が解読した要素の値（`ScopeArgKind`）から作り、元のソースの span の文字列を切り出していない。units.md の R60.14 の行は「字面を元のソースの span から取る」とするが、`function_contract` が受け取る `CheckedProgram` はソースの表を持たず、ソースを渡すには共有の `function_contract`・`main_contract`・`inspect_main`・`inspect_tests` と 6 か所の呼び手の引数を変える必要がある。解読した値はエスケープを書いた場合だけ元の字句と違い（例: `"\u{64}ata/**"` は `data/**` と示す）、それ以外は引用符の内側の字句と同じである。例の `"written": "data/**"` も引用符を含まない形なので、例と合う。endpoint は要素をコンマと空白で区切る（`API.Example.com, 443..445`）。元の字句そのものが要るなら、ソースの表を渡す形に改める（関数の引数の追加）。
- `observed` の未確定の理由に、例の `notRegistered` のほか `unavailable`（HOME の未設定・解決不能と、root・cwd の解決の失敗）を足した。check が登録しない起点（work・tmp・secrets）と、登録を試みて解けなかった起点を分けるためである。どちらも別の起点で代用しない（DET-R11 の弱め方をとらない）。
- 原子の並びは名前・範囲の順（`bounds` と同じ順序の付け方）とした。例は原子を二つ並べただけで順序を定めていない。
- `contracts` は check の main の報告にだけ置いた。`test --check` の `tests[]` と doc の報告は units.md の R60.16 の受け持ちであり、`contracts_value` と `CheckObservation` はそのまま使える形（`cli` の下から見える `pub(super)`）にした。`FunctionContract.atoms` は test・doc の経路と `run --allow-effects` の経路でも作られる（共有の `function_contract` のため）が、読むのは今は check の報告だけである。
- 範囲の表示の補助 `contract_scope_value` は `inspection.rs` に置いた（既存の `scope_value`・`host_value` を使うため）。signatures.md 第3節の名前（`ContractAtom`・`FunctionContract.atoms`・`contracts_value`・`CheckObservation`）は変えていない。`AtomOrigin` の欄は `kind`（`OriginKind`）と `location` とした。

## 4. 足した試験

試験は `tests/cli_process/scoped_reports.rs` に置いた。test-audit の作成時の関門に従い、出どころ三種・起点ごとの観測・字面の形を一つの表の試験の行とし、依存の配置の確かめは既存の試験に二つの照合を足した。

| 試験 | 入力 | 確かめること |
|---|---|---|
| `entry_contracts_report_declared_atoms_with_origins_and_check_observations`（追加） | 5 行。`example`（signatures.md 第2.2節の例と同じ二原子）、`bases`（`{root}/data/a` と `{cwd}/in/**` の群、`~/notes.txt`、`{work}/out/**`、`{tmp}/t`、`{secrets}`、`/etc/hosts`）、`home-unset`（HOME を除いた `~/notes.txt`）、`merged`（関数の `File.Read["data/**"], IO.All` とファイル単位の `File.Read["{root}/data/**"]`）、`endpoint`（`Http.Connect["API.Example.com", 443..445]` と範囲引数の無い `File.Read`） | 各行で `targets[0].main.contracts` の全体が、欄の定めから組み立てた期待と一致すること。期待の位置は入力のソースの字面から独立に数え、観測のパスは試験が独立に canonicalize したパス（unix では作業ディレクトリと HOME をシンボリックリンクにして、リンクを解いた値で観測すること）から作る。`aggregateEffects` が main の `effects` と同じで `contracts` を持たないこと |
| `dependency_based_contracts_report_from_the_entry_root`（照合を足した） | 依存のパッケージの `load` が `uses File.Read["data/**"]`、入口の main が同じ宣言 | `contracts` の原子が一つで、観測は入口のルートディレクトリからの `data`、出どころは入口の `main.bnt` の `uses` だけであること（依存の宣言の位置を混ぜない。O095） |
| `cli_process.rs` の旧受け手の形の照合（補助の変更） | 既存 | 成功した main に `contracts` があることを確かめてから除き、任意欄を除いた必須欄の形が変わらないこと |

出どころ三種の対応: `uses` は全ての行、`file` は `example`・`merged`、`ioAll` は `merged`（10 原子。名前の一覧は 06-01 と同梱 Skill の `inspection.md` の `IO.All` の展開の一覧から書いた）。同じ原子の複数の出どころ（`uses` と `file`）は `merged` の `File.Read` の行が確かめる。

### 4.1 観測を一度だけ行うことの確かめ方

`CheckObservation::observe` の呼び出しは `prepare_value` の一か所だけで、入口が決まった直後、検査の前に一度呼ぶ。報告の組み立て（`value` → `main_value` → `contracts_value` → `observed_value`）は作った `CheckObservation` の参照だけを受け取り、環境・作業ディレクトリ・HOME を読み直す経路を持たない（`git grep -n "run_input\|current_dir\|var_os(\"HOME\")" crates/benitoite/src/cli/check_report.rs` で、コメントを除くと `observe` の中の `run::run_input` の呼び出しと `prepare_value` の `CheckObservation::observe` の呼び出しの二行だけ）。全ての原子が同じ σ を読むことは、`bases` の行で root・cwd・home の三起点を同じ報告の中で観測して確かめた。解決の規則が実行と同じであること（リンクを解いた値）は、シンボリックリンクの作業ディレクトリと HOME の観測で確かめた。

## 5. `run` の固定値を保証しないことの説明（案。.22 で 06-01「main の非実行の検査報告」へ）

> 【決定】Target の `main` は、`effects` と並べて任意の欄 `contracts`（版 1）を持つ。`contracts.atoms` は宣言上限の構造上異なる原子ごとに、名前・ソースに書いた範囲引数（`written`。範囲引数の無い原子と `IO.All` の展開は null）・範囲（`scope`。bounds の四種に `basedPathExact`・`basedPathTree`・`secrets` を足した七種）・check の時点の観測（`observed`）・出どころ（`origins`。`uses`・`file`・`ioAll` と位置）を示す。`aggregateEffects` には置かない。本体の範囲付きの値の流れ（検査・拡大・渡し先）は出さない。理由: 入口の契約に現れない値を写すには型検査の内部の範囲の由来を報告へ写す必要があり、D36 の四項目のうち入口の契約に現れる「宣言」だけを出す。
>
> 【決定】`observed` は、check を起動した時点の入口と作業ディレクトリと HOME から、実行の入力と同じ解決（「パスの起点の固定と実行の準備」）で一度だけ求めた値である。root・cwd・home は解決した絶対パス、work・tmp・secrets は check に登録が無いので `{"at": "check", "unresolved": "notRegistered"}`、HOME の未設定・解決不能などで解けなかった起点は `{"at": "check", "unresolved": "unavailable"}` とし、別の起点で代用しない。`observed` は check の時点の参考の値であり、後の `run` が固定する値を保証しない。`run` は実行ごとに入口・作業ディレクトリ・HOME を改めて解決して固定するので、作業ディレクトリ・HOME・シンボリックリンクの先・入口の置き場所が check と run の間で変われば、run の起点は `observed` と異なる。起点付きの契約が run で指す対象は、run の実行前の確認（R70）が示す固定値で確かめる。

## 6. ゴールデンと報告の期待

書き直した・足したゴールデンと報告の期待のファイルはない（`testdata/`・`tests/**/expected*.json`・`report-expected.json`・生成 Skill の `crates/benitoite/skill/` の差分は 0 件）。R60.23 に渡す新旧の大きさと SHA-256 の行はない。`BENITOITE_BLESS=1` と `gen_skill` の作り直しは要らなかったので行っていない（work の `skill_generated` が生成物の不変を確かめた）。期待は全て試験の Rust のソースの中にある。

## 7. 検査

| コマンド | 終了 | 外側の時間 |
|---|---|---|
| `bash scripts/check.sh --level work --base 579f48db8cb92c7b83a91e217b541fd487023690 --test cli_process --test test_command --dry-run` | 0。選択は fmt・lint_default・lib_default・tests_related（cli_process・test_command）・source_rules・skill_generated・spec_tally | — |
| `bash scripts/check.sh --level work --base 579f48db8cb92c7b83a91e217b541fd487023690 --test cli_process --test test_command` | 0（`selected checks passed`。lib 2166 passed・34 ignored、cli_process 51 passed、test_command 52 passed。検査した HEAD は `3505b95de81fa87d7d55faefa2dbeb1c27bdcc08`） | 536 秒（最大常駐 6.2 GB） |

golden を変えていないので `--test golden` は足していない。途中で `cargo test -p benitoite --test cli_process scoped_reports`（7 件成功）と `cargo clippy -p benitoite --all-targets`（指摘なし）を直接走らせた。

作業の外側の時間は約 25 分（05:00〜05:25 JST。intelmacmini のビルド・試験の待ちを含む）。

## 8. 申し送り

- .16: `test --check` の `tests[]` に `contracts_value(contract, sources, &observe)` を置く。`CheckObservation::observe` は入口ごとに一度（`test` の入口が複数なら入口ごと）呼ぶ。doc（版 2）は置かない。
- .22: 第5節の文を 06-01 に書く。`written` が解読した要素の値であること（第3節の一つ目）と、`unavailable` の理由（第3節の二つ目）も書く。同梱 Skill の `inspection.md`（手で書く文書）に `contracts` の読み方を足すかを決める。
- 元の字句そのもの（エスケープを含む）を `written` に出す必要があれば、`function_contract` などにソースの表を渡す（第3節）。
