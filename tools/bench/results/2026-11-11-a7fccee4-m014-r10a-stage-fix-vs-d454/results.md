# 版どうしの性能比較

候補: `a7fccee474d26abc456f14834c60c52b2c39f4ad`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.013515 | 0.000189 |
| functions-main-0-0 | after | 0.013479 | 0.000341 |
| functions-main-0-1 | before | 0.013173 | 0.000452 |
| functions-main-0-1 | after | 0.013326 | 0.000052 |
| functions-main-64-0 | before | 0.013955 | 0.000459 |
| functions-main-64-0 | after | 0.013841 | 0.000318 |
| functions-main-256-0 | before | 0.015466 | 0.000278 |
| functions-main-256-0 | after | 0.015511 | 0.000117 |
| functions-main-1000-0 | before | 0.021882 | 0.000425 |
| functions-main-1000-0 | after | 0.022456 | 0.000650 |
| functions-main-1000-1 | before | 0.022373 | 0.000861 |
| functions-main-1000-1 | after | 0.022459 | 0.000669 |
| functions-args-0-0 | before | 0.013215 | 0.000358 |
| functions-args-0-0 | after | 0.013250 | 0.000333 |
| functions-args-0-1 | before | 0.013204 | 0.000291 |
| functions-args-0-1 | after | 0.013538 | 0.000384 |
| functions-args-1000-0 | before | 0.028805 | 0.000638 |
| functions-args-1000-0 | after | 0.030777 | 0.000582 |
| functions-args-1000-1 | before | 0.028819 | 0.000569 |
| functions-args-1000-1 | after | 0.030365 | 0.000361 |
| functions-modules-0-0 | before | 0.013384 | 0.000128 |
| functions-modules-0-0 | after | 0.013278 | 0.000387 |
| functions-modules-0-1 | before | 0.013354 | 0.000065 |
| functions-modules-0-1 | after | 0.013372 | 0.000827 |
| functions-modules-1000-0 | before | 0.022356 | 0.000456 |
| functions-modules-1000-0 | after | 0.023082 | 0.000392 |
| functions-modules-1000-1 | before | 0.022172 | 0.001177 |
| functions-modules-1000-1 | after | 0.022964 | 0.001218 |
| existing-fib | before | 0.014014 | 0.000498 |
| existing-fib | after | 0.014122 | 0.000421 |
| existing-loop | before | 0.013853 | 0.000365 |
| existing-loop | after | 0.014099 | 0.000554 |
| existing-string | before | 0.015971 | 0.021637 |
| existing-string | after | 0.014307 | 0.021655 |
| higher-0-0 | before | 0.013588 | 0.000258 |
| higher-0-0 | after | 0.013519 | 0.000424 |
| higher-1-0 | before | 0.014343 | 0.000035 |
| higher-1-0 | after | 0.014665 | 0.000354 |
| classes-0 | before | 0.020961 | 0.000574 |
| classes-0 | after | 0.020343 | 0.000296 |
| higher-0-300 | before | 0.030631 | 0.000397 |
| higher-0-300 | after | 0.031863 | 0.000316 |
| higher-1-300 | before | 0.033746 | 0.000486 |
| higher-1-300 | after | 0.036162 | 0.000637 |
| classes-300 | before | 0.050167 | 0.001511 |
| classes-300 | after | 0.043196 | 0.000545 |
| depth-0-8 | before | 0.015052 | 0.000381 |
| depth-0-8 | after | 0.015273 | 0.000133 |
| depth-1-8 | before | 0.015558 | 0.001073 |
| depth-1-8 | after | 0.015668 | 0.000493 |
| f1-nofail-call | before | 0.014763 | 0.000280 |
| f1-nofail-call | after | 0.014778 | 0.000216 |
| f1-join-effects | before | 0.014555 | 0.000236 |
| f1-join-effects | after | 0.014558 | 0.000478 |
| control-16.3 | before | 0.013458 | 0.000818 |
| control-16.3 | after | 0.013537 | 0.000341 |
| interval-bind-64 | before | 0.013636 | 0.000260 |
| interval-bind-64 | after | 0.013633 | 0.000181 |
| interval-bind-256 | before | 0.014001 | 0.000469 |
| interval-bind-256 | after | 0.014212 | 0.000100 |
| interval-add-64 | before | 0.013965 | 0.000582 |
| interval-add-64 | after | 0.014115 | 0.000925 |
| interval-add-256 | before | 0.015563 | 0.000496 |
| interval-add-256 | after | 0.016063 | 0.000557 |
| interval-flow-64 | before | 0.014478 | 0.000355 |
| interval-flow-64 | after | 0.014874 | 0.000167 |
| interval-flow-256 | before | 0.017979 | 0.000481 |
| interval-flow-256 | after | 0.018594 | 0.000655 |
| interval-range-0 | before | 0.021300 | 0.000157 |
| interval-range-0 | after | 0.021192 | 0.000494 |
| interval-range-64 | before | 0.025969 | 0.000570 |
| interval-range-64 | after | 0.026130 | 0.000292 |
| interval-range-256 | before | 0.040322 | 0.001152 |
| interval-range-256 | after | 0.041288 | 0.000631 |
| interval-http-0 | before | 0.021636 | 0.000499 |
| interval-http-0 | after | 0.021767 | 0.000263 |
| interval-http-64 | before | 0.025538 | 0.001256 |
| interval-http-64 | after | 0.026430 | 0.000886 |
| interval-http-256 | before | 0.033884 | 0.000710 |
| interval-http-256 | after | 0.035211 | 0.000296 |
| interval-width-Integer8-64 | before | 0.014637 | 0.000583 |
| interval-width-Integer8-64 | after | 0.014916 | 0.000228 |
| interval-width-Integer8-256 | before | 0.017645 | 0.000265 |
| interval-width-Integer8-256 | after | 0.019411 | 0.000122 |
| interval-width-Integer16-64 | before | 0.014177 | 0.000236 |
| interval-width-Integer16-64 | after | 0.014597 | 0.000369 |
| interval-width-Integer16-256 | before | 0.017296 | 0.000262 |
| interval-width-Integer16-256 | after | 0.019418 | 0.000547 |
| interval-width-Integer32-64 | before | 0.014197 | 0.000378 |
| interval-width-Integer32-64 | after | 0.014724 | 0.000435 |
| interval-width-Integer32-256 | before | 0.017572 | 0.000410 |
| interval-width-Integer32-256 | after | 0.019194 | 0.000281 |
| interval-width-Integer64-64 | before | 0.014637 | 0.000774 |
| interval-width-Integer64-64 | after | 0.014601 | 0.000372 |
| interval-width-Integer64-256 | before | 0.017429 | 0.000190 |
| interval-width-Integer64-256 | after | 0.019096 | 0.000150 |
| interval-width-UnsignedInteger16-64 | before | 0.014250 | 0.000194 |
| interval-width-UnsignedInteger16-64 | after | 0.014763 | 0.000341 |
| interval-width-UnsignedInteger16-256 | before | 0.017070 | 0.000364 |
| interval-width-UnsignedInteger16-256 | after | 0.018702 | 0.000173 |
| interval-width-UnsignedInteger32-64 | before | 0.014348 | 0.000193 |
| interval-width-UnsignedInteger32-64 | after | 0.014601 | 0.000221 |
| interval-width-UnsignedInteger32-256 | before | 0.016971 | 0.000229 |
| interval-width-UnsignedInteger32-256 | after | 0.018916 | 0.000492 |
| interval-width-UnsignedInteger64-64 | before | 0.014102 | 0.000413 |
| interval-width-UnsignedInteger64-64 | after | 0.014952 | 0.000347 |
| interval-width-UnsignedInteger64-256 | before | 0.016996 | 0.000385 |
| interval-width-UnsignedInteger64-256 | after | 0.018915 | 0.000317 |
| property-seven-24-20-1000-all-ok | before | 0.043081 | 0.000844 |
| property-seven-24-20-1000-all-ok | after | 0.042772 | 0.001206 |
| property-seven-24-20-1000-always-error | before | 0.040812 | 0.000537 |
| property-seven-24-20-1000-always-error | after | 0.041252 | 0.000819 |
| property-distinct-24-20-1000-all-ok | before | 0.041313 | 0.000243 |
| property-distinct-24-20-1000-all-ok | after | 0.041929 | 0.000465 |
| property-distinct-24-20-1000-always-error | before | 0.040734 | 0.000951 |
| property-distinct-24-20-1000-always-error | after | 0.041517 | 0.000521 |
| property-zero-24-20-1000-all-ok | before | 0.041624 | 0.000803 |
| property-zero-24-20-1000-all-ok | after | 0.042581 | 0.000493 |
| property-zero-24-20-1000-always-error | before | 0.042110 | 0.000993 |
| property-zero-24-20-1000-always-error | after | 0.042494 | 0.000902 |
| property-max-24-20-1000-all-ok | before | 0.043701 | 0.000700 |
| property-max-24-20-1000-all-ok | after | 0.043936 | 0.001192 |
| property-max-24-20-1000-always-error | before | 0.042040 | 0.000553 |
| property-max-24-20-1000-always-error | after | 0.041556 | 0.000685 |
| order-string-candidates | before | 0.041282 | 0.001116 |
| order-string-candidates | after | 0.041977 | 0.001099 |
| order-string-all-ok | before | 0.041387 | 0.000583 |
| order-string-all-ok | after | 0.041824 | 0.000589 |
| order-string-always-error | before | 0.041751 | 0.000469 |
| order-string-always-error | after | 0.041845 | 0.000610 |
| order-map-candidates | before | 0.042106 | 0.000752 |
| order-map-candidates | after | 0.042246 | 0.000475 |
| order-map-all-ok | before | 0.041508 | 0.000700 |
| order-map-all-ok | after | 0.042182 | 0.001295 |
| order-map-always-error | before | 0.041396 | 0.000410 |
| order-map-always-error | after | 0.041715 | 0.000847 |
| order-record-candidates | before | 0.041482 | 0.000490 |
| order-record-candidates | after | 0.041993 | 0.000515 |
| order-record-all-ok | before | 0.042744 | 0.000809 |
| order-record-all-ok | after | 0.042329 | 0.000432 |
| order-record-always-error | before | 0.041935 | 0.001023 |
| order-record-always-error | after | 0.042319 | 0.000375 |
| build-string-builder-8-0 | before | 0.016583 | 0.000408 |
| build-string-builder-8-0 | after | 0.016716 | 0.000195 |
| build-string-builder-all-8-0 | before | 0.016871 | 0.000262 |
| build-string-builder-all-8-0 | after | 0.016823 | 0.000113 |
| build-string-concatenate-8-0 | before | 0.016742 | 0.000683 |
| build-string-concatenate-8-0 | after | 0.017068 | 0.000231 |
| build-string-join-8-0 | before | 0.016489 | 0.000272 |
| build-string-join-8-0 | after | 0.016590 | 0.000361 |
| build-list-builder-8-0 | before | 0.016808 | 0.000158 |
| build-list-builder-8-0 | after | 0.016683 | 0.000647 |
| build-list-builder-all-8-0 | before | 0.016611 | 0.000331 |
| build-list-builder-all-8-0 | after | 0.016745 | 0.000183 |
| build-list-concatenate-8-0 | before | 0.017239 | 0.000430 |
| build-list-concatenate-8-0 | after | 0.017096 | 0.000597 |
| build-list-fold-8-0 | before | 0.016894 | 0.000130 |
| build-list-fold-8-0 | after | 0.016727 | 0.000291 |
| build-bytes-builder-8-0 | before | 0.017094 | 0.000805 |
| build-bytes-builder-8-0 | after | 0.017266 | 0.000477 |
| build-bytes-builder-all-8-0 | before | 0.017064 | 0.000199 |
| build-bytes-builder-all-8-0 | after | 0.017009 | 0.000211 |
| build-bytes-concatenate-8-0 | before | 0.016914 | 0.000181 |
| build-bytes-concatenate-8-0 | after | 0.017033 | 0.000653 |
| patterns-integer-100 | before | 0.014704 | 0.000345 |
| patterns-integer-100 | after | 0.015035 | 0.000252 |
| codegen-let-100 | before | 0.017786 | 0.000220 |
| codegen-let-100 | after | 0.017952 | 0.000268 |
| bridge-shared-8 | before | 0.004631 | 0.000153 |
| bridge-shared-8 | after | 0.004406 | 0.000474 |
| external-tests-normal-1 | before | 0.018653 | 0.000337 |
| external-tests-normal-1 | after | 0.018700 | 0.000361 |
| runtime-fib-short | before | 0.018520 | 0.000231 |
| runtime-fib-short | after | 0.018638 | 0.000097 |
| runtime-loop-short | before | 0.024499 | 0.000280 |
| runtime-loop-short | after | 0.024255 | 0.000235 |
| runtime-list-short | before | 0.030153 | 0.000676 |
| runtime-list-short | after | 0.030099 | 0.000216 |
| runtime-tree-short | before | 0.018889 | 0.000243 |
| runtime-tree-short | after | 0.019114 | 0.000081 |
| runtime-eval-short | before | 0.022621 | 0.000283 |
| runtime-eval-short | after | 0.022931 | 0.000322 |
| runtime-string-short | before | 0.017629 | 0.000299 |
| runtime-string-short | after | 0.017567 | 0.000219 |
| runtime-println-short | before | 0.017879 | 0.000348 |
| runtime-println-short | after | 0.017955 | 0.000291 |
| runtime-lines-short | before | 0.019163 | 0.000690 |
| runtime-lines-short | after | 0.019181 | 0.000560 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.6125e-05 | 6.67e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.208e-06 | 9.16e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.9333e-05 | 1.708e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.4917e-05 | 1.625e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.792e-06 | 4.17e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.8583e-05 | 1.208e-06 |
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
    "before": "d45496400db21773da4f023bef74f74e64711f4b",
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
| functions-main-64-0 | 判定不能 | None | 0.002 |
| functions-main-256-0 | 判定不能 | None | 0.002 |
| functions-main-1000-0 | 判定不能 | None | 0.0021882249999999105 |
| functions-main-1000-1 | 判定不能 | None | 0.0022372875000000294 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 達成 | 0.001972583000000583 | 0.002880474999999905 |
| functions-args-1000-1 | 達成 | 0.0015462909999985897 | 0.002881891700000061 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002235641699999924 |
| functions-modules-1000-1 | 判定不能 | None | 0.002217187499999973 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.0020961041999999707 |
| higher-0-300 | 達成 | 0.001231208999998401 | 0.003063137500000046 |
| higher-1-300 | 達成 | 0.002416082999999958 | 0.0033745791999999497 |
| classes-300 | 達成 | -0.006971333000002744 | 0.00501672080000013 |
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
| interval-range-0 | 判定不能 | None | 0.0021299708000000806 |
| interval-range-64 | 判定不能 | None | 0.00259686660000007 |
| interval-range-256 | 判定不能 | None | 0.004032158400000085 |
| interval-http-0 | 判定不能 | None | 0.0021636416999999855 |
| interval-http-64 | 判定不能 | None | 0.0025538375000000004 |
| interval-http-256 | 達成 | 0.0013272919999955946 | 0.0033883500000001735 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 達成 | 0.0017658750000038026 | 0.002 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 退行の疑い | 0.0021216670000008264 | 0.002 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 達成 | 0.001622208999997099 | 0.002 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 達成 | 0.0016671679999973321 | 0.002 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 達成 | 0.0016317920000012975 | 0.002 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 達成 | 0.0019455840000013325 | 0.002 |
| interval-width-UnsignedInteger64-64 | 達成 | 0.0008499999999997954 | 0.002 |
| interval-width-UnsignedInteger64-256 | 達成 | 0.0019196239999992315 | 0.002 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004308100000000081 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.0040811582999999985 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.004131266699999969 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004073383300000089 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004162399999999878 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004211008299999719 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004370062499999961 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004203991700000387 |
| order-string-candidates | 判定不能 | None | 0.0041282334000001695 |
| order-string-all-ok | 判定不能 | None | 0.004138691699999697 |
| order-string-always-error | 判定不能 | None | 0.004175137500000404 |
| order-map-candidates | 判定不能 | None | 0.004210612499999655 |
| order-map-all-ok | 判定不能 | None | 0.004150824999999969 |
| order-map-always-error | 判定不能 | None | 0.004139587499999919 |
| order-record-candidates | 判定不能 | None | 0.004148158299999949 |
| order-record-all-ok | 判定不能 | None | 0.0042743500000000266 |
| order-record-always-error | 判定不能 | None | 0.004193529199999802 |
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
| runtime-loop-short | 判定不能 | None | 0.002449870800000298 |
| runtime-list-short | 判定不能 | None | 0.0030152999999998546 |
| runtime-tree-short | 判定不能 | None | 0.002 |
| runtime-eval-short | 判定不能 | None | 0.0022620666999998208 |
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
    "verify": 1.331930667,
    "cli": 5.474943749000001,
    "warmup": 0.6108397950000084,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.1174318330000004,
    "cli": 12.353096207999997,
    "warmup": 1.4751194199999844,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.4607392090000006,
    "cli": 9.996749543000014,
    "warmup": 1.4335951670000036,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.371560584,
    "cli": 3.6705115829999926,
    "warmup": 0.37296812499996435,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.10131004199999971,
    "cli": 0.2854497080000016,
    "warmup": 0.030861833000003003,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03558491700000044,
    "cli": 0.34189562499999937,
    "warmup": 0.03598274999999518,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.008853624999999532,
    "cli": 0.20629829100000308,
    "warmup": 0.009813748999995653,
    "probe_warmup": 0.00794175000000763,
    "rss": 0,
    "stages": 0.038303705999993554,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.038652958000000126,
    "cli": 0.35332050000000237,
    "warmup": 0.03705445800000007,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.1862617499999999
  },
  "runtime": {
    "verify": 0.3452694999999997,
    "cli": 3.0168980839999904,
    "warmup": 0.3412015849999861,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
