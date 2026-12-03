# 版どうしの性能比較

候補: `47278a2b916b1cebbfdfbcfb3a03ee4fcdd1c274`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009634 | 0.000458 |
| functions-main-0-0 | after | 0.009669 | 0.000251 |
| functions-main-0-1 | before | 0.009839 | 0.000293 |
| functions-main-0-1 | after | 0.009669 | 0.000221 |
| functions-main-64-0 | before | 0.010317 | 0.000573 |
| functions-main-64-0 | after | 0.010119 | 0.000165 |
| functions-main-256-0 | before | 0.011758 | 0.000561 |
| functions-main-256-0 | after | 0.011860 | 0.000629 |
| functions-main-1000-0 | before | 0.017618 | 0.000364 |
| functions-main-1000-0 | after | 0.017745 | 0.000299 |
| functions-main-1000-1 | before | 0.017566 | 0.000206 |
| functions-main-1000-1 | after | 0.017756 | 0.000354 |
| functions-args-0-0 | before | 0.009928 | 0.000256 |
| functions-args-0-0 | after | 0.009869 | 0.000345 |
| functions-args-0-1 | before | 0.009908 | 0.000124 |
| functions-args-0-1 | after | 0.009880 | 0.000256 |
| functions-args-1000-0 | before | 0.026543 | 0.000222 |
| functions-args-1000-0 | after | 0.026498 | 0.000728 |
| functions-args-1000-1 | before | 0.026509 | 0.000655 |
| functions-args-1000-1 | after | 0.026285 | 0.000747 |
| functions-modules-0-0 | before | 0.009930 | 0.000229 |
| functions-modules-0-0 | after | 0.009810 | 0.000293 |
| functions-modules-0-1 | before | 0.009599 | 0.000138 |
| functions-modules-0-1 | after | 0.009540 | 0.000226 |
| functions-modules-1000-0 | before | 0.018932 | 0.000375 |
| functions-modules-1000-0 | after | 0.019065 | 0.000225 |
| functions-modules-1000-1 | before | 0.019134 | 0.000545 |
| functions-modules-1000-1 | after | 0.018913 | 0.000624 |
| existing-fib | before | 0.011499 | 0.000116 |
| existing-fib | after | 0.011445 | 0.000208 |
| existing-loop | before | 0.011447 | 0.000234 |
| existing-loop | after | 0.011507 | 0.000227 |
| existing-string | before | 0.011938 | 0.000297 |
| existing-string | after | 0.011500 | 0.000382 |
| higher-0-0 | before | 0.010062 | 0.000114 |
| higher-0-0 | after | 0.009712 | 0.000322 |
| higher-1-0 | before | 0.010100 | 0.000366 |
| higher-1-0 | after | 0.009782 | 0.000183 |
| classes-0 | before | 0.012080 | 0.000361 |
| classes-0 | after | 0.012218 | 0.000244 |
| higher-0-300 | before | 0.030992 | 0.000329 |
| higher-0-300 | after | 0.030962 | 0.000846 |
| higher-1-300 | before | 0.033557 | 0.000926 |
| higher-1-300 | after | 0.033175 | 0.001216 |
| classes-300 | before | 0.039083 | 0.000797 |
| classes-300 | after | 0.040119 | 0.001248 |
| depth-0-8 | before | 0.011343 | 0.000420 |
| depth-0-8 | after | 0.011336 | 0.000091 |
| depth-1-8 | before | 0.011228 | 0.000308 |
| depth-1-8 | after | 0.011512 | 0.000425 |
| f1-nofail-call | before | 0.010226 | 0.000273 |
| f1-nofail-call | after | 0.010046 | 0.000343 |
| f1-join-effects | before | 0.009841 | 0.000291 |
| f1-join-effects | after | 0.009678 | 0.000231 |
| control-16.3 | before | 0.009556 | 0.000285 |
| control-16.3 | after | 0.009624 | 0.000484 |
| interval-bind-64 | before | 0.009901 | 0.000313 |
| interval-bind-64 | after | 0.009822 | 0.000150 |
| interval-bind-256 | before | 0.010508 | 0.000357 |
| interval-bind-256 | after | 0.010372 | 0.000227 |
| interval-add-64 | before | 0.009896 | 0.000368 |
| interval-add-64 | after | 0.009807 | 0.000248 |
| interval-add-256 | before | 0.012596 | 0.000351 |
| interval-add-256 | after | 0.012339 | 0.000359 |
| interval-flow-64 | before | 0.011187 | 0.000657 |
| interval-flow-64 | after | 0.011155 | 0.000392 |
| interval-flow-256 | before | 0.015640 | 0.000232 |
| interval-flow-256 | after | 0.015981 | 0.000347 |
| interval-range-0 | before | 0.012923 | 0.000232 |
| interval-range-0 | after | 0.013165 | 0.000225 |
| interval-range-64 | before | 0.026602 | 0.000339 |
| interval-range-64 | after | 0.026326 | 0.000639 |
| interval-range-256 | before | 0.065917 | 0.004118 |
| interval-range-256 | after | 0.067259 | 0.001439 |
| interval-http-0 | before | 0.013087 | 0.000207 |
| interval-http-0 | after | 0.012993 | 0.000271 |
| interval-http-64 | before | 0.017845 | 0.000198 |
| interval-http-64 | after | 0.018277 | 0.000684 |
| interval-http-256 | before | 0.029839 | 0.000750 |
| interval-http-256 | after | 0.029282 | 0.001218 |
| interval-width-Integer8-64 | before | 0.011178 | 0.000447 |
| interval-width-Integer8-64 | after | 0.011602 | 0.000464 |
| interval-width-Integer8-256 | before | 0.016573 | 0.000492 |
| interval-width-Integer8-256 | after | 0.016545 | 0.000575 |
| interval-width-Integer16-64 | before | 0.011426 | 0.000266 |
| interval-width-Integer16-64 | after | 0.011242 | 0.000224 |
| interval-width-Integer16-256 | before | 0.016564 | 0.000305 |
| interval-width-Integer16-256 | after | 0.016888 | 0.000469 |
| interval-width-Integer32-64 | before | 0.011208 | 0.000273 |
| interval-width-Integer32-64 | after | 0.011549 | 0.000739 |
| interval-width-Integer32-256 | before | 0.016354 | 0.000204 |
| interval-width-Integer32-256 | after | 0.016278 | 0.000188 |
| interval-width-Integer64-64 | before | 0.011438 | 0.000378 |
| interval-width-Integer64-64 | after | 0.011325 | 0.000276 |
| interval-width-Integer64-256 | before | 0.016496 | 0.000413 |
| interval-width-Integer64-256 | after | 0.016719 | 0.000493 |
| interval-width-UnsignedInteger16-64 | before | 0.011168 | 0.000316 |
| interval-width-UnsignedInteger16-64 | after | 0.010993 | 0.000539 |
| interval-width-UnsignedInteger16-256 | before | 0.016210 | 0.000228 |
| interval-width-UnsignedInteger16-256 | after | 0.015948 | 0.000456 |
| interval-width-UnsignedInteger32-64 | before | 0.011271 | 0.000279 |
| interval-width-UnsignedInteger32-64 | after | 0.011145 | 0.000222 |
| interval-width-UnsignedInteger32-256 | before | 0.015757 | 0.000201 |
| interval-width-UnsignedInteger32-256 | after | 0.016093 | 0.000577 |
| interval-width-UnsignedInteger64-64 | before | 0.011067 | 0.000277 |
| interval-width-UnsignedInteger64-64 | after | 0.011118 | 0.000411 |
| interval-width-UnsignedInteger64-256 | before | 0.016071 | 0.000185 |
| interval-width-UnsignedInteger64-256 | after | 0.016322 | 0.000410 |
| property-seven-24-20-1000-all-ok | before | 0.026769 | 0.000636 |
| property-seven-24-20-1000-all-ok | after | 0.026709 | 0.000433 |
| property-seven-24-20-1000-always-error | before | 0.024917 | 0.000403 |
| property-seven-24-20-1000-always-error | after | 0.025034 | 0.000800 |
| property-distinct-24-20-1000-all-ok | before | 0.025855 | 0.000455 |
| property-distinct-24-20-1000-all-ok | after | 0.025934 | 0.000341 |
| property-distinct-24-20-1000-always-error | before | 0.025432 | 0.000749 |
| property-distinct-24-20-1000-always-error | after | 0.025627 | 0.000587 |
| property-zero-24-20-1000-all-ok | before | 0.026499 | 0.000282 |
| property-zero-24-20-1000-all-ok | after | 0.026354 | 0.000320 |
| property-zero-24-20-1000-always-error | before | 0.025599 | 0.000446 |
| property-zero-24-20-1000-always-error | after | 0.025331 | 0.000472 |
| property-max-24-20-1000-all-ok | before | 0.027268 | 0.000972 |
| property-max-24-20-1000-all-ok | after | 0.027287 | 0.000842 |
| property-max-24-20-1000-always-error | before | 0.025185 | 0.000886 |
| property-max-24-20-1000-always-error | after | 0.024758 | 0.000742 |
| order-string-candidates | before | 0.022620 | 0.000326 |
| order-string-candidates | after | 0.022245 | 0.000602 |
| order-string-all-ok | before | 0.024862 | 0.001263 |
| order-string-all-ok | after | 0.025302 | 0.000389 |
| order-string-always-error | before | 0.024323 | 0.000623 |
| order-string-always-error | after | 0.024959 | 0.000907 |
| order-map-candidates | before | 0.023025 | 0.000479 |
| order-map-candidates | after | 0.022797 | 0.000567 |
| order-map-all-ok | before | 0.025982 | 0.000762 |
| order-map-all-ok | after | 0.026147 | 0.000296 |
| order-map-always-error | before | 0.025588 | 0.000548 |
| order-map-always-error | after | 0.025790 | 0.000449 |
| order-record-candidates | before | 0.020828 | 0.000571 |
| order-record-candidates | after | 0.020780 | 0.000320 |
| order-record-all-ok | before | 0.022749 | 0.000311 |
| order-record-all-ok | after | 0.023078 | 0.000484 |
| order-record-always-error | before | 0.022340 | 0.001064 |
| order-record-always-error | after | 0.022385 | 0.000515 |
| build-string-builder-8-0 | before | 0.011045 | 0.000118 |
| build-string-builder-8-0 | after | 0.010826 | 0.000363 |
| build-string-builder-all-8-0 | before | 0.010918 | 0.000264 |
| build-string-builder-all-8-0 | after | 0.011054 | 0.000259 |
| build-string-concatenate-8-0 | before | 0.010763 | 0.000162 |
| build-string-concatenate-8-0 | after | 0.010816 | 0.000223 |
| build-string-join-8-0 | before | 0.010748 | 0.000139 |
| build-string-join-8-0 | after | 0.010840 | 0.000161 |
| build-list-builder-8-0 | before | 0.011123 | 0.000406 |
| build-list-builder-8-0 | after | 0.011025 | 0.000446 |
| build-list-builder-all-8-0 | before | 0.011126 | 0.000335 |
| build-list-builder-all-8-0 | after | 0.010991 | 0.000357 |
| build-list-concatenate-8-0 | before | 0.011944 | 0.000315 |
| build-list-concatenate-8-0 | after | 0.011747 | 0.000191 |
| build-list-fold-8-0 | before | 0.011694 | 0.000231 |
| build-list-fold-8-0 | after | 0.011706 | 0.000253 |
| build-bytes-builder-8-0 | before | 0.011100 | 0.000156 |
| build-bytes-builder-8-0 | after | 0.011126 | 0.000267 |
| build-bytes-builder-all-8-0 | before | 0.011160 | 0.000257 |
| build-bytes-builder-all-8-0 | after | 0.011349 | 0.000189 |
| build-bytes-concatenate-8-0 | before | 0.011675 | 0.000169 |
| build-bytes-concatenate-8-0 | after | 0.011672 | 0.000229 |
| patterns-integer-100 | before | 0.011227 | 0.000328 |
| patterns-integer-100 | after | 0.011216 | 0.000161 |
| codegen-let-100 | before | 0.011638 | 0.000315 |
| codegen-let-100 | after | 0.011474 | 0.000170 |
| bridge-shared-8 | before | 0.004791 | 0.000319 |
| bridge-shared-8 | after | 0.004331 | 0.000480 |
| external-tests-normal-1 | before | 0.012934 | 0.000323 |
| external-tests-normal-1 | after | 0.012870 | 0.000430 |
| runtime-fib-short | before | 0.014263 | 0.000379 |
| runtime-fib-short | after | 0.014232 | 0.000240 |
| runtime-loop-short | before | 0.019383 | 0.000516 |
| runtime-loop-short | after | 0.019844 | 0.000374 |
| runtime-list-short | before | 0.031257 | 0.000590 |
| runtime-list-short | after | 0.031393 | 0.000785 |
| runtime-tree-short | before | 0.014779 | 0.000177 |
| runtime-tree-short | after | 0.014676 | 0.000223 |
| runtime-eval-short | before | 0.018441 | 0.000413 |
| runtime-eval-short | after | 0.018952 | 0.000758 |
| runtime-string-short | before | 0.013249 | 0.000240 |
| runtime-string-short | after | 0.013190 | 0.000376 |
| runtime-println-short | before | 0.013653 | 0.000272 |
| runtime-println-short | after | 0.013361 | 0.000212 |
| runtime-lines-short | before | 0.012843 | 0.000190 |
| runtime-lines-short | after | 0.012906 | 0.000162 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.4375e-05 | 5.83e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.291e-06 | 5.41e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.7708e-05 | 6.68e-07 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.4625e-05 | 1.25e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.666e-06 | 2.5e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.8583e-05 | 9.17e-07 |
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
    "before": "6bb207274fdf4302982bb3c5d21e5b4db018cc83",
    "after": "47278a2b916b1cebbfdfbcfb3a03ee4fcdd1c274"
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
| functions-main-0-0 | 判定不能 | None | 0.002 |
| functions-main-0-1 | 判定不能 | None | 0.002 |
| functions-main-64-0 | 判定不能 | None | 0.002 |
| functions-main-256-0 | 判定不能 | None | 0.002 |
| functions-main-1000-0 | 判定不能 | None | 0.002 |
| functions-main-1000-1 | 判定不能 | None | 0.002 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0026543166999999815 |
| functions-args-1000-1 | 判定不能 | None | 0.0026509165999996755 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002 |
| functions-modules-1000-1 | 判定不能 | None | 0.002 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.002 |
| higher-0-300 | 判定不能 | None | 0.003099174999999832 |
| higher-1-300 | 判定不能 | None | 0.0033557125000001522 |
| classes-300 | 判定不能 | None | 0.0039082625000006034 |
| depth-0-8 | 判定不能 | None | 0.002 |
| depth-1-8 | 判定不能 | None | 0.002 |
| f1-nofail-call | 判定不能 | None | 0.002 |
| f1-join-effects | 判定不能 | None | 0.002 |
| control-16.3 | 判定不能 | None | 0.002 |
| interval-bind-64 | 判定不能 | None | 0.002 |
| interval-bind-256 | 判定不能 | None | 0.002 |
| interval-add-64 | 判定不能 | None | 0.002 |
| interval-add-256 | 判定不能 | None | 0.002 |
| interval-flow-64 | 判定不能 | None | 0.002 |
| interval-flow-256 | 判定不能 | None | 0.002 |
| interval-range-0 | 判定不能 | None | 0.002 |
| interval-range-64 | 判定不能 | None | 0.0026601833000000855 |
| interval-range-256 | 判定不能 | None | 0.006591662499999984 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.002983875000001035 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.002 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.002 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.0026769208000004597 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.0024916916999998765 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.002585524999999223 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0025432499999993754 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.0026498833999994533 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.002559854199999734 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.002726824999999167 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.002518520899999999 |
| order-string-candidates | 判定不能 | None | 0.0022619583000007995 |
| order-string-all-ok | 判定不能 | None | 0.002486216600000546 |
| order-string-always-error | 判定不能 | None | 0.0024323165999987854 |
| order-map-candidates | 判定不能 | None | 0.0023024958999997127 |
| order-map-all-ok | 判定不能 | None | 0.002598241600000506 |
| order-map-always-error | 判定不能 | None | 0.0025587625000000006 |
| order-record-candidates | 判定不能 | None | 0.002082845900000052 |
| order-record-all-ok | 判定不能 | None | 0.002274866700000189 |
| order-record-always-error | 判定不能 | None | 0.002234008300000312 |
| build-string-builder-8-0 | 判定不能 | None | 0.002 |
| build-string-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-string-concatenate-8-0 | 判定不能 | None | 0.002 |
| build-string-join-8-0 | 判定不能 | None | 0.002 |
| build-list-builder-8-0 | 判定不能 | None | 0.002 |
| build-list-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-list-concatenate-8-0 | 判定不能 | None | 0.002 |
| build-list-fold-8-0 | 判定不能 | None | 0.002 |
| build-bytes-builder-8-0 | 判定不能 | None | 0.002 |
| build-bytes-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-bytes-concatenate-8-0 | 判定不能 | None | 0.002 |
| runtime-fib-short | 判定不能 | None | 0.002 |
| runtime-loop-short | 判定不能 | None | 0.002 |
| runtime-list-short | 判定不能 | None | 0.003125695800000017 |
| runtime-tree-short | 判定不能 | None | 0.002 |
| runtime-eval-short | 判定不能 | None | 0.002 |
| runtime-string-short | 判定不能 | None | 0.002 |
| runtime-println-short | 判定不能 | None | 0.002 |
| runtime-lines-short | 判定不能 | None | 0.002 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.002 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 判定不能 | None | 0.002 |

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
    "verify": 1.7646036250000066,
    "cli": 4.129947997999992,
    "warmup": 0.49234287599998083,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.3142128750000097,
    "cli": 9.86108304299998,
    "warmup": 1.2537719199999344,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8696337499999913,
    "cli": 6.0459837499999765,
    "warmup": 0.8553092890000045,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.25418912499999635,
    "cli": 2.3922678339999948,
    "warmup": 0.2510954589999983,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.08930583400000103,
    "cli": 0.20962591699999678,
    "warmup": 0.0236480840000155,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.025731499999992025,
    "cli": 0.21667862500000012,
    "warmup": 0.02521333400000003,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010282415999995465,
    "cli": 0.14375720900000033,
    "warmup": 0.00918825099999765,
    "probe_warmup": 0.008306832999991798,
    "rss": 0,
    "stages": 0.040992667000011807,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.031129958999997598,
    "cli": 0.23379737500000886,
    "warmup": 0.024641457999990735,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.1292030410000109
  },
  "runtime": {
    "verify": 0.29002254200000266,
    "cli": 2.2335734980000126,
    "warmup": 0.27948637599999415,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
