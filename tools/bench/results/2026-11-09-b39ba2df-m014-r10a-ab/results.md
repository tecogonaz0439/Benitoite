# 版どうしの性能比較

候補: `b39ba2df758e31caa268feae09da41e570a58e5b`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014152 | 0.000644 |
| functions-main-0-0 | after | 0.014534 | 0.001049 |
| functions-main-0-1 | before | 0.014047 | 0.000311 |
| functions-main-0-1 | after | 0.013760 | 0.000463 |
| functions-main-64-0 | before | 0.014574 | 0.000378 |
| functions-main-64-0 | after | 0.014342 | 0.000840 |
| functions-main-256-0 | before | 0.015494 | 0.000357 |
| functions-main-256-0 | after | 0.015828 | 0.000285 |
| functions-main-1000-0 | before | 0.021703 | 0.000181 |
| functions-main-1000-0 | after | 0.022161 | 0.000243 |
| functions-main-1000-1 | before | 0.021440 | 0.000610 |
| functions-main-1000-1 | after | 0.022202 | 0.000323 |
| functions-args-0-0 | before | 0.013845 | 0.000218 |
| functions-args-0-0 | after | 0.014128 | 0.000178 |
| functions-args-0-1 | before | 0.013767 | 0.000349 |
| functions-args-0-1 | after | 0.014167 | 0.000325 |
| functions-args-1000-0 | before | 0.028916 | 0.000491 |
| functions-args-1000-0 | after | 0.029698 | 0.000536 |
| functions-args-1000-1 | before | 0.028982 | 0.000718 |
| functions-args-1000-1 | after | 0.029488 | 0.000861 |
| functions-modules-0-0 | before | 0.013834 | 0.000535 |
| functions-modules-0-0 | after | 0.014312 | 0.000717 |
| functions-modules-0-1 | before | 0.013849 | 0.000205 |
| functions-modules-0-1 | after | 0.013877 | 0.000465 |
| functions-modules-1000-0 | before | 0.022523 | 0.000412 |
| functions-modules-1000-0 | after | 0.022944 | 0.000329 |
| functions-modules-1000-1 | before | 0.022292 | 0.000647 |
| functions-modules-1000-1 | after | 0.022641 | 0.000101 |
| existing-fib | before | 0.014432 | 0.000227 |
| existing-fib | after | 0.014584 | 0.000290 |
| existing-loop | before | 0.014445 | 0.000205 |
| existing-loop | after | 0.014503 | 0.000237 |
| existing-string | before | 0.014436 | 0.001000 |
| existing-string | after | 0.014728 | 0.000448 |
| higher-0-0 | before | 0.013820 | 0.000229 |
| higher-0-0 | after | 0.014252 | 0.000386 |
| higher-1-0 | before | 0.014994 | 0.000289 |
| higher-1-0 | after | 0.015077 | 0.000197 |
| classes-0 | before | 0.020910 | 0.000535 |
| classes-0 | after | 0.020975 | 0.001212 |
| higher-0-300 | before | 0.030321 | 0.000720 |
| higher-0-300 | after | 0.032133 | 0.000336 |
| higher-1-300 | before | 0.035093 | 0.000988 |
| higher-1-300 | after | 0.036742 | 0.001099 |
| classes-300 | before | 0.041771 | 0.001021 |
| classes-300 | after | 0.043242 | 0.000366 |
| depth-0-8 | before | 0.015525 | 0.000224 |
| depth-0-8 | after | 0.015629 | 0.000238 |
| depth-1-8 | before | 0.015746 | 0.000442 |
| depth-1-8 | after | 0.015756 | 0.000208 |
| f1-nofail-call | before | 0.014899 | 0.000439 |
| f1-nofail-call | after | 0.015043 | 0.000461 |
| f1-join-effects | before | 0.014893 | 0.000255 |
| f1-join-effects | after | 0.015140 | 0.000334 |
| control-16.3 | before | 0.013724 | 0.000809 |
| control-16.3 | after | 0.014238 | 0.000730 |
| interval-bind-64 | before | 0.013945 | 0.000224 |
| interval-bind-64 | after | 0.014301 | 0.000317 |
| interval-bind-256 | before | 0.014594 | 0.000338 |
| interval-bind-256 | after | 0.015211 | 0.000355 |
| interval-add-64 | before | 0.013914 | 0.000294 |
| interval-add-64 | after | 0.014586 | 0.000618 |
| interval-add-256 | before | 0.016115 | 0.000668 |
| interval-add-256 | after | 0.015973 | 0.000289 |
| interval-flow-64 | before | 0.014949 | 0.000339 |
| interval-flow-64 | after | 0.015133 | 0.000086 |
| interval-flow-256 | before | 0.018200 | 0.000294 |
| interval-flow-256 | after | 0.018217 | 0.000807 |
| interval-range-0 | before | 0.022048 | 0.000834 |
| interval-range-0 | after | 0.022243 | 0.000526 |
| interval-range-64 | before | 0.025951 | 0.000729 |
| interval-range-64 | after | 0.026369 | 0.000405 |
| interval-range-256 | before | 0.040181 | 0.000834 |
| interval-range-256 | after | 0.041275 | 0.000580 |
| interval-http-0 | before | 0.021867 | 0.000630 |
| interval-http-0 | after | 0.022665 | 0.000920 |
| interval-http-64 | before | 0.025455 | 0.000418 |
| interval-http-64 | after | 0.026069 | 0.000553 |
| interval-http-256 | before | 0.033462 | 0.001001 |
| interval-http-256 | after | 0.034875 | 0.001199 |
| interval-width-Integer8-64 | before | 0.014893 | 0.000349 |
| interval-width-Integer8-64 | after | 0.014881 | 0.000452 |
| interval-width-Integer8-256 | before | 0.018010 | 0.000395 |
| interval-width-Integer8-256 | after | 0.019223 | 0.001215 |
| interval-width-Integer16-64 | before | 0.014610 | 0.000209 |
| interval-width-Integer16-64 | after | 0.015446 | 0.000415 |
| interval-width-Integer16-256 | before | 0.017614 | 0.000487 |
| interval-width-Integer16-256 | after | 0.017808 | 0.000892 |
| interval-width-Integer32-64 | before | 0.014354 | 0.000161 |
| interval-width-Integer32-64 | after | 0.014432 | 0.000273 |
| interval-width-Integer32-256 | before | 0.017913 | 0.000465 |
| interval-width-Integer32-256 | after | 0.018184 | 0.000460 |
| interval-width-Integer64-64 | before | 0.014353 | 0.000296 |
| interval-width-Integer64-64 | after | 0.015010 | 0.000384 |
| interval-width-Integer64-256 | before | 0.017640 | 0.000176 |
| interval-width-Integer64-256 | after | 0.017988 | 0.000514 |
| interval-width-UnsignedInteger16-64 | before | 0.014813 | 0.000374 |
| interval-width-UnsignedInteger16-64 | after | 0.015230 | 0.000563 |
| interval-width-UnsignedInteger16-256 | before | 0.017268 | 0.000235 |
| interval-width-UnsignedInteger16-256 | after | 0.017781 | 0.000598 |
| interval-width-UnsignedInteger32-64 | before | 0.014542 | 0.000339 |
| interval-width-UnsignedInteger32-64 | after | 0.014903 | 0.000202 |
| interval-width-UnsignedInteger32-256 | before | 0.017421 | 0.000354 |
| interval-width-UnsignedInteger32-256 | after | 0.017674 | 0.000225 |
| interval-width-UnsignedInteger64-64 | before | 0.014250 | 0.000262 |
| interval-width-UnsignedInteger64-64 | after | 0.014579 | 0.000501 |
| interval-width-UnsignedInteger64-256 | before | 0.017109 | 0.000500 |
| interval-width-UnsignedInteger64-256 | after | 0.017919 | 0.000292 |
| property-seven-24-20-1000-all-ok | before | 0.042331 | 0.001375 |
| property-seven-24-20-1000-all-ok | after | 0.043376 | 0.000603 |
| property-seven-24-20-1000-always-error | before | 0.041583 | 0.000549 |
| property-seven-24-20-1000-always-error | after | 0.043042 | 0.001411 |
| property-distinct-24-20-1000-all-ok | before | 0.042991 | 0.001135 |
| property-distinct-24-20-1000-all-ok | after | 0.043387 | 0.000570 |
| property-distinct-24-20-1000-always-error | before | 0.040149 | 0.001840 |
| property-distinct-24-20-1000-always-error | after | 0.041494 | 0.000889 |
| property-zero-24-20-1000-all-ok | before | 0.041239 | 0.000470 |
| property-zero-24-20-1000-all-ok | after | 0.042100 | 0.001771 |
| property-zero-24-20-1000-always-error | before | 0.040780 | 0.000596 |
| property-zero-24-20-1000-always-error | after | 0.041201 | 0.000939 |
| property-max-24-20-1000-all-ok | before | 0.041125 | 0.000705 |
| property-max-24-20-1000-all-ok | after | 0.042113 | 0.000809 |
| property-max-24-20-1000-always-error | before | 0.039746 | 0.001235 |
| property-max-24-20-1000-always-error | after | 0.041282 | 0.001016 |
| order-string-candidates | before | 0.039962 | 0.001050 |
| order-string-candidates | after | 0.040712 | 0.001383 |
| order-string-all-ok | before | 0.040526 | 0.000321 |
| order-string-all-ok | after | 0.041484 | 0.001252 |
| order-string-always-error | before | 0.040368 | 0.001250 |
| order-string-always-error | after | 0.040936 | 0.000757 |
| order-map-candidates | before | 0.040667 | 0.001474 |
| order-map-candidates | after | 0.040880 | 0.000231 |
| order-map-all-ok | before | 0.041446 | 0.001461 |
| order-map-all-ok | after | 0.041692 | 0.000887 |
| order-map-always-error | before | 0.041112 | 0.000792 |
| order-map-always-error | after | 0.042882 | 0.001292 |
| order-record-candidates | before | 0.041085 | 0.000721 |
| order-record-candidates | after | 0.042248 | 0.000919 |
| order-record-all-ok | before | 0.043004 | 0.001113 |
| order-record-all-ok | after | 0.041967 | 0.000929 |
| order-record-always-error | before | 0.040290 | 0.000710 |
| order-record-always-error | after | 0.041943 | 0.000736 |
| build-string-builder-8-0 | before | 0.016220 | 0.000448 |
| build-string-builder-8-0 | after | 0.016588 | 0.000404 |
| build-string-builder-all-8-0 | before | 0.016721 | 0.000404 |
| build-string-builder-all-8-0 | after | 0.016863 | 0.000389 |
| build-string-concatenate-8-0 | before | 0.016344 | 0.000496 |
| build-string-concatenate-8-0 | after | 0.016525 | 0.000572 |
| build-string-join-8-0 | before | 0.016244 | 0.000112 |
| build-string-join-8-0 | after | 0.016635 | 0.000349 |
| build-list-builder-8-0 | before | 0.016444 | 0.000266 |
| build-list-builder-8-0 | after | 0.016839 | 0.000352 |
| build-list-builder-all-8-0 | before | 0.016262 | 0.000450 |
| build-list-builder-all-8-0 | after | 0.016687 | 0.000337 |
| build-list-concatenate-8-0 | before | 0.016711 | 0.000344 |
| build-list-concatenate-8-0 | after | 0.016811 | 0.000480 |
| build-list-fold-8-0 | before | 0.016597 | 0.000634 |
| build-list-fold-8-0 | after | 0.016644 | 0.000470 |
| build-bytes-builder-8-0 | before | 0.016366 | 0.000208 |
| build-bytes-builder-8-0 | after | 0.016719 | 0.000206 |
| build-bytes-builder-all-8-0 | before | 0.016792 | 0.000361 |
| build-bytes-builder-all-8-0 | after | 0.016742 | 0.000267 |
| build-bytes-concatenate-8-0 | before | 0.016731 | 0.000489 |
| build-bytes-concatenate-8-0 | after | 0.017173 | 0.000119 |
| patterns-integer-100 | before | 0.014651 | 0.000320 |
| patterns-integer-100 | after | 0.015124 | 0.000326 |
| codegen-let-100 | before | 0.017279 | 0.000356 |
| codegen-let-100 | after | 0.017883 | 0.000257 |
| bridge-shared-8 | before | 0.004727 | 0.000141 |
| bridge-shared-8 | after | 0.004552 | 0.000470 |
| external-tests-normal-1 | before | 0.018346 | 0.000278 |
| external-tests-normal-1 | after | 0.018734 | 0.000371 |
| runtime-fib-short | before | 0.018797 | 0.000461 |
| runtime-fib-short | after | 0.018808 | 0.000340 |
| runtime-loop-short | before | 0.023945 | 0.000428 |
| runtime-loop-short | after | 0.023622 | 0.000728 |
| runtime-list-short | before | 0.029922 | 0.000552 |
| runtime-list-short | after | 0.029973 | 0.000356 |
| runtime-tree-short | before | 0.019230 | 0.000304 |
| runtime-tree-short | after | 0.019412 | 0.000809 |
| runtime-eval-short | before | 0.022594 | 0.000461 |
| runtime-eval-short | after | 0.022649 | 0.000368 |
| runtime-string-short | before | 0.017360 | 0.000530 |
| runtime-string-short | after | 0.017676 | 0.000160 |
| runtime-println-short | before | 0.017423 | 0.000508 |
| runtime-println-short | after | 0.017862 | 0.000509 |
| runtime-lines-short | before | 0.019606 | 0.000325 |
| runtime-lines-short | after | 0.018887 | 0.000752 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.2667e-05 | 1.25e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.666e-06 | 2.08e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.6333e-05 | 1.458e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.6875e-05 | 7.09e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.333e-06 | 2.92e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 2.0208e-05 | 4.17e-07 |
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
    "after": "b39ba2df758e31caa268feae09da41e570a58e5b"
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
| functions-main-1000-0 | 達成 | 0.00045850000000058344 | 0.0021702833000000867 |
| functions-main-1000-1 | 判定不能 | None | 0.0021440166999999732 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0028916208000000056 |
| functions-args-1000-1 | 判定不能 | None | 0.00289822080000004 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002252329199999892 |
| functions-modules-1000-1 | 判定不能 | None | 0.002229249999999894 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.0020910167000000256 |
| higher-0-300 | 達成 | 0.0018120420000009574 | 0.003032125000000008 |
| higher-1-300 | 判定不能 | None | 0.003509250000000108 |
| classes-300 | 達成 | 0.001471751000002186 | 0.004177054099999822 |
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
| interval-range-0 | 判定不能 | None | 0.0022047750000002255 |
| interval-range-64 | 判定不能 | None | 0.002595099999999917 |
| interval-range-256 | 判定不能 | None | 0.004018149999999921 |
| interval-http-0 | 判定不能 | None | 0.0021866874999997067 |
| interval-http-64 | 判定不能 | None | 0.002545454200000208 |
| interval-http-256 | 判定不能 | None | 0.0033462374999999158 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002 |
| interval-width-Integer16-64 | 達成 | 0.0008354579999974021 | 0.002 |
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
| interval-width-UnsignedInteger64-256 | 達成 | 0.0008092919999995729 | 0.002 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004233112500000047 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004158324999999863 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.004299066700000154 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004014904199999947 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.00412391250000006 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004078004100000143 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004112533400000018 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.00397456250000019 |
| order-string-candidates | 判定不能 | None | 0.0039961916999999405 |
| order-string-all-ok | 判定不能 | None | 0.004052629100000616 |
| order-string-always-error | 判定不能 | None | 0.004036795799999738 |
| order-map-candidates | 判定不能 | None | 0.004066699999999912 |
| order-map-all-ok | 判定不能 | None | 0.004144604100000038 |
| order-map-always-error | 判定不能 | None | 0.0041112124999997945 |
| order-record-candidates | 判定不能 | None | 0.004108462499999632 |
| order-record-all-ok | 判定不能 | None | 0.004300433299999895 |
| order-record-always-error | 達成 | 0.0016527080000017236 | 0.004029045899999773 |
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
| runtime-loop-short | 判定不能 | None | 0.0023945125000004452 |
| runtime-list-short | 判定不能 | None | 0.0029921832999995957 |
| runtime-tree-short | 判定不能 | None | 0.002 |
| runtime-eval-short | 判定不能 | None | 0.0022593624999998952 |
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
    "verify": 1.2900262500000004,
    "cli": 5.470292083999997,
    "warmup": 0.6152566629999994,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.1671644159999994,
    "cli": 12.487418999000006,
    "warmup": 1.463357451999979,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.4211190839999999,
    "cli": 9.942495791999988,
    "warmup": 1.4204415439999885,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.3713324579999995,
    "cli": 3.627852872999995,
    "warmup": 0.3690422890000207,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.10212829199999973,
    "cli": 0.2870050000000006,
    "warmup": 0.030642876000001706,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03540708299999995,
    "cli": 0.3405547079999991,
    "warmup": 0.03510049899999501,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.009898541000000094,
    "cli": 0.20544229100000422,
    "warmup": 0.009134166000002608,
    "probe_warmup": 0.00795358299999549,
    "rss": 0,
    "stages": 0.039263290000008055,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.037116499999999775,
    "cli": 0.34775125000000173,
    "warmup": 0.03617658299999249,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.1852744190000024
  },
  "runtime": {
    "verify": 0.3436823330000003,
    "cli": 3.008526040999989,
    "warmup": 0.3387188790000053,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
