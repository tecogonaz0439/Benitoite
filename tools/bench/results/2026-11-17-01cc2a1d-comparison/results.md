# 版どうしの性能比較

候補: `01cc2a1d60996e964095cf05ad9a3deb08217f7a`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.015672 | 0.000247 |
| functions-main-0-0 | after | 0.015228 | 0.000219 |
| functions-main-0-1 | before | 0.015486 | 0.001062 |
| functions-main-0-1 | after | 0.015416 | 0.000917 |
| functions-main-64-0 | before | 0.016199 | 0.000367 |
| functions-main-64-0 | after | 0.016066 | 0.000327 |
| functions-main-256-0 | before | 0.017571 | 0.000199 |
| functions-main-256-0 | after | 0.017643 | 0.001015 |
| functions-main-1000-0 | before | 0.024711 | 0.000393 |
| functions-main-1000-0 | after | 0.024909 | 0.000322 |
| functions-main-1000-1 | before | 0.024152 | 0.000728 |
| functions-main-1000-1 | after | 0.024265 | 0.000114 |
| functions-args-0-0 | before | 0.015713 | 0.000556 |
| functions-args-0-0 | after | 0.015345 | 0.000891 |
| functions-args-0-1 | before | 0.016090 | 0.000484 |
| functions-args-0-1 | after | 0.015931 | 0.000687 |
| functions-args-1000-0 | before | 0.033832 | 0.001467 |
| functions-args-1000-0 | after | 0.035041 | 0.001066 |
| functions-args-1000-1 | before | 0.033690 | 0.001689 |
| functions-args-1000-1 | after | 0.035060 | 0.001171 |
| functions-modules-0-0 | before | 0.016595 | 0.000756 |
| functions-modules-0-0 | after | 0.016601 | 0.001516 |
| functions-modules-0-1 | before | 0.016694 | 0.000803 |
| functions-modules-0-1 | after | 0.016011 | 0.000596 |
| functions-modules-1000-0 | before | 0.028179 | 0.001456 |
| functions-modules-1000-0 | after | 0.029980 | 0.004226 |
| functions-modules-1000-1 | before | 0.027439 | 0.000880 |
| functions-modules-1000-1 | after | 0.027479 | 0.000544 |
| existing-fib | before | 0.016677 | 0.000961 |
| existing-fib | after | 0.016657 | 0.000322 |
| existing-loop | before | 0.017745 | 0.000721 |
| existing-loop | after | 0.017442 | 0.000611 |
| existing-string | before | 0.017564 | 0.000871 |
| existing-string | after | 0.016641 | 0.001604 |
| higher-0-0 | before | 0.017883 | 0.000602 |
| higher-0-0 | after | 0.018817 | 0.001351 |
| higher-1-0 | before | 0.020609 | 0.000527 |
| higher-1-0 | after | 0.020427 | 0.000468 |
| classes-0 | before | 0.026989 | 0.001235 |
| classes-0 | after | 0.027235 | 0.002285 |
| higher-0-300 | before | 0.039940 | 0.002073 |
| higher-0-300 | after | 0.038933 | 0.003291 |
| higher-1-300 | before | 0.047780 | 0.003459 |
| higher-1-300 | after | 0.044223 | 0.004257 |
| classes-300 | before | 0.050406 | 0.002099 |
| classes-300 | after | 0.050946 | 0.001086 |
| depth-0-8 | before | 0.017885 | 0.000429 |
| depth-0-8 | after | 0.017752 | 0.001228 |
| depth-1-8 | before | 0.018389 | 0.000500 |
| depth-1-8 | after | 0.018481 | 0.000629 |
| f1-nofail-call | before | 0.017266 | 0.000113 |
| f1-nofail-call | after | 0.017144 | 0.000244 |
| f1-join-effects | before | 0.016711 | 0.000824 |
| f1-join-effects | after | 0.017043 | 0.000722 |
| control-16.3 | before | 0.016061 | 0.000321 |
| control-16.3 | after | 0.016233 | 0.000679 |
| interval-bind-64 | before | 0.016765 | 0.000569 |
| interval-bind-64 | after | 0.016380 | 0.000413 |
| interval-bind-256 | before | 0.018828 | 0.004068 |
| interval-bind-256 | after | 0.018939 | 0.001817 |
| interval-add-64 | before | 0.019030 | 0.000470 |
| interval-add-64 | after | 0.019587 | 0.000645 |
| interval-add-256 | before | 0.019175 | 0.000533 |
| interval-add-256 | after | 0.019375 | 0.000482 |
| interval-flow-64 | before | 0.018367 | 0.000688 |
| interval-flow-64 | after | 0.018748 | 0.001271 |
| interval-flow-256 | before | 0.021570 | 0.000749 |
| interval-flow-256 | after | 0.023377 | 0.002966 |
| interval-range-0 | before | 0.024585 | 0.001001 |
| interval-range-0 | after | 0.024699 | 0.001269 |
| interval-range-64 | before | 0.034360 | 0.005407 |
| interval-range-64 | after | 0.034985 | 0.003374 |
| interval-range-256 | before | 0.054214 | 0.001317 |
| interval-range-256 | after | 0.055216 | 0.002235 |
| interval-http-0 | before | 0.024588 | 0.000512 |
| interval-http-0 | after | 0.025227 | 0.001992 |
| interval-http-64 | before | 0.031226 | 0.001579 |
| interval-http-64 | after | 0.030422 | 0.001249 |
| interval-http-256 | before | 0.048617 | 0.006149 |
| interval-http-256 | after | 0.049352 | 0.004448 |
| interval-width-Integer8-64 | before | 0.018437 | 0.000787 |
| interval-width-Integer8-64 | after | 0.018152 | 0.000619 |
| interval-width-Integer8-256 | before | 0.024251 | 0.002392 |
| interval-width-Integer8-256 | after | 0.024496 | 0.002448 |
| interval-width-Integer16-64 | before | 0.018800 | 0.001754 |
| interval-width-Integer16-64 | after | 0.018646 | 0.000386 |
| interval-width-Integer16-256 | before | 0.023150 | 0.000885 |
| interval-width-Integer16-256 | after | 0.024144 | 0.003446 |
| interval-width-Integer32-64 | before | 0.018440 | 0.000742 |
| interval-width-Integer32-64 | after | 0.018690 | 0.000541 |
| interval-width-Integer32-256 | before | 0.023367 | 0.001327 |
| interval-width-Integer32-256 | after | 0.024652 | 0.001901 |
| interval-width-Integer64-64 | before | 0.020246 | 0.002183 |
| interval-width-Integer64-64 | after | 0.019343 | 0.002828 |
| interval-width-Integer64-256 | before | 0.024851 | 0.002472 |
| interval-width-Integer64-256 | after | 0.026262 | 0.002128 |
| interval-width-UnsignedInteger16-64 | before | 0.019261 | 0.002338 |
| interval-width-UnsignedInteger16-64 | after | 0.017995 | 0.000901 |
| interval-width-UnsignedInteger16-256 | before | 0.022412 | 0.000900 |
| interval-width-UnsignedInteger16-256 | after | 0.022242 | 0.001109 |
| interval-width-UnsignedInteger32-64 | before | 0.016937 | 0.001029 |
| interval-width-UnsignedInteger32-64 | after | 0.017826 | 0.000935 |
| interval-width-UnsignedInteger32-256 | before | 0.021256 | 0.000487 |
| interval-width-UnsignedInteger32-256 | after | 0.022515 | 0.000933 |
| interval-width-UnsignedInteger64-64 | before | 0.017004 | 0.001412 |
| interval-width-UnsignedInteger64-64 | after | 0.016974 | 0.002148 |
| interval-width-UnsignedInteger64-256 | before | 0.022076 | 0.001028 |
| interval-width-UnsignedInteger64-256 | after | 0.022271 | 0.000797 |
| property-seven-24-20-1000-all-ok | before | 0.045898 | 0.000796 |
| property-seven-24-20-1000-all-ok | after | 0.046646 | 0.000477 |
| property-seven-24-20-1000-always-error | before | 0.044962 | 0.000693 |
| property-seven-24-20-1000-always-error | after | 0.044822 | 0.000517 |
| property-distinct-24-20-1000-all-ok | before | 0.045055 | 0.000701 |
| property-distinct-24-20-1000-all-ok | after | 0.045051 | 0.001426 |
| property-distinct-24-20-1000-always-error | before | 0.045436 | 0.000388 |
| property-distinct-24-20-1000-always-error | after | 0.045545 | 0.000390 |
| property-zero-24-20-1000-all-ok | before | 0.046123 | 0.000835 |
| property-zero-24-20-1000-all-ok | after | 0.046074 | 0.000942 |
| property-zero-24-20-1000-always-error | before | 0.045216 | 0.000970 |
| property-zero-24-20-1000-always-error | after | 0.046355 | 0.001661 |
| property-max-24-20-1000-all-ok | before | 0.046220 | 0.000702 |
| property-max-24-20-1000-all-ok | after | 0.046764 | 0.000758 |
| property-max-24-20-1000-always-error | before | 0.045424 | 0.000712 |
| property-max-24-20-1000-always-error | after | 0.045158 | 0.000330 |
| order-string-candidates | before | 0.044913 | 0.000249 |
| order-string-candidates | after | 0.045394 | 0.000840 |
| order-string-all-ok | before | 0.046173 | 0.000976 |
| order-string-all-ok | after | 0.045929 | 0.000646 |
| order-string-always-error | before | 0.045931 | 0.002406 |
| order-string-always-error | after | 0.047815 | 0.002609 |
| order-map-candidates | before | 0.048246 | 0.001163 |
| order-map-candidates | after | 0.050073 | 0.001120 |
| order-map-all-ok | before | 0.047460 | 0.001770 |
| order-map-all-ok | after | 0.047456 | 0.000817 |
| order-map-always-error | before | 0.045406 | 0.000663 |
| order-map-always-error | after | 0.045739 | 0.000496 |
| order-record-candidates | before | 0.045455 | 0.000526 |
| order-record-candidates | after | 0.046074 | 0.000741 |
| order-record-all-ok | before | 0.046504 | 0.001743 |
| order-record-all-ok | after | 0.047241 | 0.000517 |
| order-record-always-error | before | 0.046994 | 0.000597 |
| order-record-always-error | after | 0.046186 | 0.000571 |
| build-string-builder-8-0 | before | 0.019344 | 0.000686 |
| build-string-builder-8-0 | after | 0.018937 | 0.000579 |
| build-string-builder-all-8-0 | before | 0.018155 | 0.000843 |
| build-string-builder-all-8-0 | after | 0.018732 | 0.000710 |
| build-string-concatenate-8-0 | before | 0.018351 | 0.000302 |
| build-string-concatenate-8-0 | after | 0.018466 | 0.000138 |
| build-string-join-8-0 | before | 0.018973 | 0.000628 |
| build-string-join-8-0 | after | 0.018790 | 0.000354 |
| build-list-builder-8-0 | before | 0.019175 | 0.000736 |
| build-list-builder-8-0 | after | 0.019076 | 0.000177 |
| build-list-builder-all-8-0 | before | 0.018717 | 0.000357 |
| build-list-builder-all-8-0 | after | 0.018657 | 0.000270 |
| build-list-concatenate-8-0 | before | 0.019203 | 0.000247 |
| build-list-concatenate-8-0 | after | 0.019281 | 0.000192 |
| build-list-fold-8-0 | before | 0.019117 | 0.000327 |
| build-list-fold-8-0 | after | 0.019137 | 0.000245 |
| build-bytes-builder-8-0 | before | 0.019400 | 0.000740 |
| build-bytes-builder-8-0 | after | 0.019139 | 0.000790 |
| build-bytes-builder-all-8-0 | before | 0.018814 | 0.000228 |
| build-bytes-builder-all-8-0 | after | 0.018869 | 0.000203 |
| build-bytes-concatenate-8-0 | before | 0.018471 | 0.000445 |
| build-bytes-concatenate-8-0 | after | 0.018672 | 0.000493 |
| patterns-integer-100 | before | 0.016828 | 0.000302 |
| patterns-integer-100 | after | 0.016723 | 0.000178 |
| codegen-let-100 | before | 0.020066 | 0.000240 |
| codegen-let-100 | after | 0.020017 | 0.000509 |
| bridge-shared-8 | before | 0.005654 | 0.000248 |
| bridge-shared-8 | after | 0.005436 | 0.000841 |
| external-tests-normal-1 | before | 0.021338 | 0.001413 |
| external-tests-normal-1 | after | 0.022254 | 0.001885 |
| runtime-fib-short | before | 0.021243 | 0.000388 |
| runtime-fib-short | after | 0.021622 | 0.000658 |
| runtime-loop-short | before | 0.029366 | 0.000594 |
| runtime-loop-short | after | 0.029456 | 0.003693 |
| runtime-list-short | before | 0.038326 | 0.002058 |
| runtime-list-short | after | 0.037812 | 0.001793 |
| runtime-tree-short | before | 0.023719 | 0.001032 |
| runtime-tree-short | after | 0.023087 | 0.001362 |
| runtime-eval-short | before | 0.025695 | 0.001047 |
| runtime-eval-short | after | 0.026756 | 0.000857 |
| runtime-string-short | before | 0.020687 | 0.000462 |
| runtime-string-short | after | 0.020772 | 0.000505 |
| runtime-println-short | before | 0.020411 | 0.000145 |
| runtime-println-short | after | 0.020522 | 0.000433 |
| runtime-lines-short | before | 0.021472 | 0.000441 |
| runtime-lines-short | after | 0.021677 | 0.000379 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 2.025e-05 | 9.58e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.625e-06 | 2.92e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 2.3542e-05 | 1.126e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.95e-05 | 1.749e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.708e-06 | 2.92e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 2.3208e-05 | 1.915e-06 |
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
    "before": "303cb67485ed78eeb37a66d66db215fc54962e8e",
    "after": "01cc2a1d60996e964095cf05ad9a3deb08217f7a"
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
| functions-main-1000-0 | 判定不能 | None | 0.0024711499999995113 |
| functions-main-1000-1 | 判定不能 | None | 0.0024151834000008423 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0033831541000012067 |
| functions-args-1000-1 | 判定不能 | None | 0.00336895410000011 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.0028178708000012875 |
| functions-modules-1000-1 | 判定不能 | None | 0.0027438917000012 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.0020609207999996216 |
| classes-0 | 判定不能 | None | 0.002698891700001127 |
| higher-0-300 | 判定不能 | None | 0.0039940374999986265 |
| higher-1-300 | 判定不能 | None | 0.004778004199999942 |
| classes-300 | 判定不能 | None | 0.005040612499999497 |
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
| interval-flow-256 | 判定不能 | None | 0.0021569916999993667 |
| interval-range-0 | 判定不能 | None | 0.0024584875000016383 |
| interval-range-64 | 判定不能 | None | 0.003436033299999508 |
| interval-range-256 | 判定不能 | None | 0.005421387500001629 |
| interval-http-0 | 判定不能 | None | 0.002458758400001671 |
| interval-http-64 | 判定不能 | None | 0.0031226250000003122 |
| interval-http-256 | 判定不能 | None | 0.004861716699997487 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002425116699998853 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.0023150458000003485 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.0023366999999979046 |
| interval-width-Integer64-64 | 判定不能 | None | 0.0020245790999979365 |
| interval-width-Integer64-256 | 判定不能 | None | 0.0024850624999999127 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.0022412000000002763 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.0021255709000001844 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.0022076459000004434 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004589774999999463 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004496191700002328 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.004505474999999137 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004543620800001236 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004612341699998979 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004521562500002574 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004621979200001647 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004542429199997855 |
| order-string-candidates | 判定不能 | None | 0.004491262500002336 |
| order-string-all-ok | 判定不能 | None | 0.004617333400000235 |
| order-string-always-error | 判定不能 | None | 0.004593141700001979 |
| order-map-candidates | 判定不能 | None | 0.004824600000000601 |
| order-map-all-ok | 判定不能 | None | 0.004746004099999368 |
| order-map-always-error | 判定不能 | None | 0.004540645800000221 |
| order-record-candidates | 判定不能 | None | 0.004545462500001918 |
| order-record-all-ok | 判定不能 | None | 0.004650383300000271 |
| order-record-always-error | 判定不能 | None | 0.004699362499999893 |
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
| runtime-fib-short | 判定不能 | None | 0.0021242583000002924 |
| runtime-loop-short | 判定不能 | None | 0.002936616699997785 |
| runtime-list-short | 判定不能 | None | 0.0038325500000013337 |
| runtime-tree-short | 判定不能 | None | 0.0023719375000013088 |
| runtime-eval-short | 判定不能 | None | 0.0025694541000007122 |
| runtime-string-short | 判定不能 | None | 0.0020687124999994922 |
| runtime-println-short | 判定不能 | None | 0.0020411499999994477 |
| runtime-lines-short | 判定不能 | None | 0.002147245799997677 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.0020066124999999603 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 判定不能 | None | 0.0021338291000006396 |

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
    "verify": 2.343708332999995,
    "cli": 6.319421291999987,
    "warmup": 0.7029701230000569,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.5850494580000145,
    "cli": 15.559289127,
    "warmup": 1.868540949000078,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.6016061250000178,
    "cli": 11.087728499000008,
    "warmup": 1.5696916239999439,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.4216670830000169,
    "cli": 4.113209834999992,
    "warmup": 0.4137771680000242,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.11121949999997582,
    "cli": 0.32223620799999253,
    "warmup": 0.033601416999999856,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.04029891700000121,
    "cli": 0.3854462920000117,
    "warmup": 0.04026491600001236,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010531833000015922,
    "cli": 0.23526274999997554,
    "warmup": 0.01045587499999101,
    "probe_warmup": 0.013675917000000481,
    "rss": 0,
    "stages": 0.06044316700001673,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04622183300000415,
    "cli": 0.4160305830000084,
    "warmup": 0.04293887500000437,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.2140050819999999
  },
  "runtime": {
    "verify": 0.3848042089999808,
    "cli": 3.57624716899997,
    "warmup": 0.39755558500002053,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
