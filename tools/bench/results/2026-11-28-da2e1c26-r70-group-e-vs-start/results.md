# 版どうしの性能比較

候補: `da2e1c26426f8f0409c893f9aaf0beffccf5535c`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009512 | 0.000602 |
| functions-main-0-0 | after | 0.009709 | 0.000172 |
| functions-main-0-1 | before | 0.009644 | 0.001082 |
| functions-main-0-1 | after | 0.009820 | 0.000235 |
| functions-main-64-0 | before | 0.009965 | 0.001135 |
| functions-main-64-0 | after | 0.010029 | 0.000575 |
| functions-main-256-0 | before | 0.011353 | 0.000679 |
| functions-main-256-0 | after | 0.011628 | 0.000310 |
| functions-main-1000-0 | before | 0.017342 | 0.000246 |
| functions-main-1000-0 | after | 0.017802 | 0.000533 |
| functions-main-1000-1 | before | 0.017801 | 0.000560 |
| functions-main-1000-1 | after | 0.017774 | 0.000343 |
| functions-args-0-0 | before | 0.009379 | 0.000258 |
| functions-args-0-0 | after | 0.009217 | 0.000539 |
| functions-args-0-1 | before | 0.009302 | 0.000257 |
| functions-args-0-1 | after | 0.009542 | 0.000294 |
| functions-args-1000-0 | before | 0.026442 | 0.000561 |
| functions-args-1000-0 | after | 0.026273 | 0.000425 |
| functions-args-1000-1 | before | 0.025777 | 0.000561 |
| functions-args-1000-1 | after | 0.026099 | 0.000761 |
| functions-modules-0-0 | before | 0.009583 | 0.000201 |
| functions-modules-0-0 | after | 0.009208 | 0.000361 |
| functions-modules-0-1 | before | 0.009463 | 0.000316 |
| functions-modules-0-1 | after | 0.009301 | 0.000155 |
| functions-modules-1000-0 | before | 0.018450 | 0.000555 |
| functions-modules-1000-0 | after | 0.018612 | 0.000547 |
| functions-modules-1000-1 | before | 0.018663 | 0.000308 |
| functions-modules-1000-1 | after | 0.018632 | 0.000477 |
| existing-fib | before | 0.011171 | 0.000224 |
| existing-fib | after | 0.011013 | 0.000192 |
| existing-loop | before | 0.011206 | 0.000197 |
| existing-loop | after | 0.011500 | 0.000665 |
| existing-string | before | 0.012105 | 0.000934 |
| existing-string | after | 0.011412 | 0.000615 |
| higher-0-0 | before | 0.009715 | 0.000365 |
| higher-0-0 | after | 0.009742 | 0.000434 |
| higher-1-0 | before | 0.009698 | 0.000303 |
| higher-1-0 | after | 0.009640 | 0.000210 |
| classes-0 | before | 0.012276 | 0.000283 |
| classes-0 | after | 0.012239 | 0.000426 |
| higher-0-300 | before | 0.031346 | 0.000870 |
| higher-0-300 | after | 0.030474 | 0.001086 |
| higher-1-300 | before | 0.032787 | 0.000686 |
| higher-1-300 | after | 0.033108 | 0.000979 |
| classes-300 | before | 0.038608 | 0.000857 |
| classes-300 | after | 0.038997 | 0.000674 |
| depth-0-8 | before | 0.010646 | 0.000174 |
| depth-0-8 | after | 0.010798 | 0.000357 |
| depth-1-8 | before | 0.010904 | 0.000233 |
| depth-1-8 | after | 0.010868 | 0.000401 |
| f1-nofail-call | before | 0.009841 | 0.000138 |
| f1-nofail-call | after | 0.009423 | 0.000154 |
| f1-join-effects | before | 0.009781 | 0.000267 |
| f1-join-effects | after | 0.009961 | 0.000489 |
| control-16.3 | before | 0.009649 | 0.000270 |
| control-16.3 | after | 0.009460 | 0.000268 |
| interval-bind-64 | before | 0.009643 | 0.000358 |
| interval-bind-64 | after | 0.009602 | 0.000377 |
| interval-bind-256 | before | 0.010154 | 0.000113 |
| interval-bind-256 | after | 0.010525 | 0.000284 |
| interval-add-64 | before | 0.009897 | 0.000415 |
| interval-add-64 | after | 0.009805 | 0.000919 |
| interval-add-256 | before | 0.012231 | 0.000408 |
| interval-add-256 | after | 0.012081 | 0.000456 |
| interval-flow-64 | before | 0.011045 | 0.000315 |
| interval-flow-64 | after | 0.011001 | 0.000179 |
| interval-flow-256 | before | 0.015791 | 0.000132 |
| interval-flow-256 | after | 0.015956 | 0.000378 |
| interval-range-0 | before | 0.012342 | 0.000177 |
| interval-range-0 | after | 0.012629 | 0.000250 |
| interval-range-64 | before | 0.025931 | 0.000692 |
| interval-range-64 | after | 0.026877 | 0.000994 |
| interval-range-256 | before | 0.067623 | 0.002143 |
| interval-range-256 | after | 0.066167 | 0.003175 |
| interval-http-0 | before | 0.012868 | 0.000215 |
| interval-http-0 | after | 0.013034 | 0.000354 |
| interval-http-64 | before | 0.017448 | 0.000116 |
| interval-http-64 | after | 0.017681 | 0.000631 |
| interval-http-256 | before | 0.029212 | 0.001817 |
| interval-http-256 | after | 0.029552 | 0.000771 |
| interval-width-Integer8-64 | before | 0.010937 | 0.000230 |
| interval-width-Integer8-64 | after | 0.011002 | 0.000113 |
| interval-width-Integer8-256 | before | 0.016172 | 0.000234 |
| interval-width-Integer8-256 | after | 0.016171 | 0.000392 |
| interval-width-Integer16-64 | before | 0.011003 | 0.000391 |
| interval-width-Integer16-64 | after | 0.011106 | 0.000450 |
| interval-width-Integer16-256 | before | 0.016049 | 0.000299 |
| interval-width-Integer16-256 | after | 0.016758 | 0.000642 |
| interval-width-Integer32-64 | before | 0.011077 | 0.000182 |
| interval-width-Integer32-64 | after | 0.011266 | 0.000281 |
| interval-width-Integer32-256 | before | 0.016240 | 0.000305 |
| interval-width-Integer32-256 | after | 0.016284 | 0.000675 |
| interval-width-Integer64-64 | before | 0.011155 | 0.000318 |
| interval-width-Integer64-64 | after | 0.011188 | 0.000180 |
| interval-width-Integer64-256 | before | 0.016265 | 0.000309 |
| interval-width-Integer64-256 | after | 0.016444 | 0.000400 |
| interval-width-UnsignedInteger16-64 | before | 0.011072 | 0.000200 |
| interval-width-UnsignedInteger16-64 | after | 0.010987 | 0.000070 |
| interval-width-UnsignedInteger16-256 | before | 0.016109 | 0.001033 |
| interval-width-UnsignedInteger16-256 | after | 0.016039 | 0.000530 |
| interval-width-UnsignedInteger32-64 | before | 0.010784 | 0.000157 |
| interval-width-UnsignedInteger32-64 | after | 0.010719 | 0.000185 |
| interval-width-UnsignedInteger32-256 | before | 0.015709 | 0.000250 |
| interval-width-UnsignedInteger32-256 | after | 0.016065 | 0.000400 |
| interval-width-UnsignedInteger64-64 | before | 0.010839 | 0.000105 |
| interval-width-UnsignedInteger64-64 | after | 0.010864 | 0.000119 |
| interval-width-UnsignedInteger64-256 | before | 0.015652 | 0.000436 |
| interval-width-UnsignedInteger64-256 | after | 0.015394 | 0.000673 |
| property-seven-24-20-1000-all-ok | before | 0.026340 | 0.000366 |
| property-seven-24-20-1000-all-ok | after | 0.026230 | 0.000846 |
| property-seven-24-20-1000-always-error | before | 0.025253 | 0.000582 |
| property-seven-24-20-1000-always-error | after | 0.024551 | 0.000415 |
| property-distinct-24-20-1000-all-ok | before | 0.025226 | 0.000352 |
| property-distinct-24-20-1000-all-ok | after | 0.025235 | 0.000586 |
| property-distinct-24-20-1000-always-error | before | 0.024696 | 0.000656 |
| property-distinct-24-20-1000-always-error | after | 0.024866 | 0.000724 |
| property-zero-24-20-1000-all-ok | before | 0.026066 | 0.000556 |
| property-zero-24-20-1000-all-ok | after | 0.025815 | 0.000313 |
| property-zero-24-20-1000-always-error | before | 0.024419 | 0.000503 |
| property-zero-24-20-1000-always-error | after | 0.024669 | 0.000309 |
| property-max-24-20-1000-all-ok | before | 0.026225 | 0.000167 |
| property-max-24-20-1000-all-ok | after | 0.026379 | 0.000549 |
| property-max-24-20-1000-always-error | before | 0.024611 | 0.000321 |
| property-max-24-20-1000-always-error | after | 0.025129 | 0.000740 |
| order-string-candidates | before | 0.022270 | 0.000475 |
| order-string-candidates | after | 0.022088 | 0.000758 |
| order-string-all-ok | before | 0.025029 | 0.000526 |
| order-string-all-ok | after | 0.024817 | 0.000385 |
| order-string-always-error | before | 0.024009 | 0.000160 |
| order-string-always-error | after | 0.024356 | 0.000756 |
| order-map-candidates | before | 0.023133 | 0.000416 |
| order-map-candidates | after | 0.023686 | 0.000548 |
| order-map-all-ok | before | 0.025489 | 0.000169 |
| order-map-all-ok | after | 0.025593 | 0.000712 |
| order-map-always-error | before | 0.025600 | 0.000710 |
| order-map-always-error | after | 0.025454 | 0.000773 |
| order-record-candidates | before | 0.020582 | 0.000638 |
| order-record-candidates | after | 0.020518 | 0.000327 |
| order-record-all-ok | before | 0.022871 | 0.000301 |
| order-record-all-ok | after | 0.022852 | 0.000504 |
| order-record-always-error | before | 0.022074 | 0.000972 |
| order-record-always-error | after | 0.022273 | 0.000533 |
| build-string-builder-8-0 | before | 0.010726 | 0.000308 |
| build-string-builder-8-0 | after | 0.010628 | 0.000105 |
| build-string-builder-all-8-0 | before | 0.010622 | 0.000163 |
| build-string-builder-all-8-0 | after | 0.010526 | 0.000224 |
| build-string-concatenate-8-0 | before | 0.010795 | 0.000196 |
| build-string-concatenate-8-0 | after | 0.010544 | 0.000382 |
| build-string-join-8-0 | before | 0.010739 | 0.000303 |
| build-string-join-8-0 | after | 0.010517 | 0.000155 |
| build-list-builder-8-0 | before | 0.011026 | 0.000557 |
| build-list-builder-8-0 | after | 0.010875 | 0.000290 |
| build-list-builder-all-8-0 | before | 0.010823 | 0.000325 |
| build-list-builder-all-8-0 | after | 0.010781 | 0.000312 |
| build-list-concatenate-8-0 | before | 0.011654 | 0.000239 |
| build-list-concatenate-8-0 | after | 0.011319 | 0.000231 |
| build-list-fold-8-0 | before | 0.011228 | 0.000332 |
| build-list-fold-8-0 | after | 0.011233 | 0.000307 |
| build-bytes-builder-8-0 | before | 0.010825 | 0.000279 |
| build-bytes-builder-8-0 | after | 0.010903 | 0.000784 |
| build-bytes-builder-all-8-0 | before | 0.011415 | 0.000711 |
| build-bytes-builder-all-8-0 | after | 0.011364 | 0.000588 |
| build-bytes-concatenate-8-0 | before | 0.011287 | 0.000244 |
| build-bytes-concatenate-8-0 | after | 0.011168 | 0.000282 |
| patterns-integer-100 | before | 0.010731 | 0.000205 |
| patterns-integer-100 | after | 0.010799 | 0.000970 |
| codegen-let-100 | before | 0.011920 | 0.000305 |
| codegen-let-100 | after | 0.011766 | 0.000297 |
| bridge-shared-8 | before | 0.004875 | 0.000140 |
| bridge-shared-8 | after | 0.004446 | 0.000422 |
| external-tests-normal-1 | before | 0.012597 | 0.000461 |
| external-tests-normal-1 | after | 0.012466 | 0.000169 |
| runtime-fib-short | before | 0.013668 | 0.000304 |
| runtime-fib-short | after | 0.013855 | 0.000277 |
| runtime-loop-short | before | 0.019261 | 0.000274 |
| runtime-loop-short | after | 0.019632 | 0.000877 |
| runtime-list-short | before | 0.030709 | 0.000408 |
| runtime-list-short | after | 0.030963 | 0.000250 |
| runtime-tree-short | before | 0.014129 | 0.000221 |
| runtime-tree-short | after | 0.014130 | 0.000306 |
| runtime-eval-short | before | 0.019066 | 0.000722 |
| runtime-eval-short | after | 0.020435 | 0.008217 |
| runtime-string-short | before | 0.013274 | 0.001132 |
| runtime-string-short | after | 0.013343 | 0.000563 |
| runtime-println-short | before | 0.013329 | 0.000378 |
| runtime-println-short | after | 0.013281 | 0.000249 |
| runtime-lines-short | before | 0.012542 | 0.000483 |
| runtime-lines-short | after | 0.012463 | 0.000335 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.4875e-05 | 9.17e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.167e-06 | 2.92e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.8042e-05 | 4.16e-07 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.4583e-05 | 8.76e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.584e-06 | 4.2e-08 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.8208e-05 | 8.77e-07 |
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
    "after": "da2e1c26426f8f0409c893f9aaf0beffccf5535c"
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
| functions-args-1000-0 | 判定不能 | None | 0.002644216699999902 |
| functions-args-1000-1 | 判定不能 | None | 0.0025777249999990206 |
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
| higher-0-300 | 判定不能 | None | 0.0031345541000007415 |
| higher-1-300 | 判定不能 | None | 0.0032786916000006276 |
| classes-300 | 判定不能 | None | 0.0038608291999992165 |
| depth-0-8 | 判定不能 | None | 0.002 |
| depth-1-8 | 判定不能 | None | 0.002 |
| f1-nofail-call | 達成 | -0.00041737600000146813 | 0.002 |
| f1-join-effects | 判定不能 | None | 0.002 |
| control-16.3 | 判定不能 | None | 0.002 |
| interval-bind-64 | 判定不能 | None | 0.002 |
| interval-bind-256 | 判定不能 | None | 0.002 |
| interval-add-64 | 判定不能 | None | 0.002 |
| interval-add-256 | 判定不能 | None | 0.002 |
| interval-flow-64 | 判定不能 | None | 0.002 |
| interval-flow-256 | 判定不能 | None | 0.002 |
| interval-range-0 | 判定不能 | None | 0.002 |
| interval-range-64 | 判定不能 | None | 0.0025931208999992353 |
| interval-range-256 | 判定不能 | None | 0.006762266600000544 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.0029212291000007442 |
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
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.002634049999998922 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.002525283399999978 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.0025226290999995626 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0024696292000001563 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.00260663749999992 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.0024418999999994643 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.002622516699999267 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.0024610999999993056 |
| order-string-candidates | 判定不能 | None | 0.002227000000000601 |
| order-string-all-ok | 判定不能 | None | 0.0025029125000003206 |
| order-string-always-error | 判定不能 | None | 0.0024008624999993346 |
| order-map-candidates | 判定不能 | None | 0.002313341699999683 |
| order-map-all-ok | 判定不能 | None | 0.002548904199998958 |
| order-map-always-error | 判定不能 | None | 0.0025599999999997183 |
| order-record-candidates | 判定不能 | None | 0.002058233399999665 |
| order-record-all-ok | 判定不能 | None | 0.0022871375000008244 |
| order-record-always-error | 判定不能 | None | 0.0022073790999996845 |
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
| runtime-list-short | 判定不能 | None | 0.0030708665999995334 |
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
    "verify": 1.7284081250000014,
    "cli": 4.041263499999985,
    "warmup": 0.4827153370000161,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.280003542000003,
    "cli": 9.692711341999967,
    "warmup": 1.2329962930000278,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.848749208000001,
    "cli": 5.952328706999964,
    "warmup": 0.8330152899999916,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.25218454199999485,
    "cli": 2.3335114179999863,
    "warmup": 0.24494745900001647,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.08633558300000743,
    "cli": 0.2028877089999952,
    "warmup": 0.02266666600000633,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.024986750000010716,
    "cli": 0.22254124999999192,
    "warmup": 0.024282791000004522,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010348207999996362,
    "cli": 0.1439748340000051,
    "warmup": 0.009112374000011414,
    "probe_warmup": 0.008583791000006613,
    "rss": 0,
    "stages": 0.0423289149999988,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.030586499999998296,
    "cli": 0.22758183300000212,
    "warmup": 0.02395758299998363,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.1258645850000022
  },
  "runtime": {
    "verify": 0.2822992920000047,
    "cli": 2.2427477919999887,
    "warmup": 0.27488287100003106,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
