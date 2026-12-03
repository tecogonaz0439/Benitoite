# 版どうしの性能比較

候補: `d45496400db21773da4f023bef74f74e64711f4b`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.015258 | 0.000473 |
| functions-main-0-0 | after | 0.015652 | 0.000535 |
| functions-main-0-1 | before | 0.014661 | 0.000343 |
| functions-main-0-1 | after | 0.015184 | 0.000569 |
| functions-main-64-0 | before | 0.015444 | 0.000492 |
| functions-main-64-0 | after | 0.015995 | 0.000432 |
| functions-main-256-0 | before | 0.017455 | 0.000592 |
| functions-main-256-0 | after | 0.018594 | 0.000944 |
| functions-main-1000-0 | before | 0.023614 | 0.000733 |
| functions-main-1000-0 | after | 0.025146 | 0.000553 |
| functions-main-1000-1 | before | 0.023566 | 0.000695 |
| functions-main-1000-1 | after | 0.025164 | 0.000454 |
| functions-args-0-0 | before | 0.015458 | 0.000968 |
| functions-args-0-0 | after | 0.015816 | 0.000479 |
| functions-args-0-1 | before | 0.015429 | 0.000479 |
| functions-args-0-1 | after | 0.016033 | 0.000596 |
| functions-args-1000-0 | before | 0.034490 | 0.024156 |
| functions-args-1000-0 | after | 0.038190 | 0.014440 |
| functions-args-1000-1 | before | 0.031286 | 0.001993 |
| functions-args-1000-1 | after | 0.033334 | 0.000555 |
| functions-modules-0-0 | before | 0.015732 | 0.000900 |
| functions-modules-0-0 | after | 0.016329 | 0.000535 |
| functions-modules-0-1 | before | 0.016035 | 0.000795 |
| functions-modules-0-1 | after | 0.016951 | 0.000531 |
| functions-modules-1000-0 | before | 0.024697 | 0.001357 |
| functions-modules-1000-0 | after | 0.025989 | 0.000829 |
| functions-modules-1000-1 | before | 0.026307 | 0.001100 |
| functions-modules-1000-1 | after | 0.028294 | 0.000625 |
| existing-fib | before | 0.017042 | 0.000767 |
| existing-fib | after | 0.017760 | 0.000927 |
| existing-loop | before | 0.017164 | 0.000597 |
| existing-loop | after | 0.017646 | 0.000266 |
| existing-string | before | 0.016666 | 0.000426 |
| existing-string | after | 0.016721 | 0.000399 |
| higher-0-0 | before | 0.015320 | 0.000595 |
| higher-0-0 | after | 0.016524 | 0.001005 |
| higher-1-0 | before | 0.017241 | 0.000595 |
| higher-1-0 | after | 0.017402 | 0.000798 |
| classes-0 | before | 0.023067 | 0.000949 |
| classes-0 | after | 0.024875 | 0.001062 |
| higher-0-300 | before | 0.033719 | 0.000808 |
| higher-0-300 | after | 0.035844 | 0.000884 |
| higher-1-300 | before | 0.037597 | 0.001647 |
| higher-1-300 | after | 0.039471 | 0.001044 |
| classes-300 | before | 0.045194 | 0.001477 |
| classes-300 | after | 0.054343 | 0.000703 |
| depth-0-8 | before | 0.017470 | 0.000652 |
| depth-0-8 | after | 0.018180 | 0.000828 |
| depth-1-8 | before | 0.018724 | 0.000656 |
| depth-1-8 | after | 0.018517 | 0.000487 |
| f1-nofail-call | before | 0.017746 | 0.001034 |
| f1-nofail-call | after | 0.018199 | 0.001301 |
| f1-join-effects | before | 0.016420 | 0.000266 |
| f1-join-effects | after | 0.017104 | 0.000640 |
| control-16.3 | before | 0.016171 | 0.000689 |
| control-16.3 | after | 0.016691 | 0.001016 |
| interval-bind-64 | before | 0.015815 | 0.001120 |
| interval-bind-64 | after | 0.016321 | 0.000595 |
| interval-bind-256 | before | 0.016439 | 0.001189 |
| interval-bind-256 | after | 0.017344 | 0.000421 |
| interval-add-64 | before | 0.015886 | 0.000549 |
| interval-add-64 | after | 0.016300 | 0.000470 |
| interval-add-256 | before | 0.017549 | 0.000484 |
| interval-add-256 | after | 0.017670 | 0.000504 |
| interval-flow-64 | before | 0.017464 | 0.000375 |
| interval-flow-64 | after | 0.017585 | 0.000566 |
| interval-flow-256 | before | 0.019926 | 0.000812 |
| interval-flow-256 | after | 0.022150 | 0.001376 |
| interval-range-0 | before | 0.024332 | 0.000687 |
| interval-range-0 | after | 0.025100 | 0.000753 |
| interval-range-64 | before | 0.030182 | 0.000842 |
| interval-range-64 | after | 0.031946 | 0.001766 |
| interval-range-256 | before | 0.044831 | 0.001566 |
| interval-range-256 | after | 0.047329 | 0.002417 |
| interval-http-0 | before | 0.024330 | 0.000428 |
| interval-http-0 | after | 0.024649 | 0.000586 |
| interval-http-64 | before | 0.029019 | 0.000386 |
| interval-http-64 | after | 0.031198 | 0.000535 |
| interval-http-256 | before | 0.038254 | 0.001105 |
| interval-http-256 | after | 0.039955 | 0.001443 |
| interval-width-Integer8-64 | before | 0.017284 | 0.000583 |
| interval-width-Integer8-64 | after | 0.018384 | 0.001188 |
| interval-width-Integer8-256 | before | 0.019763 | 0.001151 |
| interval-width-Integer8-256 | after | 0.020647 | 0.000398 |
| interval-width-Integer16-64 | before | 0.017031 | 0.000297 |
| interval-width-Integer16-64 | after | 0.017198 | 0.001233 |
| interval-width-Integer16-256 | before | 0.019502 | 0.000739 |
| interval-width-Integer16-256 | after | 0.020668 | 0.000450 |
| interval-width-Integer32-64 | before | 0.017149 | 0.001015 |
| interval-width-Integer32-64 | after | 0.017247 | 0.000645 |
| interval-width-Integer32-256 | before | 0.020198 | 0.000571 |
| interval-width-Integer32-256 | after | 0.021536 | 0.000961 |
| interval-width-Integer64-64 | before | 0.017585 | 0.000456 |
| interval-width-Integer64-64 | after | 0.018083 | 0.000964 |
| interval-width-Integer64-256 | before | 0.020523 | 0.000903 |
| interval-width-Integer64-256 | after | 0.021248 | 0.001683 |
| interval-width-UnsignedInteger16-64 | before | 0.016834 | 0.000831 |
| interval-width-UnsignedInteger16-64 | after | 0.018147 | 0.000716 |
| interval-width-UnsignedInteger16-256 | before | 0.018932 | 0.000896 |
| interval-width-UnsignedInteger16-256 | after | 0.020272 | 0.000836 |
| interval-width-UnsignedInteger32-64 | before | 0.016614 | 0.000674 |
| interval-width-UnsignedInteger32-64 | after | 0.016924 | 0.000451 |
| interval-width-UnsignedInteger32-256 | before | 0.019371 | 0.000497 |
| interval-width-UnsignedInteger32-256 | after | 0.020139 | 0.000517 |
| interval-width-UnsignedInteger64-64 | before | 0.017280 | 0.001464 |
| interval-width-UnsignedInteger64-64 | after | 0.017461 | 0.000836 |
| interval-width-UnsignedInteger64-256 | before | 0.020223 | 0.000824 |
| interval-width-UnsignedInteger64-256 | after | 0.020896 | 0.001058 |
| property-seven-24-20-1000-all-ok | before | 0.048433 | 0.001403 |
| property-seven-24-20-1000-all-ok | after | 0.049160 | 0.001179 |
| property-seven-24-20-1000-always-error | before | 0.045070 | 0.001279 |
| property-seven-24-20-1000-always-error | after | 0.047642 | 0.001512 |
| property-distinct-24-20-1000-all-ok | before | 0.045841 | 0.001665 |
| property-distinct-24-20-1000-all-ok | after | 0.048041 | 0.001019 |
| property-distinct-24-20-1000-always-error | before | 0.045861 | 0.000706 |
| property-distinct-24-20-1000-always-error | after | 0.047782 | 0.000926 |
| property-zero-24-20-1000-all-ok | before | 0.046027 | 0.001110 |
| property-zero-24-20-1000-all-ok | after | 0.047906 | 0.001441 |
| property-zero-24-20-1000-always-error | before | 0.046229 | 0.002235 |
| property-zero-24-20-1000-always-error | after | 0.048603 | 0.002048 |
| property-max-24-20-1000-all-ok | before | 0.045341 | 0.000647 |
| property-max-24-20-1000-all-ok | after | 0.048120 | 0.001660 |
| property-max-24-20-1000-always-error | before | 0.044867 | 0.000817 |
| property-max-24-20-1000-always-error | after | 0.047637 | 0.000854 |
| order-string-candidates | before | 0.045925 | 0.001314 |
| order-string-candidates | after | 0.049177 | 0.000860 |
| order-string-all-ok | before | 0.045588 | 0.001140 |
| order-string-all-ok | after | 0.049045 | 0.001534 |
| order-string-always-error | before | 0.043933 | 0.000915 |
| order-string-always-error | after | 0.047398 | 0.001546 |
| order-map-candidates | before | 0.045673 | 0.001308 |
| order-map-candidates | after | 0.047555 | 0.001632 |
| order-map-all-ok | before | 0.046141 | 0.000980 |
| order-map-all-ok | after | 0.048334 | 0.000698 |
| order-map-always-error | before | 0.045822 | 0.001629 |
| order-map-always-error | after | 0.047412 | 0.001903 |
| order-record-candidates | before | 0.044507 | 0.000977 |
| order-record-candidates | after | 0.047736 | 0.001184 |
| order-record-all-ok | before | 0.045474 | 0.001059 |
| order-record-all-ok | after | 0.048931 | 0.000899 |
| order-record-always-error | before | 0.045801 | 0.001001 |
| order-record-always-error | after | 0.049861 | 0.000655 |
| build-string-builder-8-0 | before | 0.020019 | 0.000355 |
| build-string-builder-8-0 | after | 0.020444 | 0.000485 |
| build-string-builder-all-8-0 | before | 0.019222 | 0.000893 |
| build-string-builder-all-8-0 | after | 0.019512 | 0.000871 |
| build-string-concatenate-8-0 | before | 0.018342 | 0.000345 |
| build-string-concatenate-8-0 | after | 0.019424 | 0.000618 |
| build-string-join-8-0 | before | 0.018791 | 0.000088 |
| build-string-join-8-0 | after | 0.020139 | 0.001070 |
| build-list-builder-8-0 | before | 0.018770 | 0.000675 |
| build-list-builder-8-0 | after | 0.019484 | 0.000348 |
| build-list-builder-all-8-0 | before | 0.019778 | 0.000248 |
| build-list-builder-all-8-0 | after | 0.020114 | 0.001333 |
| build-list-concatenate-8-0 | before | 0.020111 | 0.000332 |
| build-list-concatenate-8-0 | after | 0.020903 | 0.000672 |
| build-list-fold-8-0 | before | 0.019193 | 0.000974 |
| build-list-fold-8-0 | after | 0.020163 | 0.000866 |
| build-bytes-builder-8-0 | before | 0.018546 | 0.000927 |
| build-bytes-builder-8-0 | after | 0.020127 | 0.001144 |
| build-bytes-builder-all-8-0 | before | 0.018817 | 0.000227 |
| build-bytes-builder-all-8-0 | after | 0.019490 | 0.000698 |
| build-bytes-concatenate-8-0 | before | 0.019079 | 0.000324 |
| build-bytes-concatenate-8-0 | after | 0.020424 | 0.000753 |
| patterns-integer-100 | before | 0.017609 | 0.000598 |
| patterns-integer-100 | after | 0.018195 | 0.000571 |
| codegen-let-100 | before | 0.020477 | 0.000841 |
| codegen-let-100 | after | 0.021537 | 0.000474 |
| bridge-shared-8 | before | 0.005452 | 0.000642 |
| bridge-shared-8 | after | 0.005319 | 0.000697 |
| external-tests-normal-1 | before | 0.020582 | 0.001378 |
| external-tests-normal-1 | after | 0.021409 | 0.000471 |
| runtime-fib-short | before | 0.020805 | 0.000692 |
| runtime-fib-short | after | 0.021912 | 0.000459 |
| runtime-loop-short | before | 0.027078 | 0.001109 |
| runtime-loop-short | after | 0.028018 | 0.000917 |
| runtime-list-short | before | 0.033582 | 0.000788 |
| runtime-list-short | after | 0.034450 | 0.000763 |
| runtime-tree-short | before | 0.021573 | 0.000562 |
| runtime-tree-short | after | 0.022352 | 0.001046 |
| runtime-eval-short | before | 0.025587 | 0.001060 |
| runtime-eval-short | after | 0.026450 | 0.000564 |
| runtime-string-short | before | 0.021336 | 0.000844 |
| runtime-string-short | after | 0.022147 | 0.001622 |
| runtime-println-short | before | 0.020963 | 0.000542 |
| runtime-println-short | after | 0.021556 | 0.000540 |
| runtime-lines-short | before | 0.022422 | 0.000692 |
| runtime-lines-short | after | 0.023341 | 0.000951 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.575e-05 | 1.709e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 4.25e-06 | 7.5e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 2.0375e-05 | 2.417e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.8584e-05 | 2.5e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.791e-06 | 2.08e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 2.2375e-05 | 1.25e-07 |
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
    "after": "d45496400db21773da4f023bef74f74e64711f4b"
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
| functions-main-1000-0 | 達成 | 0.00153187499999774 | 0.0023613875000000565 |
| functions-main-1000-1 | 達成 | 0.0015974169999992682 | 0.0023566374999999698 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0034490166999999517 |
| functions-args-1000-1 | 判定不能 | None | 0.0031286375000000536 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.0024696915999999902 |
| functions-modules-1000-1 | 達成 | 0.0019869579999998166 | 0.0026306749999999825 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.0023066792000001612 |
| higher-0-300 | 達成 | 0.0021250410000028808 | 0.0033719249999997203 |
| higher-1-300 | 判定不能 | None | 0.0037597416000000553 |
| classes-300 | 退行の疑い | 0.009149749999998846 | 0.004519354199999981 |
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
| interval-flow-256 | 退行の疑い | 0.0022243340000009937 | 0.002 |
| interval-range-0 | 判定不能 | None | 0.0024331541999998763 |
| interval-range-64 | 判定不能 | None | 0.00301822499999993 |
| interval-range-256 | 判定不能 | None | 0.004483100000000207 |
| interval-http-0 | 判定不能 | None | 0.002432974999999971 |
| interval-http-64 | 達成 | 0.002178958999998315 | 0.002901916600000121 |
| interval-http-256 | 判定不能 | None | 0.003825425000000138 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.002 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.002019762500000155 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.002052349999999947 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.0020222666999998753 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004843316699999889 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004507020799999851 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.0045841416000001805 |
| property-distinct-24-20-1000-always-error | 達成 | 0.0019212499999952115 | 0.004586054100000326 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004602658299999974 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004622887499999707 |
| property-max-24-20-1000-all-ok | 達成 | 0.0027796669999986534 | 0.004534066700000494 |
| property-max-24-20-1000-always-error | 達成 | 0.0027700010000017983 | 0.004486745799999881 |
| order-string-candidates | 達成 | 0.0032517080000005194 | 0.004592529199999973 |
| order-string-all-ok | 達成 | 0.003457165999996903 | 0.004558816700000534 |
| order-string-always-error | 達成 | 0.003465124000008757 | 0.004393320899999509 |
| order-map-candidates | 判定不能 | None | 0.004567333299999632 |
| order-map-all-ok | 達成 | 0.0021926260000029174 | 0.004614116599999818 |
| order-map-always-error | 判定不能 | None | 0.004582208299999735 |
| order-record-candidates | 達成 | 0.0032286670000019058 | 0.004450695799999948 |
| order-record-all-ok | 達成 | 0.003457416999999907 | 0.004547399999999868 |
| order-record-always-error | 達成 | 0.004059583000007194 | 0.004580108399999716 |
| build-string-builder-8-0 | 判定不能 | None | 0.002001916700000095 |
| build-string-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-string-concatenate-8-0 | 達成 | 0.0010814580000015894 | 0.002 |
| build-string-join-8-0 | 達成 | 0.0013479170000039176 | 0.002 |
| build-list-builder-8-0 | 判定不能 | None | 0.002 |
| build-list-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-list-concatenate-8-0 | 判定不能 | None | 0.0020111124999999674 |
| build-list-fold-8-0 | 判定不能 | None | 0.002 |
| build-bytes-builder-8-0 | 判定不能 | None | 0.002 |
| build-bytes-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-bytes-concatenate-8-0 | 達成 | 0.0013454580000029637 | 0.002 |
| runtime-fib-short | 判定不能 | None | 0.0020804708000000008 |
| runtime-loop-short | 判定不能 | None | 0.0027078291999998783 |
| runtime-list-short | 判定不能 | None | 0.0033581875000002984 |
| runtime-tree-short | 判定不能 | None | 0.002157329199999936 |
| runtime-eval-short | 判定不能 | None | 0.002558725000000095 |
| runtime-string-short | 判定不能 | None | 0.002133608300000134 |
| runtime-println-short | 判定不能 | None | 0.002096304199999821 |
| runtime-lines-short | 判定不能 | None | 0.0022421667000003254 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.0020477374999998688 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 判定不能 | None | 0.00205819590000047 |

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
    "verify": 1.529228791,
    "cli": 6.398034497999996,
    "warmup": 0.7376585030000076,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.6550308750000005,
    "cli": 14.393775953000013,
    "warmup": 1.667643418000024,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.6031236250000003,
    "cli": 11.329147835,
    "warmup": 1.6154899149999906,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.4387817500000004,
    "cli": 4.294516623,
    "warmup": 0.43442662599999693,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.11217341600000097,
    "cli": 0.35065849999999443,
    "warmup": 0.03709258299999618,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03887358400000096,
    "cli": 0.4056948329999983,
    "warmup": 0.04261687599999675,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.011601124999998547,
    "cli": 0.23498212499999482,
    "warmup": 0.012513083000008862,
    "probe_warmup": 0.011607125000004714,
    "rss": 0,
    "stages": 0.04922495699999274,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04098745800000003,
    "cli": 0.3971931669999975,
    "warmup": 0.0443455000000057,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.22189462400000792
  },
  "runtime": {
    "verify": 0.3741988749999994,
    "cli": 3.5492525829999835,
    "warmup": 0.39228445900000253,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
