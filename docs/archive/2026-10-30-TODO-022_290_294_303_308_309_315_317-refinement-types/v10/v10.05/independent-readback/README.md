# 保管移動の独立した実差分照合

基点 `e74c93ea80f0b6d4e6aeb0cc15acdff76958c6d8` と移動後の木 `71876acf5ac84a359a2c957e0297f2155edf2113` を照合した。基点の全48,715追跡ファイルが移動先の実体と対応し、モードを含む欠落と意図しない差は0件であった。照合時のindexは指定した木と一致した。移動先に追加された3ファイルは、固定公開資料を変更せずに参照を解決するためのシンボリックリンクである。

実変更は291ファイルであった。Markdown 290文書の6,375リンクはhrefだけが変わり、移動前と同じ対象・同じアンカーへ対応する。残る1ファイルは現役の証拠台帳である。524行のキー・順序・全フィールドを逆写像し、元の行へ復元した。承認の参照先443件と、移動対象の証拠7参照・4実体が対応した。全1,005参照先のうち、指紋が変わったのは `r50/r50.18a/expected-diff.md` の4参照だけである。この文書の135リンクはhrefのみ変わり、他の3証拠原本は同一であった。詳しい指紋は [結果票](results.json) にある。

固定した5原本と3互換リンクは [照合票](immutable-and-aliases.json) に保存した。リンク先は現行の正式な実体へ解決し、その実体の長さ・SHAも移動前と一致した。現行19公開索引の5,388直接memberは全件一致した。配布束は [C2の6,310 memberとC3の6,347 member](distribution-members.json) をtarから独立に読み、索引の全パス・長さ・SHAへ照合した。

改造外から入る文書 `tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval-cost.md` は3リンクだけが変わる。移動前の出版manifestにある原指紋は保存し、移動後の可視文書の指紋は [別票](incoming-benchmark.json) に示す。歴史的なmanifestを現在の可視文書の指紋へ遡及して更新しない。

採取時の計画原本はC1・C2・C3で同一であり、511,435バイト、SHA-256 `205908868ff4e045ac10e0f81438eee43551f824372396dd3aadeeb28cb40b3b`である。移動により可視planの4リンクが変わるため、[原本と可視文書の指紋](plan-original-and-visible.json) を区別した。元の718根拠台帳と署名済みCLIの記録は採取時の候補Git木を対象として読む。原計画のgzip保存案は別の取り込み単位で用意した。

全ファイルの原票は [file-comparison.json.gz](file-comparison.json.gz)、実変更は [changed-files.json.gz](changed-files.json.gz)、現在の公開索引の全memberは [current-manifests.json.gz](current-manifests.json.gz) に保存した。gzip前後の指紋は結果票の `compressed_evidence` にある。[verify.py](verify.py) は公開原票の展開指紋と全件数を検査し、`--repo` 指定時は対象木の実ファイル・現行manifest member・互換リンクを読み取る。

この点検では候補・Git・別機へ書き込まず、製品と正式段を起動していない。中央の正式三検査は取りまとめが別に記録する。
