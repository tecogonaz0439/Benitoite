# 版どうしの性能比較

候補: `c086917ec53b2579b979f35e7cc9a996b1f0ae34`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009394 | 0.000406 |
| functions-main-0-0 | after | 0.009455 | 0.000216 |
| functions-main-0-1 | before | 0.009396 | 0.000124 |
| functions-main-0-1 | after | 0.009189 | 0.000347 |
| functions-main-64-0 | before | 0.009929 | 0.000433 |
| functions-main-64-0 | after | 0.009783 | 0.000244 |
| functions-main-256-0 | before | 0.011236 | 0.000328 |
| functions-main-256-0 | after | 0.011011 | 0.000429 |
| functions-main-1000-0 | before | 0.017560 | 0.000574 |
| functions-main-1000-0 | after | 0.017481 | 0.000741 |
| functions-main-1000-1 | before | 0.016934 | 0.000506 |
| functions-main-1000-1 | after | 0.017191 | 0.000472 |
| functions-args-0-0 | before | 0.009132 | 0.000528 |
| functions-args-0-0 | after | 0.009130 | 0.000152 |
| functions-args-0-1 | before | 0.009292 | 0.000218 |
| functions-args-0-1 | after | 0.009115 | 0.000326 |
| functions-args-1000-0 | before | 0.025444 | 0.000603 |
| functions-args-1000-0 | after | 0.025589 | 0.000409 |
| functions-args-1000-1 | before | 0.024961 | 0.000321 |
| functions-args-1000-1 | after | 0.025306 | 0.000463 |
| functions-modules-0-0 | before | 0.009095 | 0.000228 |
| functions-modules-0-0 | after | 0.009232 | 0.000079 |
| functions-modules-0-1 | before | 0.009488 | 0.000272 |
| functions-modules-0-1 | after | 0.009216 | 0.000259 |
| functions-modules-1000-0 | before | 0.018563 | 0.000289 |
| functions-modules-1000-0 | after | 0.018164 | 0.000358 |
| functions-modules-1000-1 | before | 0.018269 | 0.000311 |
| functions-modules-1000-1 | after | 0.018362 | 0.000541 |
| existing-fib | before | 0.010732 | 0.000149 |
| existing-fib | after | 0.011008 | 0.000265 |
| existing-loop | before | 0.010836 | 0.000368 |
| existing-loop | after | 0.011020 | 0.000227 |
| existing-string | before | 0.011335 | 0.000324 |
| existing-string | after | 0.011040 | 0.000229 |
| higher-0-0 | before | 0.009245 | 0.000250 |
| higher-0-0 | after | 0.009219 | 0.000137 |
| higher-1-0 | before | 0.009388 | 0.000205 |
| higher-1-0 | after | 0.009350 | 0.000296 |
| classes-0 | before | 0.012071 | 0.000272 |
| classes-0 | after | 0.012052 | 0.000235 |
| higher-0-300 | before | 0.029473 | 0.000258 |
| higher-0-300 | after | 0.030157 | 0.000658 |
| higher-1-300 | before | 0.032060 | 0.000719 |
| higher-1-300 | after | 0.033031 | 0.001362 |
| classes-300 | before | 0.038723 | 0.000698 |
| classes-300 | after | 0.038968 | 0.000998 |
| depth-0-8 | before | 0.010561 | 0.000245 |
| depth-0-8 | after | 0.010525 | 0.000553 |
| depth-1-8 | before | 0.010529 | 0.000222 |
| depth-1-8 | after | 0.010548 | 0.000214 |
| f1-nofail-call | before | 0.009529 | 0.000278 |
| f1-nofail-call | after | 0.009474 | 0.000089 |
| f1-join-effects | before | 0.009440 | 0.000508 |
| f1-join-effects | after | 0.009318 | 0.000117 |
| control-16.3 | before | 0.009080 | 0.000196 |
| control-16.3 | after | 0.009270 | 0.000245 |
| interval-bind-64 | before | 0.009481 | 0.000201 |
| interval-bind-64 | after | 0.009615 | 0.000681 |
| interval-bind-256 | before | 0.010074 | 0.000318 |
| interval-bind-256 | after | 0.009888 | 0.000238 |
| interval-add-64 | before | 0.009445 | 0.000166 |
| interval-add-64 | after | 0.009501 | 0.000255 |
| interval-add-256 | before | 0.011987 | 0.000304 |
| interval-add-256 | after | 0.011745 | 0.000296 |
| interval-flow-64 | before | 0.010696 | 0.000135 |
| interval-flow-64 | after | 0.010467 | 0.000202 |
| interval-flow-256 | before | 0.015698 | 0.000235 |
| interval-flow-256 | after | 0.015891 | 0.000586 |
| interval-range-0 | before | 0.012299 | 0.000371 |
| interval-range-0 | after | 0.012284 | 0.000139 |
| interval-range-64 | before | 0.025836 | 0.000610 |
| interval-range-64 | after | 0.026304 | 0.000741 |
| interval-range-256 | before | 0.065776 | 0.001317 |
| interval-range-256 | after | 0.067723 | 0.003078 |
| interval-http-0 | before | 0.012408 | 0.000185 |
| interval-http-0 | after | 0.012699 | 0.000471 |
| interval-http-64 | before | 0.017643 | 0.000835 |
| interval-http-64 | after | 0.018174 | 0.000360 |
| interval-http-256 | before | 0.029011 | 0.000534 |
| interval-http-256 | after | 0.028697 | 0.000686 |
| interval-width-Integer8-64 | before | 0.010672 | 0.000149 |
| interval-width-Integer8-64 | after | 0.010576 | 0.000156 |
| interval-width-Integer8-256 | before | 0.016034 | 0.000704 |
| interval-width-Integer8-256 | after | 0.016318 | 0.000336 |
| interval-width-Integer16-64 | before | 0.010905 | 0.000212 |
| interval-width-Integer16-64 | after | 0.010900 | 0.000476 |
| interval-width-Integer16-256 | before | 0.016007 | 0.000365 |
| interval-width-Integer16-256 | after | 0.016100 | 0.000390 |
| interval-width-Integer32-64 | before | 0.010818 | 0.000209 |
| interval-width-Integer32-64 | after | 0.010858 | 0.000323 |
| interval-width-Integer32-256 | before | 0.015950 | 0.000347 |
| interval-width-Integer32-256 | after | 0.016082 | 0.000311 |
| interval-width-Integer64-64 | before | 0.010651 | 0.000142 |
| interval-width-Integer64-64 | after | 0.010768 | 0.000572 |
| interval-width-Integer64-256 | before | 0.016099 | 0.000350 |
| interval-width-Integer64-256 | after | 0.016171 | 0.000264 |
| interval-width-UnsignedInteger16-64 | before | 0.010716 | 0.000190 |
| interval-width-UnsignedInteger16-64 | after | 0.010831 | 0.000089 |
| interval-width-UnsignedInteger16-256 | before | 0.015789 | 0.000200 |
| interval-width-UnsignedInteger16-256 | after | 0.015919 | 0.000846 |
| interval-width-UnsignedInteger32-64 | before | 0.010691 | 0.000398 |
| interval-width-UnsignedInteger32-64 | after | 0.010601 | 0.000486 |
| interval-width-UnsignedInteger32-256 | before | 0.015310 | 0.000134 |
| interval-width-UnsignedInteger32-256 | after | 0.015776 | 0.000715 |
| interval-width-UnsignedInteger64-64 | before | 0.010581 | 0.000074 |
| interval-width-UnsignedInteger64-64 | after | 0.010660 | 0.000243 |
| interval-width-UnsignedInteger64-256 | before | 0.015309 | 0.000315 |
| interval-width-UnsignedInteger64-256 | after | 0.015653 | 0.000658 |
| property-seven-24-20-1000-all-ok | before | 0.026025 | 0.000544 |
| property-seven-24-20-1000-all-ok | after | 0.026369 | 0.000903 |
| property-seven-24-20-1000-always-error | before | 0.025013 | 0.000305 |
| property-seven-24-20-1000-always-error | after | 0.025039 | 0.000581 |
| property-distinct-24-20-1000-all-ok | before | 0.025160 | 0.000424 |
| property-distinct-24-20-1000-all-ok | after | 0.025947 | 0.000530 |
| property-distinct-24-20-1000-always-error | before | 0.024352 | 0.000346 |
| property-distinct-24-20-1000-always-error | after | 0.024676 | 0.000541 |
| property-zero-24-20-1000-all-ok | before | 0.025546 | 0.000941 |
| property-zero-24-20-1000-all-ok | after | 0.025696 | 0.000343 |
| property-zero-24-20-1000-always-error | before | 0.024642 | 0.000541 |
| property-zero-24-20-1000-always-error | after | 0.024760 | 0.000484 |
| property-max-24-20-1000-all-ok | before | 0.026184 | 0.000339 |
| property-max-24-20-1000-all-ok | after | 0.026261 | 0.000658 |
| property-max-24-20-1000-always-error | before | 0.024996 | 0.000572 |
| property-max-24-20-1000-always-error | after | 0.024825 | 0.000582 |
| order-string-candidates | before | 0.022284 | 0.000445 |
| order-string-candidates | after | 0.022424 | 0.000410 |
| order-string-all-ok | before | 0.024579 | 0.000277 |
| order-string-all-ok | after | 0.024906 | 0.000441 |
| order-string-always-error | before | 0.024446 | 0.000550 |
| order-string-always-error | after | 0.024084 | 0.000837 |
| order-map-candidates | before | 0.022573 | 0.000544 |
| order-map-candidates | after | 0.023361 | 0.000504 |
| order-map-all-ok | before | 0.025900 | 0.000355 |
| order-map-all-ok | after | 0.025656 | 0.000364 |
| order-map-always-error | before | 0.025117 | 0.000291 |
| order-map-always-error | after | 0.025085 | 0.000445 |
| order-record-candidates | before | 0.020560 | 0.000855 |
| order-record-candidates | after | 0.020931 | 0.000543 |
| order-record-all-ok | before | 0.022795 | 0.000457 |
| order-record-all-ok | after | 0.022698 | 0.000075 |
| order-record-always-error | before | 0.022521 | 0.000469 |
| order-record-always-error | after | 0.022642 | 0.000505 |
| build-string-builder-8-0 | before | 0.010879 | 0.000284 |
| build-string-builder-8-0 | after | 0.010542 | 0.000179 |
| build-string-builder-all-8-0 | before | 0.011052 | 0.000303 |
| build-string-builder-all-8-0 | after | 0.011079 | 0.000284 |
| build-string-concatenate-8-0 | before | 0.010927 | 0.000142 |
| build-string-concatenate-8-0 | after | 0.010680 | 0.000339 |
| build-string-join-8-0 | before | 0.010760 | 0.000144 |
| build-string-join-8-0 | after | 0.010851 | 0.000178 |
| build-list-builder-8-0 | before | 0.011086 | 0.000313 |
| build-list-builder-8-0 | after | 0.011172 | 0.000191 |
| build-list-builder-all-8-0 | before | 0.011152 | 0.000287 |
| build-list-builder-all-8-0 | after | 0.011092 | 0.000406 |
| build-list-concatenate-8-0 | before | 0.012074 | 0.000318 |
| build-list-concatenate-8-0 | after | 0.011889 | 0.000340 |
| build-list-fold-8-0 | before | 0.011651 | 0.000228 |
| build-list-fold-8-0 | after | 0.011322 | 0.000318 |
| build-bytes-builder-8-0 | before | 0.010916 | 0.000230 |
| build-bytes-builder-8-0 | after | 0.010840 | 0.000060 |
| build-bytes-builder-all-8-0 | before | 0.011454 | 0.000066 |
| build-bytes-builder-all-8-0 | after | 0.011177 | 0.000344 |
| build-bytes-concatenate-8-0 | before | 0.011695 | 0.000200 |
| build-bytes-concatenate-8-0 | after | 0.011798 | 0.000484 |
| patterns-integer-100 | before | 0.011139 | 0.000312 |
| patterns-integer-100 | after | 0.010907 | 0.000368 |
| codegen-let-100 | before | 0.012237 | 0.000411 |
| codegen-let-100 | after | 0.012119 | 0.000216 |
| bridge-shared-8 | before | 0.004972 | 0.000539 |
| bridge-shared-8 | after | 0.004800 | 0.000411 |
| external-tests-normal-1 | before | 0.013090 | 0.000420 |
| external-tests-normal-1 | after | 0.012590 | 0.000133 |
| runtime-fib-short | before | 0.014141 | 0.000361 |
| runtime-fib-short | after | 0.014030 | 0.000228 |
| runtime-loop-short | before | 0.019717 | 0.000146 |
| runtime-loop-short | after | 0.019503 | 0.000051 |
| runtime-list-short | before | 0.031432 | 0.000090 |
| runtime-list-short | after | 0.031349 | 0.000652 |
| runtime-tree-short | before | 0.014716 | 0.000158 |
| runtime-tree-short | after | 0.014704 | 0.000078 |
| runtime-eval-short | before | 0.018534 | 0.001047 |
| runtime-eval-short | after | 0.018482 | 0.000295 |
| runtime-string-short | before | 0.013094 | 0.000196 |
| runtime-string-short | after | 0.013242 | 0.000160 |
| runtime-println-short | before | 0.013306 | 0.000430 |
| runtime-println-short | after | 0.013433 | 0.000167 |
| runtime-lines-short | before | 0.013014 | 0.000294 |
| runtime-lines-short | after | 0.012842 | 0.000128 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.5209e-05 | 1.5e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.583e-06 | 4.2e-08 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.8918e-05 | 1.167e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.425e-05 | 1.875e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.417e-06 | 4.17e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.75e-05 | 1.874e-06 |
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
    "before": "19a0b88a4f98c98182df38709fe191c9cee495f2",
    "after": "c086917ec53b2579b979f35e7cc9a996b1f0ae34"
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
| functions-args-1000-0 | 判定不能 | None | 0.0025443500000022824 |
| functions-args-1000-1 | 判定不能 | None | 0.0024960999999990466 |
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
| higher-0-300 | 判定不能 | None | 0.002947312500000976 |
| higher-1-300 | 判定不能 | None | 0.003206008399999405 |
| classes-300 | 判定不能 | None | 0.0038722707999994557 |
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
| interval-range-64 | 判定不能 | None | 0.00258362909999903 |
| interval-range-256 | 判定不能 | None | 0.006577608300000293 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.00290112079999858 |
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
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.0026024999999975764 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.002501345799998944 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.0025160040999992364 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.002435166700001901 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.002554604200000199 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.002464233399999216 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.002618416699999671 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.0024996416999982785 |
| order-string-candidates | 判定不能 | None | 0.0022283750000013924 |
| order-string-all-ok | 判定不能 | None | 0.002457850000001827 |
| order-string-always-error | 判定不能 | None | 0.0024446458999989318 |
| order-map-candidates | 判定不能 | None | 0.0022573416999989607 |
| order-map-all-ok | 判定不能 | None | 0.0025900249999978088 |
| order-map-always-error | 判定不能 | None | 0.002511704100001566 |
| order-record-candidates | 判定不能 | None | 0.0020559834000010825 |
| order-record-all-ok | 判定不能 | None | 0.002279520800001933 |
| order-record-always-error | 判定不能 | None | 0.002252062499999852 |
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
| runtime-loop-short | 達成 | -0.00021404199998187323 | 0.002 |
| runtime-list-short | 判定不能 | None | 0.003143183299999919 |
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
    "verify": 2.1508090419999917,
    "cli": 3.9330175430000054,
    "warmup": 0.4709570399998029,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.2178680830000133,
    "cli": 9.503997375000068,
    "warmup": 1.2244418770001744,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8524785000000179,
    "cli": 5.9486766260000365,
    "warmup": 0.8423396670000614,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.2463320410000165,
    "cli": 2.3887237499999685,
    "warmup": 0.24854778999991822,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.08624087499998723,
    "cli": 0.20715037499999767,
    "warmup": 0.022738709000009294,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.02435708299998396,
    "cli": 0.22675599999999463,
    "warmup": 0.024663875000015878,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010154584000019895,
    "cli": 0.15117370800001595,
    "warmup": 0.009543333999999959,
    "probe_warmup": 0.008791250000001583,
    "rss": 0,
    "stages": 0.04202870800000369,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.030692541999997047,
    "cli": 0.23358466700000236,
    "warmup": 0.025201499999980115,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.12903891399997747
  },
  "runtime": {
    "verify": 0.2754436250000083,
    "cli": 2.231148543000046,
    "warmup": 0.28124129200000425,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
