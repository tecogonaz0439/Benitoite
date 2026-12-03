# 版どうしの性能比較

候補: `12f8eed13de6744a5e6d7df8d0a7a226c88d43ff`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014502 | 0.000404 |
| functions-main-0-0 | after | 0.014465 | 0.000339 |
| functions-main-0-1 | before | 0.014287 | 0.000255 |
| functions-main-0-1 | after | 0.014294 | 0.000127 |
| functions-main-64-0 | before | 0.014861 | 0.000296 |
| functions-main-64-0 | after | 0.015062 | 0.000249 |
| functions-main-256-0 | before | 0.016223 | 0.000278 |
| functions-main-256-0 | after | 0.016354 | 0.000268 |
| functions-main-1000-0 | before | 0.022740 | 0.000151 |
| functions-main-1000-0 | after | 0.022735 | 0.000605 |
| functions-main-1000-1 | before | 0.023029 | 0.000353 |
| functions-main-1000-1 | after | 0.022834 | 0.000515 |
| functions-args-0-0 | before | 0.014452 | 0.000837 |
| functions-args-0-0 | after | 0.014472 | 0.000108 |
| functions-args-0-1 | before | 0.014613 | 0.000281 |
| functions-args-0-1 | after | 0.014366 | 0.000103 |
| functions-args-1000-0 | before | 0.031003 | 0.000347 |
| functions-args-1000-0 | after | 0.031118 | 0.000336 |
| functions-args-1000-1 | before | 0.030975 | 0.000515 |
| functions-args-1000-1 | after | 0.031183 | 0.000459 |
| functions-modules-0-0 | before | 0.014867 | 0.000530 |
| functions-modules-0-0 | after | 0.014355 | 0.000331 |
| functions-modules-0-1 | before | 0.014389 | 0.000149 |
| functions-modules-0-1 | after | 0.014277 | 0.000358 |
| functions-modules-1000-0 | before | 0.023317 | 0.000404 |
| functions-modules-1000-0 | after | 0.023145 | 0.000330 |
| functions-modules-1000-1 | before | 0.023296 | 0.000315 |
| functions-modules-1000-1 | after | 0.023219 | 0.000115 |
| existing-fib | before | 0.015488 | 0.000294 |
| existing-fib | after | 0.015449 | 0.000130 |
| existing-loop | before | 0.015405 | 0.000227 |
| existing-loop | after | 0.015434 | 0.000370 |
| existing-string | before | 0.015473 | 0.000245 |
| existing-string | after | 0.015723 | 0.000604 |
| higher-0-0 | before | 0.014626 | 0.000285 |
| higher-0-0 | after | 0.014647 | 0.000310 |
| higher-1-0 | before | 0.015708 | 0.000328 |
| higher-1-0 | after | 0.015645 | 0.000215 |
| classes-0 | before | 0.021458 | 0.000301 |
| classes-0 | after | 0.021501 | 0.000394 |
| higher-0-300 | before | 0.034742 | 0.000998 |
| higher-0-300 | after | 0.034990 | 0.000293 |
| higher-1-300 | before | 0.038134 | 0.000607 |
| higher-1-300 | after | 0.038751 | 0.000836 |
| classes-300 | before | 0.047041 | 0.001116 |
| classes-300 | after | 0.047927 | 0.002040 |
| depth-0-8 | before | 0.016267 | 0.000230 |
| depth-0-8 | after | 0.016123 | 0.000143 |
| depth-1-8 | before | 0.016657 | 0.000678 |
| depth-1-8 | after | 0.016710 | 0.000284 |
| f1-nofail-call | before | 0.015693 | 0.000390 |
| f1-nofail-call | after | 0.016042 | 0.000561 |
| f1-join-effects | before | 0.015097 | 0.000214 |
| f1-join-effects | after | 0.015170 | 0.000317 |
| control-16.3 | before | 0.014255 | 0.000259 |
| control-16.3 | after | 0.014219 | 0.000052 |
| interval-bind-64 | before | 0.014518 | 0.000488 |
| interval-bind-64 | after | 0.014383 | 0.000170 |
| interval-bind-256 | before | 0.015174 | 0.000281 |
| interval-bind-256 | after | 0.014997 | 0.000292 |
| interval-add-64 | before | 0.014728 | 0.000134 |
| interval-add-64 | after | 0.014837 | 0.000205 |
| interval-add-256 | before | 0.016824 | 0.000276 |
| interval-add-256 | after | 0.017190 | 0.000642 |
| interval-flow-64 | before | 0.016069 | 0.000389 |
| interval-flow-64 | after | 0.015963 | 0.000306 |
| interval-flow-256 | before | 0.020212 | 0.000490 |
| interval-flow-256 | after | 0.020733 | 0.000205 |
| interval-range-0 | before | 0.022114 | 0.000791 |
| interval-range-0 | after | 0.022139 | 0.000391 |
| interval-range-64 | before | 0.029275 | 0.000424 |
| interval-range-64 | after | 0.029285 | 0.000503 |
| interval-range-256 | before | 0.049417 | 0.000695 |
| interval-range-256 | after | 0.050042 | 0.000704 |
| interval-http-0 | before | 0.022488 | 0.000264 |
| interval-http-0 | after | 0.022676 | 0.000100 |
| interval-http-64 | before | 0.028866 | 0.000206 |
| interval-http-64 | after | 0.028688 | 0.000979 |
| interval-http-256 | before | 0.043764 | 0.000422 |
| interval-http-256 | after | 0.044185 | 0.001223 |
| interval-width-Integer8-64 | before | 0.016139 | 0.000639 |
| interval-width-Integer8-64 | after | 0.016103 | 0.000713 |
| interval-width-Integer8-256 | before | 0.021023 | 0.000437 |
| interval-width-Integer8-256 | after | 0.021067 | 0.000137 |
| interval-width-Integer16-64 | before | 0.015989 | 0.000157 |
| interval-width-Integer16-64 | after | 0.015930 | 0.000159 |
| interval-width-Integer16-256 | before | 0.020954 | 0.000350 |
| interval-width-Integer16-256 | after | 0.020968 | 0.000526 |
| interval-width-Integer32-64 | before | 0.015854 | 0.000254 |
| interval-width-Integer32-64 | after | 0.015827 | 0.000407 |
| interval-width-Integer32-256 | before | 0.021103 | 0.000135 |
| interval-width-Integer32-256 | after | 0.021222 | 0.000207 |
| interval-width-Integer64-64 | before | 0.016135 | 0.000427 |
| interval-width-Integer64-64 | after | 0.016138 | 0.000828 |
| interval-width-Integer64-256 | before | 0.021118 | 0.000678 |
| interval-width-Integer64-256 | after | 0.021154 | 0.000320 |
| interval-width-UnsignedInteger16-64 | before | 0.016001 | 0.000215 |
| interval-width-UnsignedInteger16-64 | after | 0.016042 | 0.000209 |
| interval-width-UnsignedInteger16-256 | before | 0.021113 | 0.000923 |
| interval-width-UnsignedInteger16-256 | after | 0.021062 | 0.000139 |
| interval-width-UnsignedInteger32-64 | before | 0.016238 | 0.000328 |
| interval-width-UnsignedInteger32-64 | after | 0.016156 | 0.000153 |
| interval-width-UnsignedInteger32-256 | before | 0.020514 | 0.000557 |
| interval-width-UnsignedInteger32-256 | after | 0.020816 | 0.000358 |
| interval-width-UnsignedInteger64-64 | before | 0.015876 | 0.000392 |
| interval-width-UnsignedInteger64-64 | after | 0.015848 | 0.000253 |
| interval-width-UnsignedInteger64-256 | before | 0.020981 | 0.000271 |
| interval-width-UnsignedInteger64-256 | after | 0.020746 | 0.000455 |
| property-seven-24-20-1000-all-ok | before | 0.045026 | 0.000876 |
| property-seven-24-20-1000-all-ok | after | 0.045068 | 0.000491 |
| property-seven-24-20-1000-always-error | before | 0.044210 | 0.000501 |
| property-seven-24-20-1000-always-error | after | 0.043703 | 0.001015 |
| property-distinct-24-20-1000-all-ok | before | 0.044975 | 0.001199 |
| property-distinct-24-20-1000-all-ok | after | 0.044071 | 0.000634 |
| property-distinct-24-20-1000-always-error | before | 0.043866 | 0.000464 |
| property-distinct-24-20-1000-always-error | after | 0.043819 | 0.000891 |
| property-zero-24-20-1000-all-ok | before | 0.045207 | 0.000624 |
| property-zero-24-20-1000-all-ok | after | 0.044551 | 0.000678 |
| property-zero-24-20-1000-always-error | before | 0.043684 | 0.000438 |
| property-zero-24-20-1000-always-error | after | 0.043749 | 0.000679 |
| property-max-24-20-1000-all-ok | before | 0.045192 | 0.000886 |
| property-max-24-20-1000-all-ok | after | 0.045666 | 0.000391 |
| property-max-24-20-1000-always-error | before | 0.043676 | 0.000457 |
| property-max-24-20-1000-always-error | after | 0.043800 | 0.000754 |
| order-string-candidates | before | 0.042809 | 0.000346 |
| order-string-candidates | after | 0.042585 | 0.000819 |
| order-string-all-ok | before | 0.043655 | 0.000427 |
| order-string-all-ok | after | 0.044499 | 0.000973 |
| order-string-always-error | before | 0.042506 | 0.000852 |
| order-string-always-error | after | 0.042782 | 0.000439 |
| order-map-candidates | before | 0.043692 | 0.001153 |
| order-map-candidates | after | 0.043719 | 0.000862 |
| order-map-all-ok | before | 0.044774 | 0.000650 |
| order-map-all-ok | after | 0.044182 | 0.000430 |
| order-map-always-error | before | 0.043278 | 0.000934 |
| order-map-always-error | after | 0.043912 | 0.000363 |
| order-record-candidates | before | 0.043495 | 0.000317 |
| order-record-candidates | after | 0.043443 | 0.000382 |
| order-record-all-ok | before | 0.044436 | 0.000436 |
| order-record-all-ok | after | 0.044152 | 0.000913 |
| order-record-always-error | before | 0.043973 | 0.000847 |
| order-record-always-error | after | 0.043965 | 0.000351 |
| build-string-builder-8-0 | before | 0.017086 | 0.000349 |
| build-string-builder-8-0 | after | 0.017294 | 0.000128 |
| build-string-builder-all-8-0 | before | 0.017499 | 0.000260 |
| build-string-builder-all-8-0 | after | 0.017590 | 0.000302 |
| build-string-concatenate-8-0 | before | 0.017288 | 0.000233 |
| build-string-concatenate-8-0 | after | 0.017535 | 0.000213 |
| build-string-join-8-0 | before | 0.017206 | 0.000270 |
| build-string-join-8-0 | after | 0.017363 | 0.000245 |
| build-list-builder-8-0 | before | 0.017775 | 0.000172 |
| build-list-builder-8-0 | after | 0.017744 | 0.000163 |
| build-list-builder-all-8-0 | before | 0.017752 | 0.000210 |
| build-list-builder-all-8-0 | after | 0.017721 | 0.000185 |
| build-list-concatenate-8-0 | before | 0.017895 | 0.000298 |
| build-list-concatenate-8-0 | after | 0.017968 | 0.000340 |
| build-list-fold-8-0 | before | 0.017936 | 0.000172 |
| build-list-fold-8-0 | after | 0.018231 | 0.000336 |
| build-bytes-builder-8-0 | before | 0.018050 | 0.000325 |
| build-bytes-builder-8-0 | after | 0.018000 | 0.000211 |
| build-bytes-builder-all-8-0 | before | 0.017870 | 0.000425 |
| build-bytes-builder-all-8-0 | after | 0.017780 | 0.000304 |
| build-bytes-concatenate-8-0 | before | 0.018445 | 0.000241 |
| build-bytes-concatenate-8-0 | after | 0.018455 | 0.000573 |
| patterns-integer-100 | before | 0.015913 | 0.000446 |
| patterns-integer-100 | after | 0.016007 | 0.000132 |
| codegen-let-100 | before | 0.019135 | 0.000252 |
| codegen-let-100 | after | 0.019057 | 0.000283 |
| bridge-shared-8 | before | 0.005758 | 0.000436 |
| bridge-shared-8 | after | 0.005391 | 0.000669 |
| external-tests-normal-1 | before | 0.020038 | 0.000367 |
| external-tests-normal-1 | after | 0.020131 | 0.000261 |
| runtime-fib-short | before | 0.020340 | 0.000290 |
| runtime-fib-short | after | 0.020378 | 0.000424 |
| runtime-loop-short | before | 0.025816 | 0.000482 |
| runtime-loop-short | after | 0.025583 | 0.000241 |
| runtime-list-short | before | 0.031416 | 0.000349 |
| runtime-list-short | after | 0.031578 | 0.000656 |
| runtime-tree-short | before | 0.020947 | 0.000336 |
| runtime-tree-short | after | 0.020652 | 0.000167 |
| runtime-eval-short | before | 0.024930 | 0.000879 |
| runtime-eval-short | after | 0.024865 | 0.000435 |
| runtime-string-short | before | 0.019174 | 0.000123 |
| runtime-string-short | after | 0.019173 | 0.000271 |
| runtime-println-short | before | 0.019364 | 0.000633 |
| runtime-println-short | after | 0.019478 | 0.000755 |
| runtime-lines-short | before | 0.020413 | 0.000166 |
| runtime-lines-short | after | 0.020222 | 0.000066 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.6042e-05 | 8.4e-08 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 2.916e-06 | 2.92e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.8958e-05 | 2.08e-07 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.7208e-05 | 2.124e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.708e-06 | 6.25e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 2.1375e-05 | 2.333e-06 |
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
    "before": "01cc2a1d60996e964095cf05ad9a3deb08217f7a",
    "after": "12f8eed13de6744a5e6d7df8d0a7a226c88d43ff"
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
| functions-main-1000-0 | 判定不能 | None | 0.0022739500000000137 |
| functions-main-1000-1 | 判定不能 | None | 0.0023028874999994286 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0031003333999990446 |
| functions-args-1000-1 | 判定不能 | None | 0.0030974582999988344 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.0023317249999990964 |
| functions-modules-1000-1 | 判定不能 | None | 0.0023295541999999616 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.002145808399998828 |
| higher-0-300 | 判定不能 | None | 0.003474220799998307 |
| higher-1-300 | 判定不能 | None | 0.0038133874999999764 |
| classes-300 | 判定不能 | None | 0.004704141700000265 |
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
| interval-flow-256 | 判定不能 | None | 0.00202122910000071 |
| interval-range-0 | 判定不能 | None | 0.0022114041999998337 |
| interval-range-64 | 判定不能 | None | 0.0029275499999982914 |
| interval-range-256 | 判定不能 | None | 0.004941662499999212 |
| interval-http-0 | 判定不能 | None | 0.00224882500000092 |
| interval-http-64 | 判定不能 | None | 0.0028866082999996936 |
| interval-http-256 | 判定不能 | None | 0.004376370899998961 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002102333400000589 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.0020953625000004195 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.0021103250000010123 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.0021117833000005247 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.0021113332999988187 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.0020513500000021168 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.0020981333000008816 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004502587499999322 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004420983299999648 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.0044974875000008295 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004386604199999056 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004520675000000552 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.0043683874999999265 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004519179199999712 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004367633300000762 |
| order-string-candidates | 判定不能 | None | 0.004280920799999421 |
| order-string-all-ok | 判定不能 | None | 0.0043654500000002375 |
| order-string-always-error | 判定不能 | None | 0.00425061669999991 |
| order-map-candidates | 判定不能 | None | 0.004369220899999959 |
| order-map-all-ok | 判定不能 | None | 0.004477412500000355 |
| order-map-always-error | 判定不能 | None | 0.004327804199999718 |
| order-record-candidates | 判定不能 | None | 0.00434947500000078 |
| order-record-all-ok | 判定不能 | None | 0.0044435749999991005 |
| order-record-always-error | 判定不能 | None | 0.004397333299999673 |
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
| runtime-fib-short | 判定不能 | None | 0.002033950000000573 |
| runtime-loop-short | 判定不能 | None | 0.0025815625000007005 |
| runtime-list-short | 判定不能 | None | 0.003141579200001843 |
| runtime-tree-short | 判定不能 | None | 0.0020947042000017293 |
| runtime-eval-short | 判定不能 | None | 0.002493033299998615 |
| runtime-string-short | 判定不能 | None | 0.002 |
| runtime-println-short | 判定不能 | None | 0.002 |
| runtime-lines-short | 判定不能 | None | 0.002041316600002574 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.002 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 判定不能 | None | 0.0020038125000013452 |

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
    "verify": 2.309130500000009,
    "cli": 5.6658682059999705,
    "warmup": 0.6458415429999604,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.4262359580000066,
    "cli": 13.45967920700005,
    "warmup": 1.621298501000041,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.538715792000005,
    "cli": 10.511112249999911,
    "warmup": 1.5003701659999251,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.403789708000005,
    "cli": 3.8536510020000208,
    "warmup": 0.39056924999988496,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.10684020800002259,
    "cli": 0.30706462500000953,
    "warmup": 0.032412623999988455,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03834354199997847,
    "cli": 0.36602504100000033,
    "warmup": 0.03806691700000897,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.009672333999986904,
    "cli": 0.22804333400000587,
    "warmup": 0.0101467500000183,
    "probe_warmup": 0.009287999999969543,
    "rss": 0,
    "stages": 0.04469016500001999,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04418624999999565,
    "cli": 0.38103399999999965,
    "warmup": 0.03943266699999981,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.200944584000041
  },
  "runtime": {
    "verify": 0.37523649999999975,
    "cli": 3.229558710000049,
    "warmup": 0.3667049580000139,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
