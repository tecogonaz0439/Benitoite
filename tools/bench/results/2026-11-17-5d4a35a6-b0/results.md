# 版どうしの性能比較

候補: `5d4a35a617c313217202fc897aa64617161bb70f`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014320 | 0.000659 |
| functions-main-0-0 | after | 0.015028 | 0.000194 |
| functions-main-0-1 | before | 0.014198 | 0.000234 |
| functions-main-0-1 | after | 0.014631 | 0.000370 |
| functions-main-64-0 | before | 0.014723 | 0.000471 |
| functions-main-64-0 | after | 0.015299 | 0.000175 |
| functions-main-256-0 | before | 0.016415 | 0.000314 |
| functions-main-256-0 | after | 0.016921 | 0.000273 |
| functions-main-1000-0 | before | 0.021913 | 0.000465 |
| functions-main-1000-0 | after | 0.023391 | 0.000335 |
| functions-main-1000-1 | before | 0.021888 | 0.000329 |
| functions-main-1000-1 | after | 0.023020 | 0.000404 |
| functions-args-0-0 | before | 0.014275 | 0.000404 |
| functions-args-0-0 | after | 0.014658 | 0.000099 |
| functions-args-0-1 | before | 0.014295 | 0.000272 |
| functions-args-0-1 | after | 0.014722 | 0.000359 |
| functions-args-1000-0 | before | 0.029490 | 0.000490 |
| functions-args-1000-0 | after | 0.031390 | 0.000458 |
| functions-args-1000-1 | before | 0.029222 | 0.000692 |
| functions-args-1000-1 | after | 0.031500 | 0.000569 |
| functions-modules-0-0 | before | 0.014136 | 0.000121 |
| functions-modules-0-0 | after | 0.014750 | 0.000172 |
| functions-modules-0-1 | before | 0.014398 | 0.000376 |
| functions-modules-0-1 | after | 0.014864 | 0.000191 |
| functions-modules-1000-0 | before | 0.022631 | 0.000463 |
| functions-modules-1000-0 | after | 0.024085 | 0.000460 |
| functions-modules-1000-1 | before | 0.023186 | 0.000799 |
| functions-modules-1000-1 | after | 0.024253 | 0.000647 |
| existing-fib | before | 0.015120 | 0.000575 |
| existing-fib | after | 0.015951 | 0.000310 |
| existing-loop | before | 0.015072 | 0.000473 |
| existing-loop | after | 0.016086 | 0.000321 |
| existing-string | before | 0.015040 | 0.000183 |
| existing-string | after | 0.016046 | 0.000123 |
| higher-0-0 | before | 0.014568 | 0.000698 |
| higher-0-0 | after | 0.015198 | 0.000269 |
| higher-1-0 | before | 0.015100 | 0.000466 |
| higher-1-0 | after | 0.015722 | 0.000344 |
| classes-0 | before | 0.021390 | 0.000507 |
| classes-0 | after | 0.022164 | 0.000968 |
| higher-0-300 | before | 0.030580 | 0.000411 |
| higher-0-300 | after | 0.035644 | 0.000457 |
| higher-1-300 | before | 0.033873 | 0.000407 |
| higher-1-300 | after | 0.040110 | 0.000765 |
| classes-300 | before | 0.042364 | 0.000821 |
| classes-300 | after | 0.048302 | 0.000422 |
| depth-0-8 | before | 0.015897 | 0.000246 |
| depth-0-8 | after | 0.016747 | 0.000311 |
| depth-1-8 | before | 0.016308 | 0.001448 |
| depth-1-8 | after | 0.017108 | 0.000178 |
| f1-nofail-call | before | 0.015198 | 0.000348 |
| f1-nofail-call | after | 0.016261 | 0.000360 |
| f1-join-effects | before | 0.015490 | 0.000298 |
| f1-join-effects | after | 0.016089 | 0.000255 |
| control-16.3 | before | 0.014260 | 0.000495 |
| control-16.3 | after | 0.014730 | 0.000389 |
| interval-bind-64 | before | 0.014631 | 0.000149 |
| interval-bind-64 | after | 0.014984 | 0.000187 |
| interval-bind-256 | before | 0.015047 | 0.000272 |
| interval-bind-256 | after | 0.015541 | 0.000087 |
| interval-add-64 | before | 0.014503 | 0.000322 |
| interval-add-64 | after | 0.015006 | 0.000179 |
| interval-add-256 | before | 0.016169 | 0.000254 |
| interval-add-256 | after | 0.017176 | 0.000311 |
| interval-flow-64 | before | 0.015195 | 0.000296 |
| interval-flow-64 | after | 0.016087 | 0.000491 |
| interval-flow-256 | before | 0.018349 | 0.000582 |
| interval-flow-256 | after | 0.020351 | 0.000398 |
| interval-range-0 | before | 0.021933 | 0.000387 |
| interval-range-0 | after | 0.022470 | 0.000418 |
| interval-range-64 | before | 0.026565 | 0.000413 |
| interval-range-64 | after | 0.029690 | 0.000448 |
| interval-range-256 | before | 0.040652 | 0.000490 |
| interval-range-256 | after | 0.049684 | 0.000653 |
| interval-http-0 | before | 0.022427 | 0.000832 |
| interval-http-0 | after | 0.022799 | 0.000370 |
| interval-http-64 | before | 0.025797 | 0.000401 |
| interval-http-64 | after | 0.029390 | 0.000758 |
| interval-http-256 | before | 0.033774 | 0.000348 |
| interval-http-256 | after | 0.044119 | 0.000521 |
| interval-width-Integer8-64 | before | 0.015150 | 0.000315 |
| interval-width-Integer8-64 | after | 0.016076 | 0.000456 |
| interval-width-Integer8-256 | before | 0.017981 | 0.000622 |
| interval-width-Integer8-256 | after | 0.020734 | 0.000404 |
| interval-width-Integer16-64 | before | 0.015008 | 0.000932 |
| interval-width-Integer16-64 | after | 0.016316 | 0.000330 |
| interval-width-Integer16-256 | before | 0.018270 | 0.000728 |
| interval-width-Integer16-256 | after | 0.020514 | 0.000710 |
| interval-width-Integer32-64 | before | 0.015018 | 0.000312 |
| interval-width-Integer32-64 | after | 0.016233 | 0.000258 |
| interval-width-Integer32-256 | before | 0.018603 | 0.000375 |
| interval-width-Integer32-256 | after | 0.020952 | 0.000424 |
| interval-width-Integer64-64 | before | 0.014819 | 0.000325 |
| interval-width-Integer64-64 | after | 0.016015 | 0.000413 |
| interval-width-Integer64-256 | before | 0.018350 | 0.000302 |
| interval-width-Integer64-256 | after | 0.020744 | 0.000251 |
| interval-width-UnsignedInteger16-64 | before | 0.015195 | 0.000210 |
| interval-width-UnsignedInteger16-64 | after | 0.016027 | 0.000981 |
| interval-width-UnsignedInteger16-256 | before | 0.017962 | 0.000270 |
| interval-width-UnsignedInteger16-256 | after | 0.020241 | 0.000212 |
| interval-width-UnsignedInteger32-64 | before | 0.015284 | 0.000499 |
| interval-width-UnsignedInteger32-64 | after | 0.016084 | 0.000232 |
| interval-width-UnsignedInteger32-256 | before | 0.018935 | 0.000449 |
| interval-width-UnsignedInteger32-256 | after | 0.021324 | 0.000237 |
| interval-width-UnsignedInteger64-64 | before | 0.015218 | 0.000453 |
| interval-width-UnsignedInteger64-64 | after | 0.015997 | 0.000189 |
| interval-width-UnsignedInteger64-256 | before | 0.017999 | 0.000239 |
| interval-width-UnsignedInteger64-256 | after | 0.020739 | 0.000232 |
| property-seven-24-20-1000-all-ok | before | 0.042144 | 0.000839 |
| property-seven-24-20-1000-all-ok | after | 0.045308 | 0.000729 |
| property-seven-24-20-1000-always-error | before | 0.040831 | 0.000976 |
| property-seven-24-20-1000-always-error | after | 0.043689 | 0.000640 |
| property-distinct-24-20-1000-all-ok | before | 0.041692 | 0.000534 |
| property-distinct-24-20-1000-all-ok | after | 0.044130 | 0.000372 |
| property-distinct-24-20-1000-always-error | before | 0.041571 | 0.000641 |
| property-distinct-24-20-1000-always-error | after | 0.044552 | 0.001106 |
| property-zero-24-20-1000-all-ok | before | 0.042367 | 0.001128 |
| property-zero-24-20-1000-all-ok | after | 0.045914 | 0.000808 |
| property-zero-24-20-1000-always-error | before | 0.041102 | 0.000959 |
| property-zero-24-20-1000-always-error | after | 0.043700 | 0.000567 |
| property-max-24-20-1000-all-ok | before | 0.042811 | 0.000607 |
| property-max-24-20-1000-all-ok | after | 0.045266 | 0.000897 |
| property-max-24-20-1000-always-error | before | 0.041260 | 0.000755 |
| property-max-24-20-1000-always-error | after | 0.043773 | 0.000798 |
| order-string-candidates | before | 0.041235 | 0.001763 |
| order-string-candidates | after | 0.043454 | 0.000679 |
| order-string-all-ok | before | 0.041460 | 0.000640 |
| order-string-all-ok | after | 0.044287 | 0.000502 |
| order-string-always-error | before | 0.040671 | 0.000842 |
| order-string-always-error | after | 0.043936 | 0.000730 |
| order-map-candidates | before | 0.042475 | 0.000731 |
| order-map-candidates | after | 0.043616 | 0.001044 |
| order-map-all-ok | before | 0.041656 | 0.000805 |
| order-map-all-ok | after | 0.044859 | 0.001180 |
| order-map-always-error | before | 0.040841 | 0.000614 |
| order-map-always-error | after | 0.044136 | 0.001439 |
| order-record-candidates | before | 0.041063 | 0.000898 |
| order-record-candidates | after | 0.043941 | 0.001199 |
| order-record-all-ok | before | 0.041536 | 0.000442 |
| order-record-all-ok | after | 0.044946 | 0.000837 |
| order-record-always-error | before | 0.042050 | 0.000735 |
| order-record-always-error | after | 0.045471 | 0.001262 |
| build-string-builder-8-0 | before | 0.016903 | 0.000216 |
| build-string-builder-8-0 | after | 0.017556 | 0.000504 |
| build-string-builder-all-8-0 | before | 0.017576 | 0.000303 |
| build-string-builder-all-8-0 | after | 0.018418 | 0.000340 |
| build-string-concatenate-8-0 | before | 0.017127 | 0.000198 |
| build-string-concatenate-8-0 | after | 0.018090 | 0.000327 |
| build-string-join-8-0 | before | 0.017151 | 0.000241 |
| build-string-join-8-0 | after | 0.018038 | 0.000569 |
| build-list-builder-8-0 | before | 0.017432 | 0.000420 |
| build-list-builder-8-0 | after | 0.018150 | 0.000429 |
| build-list-builder-all-8-0 | before | 0.016987 | 0.000262 |
| build-list-builder-all-8-0 | after | 0.018103 | 0.000430 |
| build-list-concatenate-8-0 | before | 0.017360 | 0.000345 |
| build-list-concatenate-8-0 | after | 0.018472 | 0.000203 |
| build-list-fold-8-0 | before | 0.017068 | 0.000375 |
| build-list-fold-8-0 | after | 0.017920 | 0.000460 |
| build-bytes-builder-8-0 | before | 0.017512 | 0.000182 |
| build-bytes-builder-8-0 | after | 0.018044 | 0.000228 |
| build-bytes-builder-all-8-0 | before | 0.017100 | 0.000334 |
| build-bytes-builder-all-8-0 | after | 0.018031 | 0.000529 |
| build-bytes-concatenate-8-0 | before | 0.017634 | 0.000243 |
| build-bytes-concatenate-8-0 | after | 0.018575 | 0.000354 |
| patterns-integer-100 | before | 0.015296 | 0.000666 |
| patterns-integer-100 | after | 0.015837 | 0.000360 |
| codegen-let-100 | before | 0.018033 | 0.000460 |
| codegen-let-100 | after | 0.018772 | 0.000119 |
| bridge-shared-8 | before | 0.004887 | 0.000095 |
| bridge-shared-8 | after | 0.004763 | 0.000455 |
| external-tests-normal-1 | before | 0.018754 | 0.000385 |
| external-tests-normal-1 | after | 0.019323 | 0.000218 |
| runtime-fib-short | before | 0.019309 | 0.000986 |
| runtime-fib-short | after | 0.020280 | 0.000642 |
| runtime-loop-short | before | 0.024177 | 0.000348 |
| runtime-loop-short | after | 0.025983 | 0.000450 |
| runtime-list-short | before | 0.030455 | 0.000385 |
| runtime-list-short | after | 0.032025 | 0.000416 |
| runtime-tree-short | before | 0.019220 | 0.000246 |
| runtime-tree-short | after | 0.020463 | 0.000467 |
| runtime-eval-short | before | 0.022923 | 0.000479 |
| runtime-eval-short | after | 0.024846 | 0.000263 |
| runtime-string-short | before | 0.017619 | 0.000170 |
| runtime-string-short | after | 0.019152 | 0.000276 |
| runtime-println-short | before | 0.017964 | 0.000096 |
| runtime-println-short | after | 0.019226 | 0.000517 |
| runtime-lines-short | before | 0.019128 | 0.000409 |
| runtime-lines-short | after | 0.020131 | 0.000257 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.2667e-05 | 9.17e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 4.042e-06 | 6.25e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.6709e-05 | 2.08e-07 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.5375e-05 | 1.333e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.583e-06 | 4.58e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.8958e-05 | 1.791e-06 |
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
    "after": "5d4a35a617c313217202fc897aa64617161bb70f"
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
| functions-main-1000-0 | 達成 | 0.001477957999995283 | 0.0021913042000008434 |
| functions-main-1000-1 | 達成 | 0.0011312080000038804 | 0.0021888333999996235 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 達成 | 0.0019001249999917036 | 0.002948966600000347 |
| functions-args-1000-1 | 達成 | 0.002277166999988367 | 0.0029222375000003357 |
| functions-modules-0-0 | 達成 | 0.0006134590000073104 | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 達成 | 0.0014544590000014068 | 0.0022630665999997745 |
| functions-modules-1000-1 | 判定不能 | None | 0.002318645799999786 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 達成 | 0.00101399999999785 | 0.002 |
| existing-string | 達成 | 0.0010064590000098406 | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.002138962500001185 |
| higher-0-300 | 退行の疑い | 0.005064541000010081 | 0.0030579708999994184 |
| higher-1-300 | 退行の疑い | 0.006237081999984184 | 0.003387333400000614 |
| classes-300 | 退行の疑い | 0.005937959000007709 | 0.004236437499999113 |
| depth-0-8 | 達成 | 0.0008502919999955338 | 0.002 |
| depth-1-8 | 判定不能 | None | 0.002 |
| f1-nofail-call | 達成 | 0.0010624169999999822 | 0.002 |
| f1-join-effects | 達成 | 0.0005988330000121778 | 0.002 |
| control-16.3 | 判定不能 | None | 0.002 |
| interval-bind-64 | 達成 | 0.0003530409999825679 | 0.002 |
| interval-bind-256 | 達成 | 0.0004937090000112221 | 0.002 |
| interval-add-64 | 達成 | 0.0005034590000008166 | 0.002 |
| interval-add-256 | 達成 | 0.0010068329999910475 | 0.002 |
| interval-flow-64 | 達成 | 0.0008923329999959151 | 0.002 |
| interval-flow-256 | 退行の疑い | 0.0020021670000005543 | 0.002 |
| interval-range-0 | 判定不能 | None | 0.0021932917000000887 |
| interval-range-64 | 退行の疑い | 0.00312562499999558 | 0.002656483399999843 |
| interval-range-256 | 退行の疑い | 0.00903266599999597 | 0.004065154199999199 |
| interval-http-0 | 判定不能 | None | 0.002242716700000358 |
| interval-http-64 | 退行の疑い | 0.0035933750000083364 | 0.002579662499999813 |
| interval-http-256 | 退行の疑い | 0.01034520899999336 | 0.0033774166000000608 |
| interval-width-Integer8-64 | 達成 | 0.0009262909999989688 | 0.002 |
| interval-width-Integer8-256 | 退行の疑い | 0.002753833999989297 | 0.002 |
| interval-width-Integer16-64 | 達成 | 0.0013087920000032227 | 0.002 |
| interval-width-Integer16-256 | 退行の疑い | 0.002243750000005207 | 0.002 |
| interval-width-Integer32-64 | 達成 | 0.001214957999991384 | 0.002 |
| interval-width-Integer32-256 | 退行の疑い | 0.002349166000001901 | 0.002 |
| interval-width-Integer64-64 | 達成 | 0.0011961259999964113 | 0.002 |
| interval-width-Integer64-256 | 退行の疑い | 0.0023935410000035517 | 0.002 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 退行の疑い | 0.00227875099999153 | 0.002 |
| interval-width-UnsignedInteger32-64 | 達成 | 0.0008001249999978199 | 0.002 |
| interval-width-UnsignedInteger32-256 | 退行の疑い | 0.002389000000007968 | 0.002 |
| interval-width-UnsignedInteger64-64 | 達成 | 0.0007788750000088385 | 0.002 |
| interval-width-UnsignedInteger64-256 | 退行の疑い | 0.0027403339999949594 | 0.002 |
| property-seven-24-20-1000-all-ok | 達成 | 0.0031633760000033817 | 0.004214433299999598 |
| property-seven-24-20-1000-always-error | 達成 | 0.0028582919999990963 | 0.0040830624999998125 |
| property-distinct-24-20-1000-all-ok | 達成 | 0.0024371260000037864 | 0.004169245799999999 |
| property-distinct-24-20-1000-always-error | 達成 | 0.0029808329999951866 | 0.004157091700000138 |
| property-zero-24-20-1000-all-ok | 達成 | 0.0035477090000028966 | 0.0042366708000002975 |
| property-zero-24-20-1000-always-error | 達成 | 0.00259812500000578 | 0.004110237499999414 |
| property-max-24-20-1000-all-ok | 達成 | 0.0024551669999937076 | 0.004281087500000069 |
| property-max-24-20-1000-always-error | 達成 | 0.002513082999996641 | 0.004125983300001224 |
| order-string-candidates | 判定不能 | None | 0.004123549999999909 |
| order-string-all-ok | 達成 | 0.0028264170000085187 | 0.0041460457999988876 |
| order-string-always-error | 達成 | 0.003265041999995333 | 0.004067095800000686 |
| order-map-candidates | 判定不能 | None | 0.0042474708999989735 |
| order-map-all-ok | 達成 | 0.003202875000013705 | 0.004165620799999203 |
| order-map-always-error | 達成 | 0.00329416600001764 | 0.004084133399999246 |
| order-record-candidates | 達成 | 0.002878165999987914 | 0.004106308400000103 |
| order-record-all-ok | 達成 | 0.003410083999995095 | 0.004153629099999989 |
| order-record-always-error | 達成 | 0.0034208750000033206 | 0.0042050375000002305 |
| build-string-builder-8-0 | 判定不能 | None | 0.002 |
| build-string-builder-all-8-0 | 達成 | 0.0008424579999939397 | 0.002 |
| build-string-concatenate-8-0 | 達成 | 0.0009635409999901867 | 0.002 |
| build-string-join-8-0 | 達成 | 0.0008864999999929069 | 0.002 |
| build-list-builder-8-0 | 判定不能 | None | 0.002 |
| build-list-builder-all-8-0 | 達成 | 0.0011156669999934365 | 0.002 |
| build-list-concatenate-8-0 | 達成 | 0.0011119170000029044 | 0.002 |
| build-list-fold-8-0 | 達成 | 0.0008515420000065888 | 0.002 |
| build-bytes-builder-8-0 | 達成 | 0.0005320409999995945 | 0.002 |
| build-bytes-builder-all-8-0 | 達成 | 0.0009304989999918689 | 0.002 |
| build-bytes-concatenate-8-0 | 達成 | 0.000940833000001362 | 0.002 |
| runtime-fib-short | 判定不能 | None | 0.002 |
| runtime-loop-short | 達成 | 0.0018059159999950225 | 0.0024177084000001517 |
| runtime-list-short | 達成 | 0.0015695419999843807 | 0.003045508300000677 |
| runtime-tree-short | 達成 | 0.0012425830000069027 | 0.002 |
| runtime-eval-short | 達成 | 0.0019233329999934767 | 0.0022922917000002484 |
| runtime-string-short | 達成 | 0.001532373999992842 | 0.002 |
| runtime-println-short | 達成 | 0.0012619999999969878 | 0.002 |
| runtime-lines-short | 達成 | 0.001002623999994512 | 0.002 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 達成 | 0.0007388760000139882 | 0.002 |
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
    "verify": 1.8133854160000027,
    "cli": 5.706779249999997,
    "warmup": 0.6474984970000008,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.3219653330000085,
    "cli": 13.203625500999976,
    "warmup": 1.566072621999993,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.4837984579999954,
    "cli": 10.308608501000009,
    "warmup": 1.4730566650000299,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.4005192919999985,
    "cli": 3.8551260429999985,
    "warmup": 0.391633624999983,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.10748025000000894,
    "cli": 0.2984335830000049,
    "warmup": 0.0311088739999974,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03803700000000276,
    "cli": 0.35195533299999227,
    "warmup": 0.03701566600000206,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010578999999992789,
    "cli": 0.20977674999998897,
    "warmup": 0.009399125000001618,
    "probe_warmup": 0.008339458999984117,
    "rss": 0,
    "stages": 0.04034937300002639,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.042207665999995925,
    "cli": 0.35994654199998877,
    "warmup": 0.037171625000013364,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.19170554299995501
  },
  "runtime": {
    "verify": 0.3661512080000051,
    "cli": 3.1342898319999932,
    "warmup": 0.3563337080000224,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
