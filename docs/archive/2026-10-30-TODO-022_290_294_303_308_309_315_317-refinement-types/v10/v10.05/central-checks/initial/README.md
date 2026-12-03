# 保管後の三検査の初回観測

受入基点 `e74c93ea80f0b6d4e6aeb0cc15acdff76958c6d8` へ保管差分を適用し、木 `71876acf5ac84a359a2c957e0297f2155edf2113` との一致を確認してから指定三段を実行した。dry-runは終了0、実検査と包みは終了1であり、この初回は三段成功ではない。[結果票](results.json) は実行入力・段別終了・時刻・所要・原指紋を記録する。

実行順は `heading_refs`、`python_syntax`、`policy_selftest` である。設計見出しの参照は6,085件・不一致0。Pythonの構文対象は61ファイルで、このうち保管先の7ファイルはK10.05の `verify_adoption.py` と、K10.06の `acceptance.py`、`candidates.py`、`capture.py`、`old.py`、`surface.py`、`trial.py` であった。構文段も終了0である。

方針の自己検査は44テストを86.147秒で実行し、1メソッド内の91部分検査が失敗した。最初は `PolicyTests.test_argument_errors_are_two_without_execution` の `--level` 単独指定であり、`scripts/check/test_policy.py:1624` のstderr先頭の照合で落ちた。正規のエラーの前に、親の追跡用環境を引き継いだ子bashの `BASH_XTRACEFD: 9: invalid value for trace file descriptor` が出ていた。91件すべてが同じ行・同じ警告である。[失敗の照合根拠](failure.json) と [パスを除いた抜粋](excerpts.txt) を保存した。この原記録は候補や保管差分の誤りを示すものとは確定していない。

実検査全体のGNU timeの経過は87.60秒、最大RSSは272,696 KiB（279,240,704バイト）である。入力側statusの整数計測は87秒であり、別の精度の原値として残した。EXIT trapは作業ディレクトリを変えた後の `checkout/status` に終了を記録していたため、入力側statusと両方を照合した。回収コピーは `checkout-exit-status` という別名で保存されている。検査後の木を再確認する段は実検査の終了1により未到達である。

原tarの14メンバーと回収コピーを全件一致させ、回収票の出力指紋も照合した。原ログは機内パスを含むため全文を公開せず、[結果票](results.json) に各原本の長さとSHA-256を残す。再実行と別機操作はこの読み取りでは行っていない。同一木で追跡用環境を直した後の結果を得るまでは、この初回の失敗を受入の成功へ読み替えない。
