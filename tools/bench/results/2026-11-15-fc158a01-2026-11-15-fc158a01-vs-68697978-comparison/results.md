# 版どうしの性能比較

候補: `fc158a011f00ca0ede9abd55787f5b5054621563`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.016491 | 0.000556 |
| functions-main-0-0 | after | 0.016794 | 0.000738 |
| functions-main-0-1 | before | 0.016191 | 0.000137 |
| functions-main-0-1 | after | 0.016539 | 0.000709 |
| functions-main-64-0 | before | 0.017058 | 0.001413 |
| functions-main-64-0 | after | 0.016969 | 0.000174 |
| functions-main-256-0 | before | 0.018797 | 0.000279 |
| functions-main-256-0 | after | 0.018574 | 0.000424 |
| functions-main-1000-0 | before | 0.026335 | 0.001229 |
| functions-main-1000-0 | after | 0.026612 | 0.000752 |
| functions-main-1000-1 | before | 0.025891 | 0.001615 |
| functions-main-1000-1 | after | 0.025640 | 0.001142 |
| functions-args-0-0 | before | 0.016294 | 0.000525 |
| functions-args-0-0 | after | 0.016855 | 0.000331 |
| functions-args-0-1 | before | 0.015554 | 0.000481 |
| functions-args-0-1 | after | 0.015753 | 0.000482 |
| functions-args-1000-0 | before | 0.033848 | 0.000256 |
| functions-args-1000-0 | after | 0.034355 | 0.000606 |
| functions-args-1000-1 | before | 0.034933 | 0.001020 |
| functions-args-1000-1 | after | 0.035747 | 0.001015 |
| functions-modules-0-0 | before | 0.017296 | 0.000666 |
| functions-modules-0-0 | after | 0.017743 | 0.000795 |
| functions-modules-0-1 | before | 0.016409 | 0.000535 |
| functions-modules-0-1 | after | 0.016384 | 0.000264 |
| functions-modules-1000-0 | before | 0.026432 | 0.000620 |
| functions-modules-1000-0 | after | 0.026209 | 0.001048 |
| functions-modules-1000-1 | before | 0.026135 | 0.001405 |
| functions-modules-1000-1 | after | 0.026589 | 0.001055 |
| existing-fib | before | 0.016968 | 0.000790 |
| existing-fib | after | 0.017190 | 0.001119 |
| existing-loop | before | 0.016851 | 0.000556 |
| existing-loop | after | 0.016993 | 0.000869 |
| existing-string | before | 0.018496 | 0.001832 |
| existing-string | after | 0.018163 | 0.000868 |
| higher-0-0 | before | 0.017499 | 0.002792 |
| higher-0-0 | after | 0.017557 | 0.000331 |
| higher-1-0 | before | 0.018363 | 0.001473 |
| higher-1-0 | after | 0.017620 | 0.000814 |
| classes-0 | before | 0.024193 | 0.001973 |
| classes-0 | after | 0.024070 | 0.002563 |
| higher-0-300 | before | 0.040026 | 0.000746 |
| higher-0-300 | after | 0.039519 | 0.001180 |
| higher-1-300 | before | 0.043862 | 0.000414 |
| higher-1-300 | after | 0.043875 | 0.000875 |
| classes-300 | before | 0.061065 | 0.000971 |
| classes-300 | after | 0.061697 | 0.000254 |
| depth-0-8 | before | 0.017993 | 0.000456 |
| depth-0-8 | after | 0.018271 | 0.000191 |
| depth-1-8 | before | 0.018355 | 0.000109 |
| depth-1-8 | after | 0.018524 | 0.000329 |
| f1-nofail-call | before | 0.017389 | 0.000377 |
| f1-nofail-call | after | 0.017354 | 0.000666 |
| f1-join-effects | before | 0.017061 | 0.000410 |
| f1-join-effects | after | 0.016816 | 0.000535 |
| control-16.3 | before | 0.015840 | 0.000247 |
| control-16.3 | after | 0.015838 | 0.000500 |
| interval-bind-64 | before | 0.016347 | 0.000333 |
| interval-bind-64 | after | 0.016323 | 0.000228 |
| interval-bind-256 | before | 0.017104 | 0.000251 |
| interval-bind-256 | after | 0.017365 | 0.000542 |
| interval-add-64 | before | 0.016631 | 0.000252 |
| interval-add-64 | after | 0.016469 | 0.000118 |
| interval-add-256 | before | 0.018464 | 0.000123 |
| interval-add-256 | after | 0.018836 | 0.000503 |
| interval-flow-64 | before | 0.017496 | 0.000110 |
| interval-flow-64 | after | 0.017850 | 0.000384 |
| interval-flow-256 | before | 0.021798 | 0.000516 |
| interval-flow-256 | after | 0.021675 | 0.000314 |
| interval-range-0 | before | 0.024748 | 0.000459 |
| interval-range-0 | after | 0.024285 | 0.000184 |
| interval-range-64 | before | 0.033687 | 0.000446 |
| interval-range-64 | after | 0.033638 | 0.000905 |
| interval-range-256 | before | 0.064415 | 0.001458 |
| interval-range-256 | after | 0.064222 | 0.000704 |
| interval-http-0 | before | 0.025589 | 0.000567 |
| interval-http-0 | after | 0.026069 | 0.000282 |
| interval-http-64 | before | 0.033447 | 0.000291 |
| interval-http-64 | after | 0.033481 | 0.000110 |
| interval-http-256 | before | 0.057530 | 0.001046 |
| interval-http-256 | after | 0.057492 | 0.000329 |
| interval-width-Integer8-64 | before | 0.017577 | 0.003897 |
| interval-width-Integer8-64 | after | 0.017511 | 0.000203 |
| interval-width-Integer8-256 | before | 0.021731 | 0.000223 |
| interval-width-Integer8-256 | after | 0.022186 | 0.000411 |
| interval-width-Integer16-64 | before | 0.017388 | 0.000235 |
| interval-width-Integer16-64 | after | 0.017482 | 0.000256 |
| interval-width-Integer16-256 | before | 0.021941 | 0.000617 |
| interval-width-Integer16-256 | after | 0.021719 | 0.000363 |
| interval-width-Integer32-64 | before | 0.017568 | 0.000293 |
| interval-width-Integer32-64 | after | 0.017362 | 0.000090 |
| interval-width-Integer32-256 | before | 0.021282 | 0.000310 |
| interval-width-Integer32-256 | after | 0.021436 | 0.000054 |
| interval-width-Integer64-64 | before | 0.017333 | 0.000565 |
| interval-width-Integer64-64 | after | 0.017340 | 0.000411 |
| interval-width-Integer64-256 | before | 0.021488 | 0.000302 |
| interval-width-Integer64-256 | after | 0.021902 | 0.000196 |
| interval-width-UnsignedInteger16-64 | before | 0.017362 | 0.000156 |
| interval-width-UnsignedInteger16-64 | after | 0.017166 | 0.000099 |
| interval-width-UnsignedInteger16-256 | before | 0.020925 | 0.000489 |
| interval-width-UnsignedInteger16-256 | after | 0.021389 | 0.000288 |
| interval-width-UnsignedInteger32-64 | before | 0.017279 | 0.000107 |
| interval-width-UnsignedInteger32-64 | after | 0.017332 | 0.000252 |
| interval-width-UnsignedInteger32-256 | before | 0.021382 | 0.000395 |
| interval-width-UnsignedInteger32-256 | after | 0.021337 | 0.000377 |
| interval-width-UnsignedInteger64-64 | before | 0.017183 | 0.000313 |
| interval-width-UnsignedInteger64-64 | after | 0.017374 | 0.000477 |
| interval-width-UnsignedInteger64-256 | before | 0.021009 | 0.000444 |
| interval-width-UnsignedInteger64-256 | after | 0.021041 | 0.000291 |
| property-seven-24-20-1000-all-ok | before | 0.048853 | 0.000603 |
| property-seven-24-20-1000-all-ok | after | 0.048444 | 0.000656 |
| property-seven-24-20-1000-always-error | before | 0.047496 | 0.001058 |
| property-seven-24-20-1000-always-error | after | 0.047361 | 0.000494 |
| property-distinct-24-20-1000-all-ok | before | 0.048327 | 0.001217 |
| property-distinct-24-20-1000-all-ok | after | 0.047736 | 0.000492 |
| property-distinct-24-20-1000-always-error | before | 0.046505 | 0.000557 |
| property-distinct-24-20-1000-always-error | after | 0.046607 | 0.000507 |
| property-zero-24-20-1000-all-ok | before | 0.047709 | 0.000557 |
| property-zero-24-20-1000-all-ok | after | 0.048115 | 0.000774 |
| property-zero-24-20-1000-always-error | before | 0.047540 | 0.000305 |
| property-zero-24-20-1000-always-error | after | 0.047684 | 0.000377 |
| property-max-24-20-1000-all-ok | before | 0.048843 | 0.000288 |
| property-max-24-20-1000-all-ok | after | 0.048379 | 0.001124 |
| property-max-24-20-1000-always-error | before | 0.046919 | 0.000464 |
| property-max-24-20-1000-always-error | after | 0.047055 | 0.000730 |
| order-string-candidates | before | 0.046353 | 0.000315 |
| order-string-candidates | after | 0.046538 | 0.000279 |
| order-string-all-ok | before | 0.047730 | 0.000722 |
| order-string-all-ok | after | 0.047755 | 0.000423 |
| order-string-always-error | before | 0.046630 | 0.000504 |
| order-string-always-error | after | 0.046823 | 0.000347 |
| order-map-candidates | before | 0.047123 | 0.000672 |
| order-map-candidates | after | 0.046898 | 0.000598 |
| order-map-all-ok | before | 0.047427 | 0.000414 |
| order-map-all-ok | after | 0.047858 | 0.000462 |
| order-map-always-error | before | 0.047715 | 0.000470 |
| order-map-always-error | after | 0.047687 | 0.000696 |
| order-record-candidates | before | 0.047608 | 0.000741 |
| order-record-candidates | after | 0.047667 | 0.000770 |
| order-record-all-ok | before | 0.047789 | 0.000311 |
| order-record-all-ok | after | 0.047908 | 0.000754 |
| order-record-always-error | before | 0.048099 | 0.000481 |
| order-record-always-error | after | 0.048110 | 0.000778 |
| build-string-builder-8-0 | before | 0.019485 | 0.000209 |
| build-string-builder-8-0 | after | 0.019084 | 0.000343 |
| build-string-builder-all-8-0 | before | 0.019441 | 0.000757 |
| build-string-builder-all-8-0 | after | 0.019441 | 0.000378 |
| build-string-concatenate-8-0 | before | 0.019303 | 0.000265 |
| build-string-concatenate-8-0 | after | 0.019107 | 0.000365 |
| build-string-join-8-0 | before | 0.019129 | 0.000590 |
| build-string-join-8-0 | after | 0.019427 | 0.000390 |
| build-list-builder-8-0 | before | 0.019399 | 0.000170 |
| build-list-builder-8-0 | after | 0.019430 | 0.000283 |
| build-list-builder-all-8-0 | before | 0.019427 | 0.000328 |
| build-list-builder-all-8-0 | after | 0.019595 | 0.000298 |
| build-list-concatenate-8-0 | before | 0.019681 | 0.000279 |
| build-list-concatenate-8-0 | after | 0.019851 | 0.000484 |
| build-list-fold-8-0 | before | 0.019582 | 0.000080 |
| build-list-fold-8-0 | after | 0.019500 | 0.000226 |
| build-bytes-builder-8-0 | before | 0.019256 | 0.000259 |
| build-bytes-builder-8-0 | after | 0.019302 | 0.000092 |
| build-bytes-builder-all-8-0 | before | 0.019687 | 0.000264 |
| build-bytes-builder-all-8-0 | after | 0.019581 | 0.000081 |
| build-bytes-concatenate-8-0 | before | 0.019728 | 0.000290 |
| build-bytes-concatenate-8-0 | after | 0.019950 | 0.000995 |
| patterns-integer-100 | before | 0.017663 | 0.000307 |
| patterns-integer-100 | after | 0.017709 | 0.000332 |
| codegen-let-100 | before | 0.020906 | 0.000440 |
| codegen-let-100 | after | 0.020660 | 0.000589 |
| bridge-shared-8 | before | 0.005737 | 0.000399 |
| bridge-shared-8 | after | 0.005758 | 0.000516 |
| external-tests-normal-1 | before | 0.021717 | 0.000331 |
| external-tests-normal-1 | after | 0.021456 | 0.000260 |
| runtime-fib-short | before | 0.021959 | 0.000593 |
| runtime-fib-short | after | 0.021442 | 0.000608 |
| runtime-loop-short | before | 0.027161 | 0.000218 |
| runtime-loop-short | after | 0.027188 | 0.000278 |
| runtime-list-short | before | 0.033188 | 0.000468 |
| runtime-list-short | after | 0.032775 | 0.000510 |
| runtime-tree-short | before | 0.022067 | 0.000334 |
| runtime-tree-short | after | 0.021978 | 0.000217 |
| runtime-eval-short | before | 0.026645 | 0.000306 |
| runtime-eval-short | after | 0.026778 | 0.000539 |
| runtime-string-short | before | 0.020377 | 0.000205 |
| runtime-string-short | after | 0.020562 | 0.000317 |
| runtime-println-short | before | 0.020461 | 0.000345 |
| runtime-println-short | after | 0.020424 | 0.000423 |
| runtime-lines-short | before | 0.022106 | 0.000462 |
| runtime-lines-short | after | 0.022335 | 0.000256 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.7541e-05 | 1.499e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.958e-06 | 2.92e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 2.1499e-05 | 1.958e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.5666e-05 | 1.709e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.792e-06 | 4.17e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.9626e-05 | 2.292e-06 |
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
    "before": "686979785ce3d7605da06d13f0cd83f679a6c966",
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
| functions-main-1000-0 | 判定不能 | None | 0.002633491599999616 |
| functions-main-1000-1 | 判定不能 | None | 0.002589125000000081 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0033847833000010042 |
| functions-args-1000-1 | 判定不能 | None | 0.0034932959000002484 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.0026431665999993473 |
| functions-modules-1000-1 | 判定不能 | None | 0.0026135207999999467 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.0024192708000001064 |
| higher-0-300 | 判定不能 | None | 0.004002599999999745 |
| higher-1-300 | 判定不能 | None | 0.004386229200000003 |
| classes-300 | 判定不能 | None | 0.006106545800000163 |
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
| interval-flow-256 | 判定不能 | None | 0.0021797917000000665 |
| interval-range-0 | 判定不能 | None | 0.0024747708000006697 |
| interval-range-64 | 判定不能 | None | 0.003368737499999952 |
| interval-range-256 | 判定不能 | None | 0.00644146669999941 |
| interval-http-0 | 判定不能 | None | 0.00255889590000038 |
| interval-http-64 | 判定不能 | None | 0.0033446957999998975 |
| interval-http-256 | 判定不能 | None | 0.005753033399999197 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.0021730916999999294 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.0021941416999993637 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.002128179199999636 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.002148762500002022 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.00209249170000021 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002138191599999573 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002100945800000886 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004885262499999499 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004749566600000321 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.0048326916999997145 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004650533299999893 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004770912500001146 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004753962499998466 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.0048843417000000505 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004691879200001381 |
| order-string-candidates | 判定不能 | None | 0.004635345799999868 |
| order-string-all-ok | 判定不能 | None | 0.004773041699999681 |
| order-string-always-error | 判定不能 | None | 0.004662999999999329 |
| order-map-candidates | 判定不能 | None | 0.004712329199998067 |
| order-map-all-ok | 判定不能 | None | 0.004742674999999964 |
| order-map-always-error | 判定不能 | None | 0.004771500000001084 |
| order-record-candidates | 判定不能 | None | 0.004760787499998287 |
| order-record-all-ok | 判定不能 | None | 0.004778866699999185 |
| order-record-always-error | 判定不能 | None | 0.004809945799999583 |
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
| runtime-fib-short | 判定不能 | None | 0.0021959459000015615 |
| runtime-loop-short | 判定不能 | None | 0.0027161124999992127 |
| runtime-list-short | 判定不能 | None | 0.003318791600000282 |
| runtime-tree-short | 判定不能 | None | 0.002206695799998215 |
| runtime-eval-short | 判定不能 | None | 0.002664516600000866 |
| runtime-string-short | 判定不能 | None | 0.0020377249999995683 |
| runtime-println-short | 判定不能 | None | 0.0020460832999987136 |
| runtime-lines-short | 判定不能 | None | 0.0022105584000001953 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.002090600000002496 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 判定不能 | None | 0.002171691699999201 |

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
    "verify": 1.9972582500000016,
    "cli": 6.463211084999955,
    "warmup": 0.7319955859999823,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.889844457999999,
    "cli": 15.213190420000046,
    "warmup": 1.8473787469999934,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.9202972500000044,
    "cli": 11.368265290999972,
    "warmup": 1.6239130409999802,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.45849979099999416,
    "cli": 4.240781749999968,
    "warmup": 0.4279294590000404,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.12912191699999198,
    "cli": 0.3394854169999917,
    "warmup": 0.0349859170000002,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.04631241599999214,
    "cli": 0.4019092080000064,
    "warmup": 0.0412495409999849,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.013043082999999456,
    "cli": 0.24672491700002297,
    "warmup": 0.012528458999980785,
    "probe_warmup": 0.009684042000003501,
    "rss": 0,
    "stages": 0.04877712799998335,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.050956833000000756,
    "cli": 0.4086375419999797,
    "warmup": 0.042520334000016646,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.2181892909999874
  },
  "runtime": {
    "verify": 0.42739429199998824,
    "cli": 3.464273501000008,
    "warmup": 0.3879552110001043,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
