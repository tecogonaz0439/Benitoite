# 版どうしの性能比較

候補: `5d62a854833c273e583a19afbaf21028535bf64d`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014847 | 0.000250 |
| functions-main-0-0 | after | 0.015099 | 0.000302 |
| functions-main-0-1 | before | 0.014903 | 0.000659 |
| functions-main-0-1 | after | 0.015127 | 0.000484 |
| functions-main-64-0 | before | 0.015557 | 0.000796 |
| functions-main-64-0 | after | 0.015537 | 0.001039 |
| functions-main-256-0 | before | 0.017390 | 0.000378 |
| functions-main-256-0 | after | 0.017226 | 0.000504 |
| functions-main-1000-0 | before | 0.023789 | 0.000558 |
| functions-main-1000-0 | after | 0.023667 | 0.000362 |
| functions-main-1000-1 | before | 0.023692 | 0.000693 |
| functions-main-1000-1 | after | 0.023792 | 0.000222 |
| functions-args-0-0 | before | 0.014554 | 0.000582 |
| functions-args-0-0 | after | 0.014472 | 0.000447 |
| functions-args-0-1 | before | 0.014854 | 0.000496 |
| functions-args-0-1 | after | 0.014655 | 0.000486 |
| functions-args-1000-0 | before | 0.030326 | 0.000615 |
| functions-args-1000-0 | after | 0.031042 | 0.000956 |
| functions-args-1000-1 | before | 0.031192 | 0.000287 |
| functions-args-1000-1 | after | 0.031806 | 0.000723 |
| functions-modules-0-0 | before | 0.014467 | 0.000387 |
| functions-modules-0-0 | after | 0.014450 | 0.000147 |
| functions-modules-0-1 | before | 0.014956 | 0.000279 |
| functions-modules-0-1 | after | 0.014953 | 0.000306 |
| functions-modules-1000-0 | before | 0.023671 | 0.000386 |
| functions-modules-1000-0 | after | 0.023933 | 0.000565 |
| functions-modules-1000-1 | before | 0.023545 | 0.000704 |
| functions-modules-1000-1 | after | 0.023984 | 0.000322 |
| existing-fib | before | 0.015398 | 0.000383 |
| existing-fib | after | 0.015371 | 0.000143 |
| existing-loop | before | 0.015404 | 0.000356 |
| existing-loop | after | 0.015269 | 0.000311 |
| existing-string | before | 0.015488 | 0.000392 |
| existing-string | after | 0.015481 | 0.000295 |
| higher-0-0 | before | 0.014953 | 0.000483 |
| higher-0-0 | after | 0.014928 | 0.000359 |
| higher-1-0 | before | 0.015592 | 0.000481 |
| higher-1-0 | after | 0.015502 | 0.000264 |
| classes-0 | before | 0.021616 | 0.000804 |
| classes-0 | after | 0.022425 | 0.001055 |
| higher-0-300 | before | 0.032233 | 0.000852 |
| higher-0-300 | after | 0.032723 | 0.001381 |
| higher-1-300 | before | 0.035558 | 0.000608 |
| higher-1-300 | after | 0.037123 | 0.001450 |
| classes-300 | before | 0.052485 | 0.001222 |
| classes-300 | after | 0.044912 | 0.000783 |
| depth-0-8 | before | 0.016679 | 0.000457 |
| depth-0-8 | after | 0.016947 | 0.000558 |
| depth-1-8 | before | 0.016757 | 0.000392 |
| depth-1-8 | after | 0.016715 | 0.000519 |
| f1-nofail-call | before | 0.015390 | 0.000523 |
| f1-nofail-call | after | 0.015550 | 0.000427 |
| f1-join-effects | before | 0.016135 | 0.000567 |
| f1-join-effects | after | 0.015719 | 0.000263 |
| control-16.3 | before | 0.014802 | 0.001018 |
| control-16.3 | after | 0.014364 | 0.000498 |
| interval-bind-64 | before | 0.015075 | 0.000302 |
| interval-bind-64 | after | 0.014872 | 0.000416 |
| interval-bind-256 | before | 0.015602 | 0.000631 |
| interval-bind-256 | after | 0.015397 | 0.000538 |
| interval-add-64 | before | 0.015138 | 0.000202 |
| interval-add-64 | after | 0.015222 | 0.000512 |
| interval-add-256 | before | 0.017137 | 0.000247 |
| interval-add-256 | after | 0.017609 | 0.000463 |
| interval-flow-64 | before | 0.016138 | 0.000224 |
| interval-flow-64 | after | 0.016341 | 0.000303 |
| interval-flow-256 | before | 0.019006 | 0.000287 |
| interval-flow-256 | after | 0.019998 | 0.000338 |
| interval-range-0 | before | 0.022728 | 0.000469 |
| interval-range-0 | after | 0.023187 | 0.000543 |
| interval-range-64 | before | 0.027625 | 0.001171 |
| interval-range-64 | after | 0.028222 | 0.000481 |
| interval-range-256 | before | 0.042594 | 0.000476 |
| interval-range-256 | after | 0.044470 | 0.001050 |
| interval-http-0 | before | 0.023315 | 0.000490 |
| interval-http-0 | after | 0.023494 | 0.000461 |
| interval-http-64 | before | 0.027438 | 0.000274 |
| interval-http-64 | after | 0.027427 | 0.000546 |
| interval-http-256 | before | 0.035464 | 0.000640 |
| interval-http-256 | after | 0.036187 | 0.000657 |
| interval-width-Integer8-64 | before | 0.015171 | 0.000378 |
| interval-width-Integer8-64 | after | 0.015400 | 0.000164 |
| interval-width-Integer8-256 | before | 0.019344 | 0.000376 |
| interval-width-Integer8-256 | after | 0.020666 | 0.000613 |
| interval-width-Integer16-64 | before | 0.015215 | 0.000304 |
| interval-width-Integer16-64 | after | 0.015789 | 0.000159 |
| interval-width-Integer16-256 | before | 0.018919 | 0.000407 |
| interval-width-Integer16-256 | after | 0.020538 | 0.000745 |
| interval-width-Integer32-64 | before | 0.015413 | 0.000431 |
| interval-width-Integer32-64 | after | 0.015262 | 0.000437 |
| interval-width-Integer32-256 | before | 0.019103 | 0.000428 |
| interval-width-Integer32-256 | after | 0.020142 | 0.000369 |
| interval-width-Integer64-64 | before | 0.015188 | 0.000568 |
| interval-width-Integer64-64 | after | 0.015457 | 0.000291 |
| interval-width-Integer64-256 | before | 0.019102 | 0.000334 |
| interval-width-Integer64-256 | after | 0.019928 | 0.000501 |
| interval-width-UnsignedInteger16-64 | before | 0.015198 | 0.000378 |
| interval-width-UnsignedInteger16-64 | after | 0.015467 | 0.000327 |
| interval-width-UnsignedInteger16-256 | before | 0.018227 | 0.000692 |
| interval-width-UnsignedInteger16-256 | after | 0.019606 | 0.001249 |
| interval-width-UnsignedInteger32-64 | before | 0.015798 | 0.000716 |
| interval-width-UnsignedInteger32-64 | after | 0.016012 | 0.000672 |
| interval-width-UnsignedInteger32-256 | before | 0.017937 | 0.000366 |
| interval-width-UnsignedInteger32-256 | after | 0.019382 | 0.000237 |
| interval-width-UnsignedInteger64-64 | before | 0.015770 | 0.000561 |
| interval-width-UnsignedInteger64-64 | after | 0.015851 | 0.000600 |
| interval-width-UnsignedInteger64-256 | before | 0.018324 | 0.000596 |
| interval-width-UnsignedInteger64-256 | after | 0.019656 | 0.000616 |
| property-seven-24-20-1000-all-ok | before | 0.044362 | 0.000652 |
| property-seven-24-20-1000-all-ok | after | 0.044647 | 0.001158 |
| property-seven-24-20-1000-always-error | before | 0.043205 | 0.001431 |
| property-seven-24-20-1000-always-error | after | 0.043374 | 0.000874 |
| property-distinct-24-20-1000-all-ok | before | 0.043969 | 0.001246 |
| property-distinct-24-20-1000-all-ok | after | 0.043882 | 0.001324 |
| property-distinct-24-20-1000-always-error | before | 0.043882 | 0.001523 |
| property-distinct-24-20-1000-always-error | after | 0.043964 | 0.000549 |
| property-zero-24-20-1000-all-ok | before | 0.044217 | 0.000651 |
| property-zero-24-20-1000-all-ok | after | 0.044268 | 0.000894 |
| property-zero-24-20-1000-always-error | before | 0.043436 | 0.000766 |
| property-zero-24-20-1000-always-error | after | 0.042823 | 0.000859 |
| property-max-24-20-1000-all-ok | before | 0.043796 | 0.000622 |
| property-max-24-20-1000-all-ok | after | 0.044873 | 0.001308 |
| property-max-24-20-1000-always-error | before | 0.042512 | 0.000926 |
| property-max-24-20-1000-always-error | after | 0.043124 | 0.001042 |
| order-string-candidates | before | 0.042340 | 0.000635 |
| order-string-candidates | after | 0.042344 | 0.000821 |
| order-string-all-ok | before | 0.042627 | 0.000129 |
| order-string-all-ok | after | 0.043757 | 0.000713 |
| order-string-always-error | before | 0.042703 | 0.000774 |
| order-string-always-error | after | 0.042821 | 0.001029 |
| order-map-candidates | before | 0.042646 | 0.000496 |
| order-map-candidates | after | 0.043300 | 0.000707 |
| order-map-all-ok | before | 0.042733 | 0.000979 |
| order-map-all-ok | after | 0.044271 | 0.000645 |
| order-map-always-error | before | 0.043071 | 0.000288 |
| order-map-always-error | after | 0.043332 | 0.001605 |
| order-record-candidates | before | 0.044754 | 0.001543 |
| order-record-candidates | after | 0.043762 | 0.001067 |
| order-record-all-ok | before | 0.043785 | 0.000692 |
| order-record-all-ok | after | 0.043550 | 0.000399 |
| order-record-always-error | before | 0.043448 | 0.000487 |
| order-record-always-error | after | 0.043892 | 0.001168 |
| build-string-builder-8-0 | before | 0.017856 | 0.000465 |
| build-string-builder-8-0 | after | 0.017676 | 0.000461 |
| build-string-builder-all-8-0 | before | 0.017170 | 0.000312 |
| build-string-builder-all-8-0 | after | 0.017487 | 0.000676 |
| build-string-concatenate-8-0 | before | 0.017308 | 0.000347 |
| build-string-concatenate-8-0 | after | 0.017476 | 0.000223 |
| build-string-join-8-0 | before | 0.017765 | 0.000438 |
| build-string-join-8-0 | after | 0.017516 | 0.000317 |
| build-list-builder-8-0 | before | 0.017735 | 0.000329 |
| build-list-builder-8-0 | after | 0.017957 | 0.000267 |
| build-list-builder-all-8-0 | before | 0.017631 | 0.000214 |
| build-list-builder-all-8-0 | after | 0.017473 | 0.000389 |
| build-list-concatenate-8-0 | before | 0.017840 | 0.000681 |
| build-list-concatenate-8-0 | after | 0.017704 | 0.000197 |
| build-list-fold-8-0 | before | 0.017438 | 0.000258 |
| build-list-fold-8-0 | after | 0.017333 | 0.000178 |
| build-bytes-builder-8-0 | before | 0.017562 | 0.000334 |
| build-bytes-builder-8-0 | after | 0.017814 | 0.000461 |
| build-bytes-builder-all-8-0 | before | 0.017803 | 0.000410 |
| build-bytes-builder-all-8-0 | after | 0.017872 | 0.000497 |
| build-bytes-concatenate-8-0 | before | 0.017816 | 0.000392 |
| build-bytes-concatenate-8-0 | after | 0.017849 | 0.000419 |
| patterns-integer-100 | before | 0.015835 | 0.000583 |
| patterns-integer-100 | after | 0.015871 | 0.000875 |
| codegen-let-100 | before | 0.018790 | 0.000209 |
| codegen-let-100 | after | 0.019175 | 0.000693 |
| bridge-shared-8 | before | 0.005108 | 0.000155 |
| bridge-shared-8 | after | 0.004878 | 0.000476 |
| external-tests-normal-1 | before | 0.019397 | 0.000415 |
| external-tests-normal-1 | after | 0.019532 | 0.000219 |
| runtime-fib-short | before | 0.019857 | 0.000351 |
| runtime-fib-short | after | 0.019594 | 0.000223 |
| runtime-loop-short | before | 0.025421 | 0.000543 |
| runtime-loop-short | after | 0.025591 | 0.000444 |
| runtime-list-short | before | 0.030941 | 0.000533 |
| runtime-list-short | after | 0.031356 | 0.000450 |
| runtime-tree-short | before | 0.020248 | 0.000514 |
| runtime-tree-short | after | 0.020447 | 0.000286 |
| runtime-eval-short | before | 0.023636 | 0.000448 |
| runtime-eval-short | after | 0.023693 | 0.000185 |
| runtime-string-short | before | 0.018458 | 0.000503 |
| runtime-string-short | after | 0.018398 | 0.000416 |
| runtime-println-short | before | 0.019107 | 0.000377 |
| runtime-println-short | after | 0.018766 | 0.000400 |
| runtime-lines-short | before | 0.020407 | 0.000480 |
| runtime-lines-short | after | 0.020801 | 0.000417 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.6916e-05 | 1.459e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.75e-06 | 4.16e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 2.0666e-05 | 2.042e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.3791e-05 | 1.376e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.708e-06 | 2.91e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.7499e-05 | 1.292e-06 |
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
    "before": "d45496400db21773da4f023bef74f74e64711f4b",
    "after": "5d62a854833c273e583a19afbaf21028535bf64d"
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
| functions-main-1000-0 | 判定不能 | None | 0.002378883299999757 |
| functions-main-1000-1 | 判定不能 | None | 0.002369150000001241 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0030326042000012876 |
| functions-args-1000-1 | 判定不能 | None | 0.0031192083000007643 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.0023671292000003066 |
| functions-modules-1000-1 | 判定不能 | None | 0.002354504100000554 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.0021615624999995475 |
| higher-0-300 | 判定不能 | None | 0.0032233416000011063 |
| higher-1-300 | 判定不能 | None | 0.003555800000000886 |
| classes-300 | 達成 | -0.007573417000003246 | 0.005248533399999644 |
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
| interval-flow-256 | 達成 | 0.000991917999996872 | 0.002 |
| interval-range-0 | 判定不能 | None | 0.0022728083999993486 |
| interval-range-64 | 判定不能 | None | 0.0027625499999999192 |
| interval-range-256 | 達成 | 0.001876207999998769 | 0.004259358400000224 |
| interval-http-0 | 判定不能 | None | 0.0023314709000004544 |
| interval-http-64 | 判定不能 | None | 0.002743812500000331 |
| interval-http-256 | 判定不能 | None | 0.0035464374999989445 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 達成 | 0.001322375000000875 | 0.002 |
| interval-width-Integer16-64 | 達成 | 0.0005744160000062948 | 0.002 |
| interval-width-Integer16-256 | 達成 | 0.0016192090000117787 | 0.002 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 達成 | 0.001039165999998204 | 0.002 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 達成 | 0.0014452500000032842 | 0.002 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 達成 | 0.0013317079999950465 | 0.002 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.00443622089999991 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004320483399999376 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.004396879200000115 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004388154100000464 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004421654200000092 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004343566699999713 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004379608399999313 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004251187500000242 |
| order-string-candidates | 判定不能 | None | 0.004233975000001067 |
| order-string-all-ok | 達成 | 0.0011303759999918839 | 0.004262691600000324 |
| order-string-always-error | 判定不能 | None | 0.0042702707999993095 |
| order-map-candidates | 判定不能 | None | 0.0042645540999998845 |
| order-map-all-ok | 判定不能 | None | 0.00427326249999993 |
| order-map-always-error | 判定不能 | None | 0.004307087499999795 |
| order-record-candidates | 判定不能 | None | 0.004475408300000083 |
| order-record-all-ok | 判定不能 | None | 0.004378491699999642 |
| order-record-always-error | 判定不能 | None | 0.004344849999999667 |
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
| runtime-loop-short | 判定不能 | None | 0.002542066599998805 |
| runtime-list-short | 判定不能 | None | 0.0030941250000012135 |
| runtime-tree-short | 判定不能 | None | 0.0020247500000010635 |
| runtime-eval-short | 判定不能 | None | 0.002363558400000443 |
| runtime-string-short | 判定不能 | None | 0.002 |
| runtime-println-short | 判定不能 | None | 0.002 |
| runtime-lines-short | 判定不能 | None | 0.0020407166000012467 |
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
    "verify": 1.8658343329999951,
    "cli": 5.80410995699998,
    "warmup": 0.6588189969999974,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.324678917,
    "cli": 13.26261316999998,
    "warmup": 1.5691163239998787,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.519104083000002,
    "cli": 10.433814668999986,
    "warmup": 1.4925509990000165,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.4039445410000013,
    "cli": 3.835116376000002,
    "warmup": 0.38676466399999754,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.10795408399999928,
    "cli": 0.30540591700000164,
    "warmup": 0.03231091699998956,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03888812499999972,
    "cli": 0.3650293329999954,
    "warmup": 0.03901145700001507,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010359958000009328,
    "cli": 0.21778520800000933,
    "warmup": 0.009409375000018372,
    "probe_warmup": 0.00852466599999957,
    "rss": 0,
    "stages": 0.043173623999990696,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.045352042000004644,
    "cli": 0.3671827910000047,
    "warmup": 0.038163416999992705,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.19448316600002613
  },
  "runtime": {
    "verify": 0.370944166000001,
    "cli": 3.177366624999962,
    "warmup": 0.3588732489999984,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
