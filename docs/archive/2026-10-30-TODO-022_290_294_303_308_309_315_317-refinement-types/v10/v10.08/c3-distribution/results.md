# C3の配布とCLI原証拠の保管

C3 `b34f502269fa717c98150c05cc792f2a10e42012` の保存済み配布記録を読み直した。[配布の再照合](distribution-check.json)は、個別312コマンドの624ストリーム、判定299件、通常実体とソース導入実体ごとの同梱74文書、最適化したビルドでの深い再帰10件を対象にする。各二実体の版JSONから得たproducerを、その実体の一覧・本文JSONに完全照合した。

通常実体とソース導入実体のSHAは個別に記録した。Cargoのfeatureとprofileは、候補manifest・ビルド引数・別添のビルド記録で確認した。版JSONのdirtyと収集元の記録は、実行前後のGit清浄状態と区別する。導入先の全74metadataに加え、回収した双方の導入木のファイル集合・生バイトを候補原本へ照合した。二実体そのものも回収し、別機で先に得た二SHAと照合した。

[原本と公開用コピーの索引](evidence-index.json.gz)には両方の容量・SHA-256を記録した。`redacted-view`は機微パスを除いた閲覧用の写しである。原summary・原artifact-index中のSHAは実観測の指紋のまま保存し、公開ファイルの指紋に置き換えていない。`fingerprint-only`の大きな記録と実行可能物は内容を同梱せず、原容量とSHAだけを保存した。[パス処理](redaction.json)はバイト単位で行い、非UTF-8の入力を再符号化していない。公開用コピーを固定入力や再比較の原本に使わない。

[CLI原証拠の確認範囲](cli-raw-check.json)は、配布の通常実体から事前seal・技術的な版照会1回・568対象行の原採取manifestまでの連結と、回収した原ファイルの整合性である。CLI821行の意味・引用・本文の読解、別担当の外部根拠の判定、V10全体の受け入れはこの記録に含めていない。C/C1の実測値をC3の結果として利用していない。

実際に用いた配布台本・保管台本は索引の `scripts` 群に記録し、引渡し指紋は[引渡し票](handoff-pins.json)へ保存した。生成者の再読記録は設計者の受け入れ判断を表さない。

[公開用コピーの圧縮ファイル](evidence.tar.gz)には、索引の published_path を名前として 6,347 ファイルを格納した。4 件は原本のバイト数と SHA-256 を索引に記した。[配布親コマンドの記録](evidence/release/summary.redacted.json)・[導入した二実体の検査](evidence/release/distribution/summary.redacted.json)・[通常実体の採用記録](evidence/release/ordinary-build.redacted.json)は個別にも読める。全メンバーと個別の写しを[再読用の台本](verify_archive.py)で照合した。このディレクトリで `python3 -B verify_archive.py verify .` を実行すると、[圧縮ファイルと索引の指紋](archive-info.json)から同じ検査を行える。
