# 版どうしの性能比較

候補: `d8877f1d290588edbddf20cc6f7f631c656e7ede`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.010014 | 0.000174 |
| functions-main-0-0 | after | 0.009702 | 0.000221 |
| functions-main-0-1 | before | 0.010095 | 0.000643 |
| functions-main-0-1 | after | 0.009833 | 0.000182 |
| functions-main-64-0 | before | 0.010284 | 0.000177 |
| functions-main-64-0 | after | 0.010187 | 0.000182 |
| functions-main-256-0 | before | 0.011736 | 0.000171 |
| functions-main-256-0 | after | 0.011813 | 0.000250 |
| functions-main-1000-0 | before | 0.018314 | 0.000435 |
| functions-main-1000-0 | after | 0.018466 | 0.000363 |
| functions-main-1000-1 | before | 0.018223 | 0.000526 |
| functions-main-1000-1 | after | 0.018135 | 0.000364 |
| functions-args-0-0 | before | 0.009724 | 0.000215 |
| functions-args-0-0 | after | 0.009860 | 0.000283 |
| functions-args-0-1 | before | 0.009711 | 0.001085 |
| functions-args-0-1 | after | 0.009609 | 0.000256 |
| functions-args-1000-0 | before | 0.026151 | 0.000481 |
| functions-args-1000-0 | after | 0.025859 | 0.000672 |
| functions-args-1000-1 | before | 0.025885 | 0.000548 |
| functions-args-1000-1 | after | 0.026302 | 0.001312 |
| functions-modules-0-0 | before | 0.009607 | 0.000243 |
| functions-modules-0-0 | after | 0.009643 | 0.000104 |
| functions-modules-0-1 | before | 0.009700 | 0.000412 |
| functions-modules-0-1 | after | 0.009504 | 0.000097 |
| functions-modules-1000-0 | before | 0.018805 | 0.000638 |
| functions-modules-1000-0 | after | 0.018836 | 0.000445 |
| functions-modules-1000-1 | before | 0.019243 | 0.000266 |
| functions-modules-1000-1 | after | 0.019125 | 0.000619 |
| existing-fib | before | 0.011643 | 0.000443 |
| existing-fib | after | 0.011544 | 0.000160 |
| existing-loop | before | 0.011380 | 0.000217 |
| existing-loop | after | 0.011281 | 0.000173 |
| existing-string | before | 0.011880 | 0.000200 |
| existing-string | after | 0.011796 | 0.000645 |
| higher-0-0 | before | 0.009903 | 0.000520 |
| higher-0-0 | after | 0.010102 | 0.000375 |
| higher-1-0 | before | 0.010272 | 0.000490 |
| higher-1-0 | after | 0.010046 | 0.000756 |
| classes-0 | before | 0.012751 | 0.000398 |
| classes-0 | after | 0.012719 | 0.000275 |
| higher-0-300 | before | 0.030685 | 0.001036 |
| higher-0-300 | after | 0.032478 | 0.001100 |
| higher-1-300 | before | 0.032978 | 0.000406 |
| higher-1-300 | after | 0.032965 | 0.000805 |
| classes-300 | before | 0.040698 | 0.001246 |
| classes-300 | after | 0.040975 | 0.000886 |
| depth-0-8 | before | 0.011007 | 0.000144 |
| depth-0-8 | after | 0.010789 | 0.000330 |
| depth-1-8 | before | 0.011912 | 0.000310 |
| depth-1-8 | after | 0.011372 | 0.000205 |
| f1-nofail-call | before | 0.010020 | 0.000241 |
| f1-nofail-call | after | 0.010052 | 0.000313 |
| f1-join-effects | before | 0.009495 | 0.000270 |
| f1-join-effects | after | 0.009464 | 0.000239 |
| control-16.3 | before | 0.009607 | 0.000269 |
| control-16.3 | after | 0.009390 | 0.000384 |
| interval-bind-64 | before | 0.010298 | 0.000182 |
| interval-bind-64 | after | 0.010112 | 0.000232 |
| interval-bind-256 | before | 0.010342 | 0.000337 |
| interval-bind-256 | after | 0.010317 | 0.000270 |
| interval-add-64 | before | 0.010146 | 0.000169 |
| interval-add-64 | after | 0.010118 | 0.000336 |
| interval-add-256 | before | 0.012725 | 0.000398 |
| interval-add-256 | after | 0.012414 | 0.000155 |
| interval-flow-64 | before | 0.011196 | 0.000394 |
| interval-flow-64 | after | 0.010955 | 0.000443 |
| interval-flow-256 | before | 0.015997 | 0.000273 |
| interval-flow-256 | after | 0.016411 | 0.000901 |
| interval-range-0 | before | 0.013481 | 0.000257 |
| interval-range-0 | after | 0.013138 | 0.000324 |
| interval-range-64 | before | 0.026609 | 0.000531 |
| interval-range-64 | after | 0.026577 | 0.000206 |
| interval-range-256 | before | 0.069445 | 0.004883 |
| interval-range-256 | after | 0.066501 | 0.001337 |
| interval-http-0 | before | 0.012953 | 0.000148 |
| interval-http-0 | after | 0.013009 | 0.000131 |
| interval-http-64 | before | 0.017755 | 0.000504 |
| interval-http-64 | after | 0.018648 | 0.000684 |
| interval-http-256 | before | 0.029283 | 0.000694 |
| interval-http-256 | after | 0.029960 | 0.000773 |
| interval-width-Integer8-64 | before | 0.011761 | 0.000199 |
| interval-width-Integer8-64 | after | 0.011529 | 0.000220 |
| interval-width-Integer8-256 | before | 0.016634 | 0.000263 |
| interval-width-Integer8-256 | after | 0.016699 | 0.000473 |
| interval-width-Integer16-64 | before | 0.011154 | 0.000279 |
| interval-width-Integer16-64 | after | 0.011162 | 0.000688 |
| interval-width-Integer16-256 | before | 0.016749 | 0.000296 |
| interval-width-Integer16-256 | after | 0.016602 | 0.000455 |
| interval-width-Integer32-64 | before | 0.011285 | 0.000296 |
| interval-width-Integer32-64 | after | 0.011406 | 0.000331 |
| interval-width-Integer32-256 | before | 0.016738 | 0.000298 |
| interval-width-Integer32-256 | after | 0.016620 | 0.000425 |
| interval-width-Integer64-64 | before | 0.011570 | 0.000293 |
| interval-width-Integer64-64 | after | 0.011291 | 0.000177 |
| interval-width-Integer64-256 | before | 0.016661 | 0.000523 |
| interval-width-Integer64-256 | after | 0.016567 | 0.000346 |
| interval-width-UnsignedInteger16-64 | before | 0.011423 | 0.000502 |
| interval-width-UnsignedInteger16-64 | after | 0.011328 | 0.000159 |
| interval-width-UnsignedInteger16-256 | before | 0.016192 | 0.000480 |
| interval-width-UnsignedInteger16-256 | after | 0.016360 | 0.000349 |
| interval-width-UnsignedInteger32-64 | before | 0.011278 | 0.000982 |
| interval-width-UnsignedInteger32-64 | after | 0.011297 | 0.000638 |
| interval-width-UnsignedInteger32-256 | before | 0.015909 | 0.000381 |
| interval-width-UnsignedInteger32-256 | after | 0.016155 | 0.000600 |
| interval-width-UnsignedInteger64-64 | before | 0.011477 | 0.000106 |
| interval-width-UnsignedInteger64-64 | after | 0.011288 | 0.000218 |
| interval-width-UnsignedInteger64-256 | before | 0.015960 | 0.000457 |
| interval-width-UnsignedInteger64-256 | after | 0.016252 | 0.000361 |
| property-seven-24-20-1000-all-ok | before | 0.027050 | 0.000541 |
| property-seven-24-20-1000-all-ok | after | 0.026928 | 0.000200 |
| property-seven-24-20-1000-always-error | before | 0.025421 | 0.000388 |
| property-seven-24-20-1000-always-error | after | 0.025213 | 0.000275 |
| property-distinct-24-20-1000-all-ok | before | 0.026164 | 0.000328 |
| property-distinct-24-20-1000-all-ok | after | 0.026254 | 0.000731 |
| property-distinct-24-20-1000-always-error | before | 0.025673 | 0.000625 |
| property-distinct-24-20-1000-always-error | after | 0.025187 | 0.000477 |
| property-zero-24-20-1000-all-ok | before | 0.025882 | 0.000334 |
| property-zero-24-20-1000-all-ok | after | 0.026051 | 0.000367 |
| property-zero-24-20-1000-always-error | before | 0.025542 | 0.000682 |
| property-zero-24-20-1000-always-error | after | 0.025082 | 0.000662 |
| property-max-24-20-1000-all-ok | before | 0.027459 | 0.000912 |
| property-max-24-20-1000-all-ok | after | 0.026944 | 0.000602 |
| property-max-24-20-1000-always-error | before | 0.025003 | 0.000741 |
| property-max-24-20-1000-always-error | after | 0.025593 | 0.000391 |
| order-string-candidates | before | 0.023037 | 0.000303 |
| order-string-candidates | after | 0.023337 | 0.000492 |
| order-string-all-ok | before | 0.025642 | 0.000535 |
| order-string-all-ok | after | 0.025450 | 0.000510 |
| order-string-always-error | before | 0.024854 | 0.000750 |
| order-string-always-error | after | 0.025261 | 0.000790 |
| order-map-candidates | before | 0.023669 | 0.000252 |
| order-map-candidates | after | 0.023394 | 0.000791 |
| order-map-all-ok | before | 0.026122 | 0.000478 |
| order-map-all-ok | after | 0.027011 | 0.000629 |
| order-map-always-error | before | 0.025781 | 0.000482 |
| order-map-always-error | after | 0.025690 | 0.000165 |
| order-record-candidates | before | 0.020817 | 0.000672 |
| order-record-candidates | after | 0.021085 | 0.000731 |
| order-record-all-ok | before | 0.023080 | 0.000683 |
| order-record-all-ok | after | 0.022960 | 0.000716 |
| order-record-always-error | before | 0.022441 | 0.000582 |
| order-record-always-error | after | 0.023037 | 0.000547 |
| build-string-builder-8-0 | before | 0.011011 | 0.000149 |
| build-string-builder-8-0 | after | 0.010850 | 0.000230 |
| build-string-builder-all-8-0 | before | 0.011181 | 0.000205 |
| build-string-builder-all-8-0 | after | 0.011388 | 0.000489 |
| build-string-concatenate-8-0 | before | 0.010939 | 0.000222 |
| build-string-concatenate-8-0 | after | 0.010669 | 0.000180 |
| build-string-join-8-0 | before | 0.010895 | 0.000232 |
| build-string-join-8-0 | after | 0.010959 | 0.000204 |
| build-list-builder-8-0 | before | 0.011419 | 0.000257 |
| build-list-builder-8-0 | after | 0.011314 | 0.000229 |
| build-list-builder-all-8-0 | before | 0.011690 | 0.000396 |
| build-list-builder-all-8-0 | after | 0.011209 | 0.000408 |
| build-list-concatenate-8-0 | before | 0.011925 | 0.000153 |
| build-list-concatenate-8-0 | after | 0.011742 | 0.000383 |
| build-list-fold-8-0 | before | 0.011657 | 0.000168 |
| build-list-fold-8-0 | after | 0.011619 | 0.000315 |
| build-bytes-builder-8-0 | before | 0.011136 | 0.000562 |
| build-bytes-builder-8-0 | after | 0.011615 | 0.000547 |
| build-bytes-builder-all-8-0 | before | 0.011143 | 0.000512 |
| build-bytes-builder-all-8-0 | after | 0.011062 | 0.000171 |
| build-bytes-concatenate-8-0 | before | 0.011801 | 0.000764 |
| build-bytes-concatenate-8-0 | after | 0.011867 | 0.000540 |
| patterns-integer-100 | before | 0.011036 | 0.000463 |
| patterns-integer-100 | after | 0.011057 | 0.000341 |
| codegen-let-100 | before | 0.012257 | 0.000309 |
| codegen-let-100 | after | 0.012183 | 0.000614 |
| bridge-shared-8 | before | 0.004865 | 0.000106 |
| bridge-shared-8 | after | 0.004618 | 0.000388 |
| external-tests-normal-1 | before | 0.012703 | 0.000657 |
| external-tests-normal-1 | after | 0.012645 | 0.000252 |
| runtime-fib-short | before | 0.014210 | 0.000422 |
| runtime-fib-short | after | 0.014285 | 0.000607 |
| runtime-loop-short | before | 0.019091 | 0.000455 |
| runtime-loop-short | after | 0.019152 | 0.000383 |
| runtime-list-short | before | 0.031298 | 0.000582 |
| runtime-list-short | after | 0.031448 | 0.000193 |
| runtime-tree-short | before | 0.014310 | 0.000511 |
| runtime-tree-short | after | 0.014712 | 0.000312 |
| runtime-eval-short | before | 0.018393 | 0.000288 |
| runtime-eval-short | after | 0.018768 | 0.000173 |
| runtime-string-short | before | 0.012989 | 0.000380 |
| runtime-string-short | after | 0.013289 | 0.000223 |
| runtime-println-short | before | 0.013467 | 0.000425 |
| runtime-println-short | after | 0.013789 | 0.000349 |
| runtime-lines-short | before | 0.013163 | 0.000163 |
| runtime-lines-short | after | 0.012987 | 0.000379 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.4917e-05 | 3.33e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.667e-06 | 2.09e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.8417e-05 | 1e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.5792e-05 | 1.042e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.791e-06 | 5.43e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.9583e-05 | 8.32e-07 |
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
    "before": "6bb207274fdf4302982bb3c5d21e5b4db018cc83",
    "after": "d8877f1d290588edbddf20cc6f7f631c656e7ede"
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
| functions-args-1000-0 | 判定不能 | None | 0.0026150542000010547 |
| functions-args-1000-1 | 判定不能 | None | 0.002588533299999085 |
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
| higher-0-300 | 判定不能 | None | 0.003068541700000083 |
| higher-1-300 | 判定不能 | None | 0.003297758300000453 |
| classes-300 | 判定不能 | None | 0.004069779199998891 |
| depth-0-8 | 判定不能 | None | 0.002 |
| depth-1-8 | 達成 | -0.0005404169999820851 | 0.002 |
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
| interval-range-64 | 判定不能 | None | 0.0026609332999996127 |
| interval-range-256 | 判定不能 | None | 0.00694452919999975 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.002928304100001356 |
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
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.002704983300000663 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.002542137499999342 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.002616379100000188 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0025673208000000615 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.002588187500001027 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.002554200000000151 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.002745858399998724 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.0025002709000006007 |
| order-string-candidates | 判定不能 | None | 0.0023036958000005824 |
| order-string-all-ok | 判定不能 | None | 0.0025641625000005774 |
| order-string-always-error | 判定不能 | None | 0.002485375000000545 |
| order-map-candidates | 判定不能 | None | 0.0023669208000001163 |
| order-map-all-ok | 判定不能 | None | 0.00261217500000015 |
| order-map-always-error | 判定不能 | None | 0.0025781125000008845 |
| order-record-candidates | 判定不能 | None | 0.0020816666999991184 |
| order-record-all-ok | 判定不能 | None | 0.0023079959000000374 |
| order-record-always-error | 判定不能 | None | 0.0022441125000000283 |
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
| runtime-list-short | 判定不能 | None | 0.0031297667000004027 |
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
    "verify": 1.7726661250000006,
    "cli": 4.142833917000004,
    "warmup": 0.49672616800000924,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.3326799999999963,
    "cli": 9.933356455999942,
    "warmup": 1.2671915399999847,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8844410000000096,
    "cli": 6.105726874000013,
    "warmup": 0.8589019990000537,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.2615914999999944,
    "cli": 2.4202441250000106,
    "warmup": 0.2525680809999784,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.09133820899999989,
    "cli": 0.2062837920000078,
    "warmup": 0.02310200099999804,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.026115250000003698,
    "cli": 0.22731841699999222,
    "warmup": 0.023731584000003636,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010461250000005862,
    "cli": 0.14811508399999695,
    "warmup": 0.009332499999985089,
    "probe_warmup": 0.008714042000008249,
    "rss": 0,
    "stages": 0.04217387600002098,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.03158612500000402,
    "cli": 0.2309828340000024,
    "warmup": 0.02523454100000322,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.12756133100000966
  },
  "runtime": {
    "verify": 0.2884047079999874,
    "cli": 2.2326887070000083,
    "warmup": 0.2807584980000115,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
