# 版どうしの性能比較

候補: `13b9abefc7194bf11470df4926f83566403cf9de`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014263 | 0.001035 |
| functions-main-0-0 | after | 0.015098 | 0.000378 |
| functions-main-0-1 | before | 0.014377 | 0.000421 |
| functions-main-0-1 | after | 0.015047 | 0.000271 |
| functions-main-64-0 | before | 0.014647 | 0.000547 |
| functions-main-64-0 | after | 0.015727 | 0.000218 |
| functions-main-256-0 | before | 0.016370 | 0.000175 |
| functions-main-256-0 | after | 0.017068 | 0.000427 |
| functions-main-1000-0 | before | 0.023897 | 0.001147 |
| functions-main-1000-0 | after | 0.025745 | 0.000831 |
| functions-main-1000-1 | before | 0.023730 | 0.000506 |
| functions-main-1000-1 | after | 0.025644 | 0.000535 |
| functions-args-0-0 | before | 0.015233 | 0.000276 |
| functions-args-0-0 | after | 0.016472 | 0.000290 |
| functions-args-0-1 | before | 0.015657 | 0.000176 |
| functions-args-0-1 | after | 0.016318 | 0.000668 |
| functions-args-1000-0 | before | 0.031141 | 0.000749 |
| functions-args-1000-0 | after | 0.034275 | 0.000577 |
| functions-args-1000-1 | before | 0.031685 | 0.000825 |
| functions-args-1000-1 | after | 0.033925 | 0.001091 |
| functions-modules-0-0 | before | 0.015647 | 0.000456 |
| functions-modules-0-0 | after | 0.015844 | 0.000520 |
| functions-modules-0-1 | before | 0.015683 | 0.000780 |
| functions-modules-0-1 | after | 0.015962 | 0.000802 |
| functions-modules-1000-0 | before | 0.025192 | 0.000444 |
| functions-modules-1000-0 | after | 0.026758 | 0.000099 |
| functions-modules-1000-1 | before | 0.024782 | 0.000300 |
| functions-modules-1000-1 | after | 0.026846 | 0.000879 |
| existing-fib | before | 0.017071 | 0.000796 |
| existing-fib | after | 0.017407 | 0.000235 |
| existing-loop | before | 0.016674 | 0.000495 |
| existing-loop | after | 0.017434 | 0.000858 |
| existing-string | before | 0.016010 | 0.000346 |
| existing-string | after | 0.016522 | 0.000525 |
| higher-0-0 | before | 0.015344 | 0.000321 |
| higher-0-0 | after | 0.015678 | 0.000319 |
| higher-1-0 | before | 0.016139 | 0.000294 |
| higher-1-0 | after | 0.016862 | 0.000363 |
| classes-0 | before | 0.021874 | 0.000372 |
| classes-0 | after | 0.022837 | 0.013585 |
| higher-0-300 | before | 0.076004 | 0.022224 |
| higher-0-300 | after | 0.064470 | 0.041626 |
| higher-1-300 | before | 0.088923 | 0.029020 |
| higher-1-300 | after | 0.080534 | 0.018563 |
| classes-300 | before | 0.100616 | 0.026275 |
| classes-300 | after | 0.129904 | 0.063770 |
| depth-0-8 | before | 0.036586 | 0.005502 |
| depth-0-8 | after | 0.037921 | 0.006809 |
| depth-1-8 | before | 0.031476 | 0.007294 |
| depth-1-8 | after | 0.039980 | 0.027130 |
| f1-nofail-call | before | 0.035111 | 0.004901 |
| f1-nofail-call | after | 0.036607 | 0.017088 |
| f1-join-effects | before | 0.032223 | 0.011449 |
| f1-join-effects | after | 0.033033 | 0.014648 |
| control-16.3 | before | 0.029623 | 0.003121 |
| control-16.3 | after | 0.037701 | 0.010600 |
| interval-bind-64 | before | 0.024934 | 0.005628 |
| interval-bind-64 | after | 0.026411 | 0.012650 |
| interval-bind-256 | before | 0.016781 | 0.000593 |
| interval-bind-256 | after | 0.017307 | 0.000358 |
| interval-add-64 | before | 0.016052 | 0.000363 |
| interval-add-64 | after | 0.016779 | 0.000356 |
| interval-add-256 | before | 0.017527 | 0.001950 |
| interval-add-256 | after | 0.018672 | 0.000539 |
| interval-flow-64 | before | 0.018112 | 0.001404 |
| interval-flow-64 | after | 0.017086 | 0.009106 |
| interval-flow-256 | before | 0.019706 | 0.000288 |
| interval-flow-256 | after | 0.020941 | 0.000532 |
| interval-range-0 | before | 0.022788 | 0.000246 |
| interval-range-0 | after | 0.023667 | 0.000251 |
| interval-range-64 | before | 0.027264 | 0.000746 |
| interval-range-64 | after | 0.028800 | 0.000454 |
| interval-range-256 | before | 0.042442 | 0.000825 |
| interval-range-256 | after | 0.045001 | 0.000709 |
| interval-http-0 | before | 0.022948 | 0.000460 |
| interval-http-0 | after | 0.024165 | 0.000250 |
| interval-http-64 | before | 0.026562 | 0.000535 |
| interval-http-64 | after | 0.028338 | 0.000648 |
| interval-http-256 | before | 0.035604 | 0.000584 |
| interval-http-256 | after | 0.038111 | 0.000578 |
| interval-width-Integer8-64 | before | 0.015756 | 0.000577 |
| interval-width-Integer8-64 | after | 0.016088 | 0.000316 |
| interval-width-Integer8-256 | before | 0.018692 | 0.000330 |
| interval-width-Integer8-256 | after | 0.020582 | 0.000139 |
| interval-width-Integer16-64 | before | 0.015452 | 0.001148 |
| interval-width-Integer16-64 | after | 0.016083 | 0.000409 |
| interval-width-Integer16-256 | before | 0.018459 | 0.000377 |
| interval-width-Integer16-256 | after | 0.020461 | 0.000375 |
| interval-width-Integer32-64 | before | 0.016118 | 0.000496 |
| interval-width-Integer32-64 | after | 0.016784 | 0.000563 |
| interval-width-Integer32-256 | before | 0.018231 | 0.000346 |
| interval-width-Integer32-256 | after | 0.020461 | 0.000104 |
| interval-width-Integer64-64 | before | 0.015522 | 0.000493 |
| interval-width-Integer64-64 | after | 0.016426 | 0.000627 |
| interval-width-Integer64-256 | before | 0.018030 | 0.000565 |
| interval-width-Integer64-256 | after | 0.020681 | 0.000851 |
| interval-width-UnsignedInteger16-64 | before | 0.015236 | 0.000323 |
| interval-width-UnsignedInteger16-64 | after | 0.016547 | 0.001862 |
| interval-width-UnsignedInteger16-256 | before | 0.018089 | 0.000187 |
| interval-width-UnsignedInteger16-256 | after | 0.019604 | 0.000194 |
| interval-width-UnsignedInteger32-64 | before | 0.015576 | 0.000834 |
| interval-width-UnsignedInteger32-64 | after | 0.016246 | 0.000419 |
| interval-width-UnsignedInteger32-256 | before | 0.018009 | 0.000613 |
| interval-width-UnsignedInteger32-256 | after | 0.019851 | 0.000454 |
| interval-width-UnsignedInteger64-64 | before | 0.015076 | 0.000443 |
| interval-width-UnsignedInteger64-64 | after | 0.016135 | 0.000123 |
| interval-width-UnsignedInteger64-256 | before | 0.018417 | 0.000708 |
| interval-width-UnsignedInteger64-256 | after | 0.020226 | 0.000208 |
| property-seven-24-20-1000-all-ok | before | 0.043004 | 0.000636 |
| property-seven-24-20-1000-all-ok | after | 0.045728 | 0.000424 |
| property-seven-24-20-1000-always-error | before | 0.041298 | 0.000492 |
| property-seven-24-20-1000-always-error | after | 0.044221 | 0.000370 |
| property-distinct-24-20-1000-all-ok | before | 0.042169 | 0.000293 |
| property-distinct-24-20-1000-all-ok | after | 0.044828 | 0.000639 |
| property-distinct-24-20-1000-always-error | before | 0.041842 | 0.000435 |
| property-distinct-24-20-1000-always-error | after | 0.043760 | 0.000553 |
| property-zero-24-20-1000-all-ok | before | 0.043076 | 0.000418 |
| property-zero-24-20-1000-all-ok | after | 0.044861 | 0.000686 |
| property-zero-24-20-1000-always-error | before | 0.041414 | 0.000531 |
| property-zero-24-20-1000-always-error | after | 0.044097 | 0.000513 |
| property-max-24-20-1000-all-ok | before | 0.043859 | 0.000890 |
| property-max-24-20-1000-all-ok | after | 0.045291 | 0.000609 |
| property-max-24-20-1000-always-error | before | 0.042345 | 0.001120 |
| property-max-24-20-1000-always-error | after | 0.044310 | 0.000396 |
| order-string-candidates | before | 0.041478 | 0.001019 |
| order-string-candidates | after | 0.044164 | 0.000934 |
| order-string-all-ok | before | 0.042411 | 0.000820 |
| order-string-all-ok | after | 0.044658 | 0.000586 |
| order-string-always-error | before | 0.041331 | 0.000548 |
| order-string-always-error | after | 0.044180 | 0.000799 |
| order-map-candidates | before | 0.041471 | 0.001180 |
| order-map-candidates | after | 0.044041 | 0.000725 |
| order-map-all-ok | before | 0.041385 | 0.000670 |
| order-map-all-ok | after | 0.044362 | 0.001393 |
| order-map-always-error | before | 0.041334 | 0.000537 |
| order-map-always-error | after | 0.043885 | 0.001067 |
| order-record-candidates | before | 0.041897 | 0.000917 |
| order-record-candidates | after | 0.044581 | 0.000686 |
| order-record-all-ok | before | 0.042710 | 0.001316 |
| order-record-all-ok | after | 0.045153 | 0.000392 |
| order-record-always-error | before | 0.041920 | 0.000600 |
| order-record-always-error | after | 0.044457 | 0.000605 |
| build-string-builder-8-0 | before | 0.016885 | 0.000278 |
| build-string-builder-8-0 | after | 0.017931 | 0.000411 |
| build-string-builder-all-8-0 | before | 0.017519 | 0.000264 |
| build-string-builder-all-8-0 | after | 0.018351 | 0.000176 |
| build-string-concatenate-8-0 | before | 0.017120 | 0.000400 |
| build-string-concatenate-8-0 | after | 0.017992 | 0.000346 |
| build-string-join-8-0 | before | 0.017556 | 0.000448 |
| build-string-join-8-0 | after | 0.018199 | 0.000162 |
| build-list-builder-8-0 | before | 0.017573 | 0.000460 |
| build-list-builder-8-0 | after | 0.018362 | 0.000449 |
| build-list-builder-all-8-0 | before | 0.017280 | 0.000370 |
| build-list-builder-all-8-0 | after | 0.018303 | 0.000738 |
| build-list-concatenate-8-0 | before | 0.017942 | 0.000946 |
| build-list-concatenate-8-0 | after | 0.018807 | 0.000483 |
| build-list-fold-8-0 | before | 0.017202 | 0.000449 |
| build-list-fold-8-0 | after | 0.018294 | 0.000553 |
| build-bytes-builder-8-0 | before | 0.017590 | 0.000564 |
| build-bytes-builder-8-0 | after | 0.018234 | 0.001175 |
| build-bytes-builder-all-8-0 | before | 0.017626 | 0.000215 |
| build-bytes-builder-all-8-0 | after | 0.018363 | 0.000283 |
| build-bytes-concatenate-8-0 | before | 0.017582 | 0.000375 |
| build-bytes-concatenate-8-0 | after | 0.018389 | 0.000363 |
| patterns-integer-100 | before | 0.015521 | 0.000345 |
| patterns-integer-100 | after | 0.015906 | 0.000125 |
| codegen-let-100 | before | 0.018324 | 0.000934 |
| codegen-let-100 | after | 0.019100 | 0.000303 |
| bridge-shared-8 | before | 0.005108 | 0.000188 |
| bridge-shared-8 | after | 0.005216 | 0.000605 |
| external-tests-normal-1 | before | 0.018924 | 0.000594 |
| external-tests-normal-1 | after | 0.020159 | 0.000219 |
| runtime-fib-short | before | 0.019681 | 0.000395 |
| runtime-fib-short | after | 0.020285 | 0.000394 |
| runtime-loop-short | before | 0.024834 | 0.000205 |
| runtime-loop-short | after | 0.025908 | 0.000260 |
| runtime-list-short | before | 0.030755 | 0.000517 |
| runtime-list-short | after | 0.031845 | 0.000636 |
| runtime-tree-short | before | 0.019777 | 0.000239 |
| runtime-tree-short | after | 0.020801 | 0.000298 |
| runtime-eval-short | before | 0.023680 | 0.000289 |
| runtime-eval-short | after | 0.024509 | 0.000290 |
| runtime-string-short | before | 0.018248 | 0.000595 |
| runtime-string-short | after | 0.019511 | 0.000332 |
| runtime-println-short | before | 0.018634 | 0.000310 |
| runtime-println-short | after | 0.019274 | 0.000329 |
| runtime-lines-short | before | 0.019561 | 0.000287 |
| runtime-lines-short | after | 0.020287 | 0.000282 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.2667e-05 | 1.209e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.417e-06 | 5e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.6667e-05 | 1.042e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.3667e-05 | 1e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.709e-06 | 2.5e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.7376e-05 | 1.541e-06 |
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
    "after": "13b9abefc7194bf11470df4926f83566403cf9de"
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
| functions-main-64-0 | 達成 | 0.0010795000000030086 | 0.002 |
| functions-main-256-0 | 達成 | 0.0006980409999925996 | 0.002 |
| functions-main-1000-0 | 判定不能 | None | 0.00238965420000028 |
| functions-main-1000-1 | 達成 | 0.001913959000006571 | 0.002373008300000379 |
| functions-args-0-0 | 達成 | 0.001238667000009741 | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 退行の疑い | 0.0031339989999850104 | 0.003114095900001246 |
| functions-args-1000-1 | 達成 | 0.0022396660000083557 | 0.003168495899998902 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 達成 | 0.001565791000004424 | 0.002519225000000347 |
| functions-modules-1000-1 | 達成 | 0.0020644990000135977 | 0.002478179199999886 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 達成 | 0.0007223749999951679 | 0.002 |
| classes-0 | 判定不能 | None | 0.002187362499999779 |
| higher-0-300 | 判定不能 | None | 0.007600374999999816 |
| higher-1-300 | 判定不能 | None | 0.008892262499999503 |
| classes-300 | 判定不能 | None | 0.010061591599999531 |
| depth-0-8 | 判定不能 | None | 0.003658633300000247 |
| depth-1-8 | 判定不能 | None | 0.0031475958000001473 |
| f1-nofail-call | 判定不能 | None | 0.0035111083000003876 |
| f1-join-effects | 判定不能 | None | 0.0032223082999990995 |
| control-16.3 | 判定不能 | None | 0.002962283299999058 |
| interval-bind-64 | 判定不能 | None | 0.002493425000000116 |
| interval-bind-256 | 判定不能 | None | 0.002 |
| interval-add-64 | 達成 | 0.000727541999992809 | 0.002 |
| interval-add-256 | 判定不能 | None | 0.002 |
| interval-flow-64 | 判定不能 | None | 0.002 |
| interval-flow-256 | 達成 | 0.0012347079999841526 | 0.002 |
| interval-range-0 | 達成 | 0.0008785840000058442 | 0.0022788040999998315 |
| interval-range-64 | 達成 | 0.0015362920000114855 | 0.0027263624999989133 |
| interval-range-256 | 達成 | 0.0025591659999975036 | 0.004244199999999409 |
| interval-http-0 | 達成 | 0.0012163749999842821 | 0.002294816700000979 |
| interval-http-64 | 達成 | 0.0017757500000072923 | 0.0026562332999986896 |
| interval-http-256 | 達成 | 0.002507249000018419 | 0.0035603666999975306 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 達成 | 0.0018897490000142625 | 0.002 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 退行の疑い | 0.002002376000007189 | 0.002 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 退行の疑い | 0.0022299999999972897 | 0.002 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 退行の疑い | 0.002650915999993231 | 0.002 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 達成 | 0.001514834000005294 | 0.002 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 達成 | 0.0018414989999939735 | 0.002 |
| interval-width-UnsignedInteger64-64 | 達成 | 0.0010592499999972915 | 0.002 |
| interval-width-UnsignedInteger64-256 | 達成 | 0.0018090410000013435 | 0.002 |
| property-seven-24-20-1000-all-ok | 達成 | 0.002724583000031089 | 0.004300358399999027 |
| property-seven-24-20-1000-always-error | 達成 | 0.0029231679999952576 | 0.004129779100000519 |
| property-distinct-24-20-1000-all-ok | 達成 | 0.002659207999982982 | 0.004216862500001639 |
| property-distinct-24-20-1000-always-error | 達成 | 0.001917832999993152 | 0.004184175000000324 |
| property-zero-24-20-1000-all-ok | 達成 | 0.0017855000000110977 | 0.004307599999998502 |
| property-zero-24-20-1000-always-error | 達成 | 0.002683292999989817 | 0.004141366600001107 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004385904099999039 |
| property-max-24-20-1000-always-error | 達成 | 0.0019653749999974934 | 0.004234491700000831 |
| order-string-candidates | 達成 | 0.0026868340000021362 | 0.0041477582999988275 |
| order-string-all-ok | 達成 | 0.0022462080000025253 | 0.0042411499999985836 |
| order-string-always-error | 達成 | 0.0028491250000115542 | 0.004133108299998867 |
| order-map-candidates | 達成 | 0.002570083999984263 | 0.004147100000000137 |
| order-map-all-ok | 達成 | 0.002976124999975127 | 0.00413854580000077 |
| order-map-always-error | 達成 | 0.00255049900002291 | 0.004133433399999831 |
| order-record-candidates | 達成 | 0.002683750000016971 | 0.004189687499999195 |
| order-record-all-ok | 達成 | 0.0024434999999982665 | 0.004270950000000085 |
| order-record-always-error | 達成 | 0.0025365829999941525 | 0.00419204589999822 |
| build-string-builder-8-0 | 達成 | 0.001046709000007695 | 0.002 |
| build-string-builder-all-8-0 | 達成 | 0.0008316260000071907 | 0.002 |
| build-string-concatenate-8-0 | 達成 | 0.0008719580000331462 | 0.002 |
| build-string-join-8-0 | 達成 | 0.0006431670000210943 | 0.002 |
| build-list-builder-8-0 | 判定不能 | None | 0.002 |
| build-list-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-list-concatenate-8-0 | 判定不能 | None | 0.002 |
| build-list-fold-8-0 | 達成 | 0.001091750000000502 | 0.002 |
| build-bytes-builder-8-0 | 判定不能 | None | 0.002 |
| build-bytes-builder-all-8-0 | 達成 | 0.0007371669999827191 | 0.002 |
| build-bytes-concatenate-8-0 | 達成 | 0.000806750999970518 | 0.002 |
| runtime-fib-short | 判定不能 | None | 0.002 |
| runtime-loop-short | 達成 | 0.001074292999987847 | 0.0024833916000005733 |
| runtime-list-short | 判定不能 | None | 0.003075462500001436 |
| runtime-tree-short | 達成 | 0.0010241249999864976 | 0.002 |
| runtime-eval-short | 達成 | 0.0008287919999929727 | 0.0023680124999998498 |
| runtime-string-short | 達成 | 0.0012631250000083583 | 0.002 |
| runtime-println-short | 達成 | 0.0006402499999751399 | 0.002 |
| runtime-lines-short | 達成 | 0.0007258750000005421 | 0.002 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.002 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 達成 | 0.0012351249999937863 | 0.002 |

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
    "verify": 1.8313435000000027,
    "cli": 6.128055002000025,
    "warmup": 0.6883686270000027,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.2444469170000048,
    "cli": 17.838944086000083,
    "warmup": 2.2508463389999065,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.5204925419999995,
    "cli": 10.413008249999962,
    "warmup": 1.4815288759999419,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.4017521659999943,
    "cli": 3.9045401679999827,
    "warmup": 0.39288608400002545,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.10808016699999712,
    "cli": 0.30186154100002227,
    "warmup": 0.032003917000025695,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.039051624999999035,
    "cli": 0.361740583999989,
    "warmup": 0.03785512500002142,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.01072191599999428,
    "cli": 0.21908750000000055,
    "warmup": 0.009998125999999274,
    "probe_warmup": 0.00907679200003031,
    "rss": 0,
    "stages": 0.041115792999931955,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04602887499999042,
    "cli": 0.3690853329999868,
    "warmup": 0.03905112500001451,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.19566670899999394
  },
  "runtime": {
    "verify": 0.36371970800000497,
    "cli": 3.204140043000052,
    "warmup": 0.36079250199998114,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
