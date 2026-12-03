# 版どうしの性能比較

候補: `43ebee89538d0aa9cb88aae2233a40eded95fd76`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009639 | 0.000270 |
| functions-main-0-0 | after | 0.009793 | 0.000267 |
| functions-main-0-1 | before | 0.009410 | 0.000256 |
| functions-main-0-1 | after | 0.009534 | 0.000261 |
| functions-main-64-0 | before | 0.009965 | 0.000160 |
| functions-main-64-0 | after | 0.010259 | 0.000156 |
| functions-main-256-0 | before | 0.011580 | 0.000477 |
| functions-main-256-0 | after | 0.011621 | 0.000215 |
| functions-main-1000-0 | before | 0.017668 | 0.000287 |
| functions-main-1000-0 | after | 0.018022 | 0.000515 |
| functions-main-1000-1 | before | 0.017658 | 0.000518 |
| functions-main-1000-1 | after | 0.017776 | 0.000329 |
| functions-args-0-0 | before | 0.009544 | 0.000140 |
| functions-args-0-0 | after | 0.009544 | 0.000125 |
| functions-args-0-1 | before | 0.009555 | 0.000541 |
| functions-args-0-1 | after | 0.009528 | 0.000388 |
| functions-args-1000-0 | before | 0.026056 | 0.000480 |
| functions-args-1000-0 | after | 0.026346 | 0.000508 |
| functions-args-1000-1 | before | 0.026358 | 0.000890 |
| functions-args-1000-1 | after | 0.026510 | 0.000673 |
| functions-modules-0-0 | before | 0.009604 | 0.000456 |
| functions-modules-0-0 | after | 0.009518 | 0.000284 |
| functions-modules-0-1 | before | 0.009662 | 0.000144 |
| functions-modules-0-1 | after | 0.009490 | 0.000279 |
| functions-modules-1000-0 | before | 0.019367 | 0.001033 |
| functions-modules-1000-0 | after | 0.019126 | 0.000802 |
| functions-modules-1000-1 | before | 0.018930 | 0.000693 |
| functions-modules-1000-1 | after | 0.018970 | 0.000503 |
| existing-fib | before | 0.011527 | 0.000360 |
| existing-fib | after | 0.011749 | 0.000349 |
| existing-loop | before | 0.011384 | 0.000275 |
| existing-loop | after | 0.011583 | 0.000284 |
| existing-string | before | 0.011559 | 0.000570 |
| existing-string | after | 0.011746 | 0.001117 |
| higher-0-0 | before | 0.009701 | 0.000221 |
| higher-0-0 | after | 0.009659 | 0.000395 |
| higher-1-0 | before | 0.009759 | 0.000142 |
| higher-1-0 | after | 0.009650 | 0.000540 |
| classes-0 | before | 0.012478 | 0.000150 |
| classes-0 | after | 0.012311 | 0.000581 |
| higher-0-300 | before | 0.031208 | 0.001083 |
| higher-0-300 | after | 0.031502 | 0.001421 |
| higher-1-300 | before | 0.033421 | 0.001180 |
| higher-1-300 | after | 0.032775 | 0.000241 |
| classes-300 | before | 0.039324 | 0.000322 |
| classes-300 | after | 0.039336 | 0.000585 |
| depth-0-8 | before | 0.010779 | 0.000500 |
| depth-0-8 | after | 0.010796 | 0.000217 |
| depth-1-8 | before | 0.011065 | 0.000294 |
| depth-1-8 | after | 0.011205 | 0.000209 |
| f1-nofail-call | before | 0.009853 | 0.000154 |
| f1-nofail-call | after | 0.010101 | 0.000106 |
| f1-join-effects | before | 0.009982 | 0.000280 |
| f1-join-effects | after | 0.009877 | 0.000125 |
| control-16.3 | before | 0.009619 | 0.000257 |
| control-16.3 | after | 0.009569 | 0.000066 |
| interval-bind-64 | before | 0.009792 | 0.000247 |
| interval-bind-64 | after | 0.010010 | 0.000511 |
| interval-bind-256 | before | 0.010384 | 0.000312 |
| interval-bind-256 | after | 0.010458 | 0.000292 |
| interval-add-64 | before | 0.009868 | 0.000384 |
| interval-add-64 | after | 0.010101 | 0.000233 |
| interval-add-256 | before | 0.012459 | 0.000375 |
| interval-add-256 | after | 0.012305 | 0.000285 |
| interval-flow-64 | before | 0.011284 | 0.000261 |
| interval-flow-64 | after | 0.011099 | 0.000411 |
| interval-flow-256 | before | 0.015999 | 0.000406 |
| interval-flow-256 | after | 0.016319 | 0.000266 |
| interval-range-0 | before | 0.012984 | 0.000215 |
| interval-range-0 | after | 0.013279 | 0.000408 |
| interval-range-64 | before | 0.026838 | 0.000686 |
| interval-range-64 | after | 0.026812 | 0.000891 |
| interval-range-256 | before | 0.066480 | 0.001216 |
| interval-range-256 | after | 0.066066 | 0.001633 |
| interval-http-0 | before | 0.013149 | 0.000454 |
| interval-http-0 | after | 0.013519 | 0.000478 |
| interval-http-64 | before | 0.018013 | 0.000675 |
| interval-http-64 | after | 0.017739 | 0.000500 |
| interval-http-256 | before | 0.029459 | 0.000450 |
| interval-http-256 | after | 0.030464 | 0.000591 |
| interval-width-Integer8-64 | before | 0.010810 | 0.000350 |
| interval-width-Integer8-64 | after | 0.010920 | 0.000350 |
| interval-width-Integer8-256 | before | 0.016828 | 0.000438 |
| interval-width-Integer8-256 | after | 0.016726 | 0.000414 |
| interval-width-Integer16-64 | before | 0.011399 | 0.000591 |
| interval-width-Integer16-64 | after | 0.011560 | 0.000462 |
| interval-width-Integer16-256 | before | 0.015964 | 0.001109 |
| interval-width-Integer16-256 | after | 0.016232 | 0.000344 |
| interval-width-Integer32-64 | before | 0.011227 | 0.000159 |
| interval-width-Integer32-64 | after | 0.011393 | 0.000342 |
| interval-width-Integer32-256 | before | 0.016465 | 0.001210 |
| interval-width-Integer32-256 | after | 0.016416 | 0.000603 |
| interval-width-Integer64-64 | before | 0.010777 | 0.000410 |
| interval-width-Integer64-64 | after | 0.011104 | 0.000450 |
| interval-width-Integer64-256 | before | 0.016599 | 0.000165 |
| interval-width-Integer64-256 | after | 0.016804 | 0.000486 |
| interval-width-UnsignedInteger16-64 | before | 0.011004 | 0.000441 |
| interval-width-UnsignedInteger16-64 | after | 0.010906 | 0.000610 |
| interval-width-UnsignedInteger16-256 | before | 0.015952 | 0.000944 |
| interval-width-UnsignedInteger16-256 | after | 0.015700 | 0.000410 |
| interval-width-UnsignedInteger32-64 | before | 0.010815 | 0.000174 |
| interval-width-UnsignedInteger32-64 | after | 0.011147 | 0.000062 |
| interval-width-UnsignedInteger32-256 | before | 0.015794 | 0.000307 |
| interval-width-UnsignedInteger32-256 | after | 0.016139 | 0.000227 |
| interval-width-UnsignedInteger64-64 | before | 0.010399 | 0.000328 |
| interval-width-UnsignedInteger64-64 | after | 0.010963 | 0.000306 |
| interval-width-UnsignedInteger64-256 | before | 0.016204 | 0.000843 |
| interval-width-UnsignedInteger64-256 | after | 0.016021 | 0.000670 |
| property-seven-24-20-1000-all-ok | before | 0.026206 | 0.000872 |
| property-seven-24-20-1000-all-ok | after | 0.026409 | 0.001019 |
| property-seven-24-20-1000-always-error | before | 0.024590 | 0.000552 |
| property-seven-24-20-1000-always-error | after | 0.024935 | 0.000794 |
| property-distinct-24-20-1000-all-ok | before | 0.025678 | 0.000750 |
| property-distinct-24-20-1000-all-ok | after | 0.025876 | 0.000332 |
| property-distinct-24-20-1000-always-error | before | 0.024940 | 0.000813 |
| property-distinct-24-20-1000-always-error | after | 0.024683 | 0.000533 |
| property-zero-24-20-1000-all-ok | before | 0.026213 | 0.000739 |
| property-zero-24-20-1000-all-ok | after | 0.026591 | 0.000769 |
| property-zero-24-20-1000-always-error | before | 0.024564 | 0.000306 |
| property-zero-24-20-1000-always-error | after | 0.024773 | 0.000423 |
| property-max-24-20-1000-all-ok | before | 0.026553 | 0.000195 |
| property-max-24-20-1000-all-ok | after | 0.027137 | 0.000487 |
| property-max-24-20-1000-always-error | before | 0.024866 | 0.000555 |
| property-max-24-20-1000-always-error | after | 0.025386 | 0.000430 |
| order-string-candidates | before | 0.022823 | 0.000314 |
| order-string-candidates | after | 0.022948 | 0.000498 |
| order-string-all-ok | before | 0.024461 | 0.000917 |
| order-string-all-ok | after | 0.025005 | 0.000484 |
| order-string-always-error | before | 0.024657 | 0.000426 |
| order-string-always-error | after | 0.025120 | 0.000349 |
| order-map-candidates | before | 0.022961 | 0.000657 |
| order-map-candidates | after | 0.023314 | 0.000502 |
| order-map-all-ok | before | 0.026126 | 0.000751 |
| order-map-all-ok | after | 0.026075 | 0.000570 |
| order-map-always-error | before | 0.025213 | 0.000588 |
| order-map-always-error | after | 0.025499 | 0.000381 |
| order-record-candidates | before | 0.020658 | 0.000393 |
| order-record-candidates | after | 0.020533 | 0.000986 |
| order-record-all-ok | before | 0.022798 | 0.000736 |
| order-record-all-ok | after | 0.022610 | 0.000400 |
| order-record-always-error | before | 0.022441 | 0.000569 |
| order-record-always-error | after | 0.022920 | 0.000156 |
| build-string-builder-8-0 | before | 0.010553 | 0.000910 |
| build-string-builder-8-0 | after | 0.010457 | 0.000334 |
| build-string-builder-all-8-0 | before | 0.011127 | 0.000220 |
| build-string-builder-all-8-0 | after | 0.011325 | 0.000335 |
| build-string-concatenate-8-0 | before | 0.010684 | 0.000330 |
| build-string-concatenate-8-0 | after | 0.010596 | 0.000338 |
| build-string-join-8-0 | before | 0.010326 | 0.000211 |
| build-string-join-8-0 | after | 0.010250 | 0.000359 |
| build-list-builder-8-0 | before | 0.011226 | 0.000478 |
| build-list-builder-8-0 | after | 0.011329 | 0.000749 |
| build-list-builder-all-8-0 | before | 0.011013 | 0.000388 |
| build-list-builder-all-8-0 | after | 0.010957 | 0.000340 |
| build-list-concatenate-8-0 | before | 0.011468 | 0.000422 |
| build-list-concatenate-8-0 | after | 0.011611 | 0.000308 |
| build-list-fold-8-0 | before | 0.011517 | 0.000320 |
| build-list-fold-8-0 | after | 0.011445 | 0.000244 |
| build-bytes-builder-8-0 | before | 0.010687 | 0.000360 |
| build-bytes-builder-8-0 | after | 0.011123 | 0.000336 |
| build-bytes-builder-all-8-0 | before | 0.010959 | 0.000206 |
| build-bytes-builder-all-8-0 | after | 0.010995 | 0.001050 |
| build-bytes-concatenate-8-0 | before | 0.011045 | 0.000238 |
| build-bytes-concatenate-8-0 | after | 0.011151 | 0.000233 |
| patterns-integer-100 | before | 0.010936 | 0.000310 |
| patterns-integer-100 | after | 0.010874 | 0.000399 |
| codegen-let-100 | before | 0.012389 | 0.001927 |
| codegen-let-100 | after | 0.012756 | 0.000627 |
| bridge-shared-8 | before | 0.004862 | 0.000101 |
| bridge-shared-8 | after | 0.004619 | 0.000289 |
| external-tests-normal-1 | before | 0.012607 | 0.000255 |
| external-tests-normal-1 | after | 0.012585 | 0.000203 |
| runtime-fib-short | before | 0.014288 | 0.000429 |
| runtime-fib-short | after | 0.014334 | 0.000398 |
| runtime-loop-short | before | 0.019869 | 0.000708 |
| runtime-loop-short | after | 0.019912 | 0.000883 |
| runtime-list-short | before | 0.031658 | 0.000452 |
| runtime-list-short | after | 0.031163 | 0.000476 |
| runtime-tree-short | before | 0.014505 | 0.000333 |
| runtime-tree-short | after | 0.014466 | 0.000330 |
| runtime-eval-short | before | 0.017692 | 0.000430 |
| runtime-eval-short | after | 0.018167 | 0.000366 |
| runtime-string-short | before | 0.013227 | 0.000142 |
| runtime-string-short | after | 0.013341 | 0.000719 |
| runtime-println-short | before | 0.013371 | 0.000266 |
| runtime-println-short | after | 0.013309 | 0.000240 |
| runtime-lines-short | before | 0.012886 | 0.000582 |
| runtime-lines-short | after | 0.013018 | 0.000134 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.6125e-05 | 1.125e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.584e-06 | 1.67e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.9625e-05 | 9.58e-07 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.7416e-05 | 2.459e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.5e-06 | 7.08e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 2.0916e-05 | 3.167e-06 |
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
    "after": "43ebee89538d0aa9cb88aae2233a40eded95fd76"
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
| functions-args-1000-0 | 判定不能 | None | 0.0026055834000004554 |
| functions-args-1000-1 | 判定不能 | None | 0.0026357708000006143 |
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
| higher-0-300 | 判定不能 | None | 0.0031207790999999933 |
| higher-1-300 | 判定不能 | None | 0.0033421082999993247 |
| classes-300 | 判定不能 | None | 0.003932416699998953 |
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
| interval-range-64 | 判定不能 | None | 0.0026838166999993973 |
| interval-range-256 | 判定不能 | None | 0.006647970900000644 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.002945925000000216 |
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
| interval-width-UnsignedInteger32-64 | 達成 | 0.00033208200001411114 | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.0026205915999995 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.0024590458000005814 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.0025677541999996837 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0024940208999993277 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.0026212874999998804 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.0024563833999991405 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.0026552834000000305 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.002486587500000326 |
| order-string-candidates | 判定不能 | None | 0.002282295800000611 |
| order-string-all-ok | 判定不能 | None | 0.0024460666999999606 |
| order-string-always-error | 判定不能 | None | 0.0024657417000000237 |
| order-map-candidates | 判定不能 | None | 0.0022960667000006653 |
| order-map-all-ok | 判定不能 | None | 0.0026126417000000403 |
| order-map-always-error | 判定不能 | None | 0.0025212749999994344 |
| order-record-candidates | 判定不能 | None | 0.0020658416999992826 |
| order-record-all-ok | 判定不能 | None | 0.0022797749999995177 |
| order-record-always-error | 判定不能 | None | 0.0022441166999996654 |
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
| runtime-list-short | 判定不能 | None | 0.003165766700000461 |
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
    "verify": 1.7636317500000018,
    "cli": 4.10751758100001,
    "warmup": 0.4907904619999641,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.3216783750000047,
    "cli": 9.792031206000047,
    "warmup": 1.2559334990000366,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.875605292000003,
    "cli": 5.996703336999985,
    "warmup": 0.8436687069999635,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.25750362499999824,
    "cli": 2.3447501660000114,
    "warmup": 0.24451029099996902,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.08906954199999007,
    "cli": 0.2050725830000033,
    "warmup": 0.023088333999979227,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.025973084000000313,
    "cli": 0.23906433300000174,
    "warmup": 0.024690581999990968,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010083459000000516,
    "cli": 0.1469526250000115,
    "warmup": 0.009796291000000679,
    "probe_warmup": 0.008761833999997748,
    "rss": 0,
    "stages": 0.042150164999995354,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04450320799999474,
    "cli": 0.2303276669999974,
    "warmup": 0.02403016600000285,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.12647487600000318
  },
  "runtime": {
    "verify": 0.2862309169999975,
    "cli": 2.2201677500000017,
    "warmup": 0.2782155829999766,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
