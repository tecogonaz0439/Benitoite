# 版どうしの性能比較

候補: `40be40e89e4970b3b94ae0239c0996a5a2cb3356`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009486 | 0.000372 |
| functions-main-0-0 | after | 0.009512 | 0.000232 |
| functions-main-0-1 | before | 0.009634 | 0.000182 |
| functions-main-0-1 | after | 0.009763 | 0.000160 |
| functions-main-64-0 | before | 0.010109 | 0.000219 |
| functions-main-64-0 | after | 0.010324 | 0.000278 |
| functions-main-256-0 | before | 0.011842 | 0.000993 |
| functions-main-256-0 | after | 0.012132 | 0.000673 |
| functions-main-1000-0 | before | 0.017827 | 0.000367 |
| functions-main-1000-0 | after | 0.017804 | 0.000549 |
| functions-main-1000-1 | before | 0.017566 | 0.000458 |
| functions-main-1000-1 | after | 0.017605 | 0.000292 |
| functions-args-0-0 | before | 0.009549 | 0.000257 |
| functions-args-0-0 | after | 0.009691 | 0.000329 |
| functions-args-0-1 | before | 0.009391 | 0.000428 |
| functions-args-0-1 | after | 0.009581 | 0.000647 |
| functions-args-1000-0 | before | 0.025705 | 0.000445 |
| functions-args-1000-0 | after | 0.025867 | 0.000673 |
| functions-args-1000-1 | before | 0.025509 | 0.000628 |
| functions-args-1000-1 | after | 0.025531 | 0.000283 |
| functions-modules-0-0 | before | 0.009375 | 0.000269 |
| functions-modules-0-0 | after | 0.009464 | 0.000191 |
| functions-modules-0-1 | before | 0.009717 | 0.000954 |
| functions-modules-0-1 | after | 0.009732 | 0.002081 |
| functions-modules-1000-0 | before | 0.018707 | 0.000200 |
| functions-modules-1000-0 | after | 0.018940 | 0.000478 |
| functions-modules-1000-1 | before | 0.018701 | 0.000512 |
| functions-modules-1000-1 | after | 0.018598 | 0.000349 |
| existing-fib | before | 0.011076 | 0.000663 |
| existing-fib | after | 0.011332 | 0.000201 |
| existing-loop | before | 0.011208 | 0.000382 |
| existing-loop | after | 0.011244 | 0.000251 |
| existing-string | before | 0.011460 | 0.000408 |
| existing-string | after | 0.011277 | 0.000299 |
| higher-0-0 | before | 0.009640 | 0.000311 |
| higher-0-0 | after | 0.009698 | 0.000282 |
| higher-1-0 | before | 0.009707 | 0.000257 |
| higher-1-0 | after | 0.009620 | 0.000262 |
| classes-0 | before | 0.012876 | 0.000427 |
| classes-0 | after | 0.013635 | 0.001066 |
| higher-0-300 | before | 0.029997 | 0.000527 |
| higher-0-300 | after | 0.030124 | 0.000981 |
| higher-1-300 | before | 0.033009 | 0.000724 |
| higher-1-300 | after | 0.033893 | 0.000862 |
| classes-300 | before | 0.040254 | 0.000963 |
| classes-300 | after | 0.040355 | 0.001132 |
| depth-0-8 | before | 0.010930 | 0.000383 |
| depth-0-8 | after | 0.010970 | 0.000277 |
| depth-1-8 | before | 0.011250 | 0.000570 |
| depth-1-8 | after | 0.011034 | 0.000135 |
| f1-nofail-call | before | 0.010166 | 0.000759 |
| f1-nofail-call | after | 0.010028 | 0.008948 |
| f1-join-effects | before | 0.009850 | 0.000164 |
| f1-join-effects | after | 0.009726 | 0.000278 |
| control-16.3 | before | 0.009665 | 0.000363 |
| control-16.3 | after | 0.009631 | 0.000225 |
| interval-bind-64 | before | 0.009900 | 0.000189 |
| interval-bind-64 | after | 0.009734 | 0.000252 |
| interval-bind-256 | before | 0.010248 | 0.000321 |
| interval-bind-256 | after | 0.010551 | 0.000908 |
| interval-add-64 | before | 0.010371 | 0.000657 |
| interval-add-64 | after | 0.011443 | 0.002852 |
| interval-add-256 | before | 0.012337 | 0.000180 |
| interval-add-256 | after | 0.012483 | 0.000286 |
| interval-flow-64 | before | 0.011244 | 0.000308 |
| interval-flow-64 | after | 0.011296 | 0.000306 |
| interval-flow-256 | before | 0.016628 | 0.000829 |
| interval-flow-256 | after | 0.015884 | 0.000493 |
| interval-range-0 | before | 0.012609 | 0.000332 |
| interval-range-0 | after | 0.012910 | 0.000369 |
| interval-range-64 | before | 0.026319 | 0.000555 |
| interval-range-64 | after | 0.026274 | 0.000362 |
| interval-range-256 | before | 0.068551 | 0.004853 |
| interval-range-256 | after | 0.066278 | 0.001410 |
| interval-http-0 | before | 0.013046 | 0.000162 |
| interval-http-0 | after | 0.013009 | 0.000217 |
| interval-http-64 | before | 0.017522 | 0.000210 |
| interval-http-64 | after | 0.017573 | 0.000360 |
| interval-http-256 | before | 0.029219 | 0.000855 |
| interval-http-256 | after | 0.029643 | 0.000626 |
| interval-width-Integer8-64 | before | 0.011564 | 0.001246 |
| interval-width-Integer8-64 | after | 0.011424 | 0.007128 |
| interval-width-Integer8-256 | before | 0.016462 | 0.000598 |
| interval-width-Integer8-256 | after | 0.016763 | 0.000121 |
| interval-width-Integer16-64 | before | 0.011022 | 0.000216 |
| interval-width-Integer16-64 | after | 0.011253 | 0.000410 |
| interval-width-Integer16-256 | before | 0.016330 | 0.000371 |
| interval-width-Integer16-256 | after | 0.016322 | 0.000616 |
| interval-width-Integer32-64 | before | 0.011283 | 0.000216 |
| interval-width-Integer32-64 | after | 0.011299 | 0.000391 |
| interval-width-Integer32-256 | before | 0.016587 | 0.000495 |
| interval-width-Integer32-256 | after | 0.016542 | 0.000327 |
| interval-width-Integer64-64 | before | 0.011081 | 0.009963 |
| interval-width-Integer64-64 | after | 0.012027 | 0.000877 |
| interval-width-Integer64-256 | before | 0.016528 | 0.009397 |
| interval-width-Integer64-256 | after | 0.016523 | 0.000862 |
| interval-width-UnsignedInteger16-64 | before | 0.011025 | 0.000261 |
| interval-width-UnsignedInteger16-64 | after | 0.011097 | 0.000256 |
| interval-width-UnsignedInteger16-256 | before | 0.015750 | 0.000106 |
| interval-width-UnsignedInteger16-256 | after | 0.016046 | 0.000492 |
| interval-width-UnsignedInteger32-64 | before | 0.011063 | 0.000545 |
| interval-width-UnsignedInteger32-64 | after | 0.011096 | 0.000097 |
| interval-width-UnsignedInteger32-256 | before | 0.015578 | 0.000210 |
| interval-width-UnsignedInteger32-256 | after | 0.015856 | 0.000592 |
| interval-width-UnsignedInteger64-64 | before | 0.010920 | 0.000305 |
| interval-width-UnsignedInteger64-64 | after | 0.011153 | 0.000217 |
| interval-width-UnsignedInteger64-256 | before | 0.015856 | 0.000294 |
| interval-width-UnsignedInteger64-256 | after | 0.015840 | 0.000381 |
| property-seven-24-20-1000-all-ok | before | 0.026653 | 0.000491 |
| property-seven-24-20-1000-all-ok | after | 0.026513 | 0.000506 |
| property-seven-24-20-1000-always-error | before | 0.025406 | 0.000189 |
| property-seven-24-20-1000-always-error | after | 0.025791 | 0.001482 |
| property-distinct-24-20-1000-all-ok | before | 0.025376 | 0.000350 |
| property-distinct-24-20-1000-all-ok | after | 0.025425 | 0.000712 |
| property-distinct-24-20-1000-always-error | before | 0.024876 | 0.007248 |
| property-distinct-24-20-1000-always-error | after | 0.025663 | 0.000467 |
| property-zero-24-20-1000-all-ok | before | 0.025604 | 0.000458 |
| property-zero-24-20-1000-all-ok | after | 0.026124 | 0.000579 |
| property-zero-24-20-1000-always-error | before | 0.024545 | 0.000309 |
| property-zero-24-20-1000-always-error | after | 0.024855 | 0.000523 |
| property-max-24-20-1000-all-ok | before | 0.026279 | 0.000516 |
| property-max-24-20-1000-all-ok | after | 0.026254 | 0.000377 |
| property-max-24-20-1000-always-error | before | 0.024454 | 0.006870 |
| property-max-24-20-1000-always-error | after | 0.026011 | 0.001162 |
| order-string-candidates | before | 0.022574 | 0.001232 |
| order-string-candidates | after | 0.022664 | 0.000936 |
| order-string-all-ok | before | 0.024876 | 0.000458 |
| order-string-all-ok | after | 0.025267 | 0.000659 |
| order-string-always-error | before | 0.024678 | 0.000371 |
| order-string-always-error | after | 0.024783 | 0.000762 |
| order-map-candidates | before | 0.023050 | 0.000330 |
| order-map-candidates | after | 0.023448 | 0.000757 |
| order-map-all-ok | before | 0.025914 | 0.000556 |
| order-map-all-ok | after | 0.027099 | 0.001134 |
| order-map-always-error | before | 0.025502 | 0.000690 |
| order-map-always-error | after | 0.025665 | 0.017886 |
| order-record-candidates | before | 0.020867 | 0.000430 |
| order-record-candidates | after | 0.020827 | 0.000325 |
| order-record-all-ok | before | 0.022222 | 0.000280 |
| order-record-all-ok | after | 0.022745 | 0.000635 |
| order-record-always-error | before | 0.022110 | 0.000450 |
| order-record-always-error | after | 0.022904 | 0.000513 |
| build-string-builder-8-0 | before | 0.010790 | 0.000258 |
| build-string-builder-8-0 | after | 0.010757 | 0.000517 |
| build-string-builder-all-8-0 | before | 0.011520 | 0.009467 |
| build-string-builder-all-8-0 | after | 0.011018 | 0.000597 |
| build-string-concatenate-8-0 | before | 0.010707 | 0.000218 |
| build-string-concatenate-8-0 | after | 0.010740 | 0.000209 |
| build-string-join-8-0 | before | 0.010490 | 0.000364 |
| build-string-join-8-0 | after | 0.010668 | 0.000168 |
| build-list-builder-8-0 | before | 0.010898 | 0.000345 |
| build-list-builder-8-0 | after | 0.010984 | 0.000494 |
| build-list-builder-all-8-0 | before | 0.010795 | 0.000253 |
| build-list-builder-all-8-0 | after | 0.010771 | 0.000323 |
| build-list-concatenate-8-0 | before | 0.011456 | 0.000211 |
| build-list-concatenate-8-0 | after | 0.011520 | 0.000374 |
| build-list-fold-8-0 | before | 0.011465 | 0.000366 |
| build-list-fold-8-0 | after | 0.011572 | 0.000226 |
| build-bytes-builder-8-0 | before | 0.010905 | 0.000136 |
| build-bytes-builder-8-0 | after | 0.010828 | 0.000086 |
| build-bytes-builder-all-8-0 | before | 0.011233 | 0.000170 |
| build-bytes-builder-all-8-0 | after | 0.011237 | 0.000344 |
| build-bytes-concatenate-8-0 | before | 0.011399 | 0.000165 |
| build-bytes-concatenate-8-0 | after | 0.011502 | 0.000302 |
| patterns-integer-100 | before | 0.010839 | 0.000382 |
| patterns-integer-100 | after | 0.010935 | 0.000325 |
| codegen-let-100 | before | 0.011980 | 0.000482 |
| codegen-let-100 | after | 0.012185 | 0.000177 |
| bridge-shared-8 | before | 0.005047 | 0.009321 |
| bridge-shared-8 | after | 0.004750 | 0.000517 |
| external-tests-normal-1 | before | 0.013421 | 0.000539 |
| external-tests-normal-1 | after | 0.013234 | 0.000762 |
| runtime-fib-short | before | 0.014364 | 0.000450 |
| runtime-fib-short | after | 0.014065 | 0.000253 |
| runtime-loop-short | before | 0.019178 | 0.000317 |
| runtime-loop-short | after | 0.019783 | 0.000394 |
| runtime-list-short | before | 0.031183 | 0.000326 |
| runtime-list-short | after | 0.031506 | 0.000410 |
| runtime-tree-short | before | 0.014357 | 0.000254 |
| runtime-tree-short | after | 0.014658 | 0.000139 |
| runtime-eval-short | before | 0.018334 | 0.000520 |
| runtime-eval-short | after | 0.018158 | 0.000370 |
| runtime-string-short | before | 0.012862 | 0.000162 |
| runtime-string-short | after | 0.013207 | 0.000324 |
| runtime-println-short | before | 0.013343 | 0.000128 |
| runtime-println-short | after | 0.013274 | 0.000243 |
| runtime-lines-short | before | 0.012609 | 0.000243 |
| runtime-lines-short | after | 0.012793 | 0.000301 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.4708e-05 | 2.042e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.833e-06 | 2.91e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.85e-05 | 2.292e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.8166e-05 | 1.499e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 4.25e-06 | 1.66e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 2.225e-05 | 1.498e-06 |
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
    "before": "826a10bf1ce4635d7794a642d0ce0fea6268f59c",
    "after": "40be40e89e4970b3b94ae0239c0996a5a2cb3356"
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
| functions-args-1000-0 | 判定不能 | None | 0.0025705083000005405 |
| functions-args-1000-1 | 判定不能 | None | 0.0025508999999999562 |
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
| higher-0-300 | 判定不能 | None | 0.0029997041000001446 |
| higher-1-300 | 判定不能 | None | 0.003300900000000695 |
| classes-300 | 判定不能 | None | 0.004025354199998788 |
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
| interval-range-64 | 判定不能 | None | 0.0026318791999997873 |
| interval-range-256 | 判定不能 | None | 0.006855066600000726 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.0029219208000000664 |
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
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.0026652541999993675 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.002540566700000113 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.0025376459000000296 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0024876041000013063 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.002560383300000524 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.002454524999998853 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.0026278915999995434 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.002445395799999517 |
| order-string-candidates | 判定不能 | None | 0.00225740409999986 |
| order-string-all-ok | 判定不能 | None | 0.002487637500000517 |
| order-string-always-error | 判定不能 | None | 0.002467825000000801 |
| order-map-candidates | 判定不能 | None | 0.0023049791999994796 |
| order-map-all-ok | 判定不能 | None | 0.0025914208000003217 |
| order-map-always-error | 判定不能 | None | 0.0025502291999998762 |
| order-record-candidates | 判定不能 | None | 0.0020867209000002165 |
| order-record-all-ok | 判定不能 | None | 0.0022222083999992037 |
| order-record-always-error | 判定不能 | None | 0.0022110291999993593 |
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
| runtime-list-short | 判定不能 | None | 0.003118266599999231 |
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
    "verify": 1.747132250000007,
    "cli": 4.06520662299998,
    "warmup": 0.4840151259999459,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.3029474169999986,
    "cli": 9.946468204999945,
    "warmup": 1.2444549959999733,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8550709170000061,
    "cli": 6.101475167999965,
    "warmup": 0.8643762880000168,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.2563947910000053,
    "cli": 2.384329959000013,
    "warmup": 0.24716195699997456,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.08980333299999188,
    "cli": 0.20514624999999853,
    "warmup": 0.021890457999987234,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.02503012500000068,
    "cli": 0.22800225000000296,
    "warmup": 0.024091625000011163,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010414166000003888,
    "cli": 0.1723203749999982,
    "warmup": 0.009878333000003181,
    "probe_warmup": 0.010700208000002931,
    "rss": 0,
    "stages": 0.04578620800003819,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.03060445900000275,
    "cli": 0.2554107920000064,
    "warmup": 0.025044417000003705,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.12778625199999283
  },
  "runtime": {
    "verify": 0.28338037500000723,
    "cli": 2.2128924170000204,
    "warmup": 0.27518595899996967,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
