# 版どうしの性能比較

候補: `138d6785cb6e70880d55d47187ee5e94b04678a1`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.025899 | 0.000083 |
| functions-main-0-0 | after | 0.014175 | 0.000147 |
| functions-main-0-1 | before | 0.025596 | 0.000195 |
| functions-main-0-1 | after | 0.014422 | 0.000138 |
| functions-main-64-0 | before | 0.027921 | 0.001360 |
| functions-main-64-0 | after | 0.015912 | 0.000130 |
| functions-main-256-0 | before | 0.032013 | 0.000293 |
| functions-main-256-0 | after | 0.021182 | 0.000135 |
| functions-main-1000-0 | before | 0.052804 | 0.000356 |
| functions-main-1000-0 | after | 0.043471 | 0.000726 |
| functions-main-1000-1 | before | 0.052698 | 0.000817 |
| functions-main-1000-1 | after | 0.042767 | 0.000512 |
| functions-args-0-0 | before | 0.026051 | 0.000133 |
| functions-args-0-0 | after | 0.014227 | 0.000068 |
| functions-args-0-1 | before | 0.025739 | 0.000183 |
| functions-args-0-1 | after | 0.014484 | 0.000048 |
| functions-args-1000-0 | before | 0.075798 | 0.000777 |
| functions-args-1000-0 | after | 0.071632 | 0.000433 |
| functions-args-1000-1 | before | 0.075528 | 0.001026 |
| functions-args-1000-1 | after | 0.071213 | 0.000831 |
| functions-modules-0-0 | before | 0.025999 | 0.000156 |
| functions-modules-0-0 | after | 0.014219 | 0.000087 |
| functions-modules-0-1 | before | 0.025746 | 0.000177 |
| functions-modules-0-1 | after | 0.014576 | 0.000140 |
| functions-modules-1000-0 | before | 0.050075 | 0.000849 |
| functions-modules-1000-0 | after | 0.043656 | 0.000503 |
| functions-modules-1000-1 | before | 0.049869 | 0.000674 |
| functions-modules-1000-1 | after | 0.043067 | 0.000416 |
| existing-fib | before | 0.027205 | 0.000149 |
| existing-fib | after | 0.018586 | 0.000072 |
| existing-loop | before | 0.027140 | 0.000126 |
| existing-loop | after | 0.018651 | 0.000125 |
| existing-string | before | 0.027257 | 0.000831 |
| existing-string | after | 0.018605 | 0.000776 |
| higher-0-0 | before | 0.026007 | 0.000078 |
| higher-0-0 | after | 0.014598 | 0.000114 |
| higher-1-0 | before | 0.028078 | 0.000185 |
| higher-1-0 | after | 0.014693 | 0.000062 |
| classes-0 | before | 0.043798 | 0.000397 |
| classes-0 | after | 0.022346 | 0.000109 |
| higher-0-300 | before | 0.069332 | 0.000389 |
| higher-0-300 | after | 0.068286 | 0.000449 |
| higher-1-300 | before | 0.076939 | 0.000446 |
| higher-1-300 | after | 0.073909 | 0.000440 |
| classes-300 | before | 0.097470 | 0.000462 |
| classes-300 | after | 0.092447 | 0.000481 |
| depth-0-8 | before | 0.029504 | 0.000256 |
| depth-0-8 | after | 0.017376 | 0.000089 |
| depth-1-8 | before | 0.030391 | 0.001102 |
| depth-1-8 | after | 0.018498 | 0.000755 |
| f1-nofail-call | before | 0.028074 | 0.000130 |
| f1-nofail-call | after | 0.015318 | 0.000191 |
| f1-join-effects | before | 0.027887 | 0.000383 |
| f1-join-effects | after | 0.014643 | 0.000063 |
| control-16.3 | before | 0.025912 | 0.000692 |
| control-16.3 | after | 0.014124 | 0.000050 |
| interval-bind-64 | before | 0.026194 | 0.000089 |
| interval-bind-64 | after | 0.015151 | 0.000107 |
| interval-bind-256 | before | 0.027987 | 0.000161 |
| interval-bind-256 | after | 0.016778 | 0.000083 |
| interval-add-64 | before | 0.026635 | 0.000128 |
| interval-add-64 | after | 0.015215 | 0.000081 |
| interval-add-256 | before | 0.029616 | 0.000140 |
| interval-add-256 | after | 0.019605 | 0.000084 |
| interval-flow-64 | before | 0.028571 | 0.000214 |
| interval-flow-64 | after | 0.018680 | 0.000116 |
| interval-flow-256 | before | 0.036580 | 0.000100 |
| interval-flow-256 | after | 0.032449 | 0.000247 |
| interval-range-0 | before | 0.046269 | 0.000095 |
| interval-range-0 | after | 0.023818 | 0.000159 |
| interval-range-64 | before | 0.058592 | 0.000139 |
| interval-range-64 | after | 0.054806 | 0.000241 |
| interval-range-256 | before | 0.095184 | 0.000514 |
| interval-range-256 | after | 0.149000 | 0.001016 |
| interval-http-0 | before | 0.047866 | 0.000518 |
| interval-http-0 | after | 0.024263 | 0.000118 |
| interval-http-64 | before | 0.056892 | 0.000121 |
| interval-http-64 | after | 0.035666 | 0.000212 |
| interval-http-256 | before | 0.079452 | 0.000673 |
| interval-http-256 | after | 0.066595 | 0.000665 |
| interval-width-Integer8-64 | before | 0.028162 | 0.000241 |
| interval-width-Integer8-64 | after | 0.018721 | 0.000125 |
| interval-width-Integer8-256 | before | 0.036197 | 0.000281 |
| interval-width-Integer8-256 | after | 0.032536 | 0.000149 |
| interval-width-Integer16-64 | before | 0.028269 | 0.000301 |
| interval-width-Integer16-64 | after | 0.018734 | 0.000119 |
| interval-width-Integer16-256 | before | 0.036023 | 0.000181 |
| interval-width-Integer16-256 | after | 0.032715 | 0.000307 |
| interval-width-Integer32-64 | before | 0.027979 | 0.000190 |
| interval-width-Integer32-64 | after | 0.018680 | 0.000070 |
| interval-width-Integer32-256 | before | 0.036136 | 0.000323 |
| interval-width-Integer32-256 | after | 0.032511 | 0.000182 |
| interval-width-Integer64-64 | before | 0.028126 | 0.000302 |
| interval-width-Integer64-64 | after | 0.018686 | 0.000118 |
| interval-width-Integer64-256 | before | 0.036070 | 0.000236 |
| interval-width-Integer64-256 | after | 0.032794 | 0.000186 |
| interval-width-UnsignedInteger16-64 | before | 0.027993 | 0.000142 |
| interval-width-UnsignedInteger16-64 | after | 0.018430 | 0.000091 |
| interval-width-UnsignedInteger16-256 | before | 0.035222 | 0.000168 |
| interval-width-UnsignedInteger16-256 | after | 0.032023 | 0.000230 |
| interval-width-UnsignedInteger32-64 | before | 0.028038 | 0.000187 |
| interval-width-UnsignedInteger32-64 | after | 0.018435 | 0.000086 |
| interval-width-UnsignedInteger32-256 | before | 0.035141 | 0.000080 |
| interval-width-UnsignedInteger32-256 | after | 0.031843 | 0.000088 |
| interval-width-UnsignedInteger64-64 | before | 0.028118 | 0.000052 |
| interval-width-UnsignedInteger64-64 | after | 0.018394 | 0.000025 |
| interval-width-UnsignedInteger64-256 | before | 0.035192 | 0.000143 |
| interval-width-UnsignedInteger64-256 | after | 0.032064 | 0.000268 |
| property-seven-24-20-1000-all-ok | before | 0.102231 | 0.000411 |
| property-seven-24-20-1000-all-ok | after | 0.059736 | 0.001108 |
| property-seven-24-20-1000-always-error | before | 0.098331 | 0.001361 |
| property-seven-24-20-1000-always-error | after | 0.055592 | 0.000250 |
| property-distinct-24-20-1000-all-ok | before | 0.099822 | 0.000507 |
| property-distinct-24-20-1000-all-ok | after | 0.057368 | 0.001171 |
| property-distinct-24-20-1000-always-error | before | 0.098132 | 0.000388 |
| property-distinct-24-20-1000-always-error | after | 0.055555 | 0.000224 |
| property-zero-24-20-1000-all-ok | before | 0.101137 | 0.000595 |
| property-zero-24-20-1000-all-ok | after | 0.058497 | 0.001147 |
| property-zero-24-20-1000-always-error | before | 0.098099 | 0.000555 |
| property-zero-24-20-1000-always-error | after | 0.055481 | 0.000098 |
| property-max-24-20-1000-all-ok | before | 0.101899 | 0.000467 |
| property-max-24-20-1000-all-ok | after | 0.059411 | 0.001263 |
| property-max-24-20-1000-always-error | before | 0.097880 | 0.000306 |
| property-max-24-20-1000-always-error | after | 0.055546 | 0.000198 |
| order-string-candidates | before | 0.097001 | 0.000123 |
| order-string-candidates | after | 0.049758 | 0.001034 |
| order-string-all-ok | before | 0.099600 | 0.000262 |
| order-string-all-ok | after | 0.056123 | 0.000166 |
| order-string-always-error | before | 0.097249 | 0.000653 |
| order-string-always-error | after | 0.054716 | 0.001001 |
| order-map-candidates | before | 0.098256 | 0.000283 |
| order-map-candidates | after | 0.051354 | 0.000290 |
| order-map-all-ok | before | 0.098870 | 0.000411 |
| order-map-all-ok | after | 0.057466 | 0.000082 |
| order-map-always-error | before | 0.097848 | 0.000381 |
| order-map-always-error | after | 0.056840 | 0.000314 |
| order-record-candidates | before | 0.100202 | 0.000768 |
| order-record-candidates | after | 0.044732 | 0.000357 |
| order-record-all-ok | before | 0.100125 | 0.000383 |
| order-record-all-ok | after | 0.049778 | 0.000443 |
| order-record-always-error | before | 0.099977 | 0.000525 |
| order-record-always-error | after | 0.049420 | 0.000135 |
| build-string-builder-8-0 | before | 0.033838 | 0.000230 |
| build-string-builder-8-0 | after | 0.017710 | 0.000523 |
| build-string-builder-all-8-0 | before | 0.034104 | 0.001536 |
| build-string-builder-all-8-0 | after | 0.017980 | 0.001693 |
| build-string-concatenate-8-0 | before | 0.033775 | 0.000221 |
| build-string-concatenate-8-0 | after | 0.017709 | 0.000098 |
| build-string-join-8-0 | before | 0.033418 | 0.000206 |
| build-string-join-8-0 | after | 0.017468 | 0.000166 |
| build-list-builder-8-0 | before | 0.034031 | 0.000240 |
| build-list-builder-8-0 | after | 0.018159 | 0.000140 |
| build-list-builder-all-8-0 | before | 0.034218 | 0.000210 |
| build-list-builder-all-8-0 | after | 0.018121 | 0.000194 |
| build-list-concatenate-8-0 | before | 0.034673 | 0.001118 |
| build-list-concatenate-8-0 | after | 0.019341 | 0.000075 |
| build-list-fold-8-0 | before | 0.034025 | 0.000255 |
| build-list-fold-8-0 | after | 0.019178 | 0.000117 |
| build-bytes-builder-8-0 | before | 0.033978 | 0.000278 |
| build-bytes-builder-8-0 | after | 0.017922 | 0.000114 |
| build-bytes-builder-all-8-0 | before | 0.034593 | 0.000315 |
| build-bytes-builder-all-8-0 | after | 0.018680 | 0.000131 |
| build-bytes-concatenate-8-0 | before | 0.034852 | 0.000184 |
| build-bytes-concatenate-8-0 | after | 0.019081 | 0.000302 |
| patterns-integer-100 | before | 0.029060 | 0.000114 |
| patterns-integer-100 | after | 0.017556 | 0.000161 |
| codegen-let-100 | before | 0.036722 | 0.000128 |
| codegen-let-100 | after | 0.021036 | 0.000180 |
| bridge-shared-8 | before | 0.001890 | 0.000018 |
| bridge-shared-8 | after | 0.001890 | 0.000066 |
| external-tests-normal-1 | before | 0.038881 | 0.000101 |
| external-tests-normal-1 | after | 0.022820 | 0.000084 |
| runtime-fib-short | before | 0.039240 | 0.000266 |
| runtime-fib-short | after | 0.026184 | 0.000181 |
| runtime-loop-short | before | 0.055804 | 0.001285 |
| runtime-loop-short | after | 0.041458 | 0.000217 |
| runtime-list-short | before | 0.070755 | 0.000241 |
| runtime-list-short | after | 0.059403 | 0.000315 |
| runtime-tree-short | before | 0.040317 | 0.001200 |
| runtime-tree-short | after | 0.027533 | 0.000271 |
| runtime-eval-short | before | 0.049808 | 0.000541 |
| runtime-eval-short | after | 0.036269 | 0.000173 |
| runtime-string-short | before | 0.036849 | 0.000206 |
| runtime-string-short | after | 0.023907 | 0.000085 |
| runtime-println-short | before | 0.036941 | 0.000136 |
| runtime-println-short | after | 0.024051 | 0.000113 |
| runtime-lines-short | before | 0.040213 | 0.000299 |
| runtime-lines-short | after | 0.022565 | 0.000095 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 4.291e-05 | 3.542e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 6.716e-06 | 2.51e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 5.0396e-05 | 3.51e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 4.8907e-05 | 3.561e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 6.785e-06 | 5.75e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 5.5699e-05 | 4.378e-06 |
| unique_nodes | count | bridge-shared-8 | after | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | after | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | after | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | after | 5 | 7 | 0 |
| runtime_compilations | count | external-tests-normal-1 | before | 5 | 1 | 0 |
| component_keys | count | external-tests-normal-1 | before | 5 | 1 | 0 |
| runtime_compilations | count | external-tests-normal-1 | after | 5 | 1 | 0 |
| component_keys | count | external-tests-normal-1 | after | 5 | 1 | 0 |

## 比較状態と機能

```json
{
  "commits": {
    "before": "80e8127a4f7edff946529153b2002666cc35edc1",
    "after": "138d6785cb6e70880d55d47187ee5e94b04678a1"
  },
  "features": {
    "before": {
      "shrink_steps": true,
      "builders": true,
      "timing_probe": true
    },
    "after": {
      "shrink_steps": true,
      "builders": true,
      "timing_probe": true
    }
  },
  "skipped": [],
  "unavailable_probes": {}
}
```

## 目標

| 目標 | 判定 | 値 | 上限 |
|---|---|---:|---:|
| functions-main-0-0 | 達成 | -0.011723533039912581 | 0.0025898901047185065 |
| functions-main-0-1 | 達成 | -0.01117422105744481 | 0.0025596239138394594 |
| functions-main-64-0 | 達成 | -0.012009312864392996 | 0.0027921455912292004 |
| functions-main-256-0 | 達成 | -0.01083059492520988 | 0.003201256087049842 |
| functions-main-1000-0 | 達成 | -0.009333149995654821 | 0.005280447704717518 |
| functions-main-1000-1 | 達成 | -0.009930975968018174 | 0.005269827996380628 |
| functions-args-0-0 | 達成 | -0.01182399969547987 | 0.0026051341788843278 |
| functions-args-0-1 | 達成 | -0.011254321783781052 | 0.002573854592628777 |
| functions-args-1000-0 | 達成 | -0.004166361875832081 | 0.007579848705790937 |
| functions-args-1000-1 | 達成 | -0.004315373254939914 | 0.007552822213619948 |
| functions-modules-0-0 | 達成 | -0.01177969016134739 | 0.0025998729979619384 |
| functions-modules-0-1 | 達成 | -0.011170217068865895 | 0.0025745765073224903 |
| functions-modules-1000-0 | 達成 | -0.006419193930923939 | 0.005007481900975108 |
| functions-modules-1000-1 | 達成 | -0.0068019849713891745 | 0.004986874293535948 |
| existing-fib | 達成 | -0.008618288906291127 | 0.002720453985966742 |
| existing-loop | 達成 | -0.008488520979881287 | 0.002713984902948141 |
| existing-string | 達成 | -0.008651345269754529 | 0.0027256616158410907 |
| higher-0-0 | 達成 | -0.01140893204137683 | 0.0026006723986938597 |
| higher-1-0 | 達成 | -0.01338495034724474 | 0.0028078042203560473 |
| classes-0 | 達成 | -0.021452059037983418 | 0.004379828693345189 |
| higher-0-300 | 達成 | -0.0010460189078003168 | 0.006933165108785034 |
| higher-1-300 | 達成 | -0.003030013758689165 | 0.00769387879408896 |
| classes-300 | 達成 | -0.005023038014769554 | 0.009746979409828783 |
| depth-0-8 | 達成 | -0.012127601075917482 | 0.0029503805097192528 |
| depth-1-8 | 達成 | -0.01189329824410379 | 0.0030391066102311015 |
| f1-nofail-call | 達成 | -0.012755038915202022 | 0.002807351388037205 |
| f1-join-effects | 達成 | -0.013243628200143576 | 0.002788701700046659 |
| control-16.3 | 達成 | -0.011787685099989176 | 0.0025911967037245635 |
| interval-bind-64 | 達成 | -0.01104364194907248 | 0.0026194410864263775 |
| interval-bind-256 | 達成 | -0.011208731913939118 | 0.002798708993941546 |
| interval-add-64 | 達成 | -0.011419348185881972 | 0.002663468918763101 |
| interval-add-256 | 達成 | -0.010010955156758428 | 0.0029616255080327394 |
| interval-flow-64 | 達成 | -0.009891686262562871 | 0.002857135911472142 |
| interval-flow-256 | 達成 | -0.004130752058699727 | 0.0036579725099727513 |
| interval-range-0 | 達成 | -0.022451145108789206 | 0.004626909806393087 |
| interval-range-64 | 達成 | -0.0037859620060771704 | 0.0058591590961441405 |
| interval-range-256 | 退行の疑い | 0.05381618603132665 | 0.009518386097624898 |
| interval-http-0 | 達成 | -0.023602830013260245 | 0.004786578402854503 |
| interval-http-64 | 達成 | -0.021226254990324378 | 0.0056892264867201454 |
| interval-http-256 | 達成 | -0.01285708392970264 | 0.007945226691663266 |
| interval-width-Integer8-64 | 達成 | -0.009440316120162606 | 0.0028161751106381416 |
| interval-width-Integer8-256 | 達成 | -0.00366105861030519 | 0.0036196940811350944 |
| interval-width-Integer16-64 | 達成 | -0.009535806719213724 | 0.002826933888718486 |
| interval-width-Integer16-256 | 達成 | -0.0033078999258577824 | 0.0036023088032379746 |
| interval-width-Integer32-64 | 達成 | -0.009299315977841616 | 0.0027979064034298062 |
| interval-width-Integer32-256 | 達成 | -0.003624542150646448 | 0.0036135646980255845 |
| interval-width-Integer64-64 | 達成 | -0.009439864195883274 | 0.002812582114711404 |
| interval-width-Integer64-256 | 達成 | -0.003275990951806307 | 0.0036070252070203425 |
| interval-width-UnsignedInteger16-64 | 達成 | -0.009563821135088801 | 0.0027993353083729747 |
| interval-width-UnsignedInteger16-256 | 達成 | -0.0031989070121198893 | 0.003522209101356566 |
| interval-width-UnsignedInteger32-64 | 達成 | -0.009602991864085197 | 0.002803769987076521 |
| interval-width-UnsignedInteger32-256 | 達成 | -0.0032973040360957384 | 0.003514079796150327 |
| interval-width-UnsignedInteger64-64 | 達成 | -0.009724627016112208 | 0.0028118235990405084 |
| interval-width-UnsignedInteger64-256 | 達成 | -0.0031284866854548454 | 0.003519212384708226 |
| property-seven-24-20-1000-all-ok | 達成 | -0.04249485628679395 | 0.010223130113445222 |
| property-seven-24-20-1000-always-error | 達成 | -0.04273851006291807 | 0.009833083604462445 |
| property-distinct-24-20-1000-all-ok | 達成 | -0.04245421011000872 | 0.009982206812128426 |
| property-distinct-24-20-1000-always-error | 達成 | -0.042577113257721066 | 0.00981318571139127 |
| property-zero-24-20-1000-all-ok | 達成 | -0.04264000500552356 | 0.010113705694675446 |
| property-zero-24-20-1000-always-error | 達成 | -0.042617872124537826 | 0.009809904405847192 |
| property-max-24-20-1000-all-ok | 達成 | -0.04248801292851567 | 0.01018988909199834 |
| property-max-24-20-1000-always-error | 達成 | -0.04233459499664605 | 0.009788038418628277 |
| order-string-candidates | 達成 | -0.047242925968021154 | 0.00970007940195501 |
| order-string-all-ok | 達成 | -0.04347718274220824 | 0.009960040985606612 |
| order-string-always-error | 達成 | -0.04253358603455126 | 0.009724932303652168 |
| order-map-candidates | 達成 | -0.04690265282988548 | 0.009825648996047676 |
| order-map-all-ok | 達成 | -0.041403695242479444 | 0.009887000615708531 |
| order-map-always-error | 達成 | -0.04100771574303508 | 0.009784761583432555 |
| order-record-candidates | 達成 | -0.05547078722156584 | 0.010020240815356374 |
| order-record-all-ok | 達成 | -0.05034696706570685 | 0.010012460290454328 |
| order-record-always-error | 達成 | -0.05055682291276753 | 0.009997708792798222 |
| build-string-builder-8-0 | 達成 | -0.01612796215340495 | 0.003383795008994639 |
| build-string-builder-all-8-0 | 達成 | -0.016123553039506078 | 0.0034103604033589364 |
| build-string-concatenate-8-0 | 達成 | -0.01606580731458962 | 0.0033774565206840636 |
| build-string-join-8-0 | 達成 | -0.0159497051499784 | 0.0033417881000787023 |
| build-list-builder-8-0 | 達成 | -0.015872351825237274 | 0.0034031177870929245 |
| build-list-builder-all-8-0 | 達成 | -0.016096720937639475 | 0.0034217955078929664 |
| build-list-concatenate-8-0 | 達成 | -0.01533221104182303 | 0.003467326005920768 |
| build-list-fold-8-0 | 達成 | -0.01484690885990858 | 0.0034024929860606793 |
| build-bytes-builder-8-0 | 達成 | -0.016055296873673797 | 0.0033977707847952844 |
| build-bytes-builder-all-8-0 | 達成 | -0.015912978909909725 | 0.0034592662006616595 |
| build-bytes-concatenate-8-0 | 達成 | -0.015771612990647554 | 0.003485249006189406 |
| runtime-fib-short | 達成 | -0.01305652898736298 | 0.0039240079000592235 |
| runtime-loop-short | 達成 | -0.014345721807330847 | 0.005580392200499773 |
| runtime-list-short | 達成 | -0.01135228993371129 | 0.007075517601333559 |
| runtime-tree-short | 達成 | -0.012783508049324155 | 0.004031685902737081 |
| runtime-eval-short | 達成 | -0.013538909843191504 | 0.004980769078247249 |
| runtime-string-short | 達成 | -0.012941299006342888 | 0.0036848698044195773 |
| runtime-println-short | 達成 | -0.012890053680166602 | 0.0036940758815035227 |
| runtime-lines-short | 達成 | -0.0176475727930665 | 0.004021285800263286 |
| patterns-integer-100 | 達成 | -0.011503617744892836 | 0.002905998192727566 |
| codegen-let-100 | 達成 | -0.01568632898852229 | 0.0036722387885674834 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 達成 | -0.01606149412691593 | 0.003888137615285814 |

時間差が2 ms未満、非正、または両標本集合のIQRの和以下なら比率は判定不能。確保量と整数計数には2 msを適用しない。標本数不足も合格にしない。

## 別実行と未取得

段別時間は補助バイナリのload_parse・resolve・typeck。読み込みとlex/parseは公開loaderの一つの区間に含む。reparseは同じ読み込み済みバイト列の別パスであり、load_parseへ加算しない。
RSSは既存rss.pyの独立実行。alloc-statsは別targetのバイナリ。全標本・照合出力・コマンドはsection JSONに保存する。
Fail正規化の内部訪問節数・縮小器内部の生成/比較回数は未取得。shrinksとshrinkWorkは実出力から検査する。
samplyはprofile.shの別実行で取得する。未取得のプロファイルから原因を断定しない。

## 段ごとの外側時間

```json
{
  "16.2": {
    "verify": 2.750617274083197,
    "cli": 9.163004822097719,
    "warmup": 1.1492231818847358,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 6.502815714105964,
    "cli": 20.867118556518108,
    "warmup": 2.686777247581631,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 2.620383390923962,
    "cli": 17.319647406693548,
    "warmup": 2.6133350087329745,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.5814905359875411,
    "cli": 5.650168142048642,
    "warmup": 0.5783614499960095,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.17519608419388533,
    "cli": 0.43405617005191743,
    "warmup": 0.046681144973263144,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.05793834594078362,
    "cli": 0.5382732851430774,
    "warmup": 0.05814255494624376,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.003858461044728756,
    "cli": 0.26740829017944634,
    "warmup": 0.0038207441102713346,
    "probe_warmup": 0.003682810114696622,
    "rss": 0,
    "stages": 0.018855760572478175,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.061964043881744146,
    "cli": 0.5584382568486035,
    "warmup": 0.06399069377221167,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.31281442171894014
  },
  "runtime": {
    "verify": 0.6321107938420027,
    "cli": 5.160179253667593,
    "warmup": 0.6365683074109256,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
