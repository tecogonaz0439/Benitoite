# 版どうしの性能比較

候補: `2f9cf3603ef87780961e58084484c8a81c975478`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014802 | 0.000256 |
| functions-main-0-0 | after | 0.014328 | 0.000184 |
| functions-main-0-1 | before | 0.014828 | 0.000352 |
| functions-main-0-1 | after | 0.014965 | 0.000544 |
| functions-main-64-0 | before | 0.015410 | 0.000291 |
| functions-main-64-0 | after | 0.015414 | 0.000329 |
| functions-main-256-0 | before | 0.017187 | 0.000073 |
| functions-main-256-0 | after | 0.017002 | 0.000329 |
| functions-main-1000-0 | before | 0.023269 | 0.000387 |
| functions-main-1000-0 | after | 0.023271 | 0.000154 |
| functions-main-1000-1 | before | 0.023580 | 0.000346 |
| functions-main-1000-1 | after | 0.024102 | 0.000782 |
| functions-args-0-0 | before | 0.014794 | 0.000341 |
| functions-args-0-0 | after | 0.014563 | 0.000330 |
| functions-args-0-1 | before | 0.014922 | 0.000492 |
| functions-args-0-1 | after | 0.014783 | 0.000294 |
| functions-args-1000-0 | before | 0.031356 | 0.000912 |
| functions-args-1000-0 | after | 0.031761 | 0.000747 |
| functions-args-1000-1 | before | 0.031387 | 0.000592 |
| functions-args-1000-1 | after | 0.031681 | 0.000513 |
| functions-modules-0-0 | before | 0.014769 | 0.000341 |
| functions-modules-0-0 | after | 0.014778 | 0.000429 |
| functions-modules-0-1 | before | 0.014460 | 0.000313 |
| functions-modules-0-1 | after | 0.014421 | 0.000313 |
| functions-modules-1000-0 | before | 0.024388 | 0.000408 |
| functions-modules-1000-0 | after | 0.023974 | 0.000558 |
| functions-modules-1000-1 | before | 0.023825 | 0.000341 |
| functions-modules-1000-1 | after | 0.023604 | 0.000514 |
| existing-fib | before | 0.015305 | 0.000307 |
| existing-fib | after | 0.015707 | 0.000198 |
| existing-loop | before | 0.015310 | 0.000323 |
| existing-loop | after | 0.015624 | 0.000527 |
| existing-string | before | 0.015634 | 0.000467 |
| existing-string | after | 0.015963 | 0.000224 |
| higher-0-0 | before | 0.014975 | 0.000281 |
| higher-0-0 | after | 0.014773 | 0.000236 |
| higher-1-0 | before | 0.015931 | 0.000296 |
| higher-1-0 | after | 0.015791 | 0.000530 |
| classes-0 | before | 0.022098 | 0.000350 |
| classes-0 | after | 0.021641 | 0.000247 |
| higher-0-300 | before | 0.032823 | 0.000214 |
| higher-0-300 | after | 0.035802 | 0.000599 |
| higher-1-300 | before | 0.036745 | 0.001372 |
| higher-1-300 | after | 0.039951 | 0.001262 |
| classes-300 | before | 0.045708 | 0.000538 |
| classes-300 | after | 0.048534 | 0.000984 |
| depth-0-8 | before | 0.016600 | 0.000229 |
| depth-0-8 | after | 0.016892 | 0.002324 |
| depth-1-8 | before | 0.016286 | 0.000282 |
| depth-1-8 | after | 0.016750 | 0.000282 |
| f1-nofail-call | before | 0.015850 | 0.000344 |
| f1-nofail-call | after | 0.015953 | 0.000385 |
| f1-join-effects | before | 0.015887 | 0.000607 |
| f1-join-effects | after | 0.015895 | 0.000381 |
| control-16.3 | before | 0.014323 | 0.000150 |
| control-16.3 | after | 0.014343 | 0.000149 |
| interval-bind-64 | before | 0.014877 | 0.000320 |
| interval-bind-64 | after | 0.015003 | 0.000556 |
| interval-bind-256 | before | 0.015532 | 0.000287 |
| interval-bind-256 | after | 0.015244 | 0.000595 |
| interval-add-64 | before | 0.014703 | 0.000259 |
| interval-add-64 | after | 0.014789 | 0.000449 |
| interval-add-256 | before | 0.017134 | 0.000219 |
| interval-add-256 | after | 0.017177 | 0.000244 |
| interval-flow-64 | before | 0.016034 | 0.000567 |
| interval-flow-64 | after | 0.015646 | 0.000270 |
| interval-flow-256 | before | 0.019973 | 0.000557 |
| interval-flow-256 | after | 0.020136 | 0.000388 |
| interval-range-0 | before | 0.022560 | 0.000339 |
| interval-range-0 | after | 0.022536 | 0.000522 |
| interval-range-64 | before | 0.028224 | 0.000529 |
| interval-range-64 | after | 0.029446 | 0.000235 |
| interval-range-256 | before | 0.043236 | 0.000718 |
| interval-range-256 | after | 0.050740 | 0.001074 |
| interval-http-0 | before | 0.023470 | 0.000477 |
| interval-http-0 | after | 0.023464 | 0.000179 |
| interval-http-64 | before | 0.027827 | 0.000585 |
| interval-http-64 | after | 0.031270 | 0.000589 |
| interval-http-256 | before | 0.036568 | 0.000715 |
| interval-http-256 | after | 0.051665 | 0.001140 |
| interval-width-Integer8-64 | before | 0.015545 | 0.000550 |
| interval-width-Integer8-64 | after | 0.015555 | 0.000309 |
| interval-width-Integer8-256 | before | 0.020457 | 0.000335 |
| interval-width-Integer8-256 | after | 0.020975 | 0.000537 |
| interval-width-Integer16-64 | before | 0.015427 | 0.000430 |
| interval-width-Integer16-64 | after | 0.015764 | 0.000475 |
| interval-width-Integer16-256 | before | 0.020563 | 0.000430 |
| interval-width-Integer16-256 | after | 0.021046 | 0.000361 |
| interval-width-Integer32-64 | before | 0.015887 | 0.000432 |
| interval-width-Integer32-64 | after | 0.015645 | 0.000234 |
| interval-width-Integer32-256 | before | 0.020423 | 0.000852 |
| interval-width-Integer32-256 | after | 0.020846 | 0.001240 |
| interval-width-Integer64-64 | before | 0.015651 | 0.000354 |
| interval-width-Integer64-64 | after | 0.015608 | 0.000301 |
| interval-width-Integer64-256 | before | 0.020026 | 0.000338 |
| interval-width-Integer64-256 | after | 0.020673 | 0.000361 |
| interval-width-UnsignedInteger16-64 | before | 0.015671 | 0.000406 |
| interval-width-UnsignedInteger16-64 | after | 0.016001 | 0.000410 |
| interval-width-UnsignedInteger16-256 | before | 0.019203 | 0.000715 |
| interval-width-UnsignedInteger16-256 | after | 0.019846 | 0.000458 |
| interval-width-UnsignedInteger32-64 | before | 0.015743 | 0.000370 |
| interval-width-UnsignedInteger32-64 | after | 0.015682 | 0.000460 |
| interval-width-UnsignedInteger32-256 | before | 0.019430 | 0.000410 |
| interval-width-UnsignedInteger32-256 | after | 0.019817 | 0.000457 |
| interval-width-UnsignedInteger64-64 | before | 0.016169 | 0.000732 |
| interval-width-UnsignedInteger64-64 | after | 0.016105 | 0.000463 |
| interval-width-UnsignedInteger64-256 | before | 0.019275 | 0.000249 |
| interval-width-UnsignedInteger64-256 | after | 0.019877 | 0.000401 |
| property-seven-24-20-1000-all-ok | before | 0.044998 | 0.000689 |
| property-seven-24-20-1000-all-ok | after | 0.044941 | 0.000959 |
| property-seven-24-20-1000-always-error | before | 0.043771 | 0.001009 |
| property-seven-24-20-1000-always-error | after | 0.044036 | 0.001475 |
| property-distinct-24-20-1000-all-ok | before | 0.043391 | 0.001301 |
| property-distinct-24-20-1000-all-ok | after | 0.044884 | 0.000660 |
| property-distinct-24-20-1000-always-error | before | 0.043447 | 0.000607 |
| property-distinct-24-20-1000-always-error | after | 0.043618 | 0.000419 |
| property-zero-24-20-1000-all-ok | before | 0.043453 | 0.001032 |
| property-zero-24-20-1000-all-ok | after | 0.044297 | 0.000938 |
| property-zero-24-20-1000-always-error | before | 0.043778 | 0.000695 |
| property-zero-24-20-1000-always-error | after | 0.043522 | 0.000671 |
| property-max-24-20-1000-all-ok | before | 0.044863 | 0.000651 |
| property-max-24-20-1000-all-ok | after | 0.045387 | 0.000582 |
| property-max-24-20-1000-always-error | before | 0.043177 | 0.000404 |
| property-max-24-20-1000-always-error | after | 0.043689 | 0.000714 |
| order-string-candidates | before | 0.042537 | 0.000371 |
| order-string-candidates | after | 0.042459 | 0.000665 |
| order-string-all-ok | before | 0.043556 | 0.000455 |
| order-string-all-ok | after | 0.043370 | 0.001427 |
| order-string-always-error | before | 0.042286 | 0.000532 |
| order-string-always-error | after | 0.042910 | 0.000433 |
| order-map-candidates | before | 0.042761 | 0.000317 |
| order-map-candidates | after | 0.043011 | 0.000442 |
| order-map-all-ok | before | 0.043218 | 0.000373 |
| order-map-all-ok | after | 0.043697 | 0.000848 |
| order-map-always-error | before | 0.043251 | 0.000405 |
| order-map-always-error | after | 0.043723 | 0.000983 |
| order-record-candidates | before | 0.043334 | 0.000293 |
| order-record-candidates | after | 0.043135 | 0.000692 |
| order-record-all-ok | before | 0.043560 | 0.000620 |
| order-record-all-ok | after | 0.043630 | 0.000457 |
| order-record-always-error | before | 0.043755 | 0.000648 |
| order-record-always-error | after | 0.044504 | 0.000403 |
| build-string-builder-8-0 | before | 0.017643 | 0.000402 |
| build-string-builder-8-0 | after | 0.017584 | 0.000168 |
| build-string-builder-all-8-0 | before | 0.017735 | 0.000322 |
| build-string-builder-all-8-0 | after | 0.017746 | 0.000576 |
| build-string-concatenate-8-0 | before | 0.017546 | 0.000170 |
| build-string-concatenate-8-0 | after | 0.017369 | 0.000168 |
| build-string-join-8-0 | before | 0.017342 | 0.000157 |
| build-string-join-8-0 | after | 0.017387 | 0.000279 |
| build-list-builder-8-0 | before | 0.017972 | 0.000573 |
| build-list-builder-8-0 | after | 0.017474 | 0.000217 |
| build-list-builder-all-8-0 | before | 0.017900 | 0.000397 |
| build-list-builder-all-8-0 | after | 0.017319 | 0.000332 |
| build-list-concatenate-8-0 | before | 0.017981 | 0.000247 |
| build-list-concatenate-8-0 | after | 0.017813 | 0.000298 |
| build-list-fold-8-0 | before | 0.017677 | 0.000101 |
| build-list-fold-8-0 | after | 0.017494 | 0.000358 |
| build-bytes-builder-8-0 | before | 0.017756 | 0.000804 |
| build-bytes-builder-8-0 | after | 0.017801 | 0.000513 |
| build-bytes-builder-all-8-0 | before | 0.017651 | 0.000399 |
| build-bytes-builder-all-8-0 | after | 0.017422 | 0.000288 |
| build-bytes-concatenate-8-0 | before | 0.017743 | 0.000497 |
| build-bytes-concatenate-8-0 | after | 0.017854 | 0.000252 |
| patterns-integer-100 | before | 0.015397 | 0.000408 |
| patterns-integer-100 | after | 0.015469 | 0.000203 |
| codegen-let-100 | before | 0.018676 | 0.000425 |
| codegen-let-100 | after | 0.018777 | 0.000314 |
| bridge-shared-8 | before | 0.005076 | 0.000271 |
| bridge-shared-8 | after | 0.004668 | 0.000304 |
| external-tests-normal-1 | before | 0.019544 | 0.000495 |
| external-tests-normal-1 | after | 0.019953 | 0.000238 |
| runtime-fib-short | before | 0.019849 | 0.000542 |
| runtime-fib-short | after | 0.019593 | 0.000288 |
| runtime-loop-short | before | 0.025210 | 0.000564 |
| runtime-loop-short | after | 0.025348 | 0.000508 |
| runtime-list-short | before | 0.030729 | 0.000829 |
| runtime-list-short | after | 0.031336 | 0.000373 |
| runtime-tree-short | before | 0.019902 | 0.000378 |
| runtime-tree-short | after | 0.020333 | 0.000294 |
| runtime-eval-short | before | 0.023880 | 0.000213 |
| runtime-eval-short | after | 0.024459 | 0.000158 |
| runtime-string-short | before | 0.018326 | 0.000410 |
| runtime-string-short | after | 0.018629 | 0.000222 |
| runtime-println-short | before | 0.018695 | 0.000240 |
| runtime-println-short | after | 0.019159 | 0.000498 |
| runtime-lines-short | before | 0.019835 | 0.000220 |
| runtime-lines-short | after | 0.019818 | 0.000321 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.5667e-05 | 1.334e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.792e-06 | 7.08e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.9501e-05 | 2.5e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.525e-05 | 1.582e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.958e-06 | 2.5e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.9e-05 | 2.042e-06 |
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
    "before": "35f7b097bb7558431b2318bb09d61988b30e250f",
    "after": "2f9cf3603ef87780961e58084484c8a81c975478"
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
| functions-main-0-0 | 達成 | -0.00047449999999571446 | 0.002 |
| functions-main-0-1 | 判定不能 | None | 0.002 |
| functions-main-64-0 | 判定不能 | None | 0.002 |
| functions-main-256-0 | 判定不能 | None | 0.002 |
| functions-main-1000-0 | 判定不能 | None | 0.002326941700000873 |
| functions-main-1000-1 | 判定不能 | None | 0.0023580249999994862 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.003135570899999607 |
| functions-args-1000-1 | 判定不能 | None | 0.0031387459000001175 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.0024387584000010068 |
| functions-modules-1000-1 | 判定不能 | None | 0.0023824957999991625 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.0022098459000005734 |
| higher-0-300 | 達成 | 0.00297899999999629 | 0.0032823207999996386 |
| higher-1-300 | 達成 | 0.0032052490000040734 | 0.003674545900000226 |
| classes-300 | 達成 | 0.0028262089999913087 | 0.004570795800000838 |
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
| interval-range-0 | 判定不能 | None | 0.0022560374999997636 |
| interval-range-64 | 達成 | 0.001221208000004026 | 0.0028224499999993215 |
| interval-range-256 | 退行の疑い | 0.007503625000012448 | 0.004323587499999349 |
| interval-http-0 | 判定不能 | None | 0.0023469624999989946 |
| interval-http-64 | 退行の疑い | 0.0034428749999904085 | 0.002782708300000536 |
| interval-http-256 | 退行の疑い | 0.015096999999997252 | 0.0036568250000001967 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.0020456832999997234 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.002056333400000199 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.002042258400000208 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.002002595799999085 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.0044997834000000125 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004377079100000003 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.004339099999999973 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004344741699999588 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004345299999999952 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004377795899999626 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004486324999999169 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004317658299999039 |
| order-string-candidates | 判定不能 | None | 0.004253699999999583 |
| order-string-all-ok | 判定不能 | None | 0.004355625000000885 |
| order-string-always-error | 判定不能 | None | 0.0042286292 |
| order-map-candidates | 判定不能 | None | 0.004276149999999745 |
| order-map-all-ok | 判定不能 | None | 0.004321816699999204 |
| order-map-always-error | 判定不能 | None | 0.00432511670000082 |
| order-record-candidates | 判定不能 | None | 0.004333366600000943 |
| order-record-all-ok | 判定不能 | None | 0.0043560082999988484 |
| order-record-always-error | 判定不能 | None | 0.004375495899999748 |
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
| runtime-loop-short | 判定不能 | None | 0.0025209832999991025 |
| runtime-list-short | 判定不能 | None | 0.003072858299998416 |
| runtime-tree-short | 判定不能 | None | 0.002 |
| runtime-eval-short | 達成 | 0.0005791670000121485 | 0.0023880125000005138 |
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
    "verify": 1.8485727919999988,
    "cli": 5.789149209000016,
    "warmup": 0.6550550860000897,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.4100502499999976,
    "cli": 13.46481983199999,
    "warmup": 1.603202249000006,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.5220771250000098,
    "cli": 10.431638500999995,
    "warmup": 1.4898017869999904,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.4015621669999945,
    "cli": 3.831988166000002,
    "warmup": 0.3895608339999228,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.11018570799998884,
    "cli": 0.2980552919999866,
    "warmup": 0.03141837500001543,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03925691699998879,
    "cli": 0.3578655830000059,
    "warmup": 0.03829916600003003,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.01012058399999205,
    "cli": 0.21542070799998214,
    "warmup": 0.00936583299997551,
    "probe_warmup": 0.00857495800002539,
    "rss": 0,
    "stages": 0.04072887500001343,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04488175000000183,
    "cli": 0.3702314579999779,
    "warmup": 0.03801545900000747,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.19259587499993813
  },
  "runtime": {
    "verify": 0.37253770799999586,
    "cli": 3.1622179169999924,
    "warmup": 0.35755937599998333,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
