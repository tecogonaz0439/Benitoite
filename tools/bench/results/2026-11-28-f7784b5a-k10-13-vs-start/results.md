# 版どうしの性能比較

候補: `f7784b5ad4c5311dcd33dd18b0aa873941ab7777`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.010023 | 0.000328 |
| functions-main-0-0 | after | 0.010074 | 0.000289 |
| functions-main-0-1 | before | 0.010168 | 0.000612 |
| functions-main-0-1 | after | 0.009897 | 0.000343 |
| functions-main-64-0 | before | 0.010174 | 0.000651 |
| functions-main-64-0 | after | 0.010136 | 0.000483 |
| functions-main-256-0 | before | 0.012293 | 0.001306 |
| functions-main-256-0 | after | 0.011872 | 0.001559 |
| functions-main-1000-0 | before | 0.018623 | 0.000295 |
| functions-main-1000-0 | after | 0.018743 | 0.000552 |
| functions-main-1000-1 | before | 0.017523 | 0.001010 |
| functions-main-1000-1 | after | 0.017987 | 0.000579 |
| functions-args-0-0 | before | 0.009747 | 0.000321 |
| functions-args-0-0 | after | 0.010154 | 0.000470 |
| functions-args-0-1 | before | 0.009956 | 0.000784 |
| functions-args-0-1 | after | 0.009648 | 0.000307 |
| functions-args-1000-0 | before | 0.027342 | 0.000798 |
| functions-args-1000-0 | after | 0.027187 | 0.000886 |
| functions-args-1000-1 | before | 0.026378 | 0.000549 |
| functions-args-1000-1 | after | 0.027034 | 0.000181 |
| functions-modules-0-0 | before | 0.010203 | 0.000502 |
| functions-modules-0-0 | after | 0.010070 | 0.000416 |
| functions-modules-0-1 | before | 0.010010 | 0.000286 |
| functions-modules-0-1 | after | 0.010070 | 0.000251 |
| functions-modules-1000-0 | before | 0.019735 | 0.000773 |
| functions-modules-1000-0 | after | 0.019772 | 0.000499 |
| functions-modules-1000-1 | before | 0.019390 | 0.000465 |
| functions-modules-1000-1 | after | 0.019271 | 0.000313 |
| existing-fib | before | 0.011756 | 0.000419 |
| existing-fib | after | 0.011665 | 0.000395 |
| existing-loop | before | 0.012125 | 0.000286 |
| existing-loop | after | 0.012480 | 0.000264 |
| existing-string | before | 0.011777 | 0.000275 |
| existing-string | after | 0.011751 | 0.000470 |
| higher-0-0 | before | 0.010689 | 0.000429 |
| higher-0-0 | after | 0.010186 | 0.001061 |
| higher-1-0 | before | 0.010560 | 0.000646 |
| higher-1-0 | after | 0.010681 | 0.000890 |
| classes-0 | before | 0.013739 | 0.000840 |
| classes-0 | after | 0.014521 | 0.000642 |
| higher-0-300 | before | 0.032691 | 0.001948 |
| higher-0-300 | after | 0.032365 | 0.000774 |
| higher-1-300 | before | 0.037864 | 0.001886 |
| higher-1-300 | after | 0.038125 | 0.002471 |
| classes-300 | before | 0.042581 | 0.001646 |
| classes-300 | after | 0.041242 | 0.002032 |
| depth-0-8 | before | 0.011894 | 0.000309 |
| depth-0-8 | after | 0.011656 | 0.000315 |
| depth-1-8 | before | 0.012238 | 0.000844 |
| depth-1-8 | after | 0.012139 | 0.000457 |
| f1-nofail-call | before | 0.010796 | 0.000495 |
| f1-nofail-call | after | 0.010741 | 0.000346 |
| f1-join-effects | before | 0.010886 | 0.000373 |
| f1-join-effects | after | 0.010478 | 0.000536 |
| control-16.3 | before | 0.010935 | 0.000493 |
| control-16.3 | after | 0.010542 | 0.000490 |
| interval-bind-64 | before | 0.011090 | 0.000360 |
| interval-bind-64 | after | 0.010994 | 0.001460 |
| interval-bind-256 | before | 0.011968 | 0.000982 |
| interval-bind-256 | after | 0.012258 | 0.009680 |
| interval-add-64 | before | 0.010765 | 0.000815 |
| interval-add-64 | after | 0.011055 | 0.000749 |
| interval-add-256 | before | 0.012880 | 0.006182 |
| interval-add-256 | after | 0.012569 | 0.000325 |
| interval-flow-64 | before | 0.011524 | 0.000341 |
| interval-flow-64 | after | 0.011510 | 0.000363 |
| interval-flow-256 | before | 0.016258 | 0.000309 |
| interval-flow-256 | after | 0.016416 | 0.001134 |
| interval-range-0 | before | 0.013303 | 0.000322 |
| interval-range-0 | after | 0.013143 | 0.000353 |
| interval-range-64 | before | 0.026972 | 0.000564 |
| interval-range-64 | after | 0.027320 | 0.000670 |
| interval-range-256 | before | 0.069218 | 0.001077 |
| interval-range-256 | after | 0.068935 | 0.001840 |
| interval-http-0 | before | 0.013253 | 0.000441 |
| interval-http-0 | after | 0.013311 | 0.000200 |
| interval-http-64 | before | 0.018032 | 0.000945 |
| interval-http-64 | after | 0.017837 | 0.000407 |
| interval-http-256 | before | 0.030420 | 0.000740 |
| interval-http-256 | after | 0.030388 | 0.000682 |
| interval-width-Integer8-64 | before | 0.011572 | 0.000340 |
| interval-width-Integer8-64 | after | 0.011590 | 0.000193 |
| interval-width-Integer8-256 | before | 0.016474 | 0.000255 |
| interval-width-Integer8-256 | after | 0.016748 | 0.000593 |
| interval-width-Integer16-64 | before | 0.011730 | 0.000654 |
| interval-width-Integer16-64 | after | 0.011380 | 0.000296 |
| interval-width-Integer16-256 | before | 0.016940 | 0.000892 |
| interval-width-Integer16-256 | after | 0.017204 | 0.000749 |
| interval-width-Integer32-64 | before | 0.011521 | 0.000434 |
| interval-width-Integer32-64 | after | 0.011673 | 0.000269 |
| interval-width-Integer32-256 | before | 0.017112 | 0.000660 |
| interval-width-Integer32-256 | after | 0.016918 | 0.000472 |
| interval-width-Integer64-64 | before | 0.011387 | 0.000215 |
| interval-width-Integer64-64 | after | 0.011579 | 0.000201 |
| interval-width-Integer64-256 | before | 0.016632 | 0.000258 |
| interval-width-Integer64-256 | after | 0.016797 | 0.000787 |
| interval-width-UnsignedInteger16-64 | before | 0.011371 | 0.000147 |
| interval-width-UnsignedInteger16-64 | after | 0.011364 | 0.000415 |
| interval-width-UnsignedInteger16-256 | before | 0.016442 | 0.000466 |
| interval-width-UnsignedInteger16-256 | after | 0.016192 | 0.000677 |
| interval-width-UnsignedInteger32-64 | before | 0.011376 | 0.000305 |
| interval-width-UnsignedInteger32-64 | after | 0.011415 | 0.000213 |
| interval-width-UnsignedInteger32-256 | before | 0.016101 | 0.000242 |
| interval-width-UnsignedInteger32-256 | after | 0.016155 | 0.000461 |
| interval-width-UnsignedInteger64-64 | before | 0.011283 | 0.000195 |
| interval-width-UnsignedInteger64-64 | after | 0.011225 | 0.000179 |
| interval-width-UnsignedInteger64-256 | before | 0.016354 | 0.000524 |
| interval-width-UnsignedInteger64-256 | after | 0.016047 | 0.000588 |
| property-seven-24-20-1000-all-ok | before | 0.026591 | 0.000391 |
| property-seven-24-20-1000-all-ok | after | 0.026720 | 0.000738 |
| property-seven-24-20-1000-always-error | before | 0.025572 | 0.000364 |
| property-seven-24-20-1000-always-error | after | 0.026197 | 0.000519 |
| property-distinct-24-20-1000-all-ok | before | 0.026396 | 0.000622 |
| property-distinct-24-20-1000-all-ok | after | 0.026878 | 0.000725 |
| property-distinct-24-20-1000-always-error | before | 0.025033 | 0.000710 |
| property-distinct-24-20-1000-always-error | after | 0.025710 | 0.001066 |
| property-zero-24-20-1000-all-ok | before | 0.026945 | 0.000877 |
| property-zero-24-20-1000-all-ok | after | 0.026860 | 0.000787 |
| property-zero-24-20-1000-always-error | before | 0.025108 | 0.000710 |
| property-zero-24-20-1000-always-error | after | 0.025349 | 0.000607 |
| property-max-24-20-1000-all-ok | before | 0.026275 | 0.000385 |
| property-max-24-20-1000-all-ok | after | 0.026357 | 0.000559 |
| property-max-24-20-1000-always-error | before | 0.024877 | 0.000283 |
| property-max-24-20-1000-always-error | after | 0.025215 | 0.000652 |
| order-string-candidates | before | 0.022419 | 0.000298 |
| order-string-candidates | after | 0.023146 | 0.000426 |
| order-string-all-ok | before | 0.024895 | 0.000830 |
| order-string-all-ok | after | 0.025603 | 0.000525 |
| order-string-always-error | before | 0.025046 | 0.000783 |
| order-string-always-error | after | 0.024373 | 0.008373 |
| order-map-candidates | before | 0.023986 | 0.001899 |
| order-map-candidates | after | 0.023997 | 0.008679 |
| order-map-all-ok | before | 0.026140 | 0.000710 |
| order-map-all-ok | after | 0.026137 | 0.000385 |
| order-map-always-error | before | 0.025717 | 0.000509 |
| order-map-always-error | after | 0.026086 | 0.000433 |
| order-record-candidates | before | 0.020508 | 0.000243 |
| order-record-candidates | after | 0.020845 | 0.000425 |
| order-record-all-ok | before | 0.023024 | 0.000856 |
| order-record-all-ok | after | 0.022703 | 0.000656 |
| order-record-always-error | before | 0.022453 | 0.000376 |
| order-record-always-error | after | 0.022747 | 0.000674 |
| build-string-builder-8-0 | before | 0.010675 | 0.000159 |
| build-string-builder-8-0 | after | 0.010921 | 0.000331 |
| build-string-builder-all-8-0 | before | 0.011291 | 0.000341 |
| build-string-builder-all-8-0 | after | 0.011562 | 0.000635 |
| build-string-concatenate-8-0 | before | 0.010338 | 0.000259 |
| build-string-concatenate-8-0 | after | 0.010550 | 0.000119 |
| build-string-join-8-0 | before | 0.010432 | 0.000367 |
| build-string-join-8-0 | after | 0.010472 | 0.000258 |
| build-list-builder-8-0 | before | 0.010521 | 0.000198 |
| build-list-builder-8-0 | after | 0.010704 | 0.000487 |
| build-list-builder-all-8-0 | before | 0.011093 | 0.000435 |
| build-list-builder-all-8-0 | after | 0.010781 | 0.000315 |
| build-list-concatenate-8-0 | before | 0.011665 | 0.000413 |
| build-list-concatenate-8-0 | after | 0.011575 | 0.000187 |
| build-list-fold-8-0 | before | 0.011083 | 0.000295 |
| build-list-fold-8-0 | after | 0.011144 | 0.000208 |
| build-bytes-builder-8-0 | before | 0.010691 | 0.000080 |
| build-bytes-builder-8-0 | after | 0.010825 | 0.000100 |
| build-bytes-builder-all-8-0 | before | 0.011254 | 0.000356 |
| build-bytes-builder-all-8-0 | after | 0.011438 | 0.000423 |
| build-bytes-concatenate-8-0 | before | 0.011612 | 0.000256 |
| build-bytes-concatenate-8-0 | after | 0.011536 | 0.000139 |
| patterns-integer-100 | before | 0.011177 | 0.000233 |
| patterns-integer-100 | after | 0.011472 | 0.000655 |
| codegen-let-100 | before | 0.012341 | 0.000218 |
| codegen-let-100 | after | 0.012557 | 0.000256 |
| bridge-shared-8 | before | 0.005131 | 0.000241 |
| bridge-shared-8 | after | 0.004880 | 0.000386 |
| external-tests-normal-1 | before | 0.013295 | 0.000257 |
| external-tests-normal-1 | after | 0.013170 | 0.000289 |
| runtime-fib-short | before | 0.014233 | 0.000247 |
| runtime-fib-short | after | 0.014361 | 0.000366 |
| runtime-loop-short | before | 0.019686 | 0.000294 |
| runtime-loop-short | after | 0.019695 | 0.000270 |
| runtime-list-short | before | 0.031299 | 0.000286 |
| runtime-list-short | after | 0.031452 | 0.000443 |
| runtime-tree-short | before | 0.014628 | 0.000210 |
| runtime-tree-short | after | 0.014709 | 0.000382 |
| runtime-eval-short | before | 0.018437 | 0.000142 |
| runtime-eval-short | after | 0.018865 | 0.000288 |
| runtime-string-short | before | 0.013724 | 0.000409 |
| runtime-string-short | after | 0.013645 | 0.000227 |
| runtime-println-short | before | 0.013624 | 0.000232 |
| runtime-println-short | after | 0.013417 | 0.000387 |
| runtime-lines-short | before | 0.013085 | 0.000159 |
| runtime-lines-short | after | 0.013002 | 0.000544 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.725e-05 | 1.375e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 4e-06 | 5.83e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 2.15e-05 | 4.16e-07 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.9042e-05 | 1.67e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 4.166e-06 | 4.58e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 2.3124e-05 | 5.84e-07 |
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
    "before": "081aec16fa1853d08e8ec08ac7ea86f7a19c33ac",
    "after": "f7784b5ad4c5311dcd33dd18b0aa873941ab7777"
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
| functions-args-1000-0 | 判定不能 | None | 0.002734170799999447 |
| functions-args-1000-1 | 判定不能 | None | 0.0026378125000007914 |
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
| higher-0-300 | 判定不能 | None | 0.0032690958000017646 |
| higher-1-300 | 判定不能 | None | 0.003786362499999996 |
| classes-300 | 判定不能 | None | 0.004258120800000142 |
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
| interval-range-64 | 判定不能 | None | 0.002697191699999735 |
| interval-range-256 | 判定不能 | None | 0.006921762499999318 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.003041991699998903 |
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
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.0026591416999991683 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.0025571958000000453 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.00263963330000081 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.002503312500002153 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.0026945458000000146 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.002510837500000207 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.002627462500001343 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.0024877250000002963 |
| order-string-candidates | 達成 | 0.0007268330000158585 | 0.0022418999999985092 |
| order-string-all-ok | 判定不能 | None | 0.002489500000001499 |
| order-string-always-error | 判定不能 | None | 0.002504570900001113 |
| order-map-candidates | 判定不能 | None | 0.0023986082999982727 |
| order-map-all-ok | 判定不能 | None | 0.0026140042000008636 |
| order-map-always-error | 判定不能 | None | 0.0025716749999986632 |
| order-record-candidates | 判定不能 | None | 0.0020508374999991474 |
| order-record-all-ok | 判定不能 | None | 0.002302379099998575 |
| order-record-always-error | 判定不能 | None | 0.002245312500002683 |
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
| runtime-list-short | 判定不能 | None | 0.0031298917000015082 |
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
    "verify": 2.3083215000000052,
    "cli": 4.242545210000088,
    "warmup": 0.4981837480001161,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.409051833999996,
    "cli": 10.365532167999902,
    "warmup": 1.3013248330001375,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.9429421250000019,
    "cli": 6.115943333999951,
    "warmup": 0.8685967919999484,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.2636791669999923,
    "cli": 2.3412235829999872,
    "warmup": 0.2479717910000545,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.0926160829999958,
    "cli": 0.21259841699998105,
    "warmup": 0.023650749999973186,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.02666520900001501,
    "cli": 0.2321141250000096,
    "warmup": 0.026107874999979686,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010804708999984314,
    "cli": 0.1543043329999989,
    "warmup": 0.009889999999984411,
    "probe_warmup": 0.009389833000028602,
    "rss": 0,
    "stages": 0.04541341799992438,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.033031083000025774,
    "cli": 0.241314291000009,
    "warmup": 0.025837584000015568,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.13080287599998996
  },
  "runtime": {
    "verify": 0.29415654100000665,
    "cli": 2.2466723760000207,
    "warmup": 0.28211708400002067,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
