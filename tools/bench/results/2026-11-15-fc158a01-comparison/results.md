# 版どうしの性能比較

候補: `fc158a011f00ca0ede9abd55787f5b5054621563`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.015705 | 0.000244 |
| functions-main-0-0 | after | 0.016197 | 0.000310 |
| functions-main-0-1 | before | 0.016076 | 0.000636 |
| functions-main-0-1 | after | 0.016355 | 0.000587 |
| functions-main-64-0 | before | 0.016985 | 0.000296 |
| functions-main-64-0 | after | 0.017354 | 0.000262 |
| functions-main-256-0 | before | 0.018915 | 0.000672 |
| functions-main-256-0 | after | 0.019224 | 0.000262 |
| functions-main-1000-0 | before | 0.023937 | 0.001120 |
| functions-main-1000-0 | after | 0.025252 | 0.000595 |
| functions-main-1000-1 | before | 0.024486 | 0.000469 |
| functions-main-1000-1 | after | 0.025511 | 0.000491 |
| functions-args-0-0 | before | 0.015536 | 0.000258 |
| functions-args-0-0 | after | 0.016012 | 0.000213 |
| functions-args-0-1 | before | 0.015560 | 0.000214 |
| functions-args-0-1 | after | 0.016116 | 0.000183 |
| functions-args-1000-0 | before | 0.034567 | 0.001842 |
| functions-args-1000-0 | after | 0.035777 | 0.001313 |
| functions-args-1000-1 | before | 0.034118 | 0.000472 |
| functions-args-1000-1 | after | 0.035491 | 0.000316 |
| functions-modules-0-0 | before | 0.015635 | 0.000372 |
| functions-modules-0-0 | after | 0.015991 | 0.000153 |
| functions-modules-0-1 | before | 0.015178 | 0.000363 |
| functions-modules-0-1 | after | 0.015736 | 0.000341 |
| functions-modules-1000-0 | before | 0.024546 | 0.000504 |
| functions-modules-1000-0 | after | 0.025553 | 0.000600 |
| functions-modules-1000-1 | before | 0.024943 | 0.001072 |
| functions-modules-1000-1 | after | 0.025737 | 0.000591 |
| existing-fib | before | 0.015966 | 0.000242 |
| existing-fib | after | 0.016638 | 0.000284 |
| existing-loop | before | 0.016203 | 0.000100 |
| existing-loop | after | 0.016807 | 0.000255 |
| existing-string | before | 0.015827 | 0.000997 |
| existing-string | after | 0.016720 | 0.000551 |
| higher-0-0 | before | 0.015095 | 0.000435 |
| higher-0-0 | after | 0.015856 | 0.000387 |
| higher-1-0 | before | 0.016549 | 0.000759 |
| higher-1-0 | after | 0.017113 | 0.000498 |
| classes-0 | before | 0.022118 | 0.000318 |
| classes-0 | after | 0.022770 | 0.000510 |
| higher-0-300 | before | 0.033483 | 0.000494 |
| higher-0-300 | after | 0.039547 | 0.000833 |
| higher-1-300 | before | 0.037864 | 0.000119 |
| higher-1-300 | after | 0.043511 | 0.000378 |
| classes-300 | before | 0.046233 | 0.000419 |
| classes-300 | after | 0.062044 | 0.000897 |
| depth-0-8 | before | 0.017099 | 0.000579 |
| depth-0-8 | after | 0.017582 | 0.000222 |
| depth-1-8 | before | 0.017001 | 0.000390 |
| depth-1-8 | after | 0.018125 | 0.000293 |
| f1-nofail-call | before | 0.015845 | 0.000375 |
| f1-nofail-call | after | 0.016731 | 0.000259 |
| f1-join-effects | before | 0.015616 | 0.000201 |
| f1-join-effects | after | 0.016356 | 0.000346 |
| control-16.3 | before | 0.015105 | 0.000631 |
| control-16.3 | after | 0.015464 | 0.000267 |
| interval-bind-64 | before | 0.015171 | 0.000197 |
| interval-bind-64 | after | 0.015640 | 0.000111 |
| interval-bind-256 | before | 0.015886 | 0.000073 |
| interval-bind-256 | after | 0.016379 | 0.000178 |
| interval-add-64 | before | 0.015375 | 0.000352 |
| interval-add-64 | after | 0.015810 | 0.000284 |
| interval-add-256 | before | 0.017303 | 0.000334 |
| interval-add-256 | after | 0.017835 | 0.000117 |
| interval-flow-64 | before | 0.016857 | 0.000344 |
| interval-flow-64 | after | 0.017184 | 0.000441 |
| interval-flow-256 | before | 0.019625 | 0.000288 |
| interval-flow-256 | after | 0.020572 | 0.000447 |
| interval-range-0 | before | 0.023358 | 0.000396 |
| interval-range-0 | after | 0.024526 | 0.000588 |
| interval-range-64 | before | 0.028917 | 0.000225 |
| interval-range-64 | after | 0.033347 | 0.000281 |
| interval-range-256 | before | 0.044953 | 0.001666 |
| interval-range-256 | after | 0.062650 | 0.002038 |
| interval-http-0 | before | 0.024043 | 0.000448 |
| interval-http-0 | after | 0.024765 | 0.000762 |
| interval-http-64 | before | 0.027816 | 0.000358 |
| interval-http-64 | after | 0.033333 | 0.000775 |
| interval-http-256 | before | 0.037899 | 0.000629 |
| interval-http-256 | after | 0.056551 | 0.000659 |
| interval-width-Integer8-64 | before | 0.016546 | 0.000292 |
| interval-width-Integer8-64 | after | 0.017040 | 0.000329 |
| interval-width-Integer8-256 | before | 0.020957 | 0.000161 |
| interval-width-Integer8-256 | after | 0.022037 | 0.000329 |
| interval-width-Integer16-64 | before | 0.016751 | 0.000128 |
| interval-width-Integer16-64 | after | 0.017130 | 0.000293 |
| interval-width-Integer16-256 | before | 0.021110 | 0.000351 |
| interval-width-Integer16-256 | after | 0.021834 | 0.000316 |
| interval-width-Integer32-64 | before | 0.017284 | 0.000660 |
| interval-width-Integer32-64 | after | 0.018685 | 0.001042 |
| interval-width-Integer32-256 | before | 0.020625 | 0.000563 |
| interval-width-Integer32-256 | after | 0.021400 | 0.000596 |
| interval-width-Integer64-64 | before | 0.018301 | 0.000827 |
| interval-width-Integer64-64 | after | 0.018904 | 0.000670 |
| interval-width-Integer64-256 | before | 0.022440 | 0.000888 |
| interval-width-Integer64-256 | after | 0.022451 | 0.000793 |
| interval-width-UnsignedInteger16-64 | before | 0.018299 | 0.002757 |
| interval-width-UnsignedInteger16-64 | after | 0.019626 | 0.001266 |
| interval-width-UnsignedInteger16-256 | before | 0.022616 | 0.000911 |
| interval-width-UnsignedInteger16-256 | after | 0.021991 | 0.000725 |
| interval-width-UnsignedInteger32-64 | before | 0.018297 | 0.000710 |
| interval-width-UnsignedInteger32-64 | after | 0.019129 | 0.000386 |
| interval-width-UnsignedInteger32-256 | before | 0.022373 | 0.001351 |
| interval-width-UnsignedInteger32-256 | after | 0.021979 | 0.000877 |
| interval-width-UnsignedInteger64-64 | before | 0.016835 | 0.000808 |
| interval-width-UnsignedInteger64-64 | after | 0.017494 | 0.000330 |
| interval-width-UnsignedInteger64-256 | before | 0.021688 | 0.001121 |
| interval-width-UnsignedInteger64-256 | after | 0.022260 | 0.001222 |
| property-seven-24-20-1000-all-ok | before | 0.046576 | 0.001064 |
| property-seven-24-20-1000-all-ok | after | 0.048156 | 0.001585 |
| property-seven-24-20-1000-always-error | before | 0.045734 | 0.002225 |
| property-seven-24-20-1000-always-error | after | 0.049105 | 0.001642 |
| property-distinct-24-20-1000-all-ok | before | 0.044876 | 0.002118 |
| property-distinct-24-20-1000-all-ok | after | 0.046917 | 0.000736 |
| property-distinct-24-20-1000-always-error | before | 0.044725 | 0.001573 |
| property-distinct-24-20-1000-always-error | after | 0.045451 | 0.001572 |
| property-zero-24-20-1000-all-ok | before | 0.046517 | 0.003868 |
| property-zero-24-20-1000-all-ok | after | 0.048414 | 0.002289 |
| property-zero-24-20-1000-always-error | before | 0.044344 | 0.000968 |
| property-zero-24-20-1000-always-error | after | 0.046419 | 0.000457 |
| property-max-24-20-1000-all-ok | before | 0.046101 | 0.001599 |
| property-max-24-20-1000-all-ok | after | 0.048505 | 0.001001 |
| property-max-24-20-1000-always-error | before | 0.043687 | 0.000523 |
| property-max-24-20-1000-always-error | after | 0.045688 | 0.001150 |
| order-string-candidates | before | 0.044730 | 0.002134 |
| order-string-candidates | after | 0.047274 | 0.002955 |
| order-string-all-ok | before | 0.044271 | 0.001478 |
| order-string-all-ok | after | 0.048343 | 0.001633 |
| order-string-always-error | before | 0.043867 | 0.001490 |
| order-string-always-error | after | 0.045886 | 0.000394 |
| order-map-candidates | before | 0.043922 | 0.000464 |
| order-map-candidates | after | 0.046140 | 0.000536 |
| order-map-all-ok | before | 0.044795 | 0.000885 |
| order-map-all-ok | after | 0.046469 | 0.000223 |
| order-map-always-error | before | 0.044039 | 0.000571 |
| order-map-always-error | after | 0.046522 | 0.000376 |
| order-record-candidates | before | 0.044726 | 0.000702 |
| order-record-candidates | after | 0.047091 | 0.000292 |
| order-record-all-ok | before | 0.044402 | 0.001239 |
| order-record-all-ok | after | 0.047226 | 0.001329 |
| order-record-always-error | before | 0.044503 | 0.000479 |
| order-record-always-error | after | 0.047145 | 0.000108 |
| build-string-builder-8-0 | before | 0.019739 | 0.001072 |
| build-string-builder-8-0 | after | 0.020196 | 0.000706 |
| build-string-builder-all-8-0 | before | 0.019779 | 0.000899 |
| build-string-builder-all-8-0 | after | 0.019813 | 0.000622 |
| build-string-concatenate-8-0 | before | 0.019381 | 0.000664 |
| build-string-concatenate-8-0 | after | 0.019996 | 0.001115 |
| build-string-join-8-0 | before | 0.018751 | 0.000330 |
| build-string-join-8-0 | after | 0.019518 | 0.000887 |
| build-list-builder-8-0 | before | 0.019838 | 0.000656 |
| build-list-builder-8-0 | after | 0.019891 | 0.000864 |
| build-list-builder-all-8-0 | before | 0.018418 | 0.000981 |
| build-list-builder-all-8-0 | after | 0.018974 | 0.000835 |
| build-list-concatenate-8-0 | before | 0.018965 | 0.000882 |
| build-list-concatenate-8-0 | after | 0.019354 | 0.000413 |
| build-list-fold-8-0 | before | 0.019430 | 0.001237 |
| build-list-fold-8-0 | after | 0.020063 | 0.000892 |
| build-bytes-builder-8-0 | before | 0.019311 | 0.000337 |
| build-bytes-builder-8-0 | after | 0.020017 | 0.000608 |
| build-bytes-builder-all-8-0 | before | 0.019025 | 0.000454 |
| build-bytes-builder-all-8-0 | after | 0.019450 | 0.000492 |
| build-bytes-concatenate-8-0 | before | 0.019581 | 0.000538 |
| build-bytes-concatenate-8-0 | after | 0.020024 | 0.000206 |
| patterns-integer-100 | before | 0.016627 | 0.000193 |
| patterns-integer-100 | after | 0.017309 | 0.000321 |
| codegen-let-100 | before | 0.019640 | 0.000246 |
| codegen-let-100 | after | 0.020246 | 0.000201 |
| bridge-shared-8 | before | 0.005679 | 0.000152 |
| bridge-shared-8 | after | 0.005418 | 0.000518 |
| external-tests-normal-1 | before | 0.020671 | 0.000369 |
| external-tests-normal-1 | after | 0.021204 | 0.000275 |
| runtime-fib-short | before | 0.020715 | 0.000731 |
| runtime-fib-short | after | 0.021645 | 0.000835 |
| runtime-loop-short | before | 0.028404 | 0.000737 |
| runtime-loop-short | after | 0.029060 | 0.000437 |
| runtime-list-short | before | 0.032767 | 0.000644 |
| runtime-list-short | after | 0.034039 | 0.000624 |
| runtime-tree-short | before | 0.021861 | 0.000484 |
| runtime-tree-short | after | 0.023203 | 0.000884 |
| runtime-eval-short | before | 0.025703 | 0.001397 |
| runtime-eval-short | after | 0.027209 | 0.000489 |
| runtime-string-short | before | 0.021153 | 0.001810 |
| runtime-string-short | after | 0.021960 | 0.000806 |
| runtime-println-short | before | 0.019630 | 0.000448 |
| runtime-println-short | after | 0.020407 | 0.000362 |
| runtime-lines-short | before | 0.020869 | 0.000528 |
| runtime-lines-short | after | 0.021659 | 0.000251 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.6875e-05 | 1.042e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.458e-06 | 4.58e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 2.0791e-05 | 1.792e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.5125e-05 | 2.375e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.958e-06 | 8.34e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.8958e-05 | 3.084e-06 |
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
    "before": "35f7b097bb7558431b2318bb09d61988b30e250f",
    "after": "fc158a011f00ca0ede9abd55787f5b5054621563"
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
| functions-main-1000-0 | 判定不能 | None | 0.0023936792000000652 |
| functions-main-1000-1 | 達成 | 0.0010254169999939222 | 0.002448583299999996 |
| functions-args-0-0 | 達成 | 0.0004756670000176655 | 0.002 |
| functions-args-0-1 | 達成 | 0.0005552910000119482 | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0034566917000006473 |
| functions-args-1000-1 | 達成 | 0.001373251000018172 | 0.003411758299998269 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002454612500000053 |
| functions-modules-1000-1 | 判定不能 | None | 0.0024943332999981752 |
| existing-fib | 達成 | 0.000672583000010718 | 0.002 |
| existing-loop | 達成 | 0.0006040410000309748 | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.0022118416000012076 |
| higher-0-300 | 退行の疑い | 0.00606358300001375 | 0.0033483499999988455 |
| higher-1-300 | 退行の疑い | 0.005647833000011815 | 0.003786362499999996 |
| classes-300 | 退行の疑い | 0.01581145800000172 | 0.004623266699999818 |
| depth-0-8 | 判定不能 | None | 0.002 |
| depth-1-8 | 達成 | 0.0011242090000109783 | 0.002 |
| f1-nofail-call | 達成 | 0.0008857919999627484 | 0.002 |
| f1-join-effects | 達成 | 0.0007403749999923548 | 0.002 |
| control-16.3 | 判定不能 | None | 0.002 |
| interval-bind-64 | 達成 | 0.000468291999993653 | 0.002 |
| interval-bind-256 | 達成 | 0.0004924580000249534 | 0.002 |
| interval-add-64 | 判定不能 | None | 0.002 |
| interval-add-256 | 達成 | 0.0005317500000217024 | 0.002 |
| interval-flow-64 | 判定不能 | None | 0.002 |
| interval-flow-256 | 達成 | 0.0009468739999931586 | 0.002 |
| interval-range-0 | 達成 | 0.001167916000014202 | 0.0023357792000012977 |
| interval-range-64 | 退行の疑い | 0.004430291999995006 | 0.0028917040999999703 |
| interval-range-256 | 退行の疑い | 0.017697041000019453 | 0.004495308399998521 |
| interval-http-0 | 判定不能 | None | 0.002404262499999277 |
| interval-http-64 | 退行の疑い | 0.005516957999986971 | 0.0027815666999998715 |
| interval-http-256 | 退行の疑い | 0.018651250000004893 | 0.0037899459000016126 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 達成 | 0.0010803749999865886 | 0.002095683300001383 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 達成 | 0.0007239580000089063 | 0.0021109792000004292 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.0020625166999991506 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.0022440458000005494 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002261595799998872 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.0022372749999988173 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002168833299998596 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004657558300002052 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004573441700000558 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.004487570899999582 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004472487499998579 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.00465173340000149 |
| property-zero-24-20-1000-always-error | 達成 | 0.0020749580000085643 | 0.0044344249999994645 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004610108299999638 |
| property-max-24-20-1000-always-error | 達成 | 0.002000624999965339 | 0.004368733300000827 |
| order-string-candidates | 判定不能 | None | 0.004472975000001611 |
| order-string-all-ok | 達成 | 0.004071625000023005 | 0.0044271415999986635 |
| order-string-always-error | 達成 | 0.002018708999997898 | 0.0043867000000005875 |
| order-map-candidates | 達成 | 0.002218625000011798 | 0.00439215839999747 |
| order-map-all-ok | 達成 | 0.0016736660000162829 | 0.004479499999999348 |
| order-map-always-error | 達成 | 0.0024829589999910695 | 0.004403929100001847 |
| order-record-candidates | 達成 | 0.0023644999999987704 | 0.00447264999999959 |
| order-record-all-ok | 達成 | 0.0028241669999999885 | 0.004440187500000548 |
| order-record-always-error | 達成 | 0.0026419999999802712 | 0.004450345800000833 |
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
| runtime-fib-short | 判定不能 | None | 0.00207149999999956 |
| runtime-loop-short | 判定不能 | None | 0.002840400000002319 |
| runtime-list-short | 達成 | 0.0012715410000225802 | 0.0032767208999985088 |
| runtime-tree-short | 判定不能 | None | 0.00218614579999894 |
| runtime-eval-short | 判定不能 | None | 0.002570283400001472 |
| runtime-string-short | 判定不能 | None | 0.0021152708000016676 |
| runtime-println-short | 判定不能 | None | 0.002 |
| runtime-lines-short | 達成 | 0.0007895829999711168 | 0.002086925000000406 |
| patterns-integer-100 | 達成 | 0.0006819159999906788 | 0.002 |
| codegen-let-100 | 達成 | 0.0006064579999645048 | 0.002 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 判定不能 | None | 0.0020670999999993 |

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
    "verify": 2.266787082999997,
    "cli": 6.240150876000001,
    "warmup": 0.6998651250000876,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.607189874999989,
    "cli": 14.473759413999943,
    "warmup": 1.724175379000343,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.6060285410000006,
    "cli": 11.042889124999931,
    "warmup": 1.5731344190000698,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.41435425000000237,
    "cli": 4.275070292000009,
    "warmup": 0.42843383199996765,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.11560508400000913,
    "cli": 0.3243881670000235,
    "warmup": 0.03319770900003505,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.04153100000002041,
    "cli": 0.384319167000001,
    "warmup": 0.03971554099999253,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010877708999998958,
    "cli": 0.23431199999998853,
    "warmup": 0.010275375000020404,
    "probe_warmup": 0.009295166999976345,
    "rss": 0,
    "stages": 0.045458707000108234,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04724799999999618,
    "cli": 0.39283424999999284,
    "warmup": 0.041754874999980984,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.20710508299995922
  },
  "runtime": {
    "verify": 0.38214408400000366,
    "cli": 3.486772542999944,
    "warmup": 0.38729237399991234,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
