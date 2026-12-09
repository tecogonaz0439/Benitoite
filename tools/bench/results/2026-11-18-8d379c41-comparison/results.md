# 版どうしの性能比較

候補: `8d379c416d3eedfefeb738cc7fc2849abed9f0d5`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.015450 | 0.000151 |
| functions-main-0-0 | after | 0.015543 | 0.000377 |
| functions-main-0-1 | before | 0.015552 | 0.000752 |
| functions-main-0-1 | after | 0.016230 | 0.009120 |
| functions-main-64-0 | before | 0.015774 | 0.000383 |
| functions-main-64-0 | after | 0.015921 | 0.000539 |
| functions-main-256-0 | before | 0.017270 | 0.000341 |
| functions-main-256-0 | after | 0.017325 | 0.000837 |
| functions-main-1000-0 | before | 0.023632 | 0.000678 |
| functions-main-1000-0 | after | 0.023583 | 0.000179 |
| functions-main-1000-1 | before | 0.023526 | 0.000280 |
| functions-main-1000-1 | after | 0.023522 | 0.000487 |
| functions-args-0-0 | before | 0.015040 | 0.000373 |
| functions-args-0-0 | after | 0.015301 | 0.000430 |
| functions-args-0-1 | before | 0.015105 | 0.000574 |
| functions-args-0-1 | after | 0.014947 | 0.000229 |
| functions-args-1000-0 | before | 0.032253 | 0.000181 |
| functions-args-1000-0 | after | 0.032156 | 0.000386 |
| functions-args-1000-1 | before | 0.031712 | 0.000906 |
| functions-args-1000-1 | after | 0.031984 | 0.000884 |
| functions-modules-0-0 | before | 0.015161 | 0.000234 |
| functions-modules-0-0 | after | 0.015199 | 0.000180 |
| functions-modules-0-1 | before | 0.015043 | 0.000224 |
| functions-modules-0-1 | after | 0.014936 | 0.000163 |
| functions-modules-1000-0 | before | 0.024603 | 0.000480 |
| functions-modules-1000-0 | after | 0.024326 | 0.000666 |
| functions-modules-1000-1 | before | 0.024438 | 0.007401 |
| functions-modules-1000-1 | after | 0.024365 | 0.008564 |
| existing-fib | before | 0.015925 | 0.000390 |
| existing-fib | after | 0.017430 | 0.000401 |
| existing-loop | before | 0.016093 | 0.000259 |
| existing-loop | after | 0.017185 | 0.000461 |
| existing-string | before | 0.016346 | 0.000295 |
| existing-string | after | 0.017463 | 0.000340 |
| higher-0-0 | before | 0.014845 | 0.000294 |
| higher-0-0 | after | 0.014822 | 0.000200 |
| higher-1-0 | before | 0.016196 | 0.000248 |
| higher-1-0 | after | 0.016013 | 0.000687 |
| classes-0 | before | 0.022301 | 0.000487 |
| classes-0 | after | 0.024226 | 0.000415 |
| higher-0-300 | before | 0.036761 | 0.000755 |
| higher-0-300 | after | 0.035815 | 0.001274 |
| higher-1-300 | before | 0.038962 | 0.000703 |
| higher-1-300 | after | 0.039722 | 0.001000 |
| classes-300 | before | 0.048439 | 0.001187 |
| classes-300 | after | 0.050698 | 0.000903 |
| depth-0-8 | before | 0.017007 | 0.000291 |
| depth-0-8 | after | 0.016818 | 0.000408 |
| depth-1-8 | before | 0.016730 | 0.000322 |
| depth-1-8 | after | 0.016895 | 0.000301 |
| f1-nofail-call | before | 0.016292 | 0.000252 |
| f1-nofail-call | after | 0.016681 | 0.000367 |
| f1-join-effects | before | 0.015843 | 0.000352 |
| f1-join-effects | after | 0.016123 | 0.000750 |
| control-16.3 | before | 0.015070 | 0.000103 |
| control-16.3 | after | 0.014929 | 0.000158 |
| interval-bind-64 | before | 0.015166 | 0.000152 |
| interval-bind-64 | after | 0.015034 | 0.000400 |
| interval-bind-256 | before | 0.015728 | 0.000156 |
| interval-bind-256 | after | 0.015644 | 0.000525 |
| interval-add-64 | before | 0.015249 | 0.000474 |
| interval-add-64 | after | 0.015234 | 0.000322 |
| interval-add-256 | before | 0.017353 | 0.000441 |
| interval-add-256 | after | 0.017303 | 0.000278 |
| interval-flow-64 | before | 0.016383 | 0.000213 |
| interval-flow-64 | after | 0.016521 | 0.000237 |
| interval-flow-256 | before | 0.020991 | 0.000432 |
| interval-flow-256 | after | 0.021022 | 0.000204 |
| interval-range-0 | before | 0.022729 | 0.000142 |
| interval-range-0 | after | 0.024892 | 0.000251 |
| interval-range-64 | before | 0.029277 | 0.000997 |
| interval-range-64 | after | 0.031529 | 0.000262 |
| interval-range-256 | before | 0.050492 | 0.000815 |
| interval-range-256 | after | 0.053684 | 0.001980 |
| interval-http-0 | before | 0.023280 | 0.000326 |
| interval-http-0 | after | 0.025249 | 0.000558 |
| interval-http-64 | before | 0.029366 | 0.000692 |
| interval-http-64 | after | 0.031809 | 0.000543 |
| interval-http-256 | before | 0.045099 | 0.001018 |
| interval-http-256 | after | 0.048527 | 0.000921 |
| interval-width-Integer8-64 | before | 0.016685 | 0.000323 |
| interval-width-Integer8-64 | after | 0.016631 | 0.000250 |
| interval-width-Integer8-256 | before | 0.021403 | 0.000307 |
| interval-width-Integer8-256 | after | 0.021342 | 0.000551 |
| interval-width-Integer16-64 | before | 0.016577 | 0.000160 |
| interval-width-Integer16-64 | after | 0.016570 | 0.000222 |
| interval-width-Integer16-256 | before | 0.021566 | 0.000505 |
| interval-width-Integer16-256 | after | 0.021900 | 0.000396 |
| interval-width-Integer32-64 | before | 0.016513 | 0.000324 |
| interval-width-Integer32-64 | after | 0.016635 | 0.000303 |
| interval-width-Integer32-256 | before | 0.021711 | 0.000240 |
| interval-width-Integer32-256 | after | 0.021941 | 0.000670 |
| interval-width-Integer64-64 | before | 0.016859 | 0.000360 |
| interval-width-Integer64-64 | after | 0.016708 | 0.000208 |
| interval-width-Integer64-256 | before | 0.022311 | 0.001019 |
| interval-width-Integer64-256 | after | 0.021702 | 0.000244 |
| interval-width-UnsignedInteger16-64 | before | 0.016629 | 0.000861 |
| interval-width-UnsignedInteger16-64 | after | 0.016803 | 0.000516 |
| interval-width-UnsignedInteger16-256 | before | 0.021398 | 0.000202 |
| interval-width-UnsignedInteger16-256 | after | 0.021182 | 0.000223 |
| interval-width-UnsignedInteger32-64 | before | 0.016343 | 0.000206 |
| interval-width-UnsignedInteger32-64 | after | 0.016442 | 0.000568 |
| interval-width-UnsignedInteger32-256 | before | 0.021138 | 0.000458 |
| interval-width-UnsignedInteger32-256 | after | 0.020936 | 0.000361 |
| interval-width-UnsignedInteger64-64 | before | 0.016472 | 0.000170 |
| interval-width-UnsignedInteger64-64 | after | 0.016363 | 0.000303 |
| interval-width-UnsignedInteger64-256 | before | 0.020901 | 0.000101 |
| interval-width-UnsignedInteger64-256 | after | 0.021241 | 0.000404 |
| property-seven-24-20-1000-all-ok | before | 0.045579 | 0.000842 |
| property-seven-24-20-1000-all-ok | after | 0.050772 | 0.001121 |
| property-seven-24-20-1000-always-error | before | 0.044092 | 0.000463 |
| property-seven-24-20-1000-always-error | after | 0.048989 | 0.000749 |
| property-distinct-24-20-1000-all-ok | before | 0.045418 | 0.000438 |
| property-distinct-24-20-1000-all-ok | after | 0.050467 | 0.000744 |
| property-distinct-24-20-1000-always-error | before | 0.045110 | 0.001333 |
| property-distinct-24-20-1000-always-error | after | 0.049112 | 0.000419 |
| property-zero-24-20-1000-all-ok | before | 0.045412 | 0.001265 |
| property-zero-24-20-1000-all-ok | after | 0.050416 | 0.000396 |
| property-zero-24-20-1000-always-error | before | 0.043717 | 0.000616 |
| property-zero-24-20-1000-always-error | after | 0.048929 | 0.000385 |
| property-max-24-20-1000-all-ok | before | 0.044816 | 0.001009 |
| property-max-24-20-1000-all-ok | after | 0.050382 | 0.000783 |
| property-max-24-20-1000-always-error | before | 0.044449 | 0.000759 |
| property-max-24-20-1000-always-error | after | 0.049832 | 0.001118 |
| order-string-candidates | before | 0.043697 | 0.000551 |
| order-string-candidates | after | 0.049199 | 0.001332 |
| order-string-all-ok | before | 0.044247 | 0.001246 |
| order-string-all-ok | after | 0.049742 | 0.001058 |
| order-string-always-error | before | 0.043757 | 0.000581 |
| order-string-always-error | after | 0.048191 | 0.001227 |
| order-map-candidates | before | 0.043876 | 0.000589 |
| order-map-candidates | after | 0.048794 | 0.001454 |
| order-map-all-ok | before | 0.044060 | 0.000733 |
| order-map-all-ok | after | 0.050189 | 0.000880 |
| order-map-always-error | before | 0.043753 | 0.000371 |
| order-map-always-error | after | 0.048377 | 0.001197 |
| order-record-candidates | before | 0.043717 | 0.000445 |
| order-record-candidates | after | 0.048589 | 0.000770 |
| order-record-all-ok | before | 0.044862 | 0.000546 |
| order-record-all-ok | after | 0.050580 | 0.000817 |
| order-record-always-error | before | 0.044361 | 0.000351 |
| order-record-always-error | after | 0.050025 | 0.000848 |
| build-string-builder-8-0 | before | 0.017830 | 0.000497 |
| build-string-builder-8-0 | after | 0.017910 | 0.000555 |
| build-string-builder-all-8-0 | before | 0.017692 | 0.000431 |
| build-string-builder-all-8-0 | after | 0.017939 | 0.000175 |
| build-string-concatenate-8-0 | before | 0.017430 | 0.000184 |
| build-string-concatenate-8-0 | after | 0.017673 | 0.000598 |
| build-string-join-8-0 | before | 0.017710 | 0.000321 |
| build-string-join-8-0 | after | 0.017909 | 0.000275 |
| build-list-builder-8-0 | before | 0.017647 | 0.000311 |
| build-list-builder-8-0 | after | 0.018012 | 0.000330 |
| build-list-builder-all-8-0 | before | 0.017688 | 0.000429 |
| build-list-builder-all-8-0 | after | 0.018363 | 0.000351 |
| build-list-concatenate-8-0 | before | 0.018096 | 0.000241 |
| build-list-concatenate-8-0 | after | 0.018474 | 0.000273 |
| build-list-fold-8-0 | before | 0.017921 | 0.000403 |
| build-list-fold-8-0 | after | 0.018591 | 0.001295 |
| build-bytes-builder-8-0 | before | 0.017916 | 0.000255 |
| build-bytes-builder-8-0 | after | 0.017931 | 0.000223 |
| build-bytes-builder-all-8-0 | before | 0.017955 | 0.000271 |
| build-bytes-builder-all-8-0 | after | 0.017866 | 0.000310 |
| build-bytes-concatenate-8-0 | before | 0.018225 | 0.000386 |
| build-bytes-concatenate-8-0 | after | 0.018487 | 0.000447 |
| patterns-integer-100 | before | 0.015834 | 0.000331 |
| patterns-integer-100 | after | 0.015827 | 0.000155 |
| codegen-let-100 | before | 0.018955 | 0.000945 |
| codegen-let-100 | after | 0.019203 | 0.000370 |
| bridge-shared-8 | before | 0.004891 | 0.000525 |
| external-tests-normal-1 | before | 0.019595 | 0.000291 |
| external-tests-normal-1 | after | 0.019705 | 0.000337 |
| runtime-fib-short | before | 0.020336 | 0.000286 |
| runtime-fib-short | after | 0.022735 | 0.000264 |
| runtime-loop-short | before | 0.025834 | 0.000342 |
| runtime-loop-short | after | 0.027978 | 0.000393 |
| runtime-list-short | before | 0.031889 | 0.000223 |
| runtime-list-short | after | 0.034915 | 0.000326 |
| runtime-tree-short | before | 0.020678 | 0.000218 |
| runtime-tree-short | after | 0.023031 | 0.000123 |
| runtime-eval-short | before | 0.024973 | 0.000514 |
| runtime-eval-short | after | 0.027941 | 0.000795 |
| runtime-string-short | before | 0.019303 | 0.000317 |
| runtime-string-short | after | 0.021394 | 0.000492 |
| runtime-println-short | before | 0.019425 | 0.000293 |
| runtime-println-short | after | 0.022287 | 0.000478 |
| runtime-lines-short | before | 0.020197 | 0.000613 |
| runtime-lines-short | after | 0.021282 | 0.000386 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.3792e-05 | 4.59e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.292e-06 | 6.25e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.7292e-05 | 1.125e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| runtime_compilations | count | external-tests-normal-1 | before | 5 | 1 | 0 |
| component_keys | count | external-tests-normal-1 | before | 5 | 1 | 0 |
| runtime_compilations | count | external-tests-normal-1 | after | 5 | 1 | 0 |
| component_keys | count | external-tests-normal-1 | after | 5 | 1 | 0 |

## 比較状態と機能

```json
{
  "commits": {
    "before": "46f3ff1ea104039c1a1cb777f94b91e864ab0f91",
    "after": "8d379c416d3eedfefeb738cc7fc2849abed9f0d5"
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
      "timing_probe": false
    }
  },
  "skipped": [
    {
      "case": "bridge-shared-8",
      "state": "after",
      "reason": "missing features: timing_probe"
    }
  ],
  "unavailable_probes": {
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite/target/bench/builds/8d379c416d3eedfefeb738cc7fc2849abed9f0d5-default/build.log"
  }
}
```

## 目標

| 目標 | 判定 | 値 | 上限 |
|---|---|---:|---:|
| functions-main-0-0 | 判定不能 | None | 0.002 |
| functions-main-0-1 | 判定不能 | None | 0.002 |
| functions-main-64-0 | 判定不能 | None | 0.002 |
| functions-main-256-0 | 判定不能 | None | 0.002 |
| functions-main-1000-0 | 判定不能 | None | 0.002363183299999605 |
| functions-main-1000-1 | 判定不能 | None | 0.0023526458999995727 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0032252708000001466 |
| functions-args-1000-1 | 判定不能 | None | 0.0031711999999998854 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.0024603458000001413 |
| functions-modules-1000-1 | 判定不能 | None | 0.00244379170000002 |
| existing-fib | 達成 | 0.001504749000005745 | 0.002 |
| existing-loop | 達成 | 0.001092333999991979 | 0.002 |
| existing-string | 達成 | 0.0011172070000071699 | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 達成 | 0.0019242080000054784 | 0.002230129199999453 |
| higher-0-300 | 判定不能 | None | 0.0036760749999999124 |
| higher-1-300 | 判定不能 | None | 0.003896249999999668 |
| classes-300 | 達成 | 0.0022597500000074433 | 0.00484385839999959 |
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
| interval-flow-256 | 判定不能 | None | 0.002099070799999936 |
| interval-range-0 | 達成 | 0.0021628750000104446 | 0.002272891599999127 |
| interval-range-64 | 達成 | 0.0022521670000088534 | 0.0029277249999992705 |
| interval-range-256 | 達成 | 0.003191998999994894 | 0.005049216700000159 |
| interval-http-0 | 達成 | 0.0019692489999982854 | 0.002327954199999738 |
| interval-http-64 | 達成 | 0.0024436240000085263 | 0.0029365708999989693 |
| interval-http-256 | 達成 | 0.003427582999989909 | 0.004509916700000361 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002140275000000713 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.0021566292000002817 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.002171120799999926 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.00223109580000056 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002139787500000523 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002113845800001002 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.0020900542000006797 |
| property-seven-24-20-1000-all-ok | 退行の疑い | 0.005193625000003976 | 0.004557883299999332 |
| property-seven-24-20-1000-always-error | 退行の疑い | 0.004896666999997024 | 0.004409212500000592 |
| property-distinct-24-20-1000-all-ok | 退行の疑い | 0.0050497499999977435 | 0.004541774999999859 |
| property-distinct-24-20-1000-always-error | 達成 | 0.0040014999999868905 | 0.004511025000000757 |
| property-zero-24-20-1000-all-ok | 退行の疑い | 0.005003250000001458 | 0.004541237499999795 |
| property-zero-24-20-1000-always-error | 退行の疑い | 0.005211581999986947 | 0.004371695900000816 |
| property-max-24-20-1000-all-ok | 退行の疑い | 0.005565665999981206 | 0.004481637500001057 |
| property-max-24-20-1000-always-error | 退行の疑い | 0.00538279200000602 | 0.004444879199999719 |
| order-string-candidates | 退行の疑い | 0.005501916000000051 | 0.0043696709000002444 |
| order-string-all-ok | 退行の疑い | 0.005495042000006833 | 0.004424666699999591 |
| order-string-always-error | 退行の疑い | 0.004434541000009062 | 0.004375691699999607 |
| order-map-candidates | 退行の疑い | 0.004918666999998322 | 0.004387570800000163 |
| order-map-all-ok | 退行の疑い | 0.006128833000005329 | 0.004406004199999813 |
| order-map-always-error | 退行の疑い | 0.004624250000006214 | 0.004375316699999132 |
| order-record-candidates | 退行の疑い | 0.004871998999988136 | 0.004371683400000848 |
| order-record-all-ok | 退行の疑い | 0.005718833000003087 | 0.004486162500001001 |
| order-record-always-error | 退行の疑い | 0.005663792000007106 | 0.004436120799999799 |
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
| runtime-fib-short | 退行の疑い | 0.00239837500001272 | 0.0020336249999985513 |
| runtime-loop-short | 達成 | 0.002143708999994942 | 0.002583433300000593 |
| runtime-list-short | 達成 | 0.003026042000016105 | 0.003188933299998098 |
| runtime-tree-short | 退行の疑い | 0.002353124999984857 | 0.002067762500001891 |
| runtime-eval-short | 退行の疑い | 0.0029676249999965876 | 0.0024973125000002485 |
| runtime-string-short | 退行の疑い | 0.002091500000005908 | 0.002 |
| runtime-println-short | 退行の疑い | 0.002862457999981416 | 0.002 |
| runtime-lines-short | 達成 | 0.0010855419999700189 | 0.0020196958000013865 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.002 |
| bridge-shared-8 | 判定不能 | None | None |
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
    "verify": 1.0511989580000005,
    "cli": 6.061361708000021,
    "warmup": 0.6736818359999717,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 2.6164646670000025,
    "cli": 13.969688460000057,
    "warmup": 1.6979440019999714,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.6480450829999995,
    "cli": 11.065294957999981,
    "warmup": 1.6127407099999687,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.4235345830000057,
    "cli": 3.9055372479999733,
    "warmup": 0.39867066600007206,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.09445374999999956,
    "cli": 0.3023694999999975,
    "warmup": 0.031807874999969954,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.040968917000000715,
    "cli": 0.3698212920000117,
    "warmup": 0.037926833000000215,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.005673500000000331,
    "cli": 0.10840383300001122,
    "warmup": 0.004932292000006555,
    "probe_warmup": 0.0043295000000114214,
    "rss": 0,
    "stages": 0.020491375000005974,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.046939958999999476,
    "cli": 0.36983291699999654,
    "warmup": 0.038961750000026996,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.21560970799998813
  },
  "runtime": {
    "verify": 0.4070089579999916,
    "cli": 3.33999399999999,
    "warmup": 0.3879909569999711,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
