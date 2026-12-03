# 版どうしの性能比較

候補: `13b9abefc7194bf11470df4926f83566403cf9de`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014776 | 0.000208 |
| functions-main-0-0 | after | 0.014537 | 0.000225 |
| functions-main-0-1 | before | 0.014548 | 0.000203 |
| functions-main-0-1 | after | 0.014537 | 0.000188 |
| functions-main-64-0 | before | 0.015322 | 0.000686 |
| functions-main-64-0 | after | 0.015300 | 0.000367 |
| functions-main-256-0 | before | 0.016590 | 0.000416 |
| functions-main-256-0 | after | 0.016711 | 0.000486 |
| functions-main-1000-0 | before | 0.023633 | 0.000354 |
| functions-main-1000-0 | after | 0.023693 | 0.000434 |
| functions-main-1000-1 | before | 0.023573 | 0.000132 |
| functions-main-1000-1 | after | 0.023936 | 0.000265 |
| functions-args-0-0 | before | 0.015070 | 0.000385 |
| functions-args-0-0 | after | 0.014819 | 0.000800 |
| functions-args-0-1 | before | 0.014830 | 0.000280 |
| functions-args-0-1 | after | 0.014651 | 0.000087 |
| functions-args-1000-0 | before | 0.031799 | 0.000617 |
| functions-args-1000-0 | after | 0.032145 | 0.000549 |
| functions-args-1000-1 | before | 0.031590 | 0.000386 |
| functions-args-1000-1 | after | 0.031694 | 0.000412 |
| functions-modules-0-0 | before | 0.014489 | 0.000633 |
| functions-modules-0-0 | after | 0.014886 | 0.000602 |
| functions-modules-0-1 | before | 0.014608 | 0.000706 |
| functions-modules-0-1 | after | 0.014704 | 0.000522 |
| functions-modules-1000-0 | before | 0.024038 | 0.000430 |
| functions-modules-1000-0 | after | 0.023854 | 0.000255 |
| functions-modules-1000-1 | before | 0.023859 | 0.000454 |
| functions-modules-1000-1 | after | 0.023923 | 0.000412 |
| existing-fib | before | 0.015086 | 0.000157 |
| existing-fib | after | 0.015574 | 0.000288 |
| existing-loop | before | 0.015521 | 0.000348 |
| existing-loop | after | 0.015383 | 0.000286 |
| existing-string | before | 0.015369 | 0.000230 |
| existing-string | after | 0.015465 | 0.000398 |
| higher-0-0 | before | 0.014866 | 0.000215 |
| higher-0-0 | after | 0.014885 | 0.000348 |
| higher-1-0 | before | 0.015770 | 0.000139 |
| higher-1-0 | after | 0.015741 | 0.000247 |
| classes-0 | before | 0.021539 | 0.000301 |
| classes-0 | after | 0.021547 | 0.000407 |
| higher-0-300 | before | 0.032433 | 0.000216 |
| higher-0-300 | after | 0.033150 | 0.001076 |
| higher-1-300 | before | 0.037237 | 0.000652 |
| higher-1-300 | after | 0.036886 | 0.000316 |
| classes-300 | before | 0.045056 | 0.000458 |
| classes-300 | after | 0.044594 | 0.000420 |
| depth-0-8 | before | 0.017129 | 0.001085 |
| depth-0-8 | after | 0.016596 | 0.000876 |
| depth-1-8 | before | 0.017780 | 0.000741 |
| depth-1-8 | after | 0.017142 | 0.000807 |
| f1-nofail-call | before | 0.016677 | 0.000363 |
| f1-nofail-call | after | 0.016952 | 0.000267 |
| f1-join-effects | before | 0.016805 | 0.000536 |
| f1-join-effects | after | 0.016410 | 0.000537 |
| control-16.3 | before | 0.015621 | 0.000861 |
| control-16.3 | after | 0.015582 | 0.000216 |
| interval-bind-64 | before | 0.015876 | 0.000226 |
| interval-bind-64 | after | 0.015834 | 0.000231 |
| interval-bind-256 | before | 0.016577 | 0.000246 |
| interval-bind-256 | after | 0.016461 | 0.000203 |
| interval-add-64 | before | 0.016533 | 0.000383 |
| interval-add-64 | after | 0.016263 | 0.000480 |
| interval-add-256 | before | 0.017996 | 0.000657 |
| interval-add-256 | after | 0.018403 | 0.000218 |
| interval-flow-64 | before | 0.017235 | 0.000208 |
| interval-flow-64 | after | 0.017366 | 0.000209 |
| interval-flow-256 | before | 0.020992 | 0.000502 |
| interval-flow-256 | after | 0.021224 | 0.000355 |
| interval-range-0 | before | 0.024280 | 0.000465 |
| interval-range-0 | after | 0.024461 | 0.000349 |
| interval-range-64 | before | 0.030696 | 0.004295 |
| interval-range-64 | after | 0.031931 | 0.004726 |
| interval-range-256 | before | 0.048581 | 0.007092 |
| interval-range-256 | after | 0.051462 | 0.003954 |
| interval-http-0 | before | 0.025908 | 0.000994 |
| interval-http-0 | after | 0.025516 | 0.000450 |
| interval-http-64 | before | 0.029697 | 0.000631 |
| interval-http-64 | after | 0.030165 | 0.000350 |
| interval-http-256 | before | 0.040282 | 0.000518 |
| interval-http-256 | after | 0.039984 | 0.000349 |
| interval-width-Integer8-64 | before | 0.018488 | 0.000606 |
| interval-width-Integer8-64 | after | 0.017836 | 0.000726 |
| interval-width-Integer8-256 | before | 0.022386 | 0.000182 |
| interval-width-Integer8-256 | after | 0.022737 | 0.000777 |
| interval-width-Integer16-64 | before | 0.018160 | 0.001349 |
| interval-width-Integer16-64 | after | 0.017997 | 0.000286 |
| interval-width-Integer16-256 | before | 0.022773 | 0.000956 |
| interval-width-Integer16-256 | after | 0.022690 | 0.001322 |
| interval-width-Integer32-64 | before | 0.018187 | 0.000809 |
| interval-width-Integer32-64 | after | 0.018109 | 0.000606 |
| interval-width-Integer32-256 | before | 0.022915 | 0.000430 |
| interval-width-Integer32-256 | after | 0.022454 | 0.000191 |
| interval-width-Integer64-64 | before | 0.018127 | 0.000499 |
| interval-width-Integer64-64 | after | 0.017708 | 0.000669 |
| interval-width-Integer64-256 | before | 0.021848 | 0.000458 |
| interval-width-Integer64-256 | after | 0.021636 | 0.000256 |
| interval-width-UnsignedInteger16-64 | before | 0.017397 | 0.003214 |
| interval-width-UnsignedInteger16-64 | after | 0.020081 | 0.003489 |
| interval-width-UnsignedInteger16-256 | before | 0.020004 | 0.000834 |
| interval-width-UnsignedInteger16-256 | after | 0.020098 | 0.000611 |
| interval-width-UnsignedInteger32-64 | before | 0.016545 | 0.000451 |
| interval-width-UnsignedInteger32-64 | after | 0.016231 | 0.000312 |
| interval-width-UnsignedInteger32-256 | before | 0.020185 | 0.000136 |
| interval-width-UnsignedInteger32-256 | after | 0.020240 | 0.000415 |
| interval-width-UnsignedInteger64-64 | before | 0.016052 | 0.000281 |
| interval-width-UnsignedInteger64-64 | after | 0.015916 | 0.000271 |
| interval-width-UnsignedInteger64-256 | before | 0.019812 | 0.000439 |
| interval-width-UnsignedInteger64-256 | after | 0.019560 | 0.000373 |
| property-seven-24-20-1000-all-ok | before | 0.045286 | 0.000520 |
| property-seven-24-20-1000-all-ok | after | 0.045725 | 0.000842 |
| property-seven-24-20-1000-always-error | before | 0.043397 | 0.000868 |
| property-seven-24-20-1000-always-error | after | 0.043856 | 0.000795 |
| property-distinct-24-20-1000-all-ok | before | 0.044646 | 0.000553 |
| property-distinct-24-20-1000-all-ok | after | 0.044342 | 0.000267 |
| property-distinct-24-20-1000-always-error | before | 0.044107 | 0.000637 |
| property-distinct-24-20-1000-always-error | after | 0.043983 | 0.000581 |
| property-zero-24-20-1000-all-ok | before | 0.045721 | 0.000719 |
| property-zero-24-20-1000-all-ok | after | 0.045720 | 0.001858 |
| property-zero-24-20-1000-always-error | before | 0.044356 | 0.000754 |
| property-zero-24-20-1000-always-error | after | 0.044554 | 0.000509 |
| property-max-24-20-1000-all-ok | before | 0.045756 | 0.000476 |
| property-max-24-20-1000-all-ok | after | 0.046530 | 0.000464 |
| property-max-24-20-1000-always-error | before | 0.044627 | 0.000551 |
| property-max-24-20-1000-always-error | after | 0.044739 | 0.000398 |
| order-string-candidates | before | 0.044098 | 0.000533 |
| order-string-candidates | after | 0.044103 | 0.000540 |
| order-string-all-ok | before | 0.044949 | 0.000863 |
| order-string-all-ok | after | 0.044272 | 0.001347 |
| order-string-always-error | before | 0.042446 | 0.000541 |
| order-string-always-error | after | 0.042755 | 0.000562 |
| order-map-candidates | before | 0.044658 | 0.000533 |
| order-map-candidates | after | 0.044325 | 0.001001 |
| order-map-all-ok | before | 0.045098 | 0.000480 |
| order-map-all-ok | after | 0.045281 | 0.000565 |
| order-map-always-error | before | 0.045335 | 0.000278 |
| order-map-always-error | after | 0.044957 | 0.000685 |
| order-record-candidates | before | 0.045481 | 0.000716 |
| order-record-candidates | after | 0.045454 | 0.000969 |
| order-record-all-ok | before | 0.045810 | 0.001015 |
| order-record-all-ok | after | 0.045117 | 0.001277 |
| order-record-always-error | before | 0.046352 | 0.000549 |
| order-record-always-error | after | 0.046186 | 0.001596 |
| build-string-builder-8-0 | before | 0.018861 | 0.000308 |
| build-string-builder-8-0 | after | 0.019051 | 0.000512 |
| build-string-builder-all-8-0 | before | 0.018473 | 0.000334 |
| build-string-builder-all-8-0 | after | 0.018425 | 0.000546 |
| build-string-concatenate-8-0 | before | 0.018227 | 0.000373 |
| build-string-concatenate-8-0 | after | 0.018412 | 0.000402 |
| build-string-join-8-0 | before | 0.018547 | 0.000403 |
| build-string-join-8-0 | after | 0.018194 | 0.000352 |
| build-list-builder-8-0 | before | 0.018620 | 0.000255 |
| build-list-builder-8-0 | after | 0.018538 | 0.000150 |
| build-list-builder-all-8-0 | before | 0.018582 | 0.000141 |
| build-list-builder-all-8-0 | after | 0.018661 | 0.000209 |
| build-list-concatenate-8-0 | before | 0.018818 | 0.000173 |
| build-list-concatenate-8-0 | after | 0.018540 | 0.000398 |
| build-list-fold-8-0 | before | 0.018264 | 0.000617 |
| build-list-fold-8-0 | after | 0.017891 | 0.000610 |
| build-bytes-builder-8-0 | before | 0.018279 | 0.000560 |
| build-bytes-builder-8-0 | after | 0.017992 | 0.000256 |
| build-bytes-builder-all-8-0 | before | 0.018103 | 0.000333 |
| build-bytes-builder-all-8-0 | after | 0.018350 | 0.000274 |
| build-bytes-concatenate-8-0 | before | 0.018316 | 0.000194 |
| build-bytes-concatenate-8-0 | after | 0.018371 | 0.000534 |
| patterns-integer-100 | before | 0.017732 | 0.000259 |
| patterns-integer-100 | after | 0.017707 | 0.000450 |
| codegen-let-100 | before | 0.021333 | 0.000806 |
| codegen-let-100 | after | 0.020538 | 0.000754 |
| bridge-shared-8 | before | 0.006024 | 0.000333 |
| bridge-shared-8 | after | 0.005949 | 0.000234 |
| external-tests-normal-1 | before | 0.024299 | 0.002829 |
| external-tests-normal-1 | after | 0.023299 | 0.004095 |
| runtime-fib-short | before | 0.019819 | 0.001079 |
| runtime-fib-short | after | 0.020882 | 0.001136 |
| runtime-loop-short | before | 0.026738 | 0.000669 |
| runtime-loop-short | after | 0.026759 | 0.000880 |
| runtime-list-short | before | 0.033194 | 0.001033 |
| runtime-list-short | after | 0.032843 | 0.000360 |
| runtime-tree-short | before | 0.021997 | 0.000792 |
| runtime-tree-short | after | 0.022220 | 0.000343 |
| runtime-eval-short | before | 0.025664 | 0.000195 |
| runtime-eval-short | after | 0.025616 | 0.000264 |
| runtime-string-short | before | 0.020574 | 0.000313 |
| runtime-string-short | after | 0.020757 | 0.000381 |
| runtime-println-short | before | 0.020955 | 0.000266 |
| runtime-println-short | after | 0.020820 | 0.000341 |
| runtime-lines-short | before | 0.021951 | 0.000166 |
| runtime-lines-short | after | 0.022578 | 0.000517 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 3.7333e-05 | 1.8875e-05 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 6.291e-06 | 2.251e-06 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 4.5792e-05 | 2.1126e-05 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.6709e-05 | 4.16e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 4e-06 | 2.5e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 2.0501e-05 | 5.83e-07 |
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
    "before": "7b84a72f6ddea0a7143e28fefa4197163ffd8294",
    "after": "13b9abefc7194bf11470df4926f83566403cf9de"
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
| functions-main-1000-0 | 判定不能 | None | 0.0023633166999985633 |
| functions-main-1000-1 | 判定不能 | None | 0.0023572625000014115 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0031799000000006573 |
| functions-args-1000-1 | 判定不能 | None | 0.00315903750000075 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002403800000001866 |
| functions-modules-1000-1 | 判定不能 | None | 0.0023859458999993424 |
| existing-fib | 達成 | 0.00048733400001310656 | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.002153929100001051 |
| higher-0-300 | 判定不能 | None | 0.003243316600000412 |
| higher-1-300 | 判定不能 | None | 0.0037237457999992787 |
| classes-300 | 判定不能 | None | 0.00450560419999988 |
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
| interval-flow-256 | 判定不能 | None | 0.002099162499999352 |
| interval-range-0 | 判定不能 | None | 0.0024280000000004524 |
| interval-range-64 | 判定不能 | None | 0.0030696124999991525 |
| interval-range-256 | 判定不能 | None | 0.0048580624999999605 |
| interval-http-0 | 判定不能 | None | 0.002590787500000147 |
| interval-http-64 | 判定不能 | None | 0.002969704199998091 |
| interval-http-256 | 判定不能 | None | 0.004028241699998603 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.0022385916000018827 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.002277270799999087 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.002291500000001179 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.0021848167000001694 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.0020004166999996187 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002018529099999 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004528570800002285 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004339666599997827 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.004464633300000287 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004410712499998227 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004572149999998487 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004435620800001061 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004575641599998903 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004462654200000316 |
| order-string-candidates | 判定不能 | None | 0.004409754200000293 |
| order-string-all-ok | 判定不能 | None | 0.004494887499998867 |
| order-string-always-error | 判定不能 | None | 0.004244595900001968 |
| order-map-candidates | 判定不能 | None | 0.004465795799998773 |
| order-map-all-ok | 判定不能 | None | 0.004509841699999129 |
| order-map-always-error | 判定不能 | None | 0.004533487499998046 |
| order-record-candidates | 判定不能 | None | 0.0045481040999987956 |
| order-record-all-ok | 判定不能 | None | 0.00458101250000027 |
| order-record-always-error | 判定不能 | None | 0.0046352041000005785 |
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
| runtime-loop-short | 判定不能 | None | 0.0026738082999997917 |
| runtime-list-short | 判定不能 | None | 0.003319400000000883 |
| runtime-tree-short | 判定不能 | None | 0.0021996832999974457 |
| runtime-eval-short | 判定不能 | None | 0.0025664291999987657 |
| runtime-string-short | 判定不能 | None | 0.0020573541000004528 |
| runtime-println-short | 判定不能 | None | 0.0020955250000014303 |
| runtime-lines-short | 判定不能 | None | 0.002195075000000202 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.002133283300003086 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 判定不能 | None | 0.002429891699995324 |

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
    "verify": 2.3402062499999943,
    "cli": 5.792816708000004,
    "warmup": 0.6571615809998832,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.324036917000001,
    "cli": 14.34698346199994,
    "warmup": 1.6673614940002892,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.550084040999991,
    "cli": 10.769635583000053,
    "warmup": 1.536488166999959,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.40315329199998473,
    "cli": 4.018503460000062,
    "warmup": 0.4091034170000398,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.11005295799998294,
    "cli": 0.3373869580000246,
    "warmup": 0.03526329099997838,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03845516600000565,
    "cli": 0.41313754099999755,
    "warmup": 0.0411202089999847,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010387000000008584,
    "cli": 0.25341345800001136,
    "warmup": 0.012021708000020226,
    "probe_warmup": 0.015984833999993953,
    "rss": 0,
    "stages": 0.07450608500010958,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04529162500000439,
    "cli": 0.4616043329999684,
    "warmup": 0.04845404200005987,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.23184104100005243
  },
  "runtime": {
    "verify": 0.3668115000000114,
    "cli": 3.454339711000074,
    "warmup": 0.38634171000003903,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
