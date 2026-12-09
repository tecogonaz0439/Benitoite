# 版どうしの性能比較

候補: `0ce2765ccdef36308df555dd74810f6e3c8b69a7`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.015641 | 0.000423 |
| functions-main-0-0 | after | 0.015825 | 0.000371 |
| functions-main-0-1 | before | 0.015426 | 0.000619 |
| functions-main-0-1 | after | 0.015703 | 0.000422 |
| functions-main-64-0 | before | 0.015933 | 0.000369 |
| functions-main-64-0 | after | 0.015985 | 0.000321 |
| functions-main-256-0 | before | 0.018143 | 0.000469 |
| functions-main-256-0 | after | 0.018141 | 0.000245 |
| functions-main-1000-0 | before | 0.024408 | 0.000456 |
| functions-main-1000-0 | after | 0.025162 | 0.000284 |
| functions-main-1000-1 | before | 0.024242 | 0.000258 |
| functions-main-1000-1 | after | 0.025121 | 0.000513 |
| functions-args-0-0 | before | 0.015650 | 0.000347 |
| functions-args-0-0 | after | 0.015716 | 0.000344 |
| functions-args-0-1 | before | 0.015365 | 0.000185 |
| functions-args-0-1 | after | 0.015859 | 0.000179 |
| functions-args-1000-0 | before | 0.032433 | 0.000501 |
| functions-args-1000-0 | after | 0.052975 | 0.000663 |
| functions-args-1000-1 | before | 0.032886 | 0.000457 |
| functions-args-1000-1 | after | 0.052788 | 0.000822 |
| functions-modules-0-0 | before | 0.015331 | 0.000152 |
| functions-modules-0-0 | after | 0.015838 | 0.000388 |
| functions-modules-0-1 | before | 0.015558 | 0.000177 |
| functions-modules-0-1 | after | 0.015836 | 0.000292 |
| functions-modules-1000-0 | before | 0.024579 | 0.000438 |
| functions-modules-1000-0 | after | 0.025490 | 0.000279 |
| functions-modules-1000-1 | before | 0.025410 | 0.001377 |
| functions-modules-1000-1 | after | 0.025641 | 0.000439 |
| existing-fib | before | 0.015912 | 0.000221 |
| existing-fib | after | 0.016638 | 0.000334 |
| existing-loop | before | 0.016137 | 0.000388 |
| existing-loop | after | 0.016901 | 0.000504 |
| existing-string | before | 0.016010 | 0.000200 |
| existing-string | after | 0.016499 | 0.000308 |
| higher-0-0 | before | 0.015518 | 0.000158 |
| higher-0-0 | after | 0.016149 | 0.000338 |
| higher-1-0 | before | 0.016822 | 0.000440 |
| higher-1-0 | after | 0.016909 | 0.000146 |
| classes-0 | before | 0.022879 | 0.000343 |
| classes-0 | after | 0.023386 | 0.000274 |
| higher-0-300 | before | 0.033934 | 0.000416 |
| higher-0-300 | after | 0.038531 | 0.000690 |
| higher-1-300 | before | 0.038823 | 0.000696 |
| higher-1-300 | after | 0.044125 | 0.003441 |
| classes-300 | before | 0.047443 | 0.001315 |
| classes-300 | after | 0.050049 | 0.000786 |
| depth-0-8 | before | 0.017345 | 0.000548 |
| depth-0-8 | after | 0.017661 | 0.001044 |
| depth-1-8 | before | 0.017253 | 0.000436 |
| depth-1-8 | after | 0.017668 | 0.000411 |
| f1-nofail-call | before | 0.016971 | 0.000744 |
| f1-nofail-call | after | 0.017381 | 0.000343 |
| f1-join-effects | before | 0.016706 | 0.000647 |
| f1-join-effects | after | 0.017088 | 0.000269 |
| control-16.3 | before | 0.015755 | 0.000160 |
| control-16.3 | after | 0.015652 | 0.000266 |
| interval-bind-64 | before | 0.016139 | 0.000297 |
| interval-bind-64 | after | 0.016292 | 0.000370 |
| interval-bind-256 | before | 0.016131 | 0.000417 |
| interval-bind-256 | after | 0.016488 | 0.000332 |
| interval-add-64 | before | 0.016035 | 0.000504 |
| interval-add-64 | after | 0.016624 | 0.000698 |
| interval-add-256 | before | 0.018316 | 0.000510 |
| interval-add-256 | after | 0.018580 | 0.000488 |
| interval-flow-64 | before | 0.018343 | 0.004282 |
| interval-flow-64 | after | 0.019519 | 0.001108 |
| interval-flow-256 | before | 0.020857 | 0.000307 |
| interval-flow-256 | after | 0.021764 | 0.000742 |
| interval-range-0 | before | 0.023974 | 0.000288 |
| interval-range-0 | after | 0.024756 | 0.000414 |
| interval-range-64 | before | 0.030237 | 0.001207 |
| interval-range-64 | after | 0.033061 | 0.001406 |
| interval-range-256 | before | 0.048877 | 0.003824 |
| interval-range-256 | after | 0.056807 | 0.001525 |
| interval-http-0 | before | 0.024820 | 0.000649 |
| interval-http-0 | after | 0.025343 | 0.000867 |
| interval-http-64 | before | 0.028332 | 0.001274 |
| interval-http-64 | after | 0.033290 | 0.001016 |
| interval-http-256 | before | 0.038117 | 0.002350 |
| interval-http-256 | after | 0.055092 | 0.014111 |
| interval-width-Integer8-64 | before | 0.019863 | 0.001318 |
| interval-width-Integer8-64 | after | 0.020647 | 0.001090 |
| interval-width-Integer8-256 | before | 0.027092 | 0.004047 |
| interval-width-Integer8-256 | after | 0.036570 | 0.005473 |
| interval-width-Integer16-64 | before | 0.018349 | 0.000985 |
| interval-width-Integer16-64 | after | 0.020203 | 0.000971 |
| interval-width-Integer16-256 | before | 0.023266 | 0.000978 |
| interval-width-Integer16-256 | after | 0.027304 | 0.001168 |
| interval-width-Integer32-64 | before | 0.020190 | 0.001707 |
| interval-width-Integer32-64 | after | 0.020164 | 0.000464 |
| interval-width-Integer32-256 | before | 0.023081 | 0.001869 |
| interval-width-Integer32-256 | after | 0.026638 | 0.001605 |
| interval-width-Integer64-64 | before | 0.016705 | 0.000876 |
| interval-width-Integer64-64 | after | 0.017868 | 0.000858 |
| interval-width-Integer64-256 | before | 0.022770 | 0.000365 |
| interval-width-Integer64-256 | after | 0.025554 | 0.001174 |
| interval-width-UnsignedInteger16-64 | before | 0.018250 | 0.000313 |
| interval-width-UnsignedInteger16-64 | after | 0.018913 | 0.000560 |
| interval-width-UnsignedInteger16-256 | before | 0.023023 | 0.001391 |
| interval-width-UnsignedInteger16-256 | after | 0.025471 | 0.001916 |
| interval-width-UnsignedInteger32-64 | before | 0.017505 | 0.000560 |
| interval-width-UnsignedInteger32-64 | after | 0.018154 | 0.000268 |
| interval-width-UnsignedInteger32-256 | before | 0.020429 | 0.000451 |
| interval-width-UnsignedInteger32-256 | after | 0.022559 | 0.000374 |
| interval-width-UnsignedInteger64-64 | before | 0.018018 | 0.000393 |
| interval-width-UnsignedInteger64-64 | after | 0.018576 | 0.001207 |
| interval-width-UnsignedInteger64-256 | before | 0.021524 | 0.000342 |
| interval-width-UnsignedInteger64-256 | after | 0.023175 | 0.000424 |
| property-seven-24-20-1000-all-ok | before | 0.046154 | 0.001096 |
| property-seven-24-20-1000-all-ok | after | 0.048679 | 0.001937 |
| property-seven-24-20-1000-always-error | before | 0.044727 | 0.002283 |
| property-seven-24-20-1000-always-error | after | 0.047488 | 0.005017 |
| property-distinct-24-20-1000-all-ok | before | 0.045702 | 0.002468 |
| property-distinct-24-20-1000-all-ok | after | 0.052236 | 0.003245 |
| property-distinct-24-20-1000-always-error | before | 0.044195 | 0.001642 |
| property-distinct-24-20-1000-always-error | after | 0.046797 | 0.000681 |
| property-zero-24-20-1000-all-ok | before | 0.047390 | 0.002649 |
| property-zero-24-20-1000-all-ok | after | 0.049053 | 0.003163 |
| property-zero-24-20-1000-always-error | before | 0.049514 | 0.002339 |
| property-zero-24-20-1000-always-error | after | 0.048487 | 0.002157 |
| property-max-24-20-1000-all-ok | before | 0.045726 | 0.001075 |
| property-max-24-20-1000-all-ok | after | 0.047110 | 0.000874 |
| property-max-24-20-1000-always-error | before | 0.043791 | 0.000381 |
| property-max-24-20-1000-always-error | after | 0.045447 | 0.000541 |
| order-string-candidates | before | 0.043979 | 0.000460 |
| order-string-candidates | after | 0.044979 | 0.000550 |
| order-string-all-ok | before | 0.044488 | 0.000643 |
| order-string-all-ok | after | 0.046364 | 0.000884 |
| order-string-always-error | before | 0.043510 | 0.000251 |
| order-string-always-error | after | 0.045037 | 0.000436 |
| order-map-candidates | before | 0.044833 | 0.001278 |
| order-map-candidates | after | 0.046287 | 0.000987 |
| order-map-all-ok | before | 0.044774 | 0.001928 |
| order-map-all-ok | after | 0.045539 | 0.000493 |
| order-map-always-error | before | 0.044810 | 0.000880 |
| order-map-always-error | after | 0.045563 | 0.000590 |
| order-record-candidates | before | 0.045406 | 0.001072 |
| order-record-candidates | after | 0.046735 | 0.001214 |
| order-record-all-ok | before | 0.044930 | 0.001827 |
| order-record-all-ok | after | 0.046493 | 0.000893 |
| order-record-always-error | before | 0.044417 | 0.000688 |
| order-record-always-error | after | 0.046799 | 0.001097 |
| build-string-builder-8-0 | before | 0.018268 | 0.000161 |
| build-string-builder-8-0 | after | 0.018412 | 0.000420 |
| build-string-builder-all-8-0 | before | 0.018077 | 0.000292 |
| build-string-builder-all-8-0 | after | 0.018576 | 0.000097 |
| build-string-concatenate-8-0 | before | 0.018088 | 0.000395 |
| build-string-concatenate-8-0 | after | 0.018743 | 0.000329 |
| build-string-join-8-0 | before | 0.018076 | 0.000280 |
| build-string-join-8-0 | after | 0.018245 | 0.000311 |
| build-list-builder-8-0 | before | 0.018177 | 0.000215 |
| build-list-builder-8-0 | after | 0.018858 | 0.000453 |
| build-list-builder-all-8-0 | before | 0.018286 | 0.000170 |
| build-list-builder-all-8-0 | after | 0.018333 | 0.000186 |
| build-list-concatenate-8-0 | before | 0.018565 | 0.000541 |
| build-list-concatenate-8-0 | after | 0.019082 | 0.000228 |
| build-list-fold-8-0 | before | 0.018269 | 0.000351 |
| build-list-fold-8-0 | after | 0.018701 | 0.000462 |
| build-bytes-builder-8-0 | before | 0.018369 | 0.000429 |
| build-bytes-builder-8-0 | after | 0.018296 | 0.000309 |
| build-bytes-builder-all-8-0 | before | 0.018271 | 0.000220 |
| build-bytes-builder-all-8-0 | after | 0.018666 | 0.000281 |
| build-bytes-concatenate-8-0 | before | 0.018868 | 0.000210 |
| build-bytes-concatenate-8-0 | after | 0.019045 | 0.000368 |
| patterns-integer-100 | before | 0.016112 | 0.000598 |
| patterns-integer-100 | after | 0.016706 | 0.000108 |
| codegen-let-100 | before | 0.019598 | 0.000182 |
| codegen-let-100 | after | 0.019887 | 0.000336 |
| bridge-shared-8 | before | 0.005384 | 0.000122 |
| bridge-shared-8 | after | 0.005159 | 0.000414 |
| external-tests-normal-1 | before | 0.020362 | 0.000501 |
| external-tests-normal-1 | after | 0.020869 | 0.000683 |
| runtime-fib-short | before | 0.020245 | 0.000191 |
| runtime-fib-short | after | 0.021121 | 0.000559 |
| runtime-loop-short | before | 0.025841 | 0.000401 |
| runtime-loop-short | after | 0.026505 | 0.000297 |
| runtime-list-short | before | 0.031246 | 0.000526 |
| runtime-list-short | after | 0.032316 | 0.000392 |
| runtime-tree-short | before | 0.020763 | 0.000453 |
| runtime-tree-short | after | 0.021292 | 0.000444 |
| runtime-eval-short | before | 0.024644 | 0.000381 |
| runtime-eval-short | after | 0.026105 | 0.000251 |
| runtime-string-short | before | 0.019164 | 0.000218 |
| runtime-string-short | after | 0.019474 | 0.000271 |
| runtime-println-short | before | 0.019650 | 0.000338 |
| runtime-println-short | after | 0.019815 | 0.000442 |
| runtime-lines-short | before | 0.020814 | 0.000174 |
| runtime-lines-short | after | 0.021339 | 0.000272 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.6041e-05 | 8.74e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.541e-06 | 2.5e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.9582e-05 | 1.124e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.4459e-05 | 1.834e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.958e-06 | 2.49e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.9084e-05 | 2.375e-06 |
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
    "after": "0ce2765ccdef36308df555dd74810f6e3c8b69a7"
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
| functions-main-1000-0 | 達成 | 0.0007544999999851143 | 0.0024407750000008835 |
| functions-main-1000-1 | 達成 | 0.0008797920000063186 | 0.0024241666999998304 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 達成 | 0.0004942499999884831 | 0.002 |
| functions-args-1000-0 | 退行の疑い | 0.020541167000004634 | 0.0032433374999996547 |
| functions-args-1000-1 | 退行の疑い | 0.0199022919999976 | 0.0032885667000002172 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 達成 | 0.000911250999990898 | 0.002457883300000674 |
| functions-modules-1000-1 | 判定不能 | None | 0.0025409791000001293 |
| existing-fib | 達成 | 0.0007252510000057555 | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 達成 | 0.0006306249999994407 | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.00228785409999972 |
| higher-0-300 | 退行の疑い | 0.004597208999996383 | 0.0033933665999995814 |
| higher-1-300 | 退行の疑い | 0.005301708999994048 | 0.003882337500000688 |
| classes-300 | 達成 | 0.0026054999999871598 | 0.0047443417000010875 |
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
| interval-flow-256 | 判定不能 | None | 0.0020856917000003253 |
| interval-range-0 | 達成 | 0.0007814589999952659 | 0.002397424999999487 |
| interval-range-64 | 達成 | 0.0028239170000006197 | 0.0030236999999999625 |
| interval-range-256 | 退行の疑い | 0.007930333000004453 | 0.004887704200000087 |
| interval-http-0 | 判定不能 | None | 0.0024819749999991816 |
| interval-http-64 | 退行の疑い | 0.004957876000005967 | 0.002833216599999844 |
| interval-http-256 | 退行の疑い | 0.016975000000002183 | 0.003811675000000037 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002709245799999849 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 退行の疑い | 0.004038166999990267 | 0.0023265625000007616 |
| interval-width-Integer32-64 | 判定不能 | None | 0.0020189583999993487 |
| interval-width-Integer32-256 | 退行の疑い | 0.003557376000003387 | 0.0023080665999998472 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 退行の疑い | 0.0027836670000027652 | 0.002277020799999718 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.0023023250000008487 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 退行の疑い | 0.0021298750000084965 | 0.0020429374999991977 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 達成 | 0.0016505409999894027 | 0.0021524084000006383 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004615354100000957 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004472687499999495 |
| property-distinct-24-20-1000-all-ok | 退行の疑い | 0.006533791999999039 | 0.0045701875000006 |
| property-distinct-24-20-1000-always-error | 達成 | 0.0026026249999944184 | 0.004419458299999235 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004739025000000652 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004951375000000269 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004572616699999798 |
| property-max-24-20-1000-always-error | 達成 | 0.0016561669999930473 | 0.004379108300000212 |
| order-string-candidates | 判定不能 | None | 0.004397854199999074 |
| order-string-all-ok | 達成 | 0.001876334000002089 | 0.004448779099999456 |
| order-string-always-error | 達成 | 0.0015275829999836787 | 0.004350987500001224 |
| order-map-candidates | 判定不能 | None | 0.004483262499999796 |
| order-map-all-ok | 判定不能 | None | 0.00447743749999745 |
| order-map-always-error | 判定不能 | None | 0.004481016599999066 |
| order-record-candidates | 判定不能 | None | 0.004540587500000015 |
| order-record-all-ok | 判定不能 | None | 0.004493025000002149 |
| order-record-always-error | 達成 | 0.0023820830000147453 | 0.004441679199999271 |
| build-string-builder-8-0 | 判定不能 | None | 0.002 |
| build-string-builder-all-8-0 | 達成 | 0.0004992910000112261 | 0.002 |
| build-string-concatenate-8-0 | 判定不能 | None | 0.002 |
| build-string-join-8-0 | 判定不能 | None | 0.002 |
| build-list-builder-8-0 | 達成 | 0.0006806250000011005 | 0.002 |
| build-list-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-list-concatenate-8-0 | 判定不能 | None | 0.002 |
| build-list-fold-8-0 | 判定不能 | None | 0.002 |
| build-bytes-builder-8-0 | 判定不能 | None | 0.002 |
| build-bytes-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-bytes-concatenate-8-0 | 判定不能 | None | 0.002 |
| runtime-fib-short | 達成 | 0.0008752500000070995 | 0.0020245290999980625 |
| runtime-loop-short | 判定不能 | None | 0.0025840541999997413 |
| runtime-list-short | 達成 | 0.0010699579999595699 | 0.003124645800002668 |
| runtime-tree-short | 判定不能 | None | 0.002076312500000199 |
| runtime-eval-short | 達成 | 0.0014607489999889367 | 0.0024644042000005585 |
| runtime-string-short | 判定不能 | None | 0.002 |
| runtime-println-short | 判定不能 | None | 0.002 |
| runtime-lines-short | 達成 | 0.000524541999993744 | 0.0020814375000014706 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.002 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 判定不能 | None | 0.0020362082999980657 |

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
    "verify": 2.0210318339999986,
    "cli": 6.308139876000013,
    "warmup": 0.7287999540000101,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.594289625000002,
    "cli": 15.182671875999958,
    "warmup": 1.7936041249999732,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.5743997919999941,
    "cli": 11.077810999999997,
    "warmup": 1.5680743740000622,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.4269748749999991,
    "cli": 4.021959916000014,
    "warmup": 0.40681687099998953,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.1150207090000066,
    "cli": 0.3141306250000184,
    "warmup": 0.033398123999972995,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.040963542000000075,
    "cli": 0.37934320799999455,
    "warmup": 0.03887604199999828,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.011453208000006043,
    "cli": 0.22769475000001194,
    "warmup": 0.01019429199999422,
    "probe_warmup": 0.009236333000018249,
    "rss": 0,
    "stages": 0.04264716999992402,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04641408399999136,
    "cli": 0.3926102920000005,
    "warmup": 0.040033082999997305,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.20538945799998487
  },
  "runtime": {
    "verify": 0.38282045800001185,
    "cli": 3.3012657899999738,
    "warmup": 0.37157495799991125,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
