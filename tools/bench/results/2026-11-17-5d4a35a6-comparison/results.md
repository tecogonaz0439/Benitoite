# 版どうしの性能比較

候補: `5d4a35a617c313217202fc897aa64617161bb70f`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014616 | 0.000526 |
| functions-main-0-0 | after | 0.014980 | 0.000405 |
| functions-main-0-1 | before | 0.015228 | 0.000294 |
| functions-main-0-1 | after | 0.014990 | 0.000274 |
| functions-main-64-0 | before | 0.015590 | 0.000608 |
| functions-main-64-0 | after | 0.015618 | 0.000446 |
| functions-main-256-0 | before | 0.017255 | 0.000326 |
| functions-main-256-0 | after | 0.016958 | 0.000154 |
| functions-main-1000-0 | before | 0.023666 | 0.000604 |
| functions-main-1000-0 | after | 0.023285 | 0.000189 |
| functions-main-1000-1 | before | 0.023332 | 0.000287 |
| functions-main-1000-1 | after | 0.023213 | 0.000339 |
| functions-args-0-0 | before | 0.014843 | 0.000130 |
| functions-args-0-0 | after | 0.014748 | 0.000241 |
| functions-args-0-1 | before | 0.014928 | 0.000389 |
| functions-args-0-1 | after | 0.014948 | 0.000454 |
| functions-args-1000-0 | before | 0.031019 | 0.000777 |
| functions-args-1000-0 | after | 0.031785 | 0.000555 |
| functions-args-1000-1 | before | 0.031486 | 0.000714 |
| functions-args-1000-1 | after | 0.030695 | 0.000639 |
| functions-modules-0-0 | before | 0.014721 | 0.000153 |
| functions-modules-0-0 | after | 0.014700 | 0.000374 |
| functions-modules-0-1 | before | 0.014946 | 0.000518 |
| functions-modules-0-1 | after | 0.014917 | 0.000249 |
| functions-modules-1000-0 | before | 0.024003 | 0.000384 |
| functions-modules-1000-0 | after | 0.023716 | 0.000759 |
| functions-modules-1000-1 | before | 0.024527 | 0.000631 |
| functions-modules-1000-1 | after | 0.023717 | 0.000762 |
| existing-fib | before | 0.015648 | 0.000307 |
| existing-fib | after | 0.015671 | 0.000350 |
| existing-loop | before | 0.015373 | 0.000140 |
| existing-loop | after | 0.015746 | 0.000241 |
| existing-string | before | 0.015810 | 0.000363 |
| existing-string | after | 0.015879 | 0.000423 |
| higher-0-0 | before | 0.014748 | 0.000316 |
| higher-0-0 | after | 0.015081 | 0.000287 |
| higher-1-0 | before | 0.016365 | 0.000406 |
| higher-1-0 | after | 0.016094 | 0.000398 |
| classes-0 | before | 0.022593 | 0.000509 |
| classes-0 | after | 0.023030 | 0.000769 |
| higher-0-300 | before | 0.035037 | 0.001072 |
| higher-0-300 | after | 0.036982 | 0.001197 |
| higher-1-300 | before | 0.037114 | 0.000851 |
| higher-1-300 | after | 0.039588 | 0.000417 |
| classes-300 | before | 0.044402 | 0.001328 |
| classes-300 | after | 0.048142 | 0.000732 |
| depth-0-8 | before | 0.016719 | 0.000280 |
| depth-0-8 | after | 0.016825 | 0.000194 |
| depth-1-8 | before | 0.016738 | 0.000332 |
| depth-1-8 | after | 0.017215 | 0.000641 |
| f1-nofail-call | before | 0.016027 | 0.000415 |
| f1-nofail-call | after | 0.016199 | 0.000309 |
| f1-join-effects | before | 0.016127 | 0.000506 |
| f1-join-effects | after | 0.015998 | 0.000225 |
| control-16.3 | before | 0.014750 | 0.000301 |
| control-16.3 | after | 0.014860 | 0.000231 |
| interval-bind-64 | before | 0.014969 | 0.000396 |
| interval-bind-64 | after | 0.014971 | 0.000119 |
| interval-bind-256 | before | 0.015771 | 0.000230 |
| interval-bind-256 | after | 0.015809 | 0.000235 |
| interval-add-64 | before | 0.015208 | 0.000154 |
| interval-add-64 | after | 0.015253 | 0.000319 |
| interval-add-256 | before | 0.017462 | 0.000240 |
| interval-add-256 | after | 0.017479 | 0.000280 |
| interval-flow-64 | before | 0.016060 | 0.000483 |
| interval-flow-64 | after | 0.016132 | 0.000490 |
| interval-flow-256 | before | 0.019707 | 0.000450 |
| interval-flow-256 | after | 0.020064 | 0.000321 |
| interval-range-0 | before | 0.022296 | 0.000511 |
| interval-range-0 | after | 0.021771 | 0.000831 |
| interval-range-64 | before | 0.028173 | 0.000649 |
| interval-range-64 | after | 0.029483 | 0.000754 |
| interval-range-256 | before | 0.043481 | 0.001347 |
| interval-range-256 | after | 0.049747 | 0.001017 |
| interval-http-0 | before | 0.023395 | 0.000447 |
| interval-http-0 | after | 0.023489 | 0.000872 |
| interval-http-64 | before | 0.027497 | 0.000712 |
| interval-http-64 | after | 0.029553 | 0.000717 |
| interval-http-256 | before | 0.036439 | 0.000763 |
| interval-http-256 | after | 0.044884 | 0.000740 |
| interval-width-Integer8-64 | before | 0.016287 | 0.000308 |
| interval-width-Integer8-64 | after | 0.016210 | 0.000128 |
| interval-width-Integer8-256 | before | 0.020472 | 0.000253 |
| interval-width-Integer8-256 | after | 0.020765 | 0.000171 |
| interval-width-Integer16-64 | before | 0.016269 | 0.000105 |
| interval-width-Integer16-64 | after | 0.016203 | 0.000152 |
| interval-width-Integer16-256 | before | 0.020348 | 0.000248 |
| interval-width-Integer16-256 | after | 0.020723 | 0.000264 |
| interval-width-Integer32-64 | before | 0.016352 | 0.000360 |
| interval-width-Integer32-64 | after | 0.016519 | 0.000370 |
| interval-width-Integer32-256 | before | 0.020346 | 0.000541 |
| interval-width-Integer32-256 | after | 0.020970 | 0.000266 |
| interval-width-Integer64-64 | before | 0.016243 | 0.000190 |
| interval-width-Integer64-64 | after | 0.016178 | 0.000193 |
| interval-width-Integer64-256 | before | 0.020575 | 0.000398 |
| interval-width-Integer64-256 | after | 0.021059 | 0.000708 |
| interval-width-UnsignedInteger16-64 | before | 0.015847 | 0.000308 |
| interval-width-UnsignedInteger16-64 | after | 0.016140 | 0.000232 |
| interval-width-UnsignedInteger16-256 | before | 0.019659 | 0.000485 |
| interval-width-UnsignedInteger16-256 | after | 0.020176 | 0.000188 |
| interval-width-UnsignedInteger32-64 | before | 0.016019 | 0.000221 |
| interval-width-UnsignedInteger32-64 | after | 0.016053 | 0.000284 |
| interval-width-UnsignedInteger32-256 | before | 0.019384 | 0.000521 |
| interval-width-UnsignedInteger32-256 | after | 0.020323 | 0.000574 |
| interval-width-UnsignedInteger64-64 | before | 0.016124 | 0.000349 |
| interval-width-UnsignedInteger64-64 | after | 0.016043 | 0.000528 |
| interval-width-UnsignedInteger64-256 | before | 0.019233 | 0.000292 |
| interval-width-UnsignedInteger64-256 | after | 0.019990 | 0.000515 |
| property-seven-24-20-1000-all-ok | before | 0.045237 | 0.000411 |
| property-seven-24-20-1000-all-ok | after | 0.045534 | 0.000784 |
| property-seven-24-20-1000-always-error | before | 0.044036 | 0.001161 |
| property-seven-24-20-1000-always-error | after | 0.044287 | 0.000950 |
| property-distinct-24-20-1000-all-ok | before | 0.044239 | 0.000850 |
| property-distinct-24-20-1000-all-ok | after | 0.044541 | 0.000692 |
| property-distinct-24-20-1000-always-error | before | 0.042770 | 0.000809 |
| property-distinct-24-20-1000-always-error | after | 0.044045 | 0.000725 |
| property-zero-24-20-1000-all-ok | before | 0.044260 | 0.000690 |
| property-zero-24-20-1000-all-ok | after | 0.045001 | 0.001057 |
| property-zero-24-20-1000-always-error | before | 0.043756 | 0.001370 |
| property-zero-24-20-1000-always-error | after | 0.043813 | 0.001408 |
| property-max-24-20-1000-all-ok | before | 0.045210 | 0.000927 |
| property-max-24-20-1000-all-ok | after | 0.045077 | 0.000981 |
| property-max-24-20-1000-always-error | before | 0.043082 | 0.000499 |
| property-max-24-20-1000-always-error | after | 0.044158 | 0.001074 |
| order-string-candidates | before | 0.043320 | 0.000679 |
| order-string-candidates | after | 0.043747 | 0.000552 |
| order-string-all-ok | before | 0.043881 | 0.000443 |
| order-string-all-ok | after | 0.044140 | 0.000896 |
| order-string-always-error | before | 0.043959 | 0.001166 |
| order-string-always-error | after | 0.044028 | 0.001148 |
| order-map-candidates | before | 0.043396 | 0.001092 |
| order-map-candidates | after | 0.044066 | 0.000480 |
| order-map-all-ok | before | 0.043643 | 0.000907 |
| order-map-all-ok | after | 0.044421 | 0.000763 |
| order-map-always-error | before | 0.043277 | 0.001668 |
| order-map-always-error | after | 0.043782 | 0.001213 |
| order-record-candidates | before | 0.043544 | 0.000782 |
| order-record-candidates | after | 0.044283 | 0.000721 |
| order-record-all-ok | before | 0.044141 | 0.000703 |
| order-record-all-ok | after | 0.044649 | 0.000729 |
| order-record-always-error | before | 0.044759 | 0.000601 |
| order-record-always-error | after | 0.044201 | 0.000723 |
| build-string-builder-8-0 | before | 0.017958 | 0.000453 |
| build-string-builder-8-0 | after | 0.017679 | 0.000310 |
| build-string-builder-all-8-0 | before | 0.017816 | 0.000355 |
| build-string-builder-all-8-0 | after | 0.017625 | 0.000345 |
| build-string-concatenate-8-0 | before | 0.017827 | 0.000504 |
| build-string-concatenate-8-0 | after | 0.017613 | 0.000134 |
| build-string-join-8-0 | before | 0.017748 | 0.000514 |
| build-string-join-8-0 | after | 0.017625 | 0.000343 |
| build-list-builder-8-0 | before | 0.018300 | 0.000719 |
| build-list-builder-8-0 | after | 0.018039 | 0.000204 |
| build-list-builder-all-8-0 | before | 0.017927 | 0.000420 |
| build-list-builder-all-8-0 | after | 0.017761 | 0.000107 |
| build-list-concatenate-8-0 | before | 0.017787 | 0.000383 |
| build-list-concatenate-8-0 | after | 0.018031 | 0.000283 |
| build-list-fold-8-0 | before | 0.017840 | 0.000292 |
| build-list-fold-8-0 | after | 0.018087 | 0.000343 |
| build-bytes-builder-8-0 | before | 0.017766 | 0.000334 |
| build-bytes-builder-8-0 | after | 0.017884 | 0.000213 |
| build-bytes-builder-all-8-0 | before | 0.017776 | 0.000213 |
| build-bytes-builder-all-8-0 | after | 0.017774 | 0.000123 |
| build-bytes-concatenate-8-0 | before | 0.017892 | 0.000360 |
| build-bytes-concatenate-8-0 | after | 0.018419 | 0.000156 |
| patterns-integer-100 | before | 0.015918 | 0.000274 |
| patterns-integer-100 | after | 0.015863 | 0.000198 |
| codegen-let-100 | before | 0.018968 | 0.000292 |
| codegen-let-100 | after | 0.019033 | 0.000124 |
| bridge-shared-8 | before | 0.005083 | 0.000179 |
| bridge-shared-8 | after | 0.005090 | 0.000510 |
| external-tests-normal-1 | before | 0.019754 | 0.000234 |
| external-tests-normal-1 | after | 0.019584 | 0.000317 |
| runtime-fib-short | before | 0.019951 | 0.000269 |
| runtime-fib-short | after | 0.020291 | 0.000525 |
| runtime-loop-short | before | 0.025521 | 0.000377 |
| runtime-loop-short | after | 0.025899 | 0.000432 |
| runtime-list-short | before | 0.030916 | 0.000298 |
| runtime-list-short | after | 0.031568 | 0.000414 |
| runtime-tree-short | before | 0.020212 | 0.000274 |
| runtime-tree-short | after | 0.020548 | 0.000361 |
| runtime-eval-short | before | 0.023757 | 0.000263 |
| runtime-eval-short | after | 0.025108 | 0.000440 |
| runtime-string-short | before | 0.018559 | 0.000403 |
| runtime-string-short | after | 0.019206 | 0.000204 |
| runtime-println-short | before | 0.018962 | 0.000412 |
| runtime-println-short | after | 0.019430 | 0.000397 |
| runtime-lines-short | before | 0.020014 | 0.000240 |
| runtime-lines-short | after | 0.020317 | 0.000361 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.4667e-05 | 1.834e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.375e-06 | 3.33e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.8042e-05 | 2.542e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.5542e-05 | 1.083e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.5e-06 | 5.42e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.9042e-05 | 1.791e-06 |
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
| functions-main-1000-0 | 判定不能 | None | 0.0023666375000004794 |
| functions-main-1000-1 | 判定不能 | None | 0.0023332457999998726 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0031019290999992678 |
| functions-args-1000-1 | 判定不能 | None | 0.0031486291999996753 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002400250000000881 |
| functions-modules-1000-1 | 判定不能 | None | 0.002452650000000745 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.0022592708000004793 |
| higher-0-300 | 判定不能 | None | 0.003503745800000502 |
| higher-1-300 | 達成 | 0.002474000999995951 | 0.00371144580000049 |
| classes-300 | 達成 | 0.003740833000023258 | 0.004440154199998859 |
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
| interval-range-0 | 判定不能 | None | 0.0022296332999999892 |
| interval-range-64 | 判定不能 | None | 0.002817279099998871 |
| interval-range-256 | 退行の疑い | 0.006266082999999867 | 0.004348075000000051 |
| interval-http-0 | 判定不能 | None | 0.0023394999999993616 |
| interval-http-64 | 達成 | 0.0020559990000208472 | 0.0027496958999989832 |
| interval-http-256 | 退行の疑い | 0.008445499999993444 | 0.0036438750000002077 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002047204199999442 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.0020347750000013322 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.0020346000000003527 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.002057479100000137 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004523695900000746 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004403616700000157 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.0044239000000004585 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004277008300000773 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004425995800001204 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.0043756208000004905 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004520974999999794 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.0043081749999998925 |
| order-string-candidates | 判定不能 | None | 0.0043320000000008465 |
| order-string-all-ok | 判定不能 | None | 0.004388091699999564 |
| order-string-always-error | 判定不能 | None | 0.004395945799998913 |
| order-map-candidates | 判定不能 | None | 0.004339600000000133 |
| order-map-all-ok | 判定不能 | None | 0.004364254200000062 |
| order-map-always-error | 判定不能 | None | 0.004327720799999213 |
| order-record-candidates | 判定不能 | None | 0.004354400000001135 |
| order-record-all-ok | 判定不能 | None | 0.004414066699999353 |
| order-record-always-error | 判定不能 | None | 0.004475874999999974 |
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
| build-bytes-concatenate-8-0 | 達成 | 0.0005267090000131702 | 0.002 |
| runtime-fib-short | 判定不能 | None | 0.002 |
| runtime-loop-short | 判定不能 | None | 0.002552112500001158 |
| runtime-list-short | 判定不能 | None | 0.0030915917000015726 |
| runtime-tree-short | 判定不能 | None | 0.0020212416999981996 |
| runtime-eval-short | 達成 | 0.001351416999995081 | 0.0023756875000003675 |
| runtime-string-short | 達成 | 0.0006467089999659947 | 0.002 |
| runtime-println-short | 判定不能 | None | 0.002 |
| runtime-lines-short | 判定不能 | None | 0.0020013625000018464 |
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
    "verify": 1.8741023329999962,
    "cli": 5.839092375999982,
    "warmup": 0.6605007090000328,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.4174062920000097,
    "cli": 13.590363501999988,
    "warmup": 1.6244598759999462,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.5239517910000018,
    "cli": 10.563207500999994,
    "warmup": 1.5130984960000404,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.4118057079999886,
    "cli": 3.8846029179999846,
    "warmup": 0.3921594599999594,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.11132904100000474,
    "cli": 0.3057995420000168,
    "warmup": 0.03181849999998576,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03947745799999325,
    "cli": 0.36492808300002366,
    "warmup": 0.03784562499998856,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.011057542000003195,
    "cli": 0.21896449999999845,
    "warmup": 0.009650208000010707,
    "probe_warmup": 0.008861623999990798,
    "rss": 0,
    "stages": 0.042522083000051225,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.045452832999998805,
    "cli": 0.37147629099999335,
    "warmup": 0.038835415999983525,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.1984927100000391
  },
  "runtime": {
    "verify": 0.3761497909999889,
    "cli": 3.203040876000017,
    "warmup": 0.36150796199999036,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
