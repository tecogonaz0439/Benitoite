# セキュリティモデル

> この文書は、[英語版](../../../design/07-quality/07-01-security-model.md)（`docs/design/07-quality/07-01-security-model.md`）の日本語の訳である。訳の元: 英語版 `docs/design/07-quality/07-01-security-model.md`（blob `bc4c23a7c16a8680abcc183f43b0107a5f2c4dd1`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

処理系（language implementation）が利用者に宣言する保証の範囲を定める。対象は、保証の前提とする脅威モデル（threat model）、エフェクト（effect）とハンドラ（handler）のそれぞれが保証すること、保証しないこと、保証が成り立つ条件、Agent Skills を実行するハーネス（harness）との分担である。

初回リリース版（first release）は、エフェクト（effect）の静的な検査だけを保証し、実行時の権限制御（runtime permission control）と OS のサンドボックス（OS sandbox）を持たない。隔離は、処理系（language implementation）を起動する側（ハーネス（harness）のサンドボックス、コンテナ、OS の権限）に委ねる。処理系（language implementation）をサーバとして動かす形（サーバモード（server mode））と、そこで加える実行時の権限制御（runtime permission control）・OS のサンドボックス（OS sandbox）・認証・監査の記録は、初回リリース版（first release）に含めない。その後、実験的（experimental）としてパッケージ（package）と外部の関数（external function）を加えた。本章はそれらの保証も定める。

## 前提

エフェクト（effect）とハンドラ（handler）の規則は[エフェクト](../01-spec/01-07-effects.md)で定める。[全体像](../00-overview/00-02-architecture.md)の「エフェクトと権限の置き場所」は、エフェクト（effect）の静的な追跡、ハンドラ（handler）、実行時の権限制御（runtime permission control）を別々の機構とする。影響の大きい操作は、ケーパビリティ（capability）の値ではなくエフェクト（effect）で制限する。本章は、静的な追跡（エフェクト（effect））と実行時の権限制御（runtime permission control）を分けて扱う（[目的と設計原則](../00-overview/00-01-goals.md)）。

本章でいう「保証」は、処理系（language implementation）が規則どおりに実装されていることを前提とする。処理系の不具合（internal error）による保証の破れは、[処理系のテスト戦略](07-03-compiler-testing.md)で扱う。

## 仕様

### 脅威モデル

【決定】本章の保証は、次の脅威モデル（threat model）を前提とする。脅威モデル（threat model）は、関係する者のうちどれを信頼するか、何を守るか、どこに信頼の境界（trust boundary）を置くかを定めたものである。保証は、この前提の範囲に限る。

#### 関係する者

| 関係する者 | 信頼 | 想定する振る舞い |
|---|---|---|
| 利用者 | 信頼する | 行いたい作業と、スクリプトに許可する操作を決める |
| コーディングエージェント（LLM と、それを動かすハーネス（harness）） | 信頼しない | 利用者の指示に沿ってスクリプトを書いて実行するが、誤りうる。読んだ文書やウェブのページに埋め込まれた指示に従い（プロンプトインジェクション（prompt injection））、攻撃者の意図した操作を試みうる |
| スクリプト | 信頼しない | 主に LLM が書いたものであり、利用者の意図と違う操作や、攻撃者が紛れ込ませた操作を含みうる |
| 依存のパッケージ（package。手元のパスのディレクトリ） | 信頼しない | スクリプトと同じく、利用者の意図と違う操作を含みうる。`hash` を書かなければ中身を確かめない。書いても、照合と読み込みの間の書き換えは防がない |
| 外部の関数（external function）のコンポーネント（component） | 信頼しない | 不正なバイナリや、コンパイルに多くの時間とメモリを要する内容を含みうる。`check` でも Cranelift でコンパイルする |
| スクリプトが受け取る外部の入力（ファイル、HTTP の要求、外部コマンドの出力、環境変数） | 信頼しない | 形式の誤りや、悪意のある内容を含みうる |
| 同じ機械の、ほかの OS の利用者 | 信頼しない | 利用者のファイルとプロセスに近づくことは、OS の利用者の分離で防ぐ |
| 処理系（language implementation）、処理系（language implementation）が依存するクレート（Wasmtime を含む）、OS | 信頼する | 規則どおりに動くことを前提とする。これらの不具合を突く攻撃は、保証の外である（後述の「ハーネスとの分担」） |

#### 守るもの

- 利用者のファイル。特に、秘密を含むもの（SSH の鍵、サービスの認証の情報など）。
- 外部に作用する操作（ファイルの書き込み、外部コマンドの起動、ネットワークの通信）が、利用者の許可の範囲に収まること。

#### 信頼の境界

【決定】初回リリース版（first release）の信頼の境界（trust boundary）は、処理系（language implementation）を起動する側（ハーネス（harness）のサンドボックス、コンテナ、OS の権限）と、その中で動く処理系（language implementation）とスクリプトの間だけにある。処理系（language implementation）は、スクリプトの操作を、利用者の OS の権限の範囲ですべて行う。エフェクト（effect）の検査は、スクリプトが行いうる操作の種類を実行の前に示すが、信頼しないスクリプトの操作を止める境界ではない。

【決定】外部の関数（external function）の宣言の照合では、未信頼のコンポーネント（component）を、インスタンス化せずに Cranelift でコンパイルする。元のコンポーネント（component）のコンパイルの費用に対する制限は、ファイルの大きさの上限 256 MiB だけである。境界の型の展開には深さ 97・根ごとの出現数 100,000・検査の合計 1,000,000、補助の準備には宣言ごとの走査 4,000,000、補助の生成量には元の入力を除く 16 MiB の上限を設ける。パッケージ（package）のハッシュを計算する場合には、含めるファイルの合計に 128 MiB の上限もある。コンパイルの時間やホストのメモリ使用量の上限は設けていないため、悪意のあるコンポーネント（component）の検査で処理系（language implementation）の応答が長時間止まったり、メモリを使い切ったりする可能性がある。検査時の資源の隔離も、処理系（language implementation）を起動する側に委ねる。理由: 現在の照合は、[外部の関数](../03-interop/03-10-external-functions.md)で定める、検査ごとにコンパイルする方式を使うためである。

### 各機構が保証すること

【方針】エフェクト（effect）とハンドラ（handler）に、初回リリース版（first release）の後に加えた外部の関数（external function）とパッケージ（package）を含め、宣言する保証は次の表の範囲に限る。スクリプトは、処理系（language implementation）を起動した利用者の OS の権限で行える操作をすべて行える。

| 機構 | 保証すること | 保証しないこと |
|---|---|---|
| エフェクト（effect） | 関数の型のエフェクト（effect）に組み込みのエフェクト（built-in effect） X を含まない関数の呼び出しは、X の操作を処理系（language implementation）に行わせない。エフェクト（effect）が空の関数（純粋（pure）な関数）は、外部に作用する操作（IO とネットワークの操作（network operation））をどれも行わない。範囲付きの原子は、操作の対象の静的な上限を表す。パスの上限は、実行ごとに固定した起点（path base）と秘密の範囲の一覧（[ランタイム](../02-impl/02-09-runtime.md#パスの起点の固定と実行の準備)で定める `PathEnv` σ）で解釈する | 範囲を持たない原子（Top）では対象を絞れない。範囲付きの原子でも、操作の対象と実体の一致、操作の許可、内容の流れの制限は保証しない。`uses IO.All` は、まとめた各エフェクト（effect）の Top を許す |
| ハンドラ（handler） | ハンドラ（handler）は、処理した操作を別の計算に置き換えるだけであり、節の本体のエフェクト（effect）は、`handle` を含む関数の型に現れる。したがって、ハンドラ（handler）を使っても、上のエフェクト（effect）の保証は破れない | ハンドラ（handler）が置き換えた計算が、元の操作と同じ振る舞いをすること |
| 外部の関数（external function） | 取り込みのない WASM のコンポーネント（component）に限る。宣言の型に外部の型（external type）を含む関数は `State`、それ以外は純粋（pure）な関数として型が付く。外部に作用する操作を行わない。補助のメモリと生成した走査も Store の上限・燃料（fuel）・中断へ含める | 計算の結果の正しさ、正常に戻ること。外部の型（external type）を使う関数の結果は、ゲストが共有の状態を持つ場合、回収の時期に依存しうる。状態を持つインスタンス（stateful instance）の線形メモリの上限は寿命の合計である。燃料（fuel）の上限に達した計算は停止する。転送・構築の予算は論理上の量であり、プロセス全体のメモリ上限を保証しない |
| パッケージ（package） | パッケージ（package）のエフェクト（effect）は公開の関数の型に現れ、呼び出す側のエフェクト（effect）の検査に含める。`main` から行いうる組み込みの操作は、その `uses` に現れる。`hash` を書いた依存は読み込みのたびに中身を確かめる | `hash` のない依存の中身が変わっていないこと、計算の結果の正しさ、操作の対象と実体の一致。ハッシュの照合と読み込みの間の外部からの書き換え |

エフェクト（effect）は、実行の前に検査で確かめる。範囲付きの原子が表す操作の対象の上限は、以下の条件と信頼する実装の範囲に限る。情報フロー制御（information-flow control）は、値の機密性や完全性の方針に基づいて、プログラムの中の情報の流れ（暗黙の流れを含む）を制限する仕組みであり、処理系（language implementation）は実装していない。

【決定】六つの `File.*In` は、対象引数 `Scope.PathIn[R]` の型から求めた R を `File.Read[R]` または `File.Write[R]` に用い、成功値に保持した同じパス文字列を実処理へ渡す。静的な範囲はこのパス文字列についての上限であり、実パス・シンボリックリンクの解決先・特殊ファイルの隔離、操作の許可や成功を保証しない。旧 File の文字列の入口は Top のままである。完全なハンドラ（handler）で元の効果を消しても、節が別のパスに対して行う IO の効果は外側へ残る（[IO のモジュール](../03-interop/03-07-io-modules.md#file)）。

【決定】At は、渡された `PathBases` が保持する σ で動的な条件・対象・静的な添字を解決し、同じ対象が両条件に属するときだけ成功する。静的な被覆（covering）は起点（path base）の名前を保ち、実行時に同じパスへ解決されることを根拠に起点（path base）を同一視しない。必要な静的な起点（path base）の未束縛は入口の開始前に R0302、動的な解決の失敗は At の Error とする。どちらも起点（path base）を cwd や Top で代用しない。成功が保証するのは固定した起点（path base）の下のパスの字面の所属であり、ファイルの実体・リンク先・検査後の外部変更・読み書きの許可を制限しない。`PathBases` の発行を持つ `Process.Environment` は、全操作の節がそろうハンドラ（handler）でも差し引かない。

起動側が登録したパスは実行時の起点（path base）を定める。必要な起点（path base）が不足すれば VM 起動前に R0302 となる。登録、固定、実行前の確認（preflight report）は権限（permission）の付与や隔離ではない。未作成の秘密の木を登録できる場合も、解決後のファイルの実体、変更、読み書きの許可は保証しない。隔離はハーネス（harness）と OS が担う。

【決定】`Refinement.check` は期待型の外側の述語を実際の値で検査し、真と評価できた場合だけ同じ値を Ok に入れる。外部関数の結果は宣言した型の全入れ子の篩を検査してから返し、不成立・評価不能なら R0602 で停止する。これらは宣言した型の条件への適合の検査であり、計算が意図に合うこと、外部操作の許可、停止性、内容の情報フローを保証しない。実行時の篩検査を、実行時の権限制御（runtime permission control）とは区別する。

【決定】純粋（pure）な `Http.checkRequestIn` は、渡された要求の URL から実効のホストとポートを得て、明示した条件への所属を検査する。成功値は同じ要求のレコード（record）と端点を保持し、`Http.requestInValue` は同じレコード（record）を返す。Top は動的な検査を省く理由にはしない。この検査は、操作の許可、DNS の解決先、網に依るアドレスやポートの変換（NAT64 など）、通信の成功、送る内容の制限を保証しない。端点の範囲に scheme を含めないため、固定した origin の制限も保証しない（[ネットワークのモジュール](../03-interop/03-09-network.md#クライアント)）。射影したレコード（record）の更新は元の成功値を変えず、URL の変更には再検査を要する。

【決定】HTTPS の証明書の検証では、OS が中間証明書（AIA の `caIssuers`）や失効の情報（OCSP など）を別の宛先から取得しうる。これは標準の範囲の動作であり、DNS の問い合わせと同じく OS が行う副次的な通信として扱う（[RFC 5280 §4.2.2.1](https://www.rfc-editor.org/rfc/rfc5280.html#section-4.2.2.1)）。macOS の SecTrust では、SSL policy による不足した中間証明書のネットワーク取得は既定で有効であり、信頼の評価は失効の検査のための通信も含みうる（出典: macOS 27.0 SDK の `System/Library/Frameworks/Security.framework/Headers/SecTrust.h`、260〜289行の `SecTrustSetNetworkFetchAllowed`・`SecTrustGetNetworkFetchAllowed`、405〜425行の `SecTrustEvaluateWithError`）。固定した `ureq 3.4.2` の PlatformVerifier が使う `rustls-platform-verifier 0.7.1` の Apple 実装はこの取得を無効化せず、OS による取得は ureq の解決器と proxy の設定を通らず、明示した `--http-proxy` も通らない（[検証器の実装](https://docs.rs/crate/rustls-platform-verifier/0.7.1/source/src/verification/apple.rs)）。静的な端点の範囲は、DNS の解決先とともに、これらの副次的な通信の宛先を保証しない。

【決定】`Http.sendIn` は保持した要求と端点を読み、送信用 URI と明示された Host の実効 host/port を照合し、リダイレクトも環境 proxy への自動接続も行わない。3xx は応答として返す。起動する側が `run` または実行する `test` に `--http-proxy` を指定したときは、すべての HTTP のクライアントの接続を、その proxy に通す。平文の `http` の宛先も例外ではない。この接続は、名前の解決（name resolution）と同じく、起動する側が選んだ付随の通信であり、要求が保持する端点の範囲には含めない。`sendIn` は、proxy に接続する前に、送信する要求を保持した端点と照合する。対象の観測の単位は、プログラムが接続する endpoint（DNS と OS による変換前の、保持した endpoint）一つである。`--http-proxy` を指定したときは、ソケットがつながる proxy ではなく、`CONNECT` の要求で示す endpoint をこの単位とする。DNS の問い合わせと TLS の証明書の検証に伴う OS の副次的な通信は、この観測に含めない。名前の解決で得た複数のアドレスへの接続試行の数や、ソケットの相手のアドレスの族も、この一対象の数え方とは別である。旧 `Http.send` の自動追従は保ち、検査済みの要求を射影して旧入口へ渡すだけでは、プログラムが接続する endpoint を一つに保てない。

【決定】IPv4 射影の IPv6（`::ffff:0:0/96`）は対象の検査で拒否する。これは IPv4 のノードを表すソケット API の形であり（[RFC 4291 §2.5.5.2](https://www.rfc-editor.org/rfc/rfc4291.html#section-2.5.5.2)、[RFC 3493 §3.7](https://www.rfc-editor.org/rfc/rfc3493.html#section-3.7)）、網に配置された変換器の動作とは分ける。NAT64 の既知の prefix `64:ff9b::/96` と網ごとの prefix は追加拒否せず、検査した IPv6 の endpoint と変換後の IPv4 の宛先との一致を保証しない（[RFC 6052 §2](https://www.rfc-editor.org/rfc/rfc6052.html#section-2)、[RFC 6146 §1.2.1](https://www.rfc-editor.org/rfc/rfc6146.html#section-1.2.1)）。IPv4 互換の IPv6 は非推奨であり、新しい実装に対応を要求しない形であるため、IPv4 射影の形と同じ追加拒否には含めない（[RFC 4291 §2.5.5.1](https://www.rfc-editor.org/rfc/rfc4291.html#section-2.5.5.1)）。直接入力では既存の正規形（canonical form）の条件を保つ。

【決定】`run` と `test` の `--allow-effects` は、検査に成功した実行対象の宣言上限が、許す組み込みエフェクト（built-in effect）の集合に含まれるかを実行前に照合する。不足は E0512・終了状態（exit status）2で拒否し、上限付き `test` は全入口の準備が成功するまで一つも開始しない。run は照合した検査済みプログラムをコンパイルし、test は照合・コンパイルした成果物を保持してそのまま実行する。理由: 照合した契約（contract）と実行する成果物を一致させ、後の入口の拒否までに先のテストが外部操作を行うことを防ぐためである。引数と開始条件は [CLI](../06-tooling/06-01-cli.md#実行前のエフェクト上限の照合)で定める。

検査報告と後の実行の間のソースの同一性は保証しない。報告のハッシュは実行入力を固定せず、報告の集合を許す集合として渡した場合も、新しく検査した契約（contract）が収まれば実行する。同じ `File.Write` のまま書き込み先や内容を変える場合や、同じ `Process.Run` のまま起動するコマンドを変える場合は拒否できない。上限付き test でも、入口ごとの準備の間の変更をまとめて排除する一時点のスナップショットは保証しない。この静的な照合は実行時の権限制御（runtime permission control）や隔離の代わりにはならない。

【決定】`try e or die` の終了とホストの失敗報告は Process.Exit に含め、Console.Write は要求しない。ハンドラ（handler）が終了操作を置き換えれば既定の終了と報告は行わず、処理した原因を後の終了へ持ち越さない。純粋（pure）な説明と Show にも停止性の保証はなく、型とエフェクト（effect）の検査は実行が必ず die に到達すること、意図した結果になること、外部操作の成功を保証しない。取消しとリソース解放は、既に行った外部操作を巻き戻すものではない（[エラー処理](../01-spec/01-09-errors.md#失敗時に終了する処置)）。

【決定】リソース（resource）の解放（release）は、どのリソース（resource）の型でもエフェクト（effect） `State` を持ち、ハンドラ（handler）で処理できない。`File.Writer` の解放（release）は書いた内容を書き出し、`Http.Exchange` の解放（release）は応答を送っていなければ状態コード 500 の応答を送る。これらは、既に開いたリソース（resource）で行った操作を完了させる処理であり、上の表の「X の操作」には数えない。したがって、`uses State` だけを持つ関数も、受け取ったリソース（resource）を解放すれば、この書き出しと応答を処理系（language implementation）に行わせうる。

【決定】影響の大きい操作（外部コマンドの起動、プロセスの終了、ファイルの書き込み）は、`Process.Run`・`Process.Exit`・`File.Write` のエフェクト（effect）で制限する（[エフェクト](../01-spec/01-07-effects.md)の「影響の大きい操作（初回リリース版）」）。ラムダ（lambda）のエフェクト（effect）はラムダ（lambda）の型に現れるので、影響の大きい操作を行うラムダ（lambda）を受け取る関数も、そのエフェクト（effect）を型に持つ（エフェクト変数（effect variable）を持つ関数では、呼び出しの側の型に現れる）。関数の型から、その関数が影響の大きい操作を行いうるかが分かる。

【決定】スクリプトは権限（permission）を宣言しない。利用者が実行の前に確かめるのは、`main`（テストではテストの関数（test function））の `uses` のエフェクト（effect）である（[Agent Skills 対応](../06-tooling/06-06-agent-skills.md)の「実行の前の確認」）。組み込みのエフェクト（built-in effect）を宣言するモジュール（module）は `as` で別の名前を付けて取り込めないので、`uses` に現れる組み込みのエフェクト（built-in effect）の名前（`Console.Write`・`File.Write` など）は、行いうる操作をそのまま表す（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「モジュールと import（初回リリース版）」）。

【決定】テストでは、組み込みの操作をハンドラ（handler）で差し替える。ハンドラ（handler）が処理した操作は処理系（language implementation）が行わない。差し替えは、スクリプトが持つエフェクト（effect）を増やさない。

### 保証が成り立つ条件

【方針】エフェクト（effect）が保証として成り立つには、次の三つの条件がすべて要る。

1. 利用者のコードが、型検査（type checking）を通らずに操作を行えない（エフェクト（effect）を型に現さずに組み込みの操作を行う手段がない）。
2. 許可の外の資源への参照を得る経路がない。
3. プログラムが要求する外部への操作が、同じ制御（IO 実行器（IO executor））を通る。DNS と TLS の検証に伴う OS の副次的な通信は、上で述べた保証の外にある。

範囲付きの原子が表す操作の対象の上限が成り立つには、さらに、範囲付きの IO が検査済みの値に保持した同じ操作の対象を使うことが要る。

【方針】実験的（experimental）な機能を含む現在の言語の範囲では、次のようにして条件を満たす。

- 処理系（language implementation）は、型検査（type checking）を通ったプログラムだけを実行する（[パイプライン](../02-impl/02-01-pipeline.md)）。組み込みの操作を行う関数は、どれもその操作のエフェクト（effect）を型に持つ。
- 処理系（language implementation）は、組み込みのモジュール（module）とエフェクト（effect）を、綴りではなく `Benitoite` の名前空間（namespace）のどの名前かで照合する。利用者が組み込みと同じ綴りのモジュール（module）やエフェクト（effect）を宣言しても、組み込みの操作やエフェクト（effect）として扱われない。
- 範囲付きの File の操作は保持した同じパスを使い、`Http.sendIn` は保持した要求と端点を使う。これらの実装と対象の一致は、形式化の `io_target` に対応する信頼の条件であり、文字列の解析や実 IO の実装の正しさまで Lean が証明するものではない（[形式意味論と検証](07-04-formal-semantics.md#形式化で仮定するもの)）。
- 標準ライブラリ（standard library）の IO とネットワークの操作（network operation）は、すべて IO 実行器（IO executor）を通す（[ランタイム](../02-impl/02-09-runtime.md)）。
- 利用者が指定した外部の関数（external function）のコンポーネント（component）は取り込みを持たず、ホストの関数を呼べない。補助の合成した外側だけが内部の失敗の報告関数を取り込み、数値の分類と要求量・上限を返す。元ゲストへこの関数を公開せず、利用者のホストの関数を接続する入口を持たない。IO 実行器（IO executor）を通らずに外部に作用する経路にならない。

現在の言語の範囲には、条件 3 が成り立たない経路はない。起動を許可した外部コマンドの中の操作は、これとは別に、処理系（language implementation）の検査の外にある（後述の「ハーネスとの分担」）。

### ハーネスとの分担

【方針】言語のエフェクト（effect）は、スクリプトが意図せず危険な操作をしないための防壁と位置付ける。敵対的なコードからの隔離は、Agent Skills を実行するハーネス側のサンドボックス（コンテナや OS の権限）が担う。言語側だけでセキュリティ境界を完結させる前提は置かない。

【決定】初回リリース版（first release）の処理系（language implementation）は、実行時の権限制御（runtime permission control）も OS のサンドボックス（OS sandbox）も持たない。したがって、初回リリース版（first release）でスクリプトが触れる範囲を制限するのは、処理系（language implementation）を起動する側（ハーネス（harness）のサンドボックス、コンテナ、OS の権限）だけである。利用者向けの文書と同梱の Agent Skill では、隔離をこれらに頼る必要があることを示す。理由: 初回リリース版（first release）はスタンドアロンモード（standalone mode）だけを持ち、実行時の権限制御（runtime permission control）と OS のサンドボックス（OS sandbox）は、それを設定する場所であるサーバモード（server mode）とあわせて提供するからである。

【決定】`Process.run`・`Process.runAttached` は、`Command.environment` に明示した `DYLD_`・`LD_` で始まる名前を ASCII の大文字小文字を区別せず拒否し、子を起動する前に `IOErrorKind.InvalidInput` を値として返す。空値・同じ値の上書き・`LD_RUN_PATH` も対象とし、メッセージには元の名前の辞書順で最初の禁止名だけを含め、値を含めない。既存の不正入力の検査を先に行う（[IO モジュール](../03-interop/03-07-io-modules.md#process)）。この規則は OS によらず適用するが、親からの継承を変更・除去せず、`Process.shell` も継承を続ける。`Process.Run` を許せば `env` やシェルを介して設定でき、起動前の環境、PATH、コマンド固有の設定、孫プロセスと Windows の DLL 探索全体を制御するものではない。隔離は引き続きハーネス（harness）と OS が担う。

次のことは言語の保証の対象外とし、ハーネス（harness）に委ねる。

- 処理系（language implementation）そのものの不具合や、処理系（language implementation）が依存するライブラリの脆弱性を突く攻撃からの防御。
- 実行時間、メモリ、プロセスの数などの資源の上限（[スクリプト実行と埋め込み](../02-impl/02-11-embedding.md)）。
- 許可したコマンドが、その先で行う操作の制限。`git` の起動（`Process.Run`）を許すと、`git` が行う操作は処理系（language implementation）の検査の外にある。`git` は、hooks・credential helper・diff driver・ssh などの別のプログラムを起動しうるので、読み取りの操作であっても「読むだけ」とは言えない。
- ファイルシステムを変える攻撃（シンボリックリンクの差し替えなど、検査と使用の時刻の差を突くもの）からの防御。
