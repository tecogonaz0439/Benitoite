# 版どうしの性能比較

候補: `a7fccee474d26abc456f14834c60c52b2c39f4ad`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014641 | 0.000355 |
| functions-main-0-0 | after | 0.015176 | 0.000424 |
| functions-main-0-1 | before | 0.014355 | 0.000386 |
| functions-main-0-1 | after | 0.014908 | 0.000254 |
| functions-main-64-0 | before | 0.014191 | 0.000454 |
| functions-main-64-0 | after | 0.015057 | 0.000130 |
| functions-main-256-0 | before | 0.016482 | 0.000503 |
| functions-main-256-0 | after | 0.016722 | 0.000767 |
| functions-main-1000-0 | before | 0.021678 | 0.000570 |
| functions-main-1000-0 | after | 0.023687 | 0.000717 |
| functions-main-1000-1 | before | 0.022529 | 0.000591 |
| functions-main-1000-1 | after | 0.024237 | 0.000691 |
| functions-args-0-0 | before | 0.014225 | 0.000546 |
| functions-args-0-0 | after | 0.014590 | 0.000327 |
| functions-args-0-1 | before | 0.014089 | 0.000548 |
| functions-args-0-1 | after | 0.014760 | 0.000245 |
| functions-args-1000-0 | before | 0.029270 | 0.001168 |
| functions-args-1000-0 | after | 0.033231 | 0.001161 |
| functions-args-1000-1 | before | 0.029474 | 0.000718 |
| functions-args-1000-1 | after | 0.032221 | 0.000719 |
| functions-modules-0-0 | before | 0.014272 | 0.000336 |
| functions-modules-0-0 | after | 0.014840 | 0.000266 |
| functions-modules-0-1 | before | 0.014223 | 0.000311 |
| functions-modules-0-1 | after | 0.014899 | 0.000296 |
| functions-modules-1000-0 | before | 0.023011 | 0.000453 |
| functions-modules-1000-0 | after | 0.024855 | 0.000373 |
| functions-modules-1000-1 | before | 0.022436 | 0.000533 |
| functions-modules-1000-1 | after | 0.024210 | 0.000642 |
| existing-fib | before | 0.014651 | 0.000402 |
| existing-fib | after | 0.015531 | 0.000158 |
| existing-loop | before | 0.015140 | 0.000454 |
| existing-loop | after | 0.016013 | 0.000827 |
| existing-string | before | 0.014754 | 0.000456 |
| existing-string | after | 0.015041 | 0.000301 |
| higher-0-0 | before | 0.013817 | 0.000599 |
| higher-0-0 | after | 0.014410 | 0.000433 |
| higher-1-0 | before | 0.015172 | 0.000426 |
| higher-1-0 | after | 0.015958 | 0.000030 |
| classes-0 | before | 0.020861 | 0.000411 |
| classes-0 | after | 0.021604 | 0.000280 |
| higher-0-300 | before | 0.031090 | 0.001061 |
| higher-0-300 | after | 0.033356 | 0.000423 |
| higher-1-300 | before | 0.034103 | 0.000775 |
| higher-1-300 | after | 0.037958 | 0.001397 |
| classes-300 | before | 0.042518 | 0.001295 |
| classes-300 | after | 0.044949 | 0.001371 |
| depth-0-8 | before | 0.015807 | 0.000387 |
| depth-0-8 | after | 0.017000 | 0.000633 |
| depth-1-8 | before | 0.016481 | 0.000218 |
| depth-1-8 | after | 0.016941 | 0.000472 |
| f1-nofail-call | before | 0.015266 | 0.000283 |
| f1-nofail-call | after | 0.016438 | 0.003485 |
| f1-join-effects | before | 0.015061 | 0.000540 |
| f1-join-effects | after | 0.015658 | 0.000357 |
| control-16.3 | before | 0.014167 | 0.000410 |
| control-16.3 | after | 0.014881 | 0.000193 |
| interval-bind-64 | before | 0.014449 | 0.000424 |
| interval-bind-64 | after | 0.014849 | 0.000404 |
| interval-bind-256 | before | 0.014885 | 0.000214 |
| interval-bind-256 | after | 0.015723 | 0.000597 |
| interval-add-64 | before | 0.014716 | 0.000272 |
| interval-add-64 | after | 0.015381 | 0.000270 |
| interval-add-256 | before | 0.016407 | 0.000525 |
| interval-add-256 | after | 0.017320 | 0.000401 |
| interval-flow-64 | before | 0.015217 | 0.000563 |
| interval-flow-64 | after | 0.016103 | 0.000386 |
| interval-flow-256 | before | 0.017872 | 0.000302 |
| interval-flow-256 | after | 0.020001 | 0.000411 |
| interval-range-0 | before | 0.021568 | 0.000690 |
| interval-range-0 | after | 0.022651 | 0.000341 |
| interval-range-64 | before | 0.026247 | 0.001014 |
| interval-range-64 | after | 0.028279 | 0.000874 |
| interval-range-256 | before | 0.040811 | 0.000853 |
| interval-range-256 | after | 0.044295 | 0.001492 |
| interval-http-0 | before | 0.023123 | 0.000716 |
| interval-http-0 | after | 0.023648 | 0.000300 |
| interval-http-64 | before | 0.025571 | 0.001234 |
| interval-http-64 | after | 0.027840 | 0.000559 |
| interval-http-256 | before | 0.035586 | 0.000604 |
| interval-http-256 | after | 0.038210 | 0.001239 |
| interval-width-Integer8-64 | before | 0.015620 | 0.000697 |
| interval-width-Integer8-64 | after | 0.016585 | 0.000608 |
| interval-width-Integer8-256 | before | 0.018398 | 0.000572 |
| interval-width-Integer8-256 | after | 0.021128 | 0.000677 |
| interval-width-Integer16-64 | before | 0.014871 | 0.000723 |
| interval-width-Integer16-64 | after | 0.015922 | 0.000486 |
| interval-width-Integer16-256 | before | 0.018388 | 0.000465 |
| interval-width-Integer16-256 | after | 0.021177 | 0.000310 |
| interval-width-Integer32-64 | before | 0.014664 | 0.000739 |
| interval-width-Integer32-64 | after | 0.016063 | 0.000438 |
| interval-width-Integer32-256 | before | 0.018663 | 0.000571 |
| interval-width-Integer32-256 | after | 0.021125 | 0.000819 |
| interval-width-Integer64-64 | before | 0.014732 | 0.000401 |
| interval-width-Integer64-64 | after | 0.015506 | 0.000566 |
| interval-width-Integer64-256 | before | 0.018667 | 0.000425 |
| interval-width-Integer64-256 | after | 0.021450 | 0.000384 |
| interval-width-UnsignedInteger16-64 | before | 0.014477 | 0.000488 |
| interval-width-UnsignedInteger16-64 | after | 0.016163 | 0.001014 |
| interval-width-UnsignedInteger16-256 | before | 0.017678 | 0.000167 |
| interval-width-UnsignedInteger16-256 | after | 0.019751 | 0.000399 |
| interval-width-UnsignedInteger32-64 | before | 0.015004 | 0.000239 |
| interval-width-UnsignedInteger32-64 | after | 0.016153 | 0.000450 |
| interval-width-UnsignedInteger32-256 | before | 0.017473 | 0.000486 |
| interval-width-UnsignedInteger32-256 | after | 0.019766 | 0.000334 |
| interval-width-UnsignedInteger64-64 | before | 0.015080 | 0.000404 |
| interval-width-UnsignedInteger64-64 | after | 0.016069 | 0.000183 |
| interval-width-UnsignedInteger64-256 | before | 0.017960 | 0.000158 |
| interval-width-UnsignedInteger64-256 | after | 0.020278 | 0.000463 |
| property-seven-24-20-1000-all-ok | before | 0.042816 | 0.000291 |
| property-seven-24-20-1000-all-ok | after | 0.045600 | 0.000539 |
| property-seven-24-20-1000-always-error | before | 0.041475 | 0.001049 |
| property-seven-24-20-1000-always-error | after | 0.044220 | 0.001366 |
| property-distinct-24-20-1000-all-ok | before | 0.041509 | 0.000842 |
| property-distinct-24-20-1000-all-ok | after | 0.044036 | 0.000870 |
| property-distinct-24-20-1000-always-error | before | 0.042281 | 0.001156 |
| property-distinct-24-20-1000-always-error | after | 0.043755 | 0.000609 |
| property-zero-24-20-1000-all-ok | before | 0.041933 | 0.000463 |
| property-zero-24-20-1000-all-ok | after | 0.045137 | 0.000962 |
| property-zero-24-20-1000-always-error | before | 0.040252 | 0.000726 |
| property-zero-24-20-1000-always-error | after | 0.043352 | 0.000773 |
| property-max-24-20-1000-all-ok | before | 0.042136 | 0.000698 |
| property-max-24-20-1000-all-ok | after | 0.045412 | 0.000509 |
| property-max-24-20-1000-always-error | before | 0.041156 | 0.001427 |
| property-max-24-20-1000-always-error | after | 0.044062 | 0.001340 |
| order-string-candidates | before | 0.041067 | 0.001106 |
| order-string-candidates | after | 0.043166 | 0.000553 |
| order-string-all-ok | before | 0.041236 | 0.000605 |
| order-string-all-ok | after | 0.044109 | 0.000527 |
| order-string-always-error | before | 0.040084 | 0.000548 |
| order-string-always-error | after | 0.043491 | 0.000454 |
| order-map-candidates | before | 0.041131 | 0.001180 |
| order-map-candidates | after | 0.043758 | 0.000435 |
| order-map-all-ok | before | 0.041208 | 0.000723 |
| order-map-all-ok | after | 0.043294 | 0.000883 |
| order-map-always-error | before | 0.040380 | 0.000652 |
| order-map-always-error | after | 0.043386 | 0.001163 |
| order-record-candidates | before | 0.040744 | 0.000801 |
| order-record-candidates | after | 0.044129 | 0.001196 |
| order-record-all-ok | before | 0.041019 | 0.001091 |
| order-record-all-ok | after | 0.044421 | 0.001564 |
| order-record-always-error | before | 0.041343 | 0.000636 |
| order-record-always-error | after | 0.043888 | 0.000460 |
| build-string-builder-8-0 | before | 0.016625 | 0.000411 |
| build-string-builder-8-0 | after | 0.017345 | 0.000145 |
| build-string-builder-all-8-0 | before | 0.016837 | 0.000228 |
| build-string-builder-all-8-0 | after | 0.017945 | 0.000389 |
| build-string-concatenate-8-0 | before | 0.016446 | 0.000467 |
| build-string-concatenate-8-0 | after | 0.017469 | 0.000286 |
| build-string-join-8-0 | before | 0.016717 | 0.000238 |
| build-string-join-8-0 | after | 0.017598 | 0.000289 |
| build-list-builder-8-0 | before | 0.016867 | 0.000495 |
| build-list-builder-8-0 | after | 0.017792 | 0.000196 |
| build-list-builder-all-8-0 | before | 0.016596 | 0.000230 |
| build-list-builder-all-8-0 | after | 0.017610 | 0.000318 |
| build-list-concatenate-8-0 | before | 0.016841 | 0.000234 |
| build-list-concatenate-8-0 | after | 0.017860 | 0.000422 |
| build-list-fold-8-0 | before | 0.016859 | 0.000313 |
| build-list-fold-8-0 | after | 0.017895 | 0.000381 |
| build-bytes-builder-8-0 | before | 0.016738 | 0.000524 |
| build-bytes-builder-8-0 | after | 0.017641 | 0.000396 |
| build-bytes-builder-all-8-0 | before | 0.017192 | 0.000493 |
| build-bytes-builder-all-8-0 | after | 0.018613 | 0.000870 |
| build-bytes-concatenate-8-0 | before | 0.017330 | 0.000326 |
| build-bytes-concatenate-8-0 | after | 0.018020 | 0.000272 |
| patterns-integer-100 | before | 0.015209 | 0.000611 |
| patterns-integer-100 | after | 0.015848 | 0.000464 |
| codegen-let-100 | before | 0.018155 | 0.000462 |
| codegen-let-100 | after | 0.018998 | 0.000481 |
| bridge-shared-8 | before | 0.005001 | 0.000200 |
| bridge-shared-8 | after | 0.005072 | 0.000515 |
| external-tests-normal-1 | before | 0.018814 | 0.000314 |
| external-tests-normal-1 | after | 0.020088 | 0.000537 |
| runtime-fib-short | before | 0.018828 | 0.000389 |
| runtime-fib-short | after | 0.019728 | 0.000362 |
| runtime-loop-short | before | 0.023877 | 0.000180 |
| runtime-loop-short | after | 0.025031 | 0.000175 |
| runtime-list-short | before | 0.029895 | 0.000301 |
| runtime-list-short | after | 0.030760 | 0.000520 |
| runtime-tree-short | before | 0.019409 | 0.000470 |
| runtime-tree-short | after | 0.019823 | 0.000281 |
| runtime-eval-short | before | 0.023114 | 0.000222 |
| runtime-eval-short | after | 0.024093 | 0.000274 |
| runtime-string-short | before | 0.017974 | 0.000496 |
| runtime-string-short | after | 0.018793 | 0.000292 |
| runtime-println-short | before | 0.017944 | 0.000520 |
| runtime-println-short | after | 0.019059 | 0.000414 |
| runtime-lines-short | before | 0.018982 | 0.000288 |
| runtime-lines-short | after | 0.019833 | 0.000382 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.3125e-05 | 1.001e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.625e-06 | 4.59e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.7e-05 | 7.09e-07 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.6041e-05 | 2.916e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 4.042e-06 | 8.4e-08 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.9416e-05 | 2.584e-06 |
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
    "after": "a7fccee474d26abc456f14834c60c52b2c39f4ad"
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
| functions-main-64-0 | 達成 | 0.0008664160000080301 | 0.002 |
| functions-main-256-0 | 判定不能 | None | 0.002 |
| functions-main-1000-0 | 達成 | 0.002008750000001669 | 0.0021677958000012156 |
| functions-main-1000-1 | 達成 | 0.001708042000018395 | 0.002252924999999095 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 退行の疑い | 0.003961625999991725 | 0.002926958300000138 |
| functions-args-1000-1 | 達成 | 0.002747041000006334 | 0.0029473666999990655 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 達成 | 0.0006756249999853026 | 0.002 |
| functions-modules-1000-0 | 達成 | 0.0018447089999966693 | 0.002301058300000136 |
| functions-modules-1000-1 | 達成 | 0.0017732089999924483 | 0.002243645800000138 |
| existing-fib | 達成 | 0.0008800840000020571 | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 達成 | 0.0007862089999974842 | 0.002 |
| classes-0 | 達成 | 0.0007437499999980446 | 0.002086070800000073 |
| higher-0-300 | 達成 | 0.002266500000004612 | 0.003108999999999185 |
| higher-1-300 | 退行の疑い | 0.003855541000007179 | 0.0034102708999995458 |
| classes-300 | 判定不能 | None | 0.004251825000000054 |
| depth-0-8 | 達成 | 0.0011933760000033544 | 0.002 |
| depth-1-8 | 判定不能 | None | 0.002 |
| f1-nofail-call | 判定不能 | None | 0.002 |
| f1-join-effects | 判定不能 | None | 0.002 |
| control-16.3 | 達成 | 0.0007135410000103093 | 0.002 |
| interval-bind-64 | 判定不能 | None | 0.002 |
| interval-bind-256 | 達成 | 0.0008377080000059323 | 0.002 |
| interval-add-64 | 達成 | 0.0006655410000036 | 0.002 |
| interval-add-256 | 判定不能 | None | 0.002 |
| interval-flow-64 | 判定不能 | None | 0.002 |
| interval-flow-256 | 退行の疑い | 0.002129166999992549 | 0.002 |
| interval-range-0 | 達成 | 0.0010833329999968555 | 0.00215680419999984 |
| interval-range-64 | 達成 | 0.002032498999994914 | 0.0026246792000009125 |
| interval-range-256 | 達成 | 0.0034837510000045313 | 0.004081120799999382 |
| interval-http-0 | 判定不能 | None | 0.0023123333000000914 |
| interval-http-64 | 達成 | 0.002268833000002246 | 0.0025571499999998085 |
| interval-http-256 | 達成 | 0.0026246670000062977 | 0.003558574999999564 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 退行の疑い | 0.0027302080000026763 | 0.002 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 退行の疑い | 0.002789083999999775 | 0.002 |
| interval-width-Integer32-64 | 達成 | 0.00139824999999405 | 0.002 |
| interval-width-Integer32-256 | 退行の疑い | 0.002462542000003509 | 0.002 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 退行の疑い | 0.0027834579999961306 | 0.002 |
| interval-width-UnsignedInteger16-64 | 達成 | 0.001685957999995935 | 0.002 |
| interval-width-UnsignedInteger16-256 | 退行の疑い | 0.0020725840000039852 | 0.002 |
| interval-width-UnsignedInteger32-64 | 達成 | 0.0011485420000099111 | 0.002 |
| interval-width-UnsignedInteger32-256 | 退行の疑い | 0.0022927089999882355 | 0.002 |
| interval-width-UnsignedInteger64-64 | 達成 | 0.0009894169999995484 | 0.002 |
| interval-width-UnsignedInteger64-256 | 退行の疑い | 0.0023175409999964813 | 0.002 |
| property-seven-24-20-1000-all-ok | 達成 | 0.002783917000002134 | 0.004281616699999802 |
| property-seven-24-20-1000-always-error | 達成 | 0.002744874999990543 | 0.004147491700000216 |
| property-distinct-24-20-1000-all-ok | 達成 | 0.0025264169999985597 | 0.004150912500000459 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0042280667 |
| property-zero-24-20-1000-all-ok | 達成 | 0.0032038339999900245 | 0.004193287500000054 |
| property-zero-24-20-1000-always-error | 達成 | 0.003099874999989538 | 0.004025191700000619 |
| property-max-24-20-1000-all-ok | 達成 | 0.0032759999999854017 | 0.00421355840000075 |
| property-max-24-20-1000-always-error | 達成 | 0.00290620899998828 | 0.004115600000000086 |
| order-string-candidates | 達成 | 0.0020986670000127106 | 0.004106699999999819 |
| order-string-all-ok | 達成 | 0.0028732079999969073 | 0.004123587499999815 |
| order-string-always-error | 達成 | 0.0034064999999969814 | 0.0040084457999995495 |
| order-map-candidates | 達成 | 0.002626625999994303 | 0.004113104099999987 |
| order-map-all-ok | 達成 | 0.0020858329999811076 | 0.004120812500001137 |
| order-map-always-error | 達成 | 0.0030059580000028063 | 0.0040380042000009555 |
| order-record-candidates | 達成 | 0.0033856249999928423 | 0.004074358300000825 |
| order-record-all-ok | 達成 | 0.003402084000001082 | 0.004101920799999448 |
| order-record-always-error | 達成 | 0.002545249999997168 | 0.004134320800000069 |
| build-string-builder-8-0 | 達成 | 0.0007197510000054308 | 0.002 |
| build-string-builder-all-8-0 | 達成 | 0.0011083320000011554 | 0.002 |
| build-string-concatenate-8-0 | 達成 | 0.0010235409999950207 | 0.002 |
| build-string-join-8-0 | 達成 | 0.0008807910000001584 | 0.002 |
| build-list-builder-8-0 | 達成 | 0.0009249999999951797 | 0.002 |
| build-list-builder-all-8-0 | 達成 | 0.0010144170000074837 | 0.002 |
| build-list-concatenate-8-0 | 達成 | 0.0010197080000011738 | 0.002 |
| build-list-fold-8-0 | 達成 | 0.0010362919999948872 | 0.002 |
| build-bytes-builder-8-0 | 判定不能 | None | 0.002 |
| build-bytes-builder-all-8-0 | 達成 | 0.001421206999992819 | 0.002 |
| build-bytes-concatenate-8-0 | 達成 | 0.0006897910000134289 | 0.002 |
| runtime-fib-short | 達成 | 0.0009003330000041387 | 0.002 |
| runtime-loop-short | 達成 | 0.001153874999999971 | 0.0023877374999997873 |
| runtime-list-short | 達成 | 0.0008640839999998207 | 0.00298954579999986 |
| runtime-tree-short | 判定不能 | None | 0.002 |
| runtime-eval-short | 達成 | 0.0009790409999936855 | 0.002311383400000011 |
| runtime-string-short | 達成 | 0.0008190420000033782 | 0.002 |
| runtime-println-short | 達成 | 0.0011149160000343272 | 0.002 |
| runtime-lines-short | 達成 | 0.0008511670000075355 | 0.002 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.002 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 達成 | 0.0012735829999996895 | 0.002 |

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
    "verify": 1.8162565409999871,
    "cli": 5.6921850830000125,
    "warmup": 0.6470650770000077,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.2524935,
    "cli": 13.063163337999995,
    "warmup": 1.5392476710000835,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.4736150419999916,
    "cli": 10.213294210000058,
    "warmup": 1.469021208999962,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.39594837500000324,
    "cli": 3.7699566670000166,
    "warmup": 0.3831848339999624,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.10705687499999783,
    "cli": 0.29693583300002047,
    "warmup": 0.031108040999981768,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03837620799998831,
    "cli": 0.357617375000018,
    "warmup": 0.0371472510000217,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010712167000008321,
    "cli": 0.2127335420000236,
    "warmup": 0.00980829200003086,
    "probe_warmup": 0.009074749999996357,
    "rss": 0,
    "stages": 0.04138854000001402,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.045447499999994534,
    "cli": 0.36721233299999767,
    "warmup": 0.038947332999981654,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.19580425199998786
  },
  "runtime": {
    "verify": 0.36155137499999057,
    "cli": 3.10227612500006,
    "warmup": 0.34936470799996755,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
