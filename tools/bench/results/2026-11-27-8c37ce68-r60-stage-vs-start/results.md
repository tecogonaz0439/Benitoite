# 版どうしの性能比較

候補: `8c37ce6860d749205ecb0b898caf9551cd7c6e81`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009721 | 0.000273 |
| functions-main-0-0 | after | 0.009596 | 0.000185 |
| functions-main-0-1 | before | 0.009531 | 0.000209 |
| functions-main-0-1 | after | 0.009806 | 0.000250 |
| functions-main-64-0 | before | 0.010517 | 0.000184 |
| functions-main-64-0 | after | 0.010270 | 0.000329 |
| functions-main-256-0 | before | 0.011410 | 0.000227 |
| functions-main-256-0 | after | 0.011409 | 0.000298 |
| functions-main-1000-0 | before | 0.017850 | 0.000469 |
| functions-main-1000-0 | after | 0.018003 | 0.000579 |
| functions-main-1000-1 | before | 0.018138 | 0.000528 |
| functions-main-1000-1 | after | 0.018138 | 0.000635 |
| functions-args-0-0 | before | 0.009673 | 0.000520 |
| functions-args-0-0 | after | 0.009587 | 0.000314 |
| functions-args-0-1 | before | 0.009750 | 0.000185 |
| functions-args-0-1 | after | 0.009724 | 0.000349 |
| functions-args-1000-0 | before | 0.026307 | 0.000359 |
| functions-args-1000-0 | after | 0.026419 | 0.000491 |
| functions-args-1000-1 | before | 0.025907 | 0.000566 |
| functions-args-1000-1 | after | 0.025882 | 0.000516 |
| functions-modules-0-0 | before | 0.009626 | 0.000333 |
| functions-modules-0-0 | after | 0.009471 | 0.000109 |
| functions-modules-0-1 | before | 0.009574 | 0.000192 |
| functions-modules-0-1 | after | 0.009538 | 0.000110 |
| functions-modules-1000-0 | before | 0.018634 | 0.000526 |
| functions-modules-1000-0 | after | 0.019225 | 0.000417 |
| functions-modules-1000-1 | before | 0.019006 | 0.000480 |
| functions-modules-1000-1 | after | 0.018896 | 0.000365 |
| existing-fib | before | 0.011206 | 0.000188 |
| existing-fib | after | 0.011538 | 0.000134 |
| existing-loop | before | 0.011460 | 0.000410 |
| existing-loop | after | 0.011432 | 0.000286 |
| existing-string | before | 0.011338 | 0.000559 |
| existing-string | after | 0.011444 | 0.000162 |
| higher-0-0 | before | 0.010017 | 0.000710 |
| higher-0-0 | after | 0.009910 | 0.000452 |
| higher-1-0 | before | 0.010184 | 0.000555 |
| higher-1-0 | after | 0.010432 | 0.000997 |
| classes-0 | before | 0.012215 | 0.001045 |
| classes-0 | after | 0.012663 | 0.000820 |
| higher-0-300 | before | 0.031036 | 0.001010 |
| higher-0-300 | after | 0.030997 | 0.000957 |
| higher-1-300 | before | 0.033794 | 0.001032 |
| higher-1-300 | after | 0.032743 | 0.000806 |
| classes-300 | before | 0.039790 | 0.000757 |
| classes-300 | after | 0.040484 | 0.001120 |
| depth-0-8 | before | 0.010882 | 0.000291 |
| depth-0-8 | after | 0.011046 | 0.000173 |
| depth-1-8 | before | 0.010639 | 0.000335 |
| depth-1-8 | after | 0.011121 | 0.000337 |
| f1-nofail-call | before | 0.010182 | 0.000635 |
| f1-nofail-call | after | 0.010076 | 0.000447 |
| f1-join-effects | before | 0.009894 | 0.000299 |
| f1-join-effects | after | 0.009648 | 0.000203 |
| control-16.3 | before | 0.009411 | 0.000385 |
| control-16.3 | after | 0.009505 | 0.000402 |
| interval-bind-64 | before | 0.010076 | 0.000744 |
| interval-bind-64 | after | 0.009806 | 0.000414 |
| interval-bind-256 | before | 0.010574 | 0.000259 |
| interval-bind-256 | after | 0.010583 | 0.000129 |
| interval-add-64 | before | 0.009905 | 0.000324 |
| interval-add-64 | after | 0.009933 | 0.000407 |
| interval-add-256 | before | 0.012705 | 0.000620 |
| interval-add-256 | after | 0.012247 | 0.000425 |
| interval-flow-64 | before | 0.011723 | 0.001491 |
| interval-flow-64 | after | 0.011390 | 0.025660 |
| interval-flow-256 | before | 0.015958 | 0.000774 |
| interval-flow-256 | after | 0.016167 | 0.000263 |
| interval-range-0 | before | 0.012702 | 0.000793 |
| interval-range-0 | after | 0.013318 | 0.000287 |
| interval-range-64 | before | 0.026808 | 0.000953 |
| interval-range-64 | after | 0.027080 | 0.000627 |
| interval-range-256 | before | 0.066263 | 0.003621 |
| interval-range-256 | after | 0.066747 | 0.002943 |
| interval-http-0 | before | 0.012620 | 0.000204 |
| interval-http-0 | after | 0.013234 | 0.000502 |
| interval-http-64 | before | 0.017854 | 0.000214 |
| interval-http-64 | after | 0.017763 | 0.000667 |
| interval-http-256 | before | 0.029682 | 0.000947 |
| interval-http-256 | after | 0.030021 | 0.000736 |
| interval-width-Integer8-64 | before | 0.011263 | 0.000136 |
| interval-width-Integer8-64 | after | 0.011232 | 0.000284 |
| interval-width-Integer8-256 | before | 0.016338 | 0.000240 |
| interval-width-Integer8-256 | after | 0.016721 | 0.000193 |
| interval-width-Integer16-64 | before | 0.011037 | 0.000175 |
| interval-width-Integer16-64 | after | 0.010857 | 0.000277 |
| interval-width-Integer16-256 | before | 0.016298 | 0.000550 |
| interval-width-Integer16-256 | after | 0.016711 | 0.000505 |
| interval-width-Integer32-64 | before | 0.011252 | 0.000170 |
| interval-width-Integer32-64 | after | 0.011290 | 0.000126 |
| interval-width-Integer32-256 | before | 0.016665 | 0.000476 |
| interval-width-Integer32-256 | after | 0.016572 | 0.000672 |
| interval-width-Integer64-64 | before | 0.010997 | 0.000254 |
| interval-width-Integer64-64 | after | 0.010945 | 0.000165 |
| interval-width-Integer64-256 | before | 0.016358 | 0.000243 |
| interval-width-Integer64-256 | after | 0.016848 | 0.000665 |
| interval-width-UnsignedInteger16-64 | before | 0.010820 | 0.000271 |
| interval-width-UnsignedInteger16-64 | after | 0.010765 | 0.000315 |
| interval-width-UnsignedInteger16-256 | before | 0.015994 | 0.000439 |
| interval-width-UnsignedInteger16-256 | after | 0.016010 | 0.000190 |
| interval-width-UnsignedInteger32-64 | before | 0.011339 | 0.000195 |
| interval-width-UnsignedInteger32-64 | after | 0.011373 | 0.000465 |
| interval-width-UnsignedInteger32-256 | before | 0.015753 | 0.000281 |
| interval-width-UnsignedInteger32-256 | after | 0.016317 | 0.000610 |
| interval-width-UnsignedInteger64-64 | before | 0.011145 | 0.001100 |
| interval-width-UnsignedInteger64-64 | after | 0.011242 | 0.000311 |
| interval-width-UnsignedInteger64-256 | before | 0.015941 | 0.000127 |
| interval-width-UnsignedInteger64-256 | after | 0.016180 | 0.000376 |
| property-seven-24-20-1000-all-ok | before | 0.026365 | 0.000444 |
| property-seven-24-20-1000-all-ok | after | 0.026292 | 0.001196 |
| property-seven-24-20-1000-always-error | before | 0.024909 | 0.000410 |
| property-seven-24-20-1000-always-error | after | 0.025525 | 0.000518 |
| property-distinct-24-20-1000-all-ok | before | 0.025455 | 0.000674 |
| property-distinct-24-20-1000-all-ok | after | 0.025551 | 0.000199 |
| property-distinct-24-20-1000-always-error | before | 0.025681 | 0.001009 |
| property-distinct-24-20-1000-always-error | after | 0.025437 | 0.000581 |
| property-zero-24-20-1000-all-ok | before | 0.027420 | 0.001273 |
| property-zero-24-20-1000-all-ok | after | 0.027958 | 0.008147 |
| property-zero-24-20-1000-always-error | before | 0.025516 | 0.000371 |
| property-zero-24-20-1000-always-error | after | 0.025385 | 0.000522 |
| property-max-24-20-1000-all-ok | before | 0.026290 | 0.000383 |
| property-max-24-20-1000-all-ok | after | 0.026827 | 0.000611 |
| property-max-24-20-1000-always-error | before | 0.024864 | 0.000568 |
| property-max-24-20-1000-always-error | after | 0.025263 | 0.000490 |
| order-string-candidates | before | 0.022945 | 0.000354 |
| order-string-candidates | after | 0.023293 | 0.000431 |
| order-string-all-ok | before | 0.024851 | 0.000449 |
| order-string-all-ok | after | 0.024889 | 0.000333 |
| order-string-always-error | before | 0.024004 | 0.000453 |
| order-string-always-error | after | 0.024539 | 0.000345 |
| order-map-candidates | before | 0.023275 | 0.001184 |
| order-map-candidates | after | 0.023270 | 0.001146 |
| order-map-all-ok | before | 0.025591 | 0.000524 |
| order-map-all-ok | after | 0.025519 | 0.000290 |
| order-map-always-error | before | 0.025641 | 0.000760 |
| order-map-always-error | after | 0.025196 | 0.000693 |
| order-record-candidates | before | 0.020274 | 0.000482 |
| order-record-candidates | after | 0.020346 | 0.000351 |
| order-record-all-ok | before | 0.022226 | 0.000449 |
| order-record-all-ok | after | 0.022478 | 0.000328 |
| order-record-always-error | before | 0.022100 | 0.000628 |
| order-record-always-error | after | 0.022774 | 0.000469 |
| build-string-builder-8-0 | before | 0.010562 | 0.000370 |
| build-string-builder-8-0 | after | 0.010521 | 0.000184 |
| build-string-builder-all-8-0 | before | 0.010724 | 0.000322 |
| build-string-builder-all-8-0 | after | 0.010551 | 0.000315 |
| build-string-concatenate-8-0 | before | 0.010298 | 0.000147 |
| build-string-concatenate-8-0 | after | 0.010350 | 0.000578 |
| build-string-join-8-0 | before | 0.010270 | 0.000260 |
| build-string-join-8-0 | after | 0.010506 | 0.000348 |
| build-list-builder-8-0 | before | 0.010926 | 0.001029 |
| build-list-builder-8-0 | after | 0.010867 | 0.000368 |
| build-list-builder-all-8-0 | before | 0.010823 | 0.000270 |
| build-list-builder-all-8-0 | after | 0.010646 | 0.000287 |
| build-list-concatenate-8-0 | before | 0.011358 | 0.000395 |
| build-list-concatenate-8-0 | after | 0.011465 | 0.000336 |
| build-list-fold-8-0 | before | 0.011410 | 0.000585 |
| build-list-fold-8-0 | after | 0.011424 | 0.000456 |
| build-bytes-builder-8-0 | before | 0.010620 | 0.000256 |
| build-bytes-builder-8-0 | after | 0.010757 | 0.000307 |
| build-bytes-builder-all-8-0 | before | 0.011051 | 0.000368 |
| build-bytes-builder-all-8-0 | after | 0.010970 | 0.000774 |
| build-bytes-concatenate-8-0 | before | 0.011482 | 0.000392 |
| build-bytes-concatenate-8-0 | after | 0.011404 | 0.000878 |
| patterns-integer-100 | before | 0.010805 | 0.000424 |
| patterns-integer-100 | after | 0.010680 | 0.000283 |
| codegen-let-100 | before | 0.012140 | 0.000896 |
| codegen-let-100 | after | 0.011949 | 0.000656 |
| bridge-shared-8 | before | 0.004514 | 0.000119 |
| bridge-shared-8 | after | 0.004256 | 0.000388 |
| external-tests-normal-1 | before | 0.012213 | 0.000313 |
| external-tests-normal-1 | after | 0.012496 | 0.000255 |
| runtime-fib-short | before | 0.013988 | 0.000532 |
| runtime-fib-short | after | 0.014070 | 0.000178 |
| runtime-loop-short | before | 0.019010 | 0.000163 |
| runtime-loop-short | after | 0.019098 | 0.000331 |
| runtime-list-short | before | 0.031103 | 0.000437 |
| runtime-list-short | after | 0.030963 | 0.000528 |
| runtime-tree-short | before | 0.014364 | 0.000501 |
| runtime-tree-short | after | 0.014442 | 0.000207 |
| runtime-eval-short | before | 0.018220 | 0.000415 |
| runtime-eval-short | after | 0.018183 | 0.000203 |
| runtime-string-short | before | 0.012521 | 0.000293 |
| runtime-string-short | after | 0.012799 | 0.000353 |
| runtime-println-short | before | 0.013016 | 0.000204 |
| runtime-println-short | after | 0.013253 | 0.000534 |
| runtime-lines-short | before | 0.012272 | 0.000242 |
| runtime-lines-short | after | 0.012504 | 0.000334 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.775e-05 | 1.333e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.5e-06 | 1.67e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 2.1792e-05 | 4.58e-07 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.525e-05 | 5.42e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 4.084e-06 | 5.83e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.8876e-05 | 4.59e-07 |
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
    "before": "3c0d927c651fc4a6e2bd5dffdaab73eeed68234c",
    "after": "8c37ce6860d749205ecb0b898caf9551cd7c6e81"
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
| functions-args-1000-0 | 判定不能 | None | 0.0026306999999988535 |
| functions-args-1000-1 | 判定不能 | None | 0.0025907333000006363 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002 |
| functions-modules-1000-1 | 判定不能 | None | 0.002 |
| existing-fib | 達成 | 0.0003315409999942176 | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.002 |
| higher-0-300 | 判定不能 | None | 0.003103624999999966 |
| higher-1-300 | 判定不能 | None | 0.0033794208000003326 |
| classes-300 | 判定不能 | None | 0.003978974999999707 |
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
| interval-range-64 | 判定不能 | None | 0.0026807666999999927 |
| interval-range-256 | 判定不能 | None | 0.006626254200000403 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.0029682332999996677 |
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
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.002636470799998847 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.0024909166000000485 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.002545525000000737 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0025681040999998572 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.0027419582999996805 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.0025515874999996416 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.00262897909999964 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.002486370799999804 |
| order-string-candidates | 判定不能 | None | 0.002294475000000773 |
| order-string-all-ok | 判定不能 | None | 0.0024850542000010023 |
| order-string-always-error | 判定不能 | None | 0.002400366700000234 |
| order-map-candidates | 判定不能 | None | 0.0023275208999990584 |
| order-map-all-ok | 判定不能 | None | 0.0025590750000006324 |
| order-map-always-error | 判定不能 | None | 0.002564145800000972 |
| order-record-candidates | 判定不能 | None | 0.0020274249999999937 |
| order-record-all-ok | 判定不能 | None | 0.002222645800000578 |
| order-record-always-error | 判定不能 | None | 0.002210000000000889 |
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
| runtime-list-short | 判定不能 | None | 0.003110250000000292 |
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
    "verify": 1.7464333749999952,
    "cli": 4.0935815849999955,
    "warmup": 0.48454858799999556,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.2783339169999977,
    "cli": 9.93988283600008,
    "warmup": 1.2544739559999698,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8590406249999916,
    "cli": 6.040772457999921,
    "warmup": 0.8519261679999488,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.2574692080000034,
    "cli": 2.3147363359999673,
    "warmup": 0.24327574899997728,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.08747400000000027,
    "cli": 0.20221587500000737,
    "warmup": 0.02198783299999718,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.025056000000006406,
    "cli": 0.22582545899999218,
    "warmup": 0.024058459000002586,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010282040999996411,
    "cli": 0.14011829200001102,
    "warmup": 0.0089925409999978,
    "probe_warmup": 0.00789799899999366,
    "rss": 0,
    "stages": 0.042808791999959794,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.030457665999989558,
    "cli": 0.22724641700000348,
    "warmup": 0.025651707000008628,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.12804808500004583
  },
  "runtime": {
    "verify": 0.2837738750000085,
    "cli": 2.176533957999993,
    "warmup": 0.2736814159999881,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
