# random-906の六つのUnsupportedKey応答

同じ `random-906.bnt`、program/original、round 1、path `[0,38,1,0,0,3]`、index 0の六候補を照合した。両版とも判定は `unsupported`、理由は `UnsupportedKey`、証明書は `null`、actionsは空配列である。usedOperationsだけが各8,307から29,629へ増え、六件計127,932増えた。残共通1,014文書の増加141,146のうちの値であり、新21文書や既読四文書とは別である。

| 原query位置（0基点） | bindingMode | closeValues | operatorRelations | 判定・理由 | usedOperations 旧→C3 |
|---:|---|---|---|---|---:|
| 5 | `related` | `true` | `true` | unsupported / UnsupportedKey | 8,307→29,629 |
| 6 | `related` | `false` | `true` | unsupported / UnsupportedKey | 8,307→29,629 |
| 7 | `ordinary` | `true` | `true` | unsupported / UnsupportedKey | 8,307→29,629 |
| 8 | `related` | `true` | `false` | unsupported / UnsupportedKey | 8,307→29,629 |
| 9 | `related` | `false` | `false` | unsupported / UnsupportedKey | 8,307→29,629 |
| 10 | `ordinary` | `true` | `false` | unsupported / UnsupportedKey | 8,307→29,629 |

原文に独立した候補のname欄はないため、上表はcandidateの三欄をそのまま表示した。[note.json](note.json)は六候補、元応答位置、差分JSONLの行番号、両側のbasis・元part/query/responseの相対名とbytes/SHAを持つ。

六件のquery identityとcontextは一致し、同じ文書の全11 query行の正準化指紋も旧新で一致する。共通contextの指紋は613 B／`a4f7f93b57cc1e0da0b1d2d6ff190c8f4c8e6704ff152a1d140d5d73cd04e112`。前提のASTはv0を `[-11,21,22]` のlistLengthと等置し、64bit整数の上下限を含む。目標のASTはv0を `[-15]` のlistLengthと等置する。これらの形を、solverが反証又は証明を返したという意味にはしない。原応答はunsupportedのままである。

一致するのはkey/entry、proofStepsの100000と出どころ、proofMultiplierの10、六件のidentity/context、status/reason/certificate/actionsである。corpusSha256・builtinsSha256・stdlibSha256の三つのbasis指紋は旧新で異なる。query全体は両方16,767 BだがSHAが異なり、response全体も旧857,121 B／C3 857,177 BでSHAが異なる。六つのresponse行の正準化指紋もusedOperationsの変更を含むため異なる。全体文書の指紋差を、そのまま今回のquery/contextの差とは解釈しない。

C3のquery原本文16,767 Bはローカル保存原物を独立に再ハッシュし、六行の正準化指紋とcontextを受領済み差分へ照合した。旧queryおよび両responseの全原本文をこのメモで再回収・ローカル再ハッシュしたとは述べない。それらは固定readerが中央の両合成・元part artifactsへ原bytes/SHAを照合した受領票に結ぶ。

空actionsからusedOperationsが0だったとはいえない。UnsupportedKeyまでの内部処理のどこで各21,322増えたか、basis三原本の差がこの計数差へどう影響したかは、この応答とquery/contextだけでは特定できない。内部経路の同一性、性能差、メモリ差、停止性を追加で立証していない。SSH・製品・正式比較の再実行は行っていない。
