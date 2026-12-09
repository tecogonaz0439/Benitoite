# 版どうしの性能比較

候補: `ced52e9f4b1939d0bb887a2fc4d3b6062f616bef`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.015148 | 0.000483 |
| functions-main-0-0 | after | 0.015148 | 0.000350 |
| functions-main-0-1 | before | 0.015659 | 0.000712 |
| functions-main-0-1 | after | 0.015410 | 0.000422 |
| functions-main-64-0 | before | 0.016493 | 0.000737 |
| functions-main-64-0 | after | 0.016228 | 0.001496 |
| functions-main-256-0 | before | 0.017773 | 0.000914 |
| functions-main-256-0 | after | 0.018257 | 0.000852 |
| functions-main-1000-0 | before | 0.025793 | 0.000865 |
| functions-main-1000-0 | after | 0.025852 | 0.000928 |
| functions-main-1000-1 | before | 0.024907 | 0.001261 |
| functions-main-1000-1 | after | 0.024764 | 0.000536 |
| functions-args-0-0 | before | 0.015113 | 0.000536 |
| functions-args-0-0 | after | 0.014856 | 0.000290 |
| functions-args-0-1 | before | 0.014714 | 0.000433 |
| functions-args-0-1 | after | 0.015147 | 0.000245 |
| functions-args-1000-0 | before | 0.032431 | 0.000214 |
| functions-args-1000-0 | after | 0.032192 | 0.000406 |
| functions-args-1000-1 | before | 0.032321 | 0.000125 |
| functions-args-1000-1 | after | 0.032378 | 0.000415 |
| functions-modules-0-0 | before | 0.015380 | 0.000276 |
| functions-modules-0-0 | after | 0.015316 | 0.000261 |
| functions-modules-0-1 | before | 0.015346 | 0.000392 |
| functions-modules-0-1 | after | 0.015246 | 0.000177 |
| functions-modules-1000-0 | before | 0.024754 | 0.000162 |
| functions-modules-1000-0 | after | 0.024672 | 0.000223 |
| functions-modules-1000-1 | before | 0.024527 | 0.000533 |
| functions-modules-1000-1 | after | 0.024250 | 0.000128 |
| existing-fib | before | 0.016174 | 0.000432 |
| existing-fib | after | 0.015685 | 0.000881 |
| existing-loop | before | 0.016014 | 0.000593 |
| existing-loop | after | 0.016168 | 0.000332 |
| existing-string | before | 0.016571 | 0.000396 |
| existing-string | after | 0.016048 | 0.000701 |
| higher-0-0 | before | 0.016125 | 0.000709 |
| higher-0-0 | after | 0.016045 | 0.000506 |
| higher-1-0 | before | 0.018005 | 0.001050 |
| higher-1-0 | after | 0.017802 | 0.000660 |
| classes-0 | before | 0.022813 | 0.000633 |
| classes-0 | after | 0.022970 | 0.000435 |
| higher-0-300 | before | 0.034278 | 0.001309 |
| higher-0-300 | after | 0.033840 | 0.000718 |
| higher-1-300 | before | 0.037140 | 0.000609 |
| higher-1-300 | after | 0.036845 | 0.000481 |
| classes-300 | before | 0.045534 | 0.000643 |
| classes-300 | after | 0.045539 | 0.000403 |
| depth-0-8 | before | 0.016823 | 0.000168 |
| depth-0-8 | after | 0.016746 | 0.000093 |
| depth-1-8 | before | 0.017493 | 0.000193 |
| depth-1-8 | after | 0.017545 | 0.000227 |
| f1-nofail-call | before | 0.016898 | 0.000295 |
| f1-nofail-call | after | 0.016729 | 0.000194 |
| f1-join-effects | before | 0.016680 | 0.000463 |
| f1-join-effects | after | 0.016880 | 0.000857 |
| control-16.3 | before | 0.015269 | 0.000479 |
| control-16.3 | after | 0.015160 | 0.000481 |
| interval-bind-64 | before | 0.015766 | 0.000632 |
| interval-bind-64 | after | 0.015301 | 0.000160 |
| interval-bind-256 | before | 0.016922 | 0.000725 |
| interval-bind-256 | after | 0.016682 | 0.000999 |
| interval-add-64 | before | 0.015998 | 0.000204 |
| interval-add-64 | after | 0.016117 | 0.000425 |
| interval-add-256 | before | 0.017723 | 0.000162 |
| interval-add-256 | after | 0.017819 | 0.000350 |
| interval-flow-64 | before | 0.016858 | 0.000274 |
| interval-flow-64 | after | 0.016666 | 0.000275 |
| interval-flow-256 | before | 0.020915 | 0.000674 |
| interval-flow-256 | after | 0.020647 | 0.000317 |
| interval-range-0 | before | 0.023489 | 0.000433 |
| interval-range-0 | after | 0.023324 | 0.000369 |
| interval-range-64 | before | 0.027969 | 0.000473 |
| interval-range-64 | after | 0.027923 | 0.000405 |
| interval-range-256 | before | 0.043374 | 0.000332 |
| interval-range-256 | after | 0.043335 | 0.000379 |
| interval-http-0 | before | 0.025363 | 0.000706 |
| interval-http-0 | after | 0.024689 | 0.000696 |
| interval-http-64 | before | 0.028317 | 0.000719 |
| interval-http-64 | after | 0.028250 | 0.000319 |
| interval-http-256 | before | 0.038850 | 0.002118 |
| interval-http-256 | after | 0.038264 | 0.001559 |
| interval-width-Integer8-64 | before | 0.017241 | 0.000533 |
| interval-width-Integer8-64 | after | 0.016988 | 0.000370 |
| interval-width-Integer8-256 | before | 0.020631 | 0.000430 |
| interval-width-Integer8-256 | after | 0.020671 | 0.000454 |
| interval-width-Integer16-64 | before | 0.016212 | 0.000422 |
| interval-width-Integer16-64 | after | 0.016428 | 0.000189 |
| interval-width-Integer16-256 | before | 0.020886 | 0.000465 |
| interval-width-Integer16-256 | after | 0.020702 | 0.000187 |
| interval-width-Integer32-64 | before | 0.016502 | 0.000157 |
| interval-width-Integer32-64 | after | 0.016434 | 0.000131 |
| interval-width-Integer32-256 | before | 0.020934 | 0.000327 |
| interval-width-Integer32-256 | after | 0.020766 | 0.000344 |
| interval-width-Integer64-64 | before | 0.016328 | 0.000281 |
| interval-width-Integer64-64 | after | 0.016483 | 0.000308 |
| interval-width-Integer64-256 | before | 0.021107 | 0.001091 |
| interval-width-Integer64-256 | after | 0.021044 | 0.002182 |
| interval-width-UnsignedInteger16-64 | before | 0.016572 | 0.001151 |
| interval-width-UnsignedInteger16-64 | after | 0.017063 | 0.000945 |
| interval-width-UnsignedInteger16-256 | before | 0.020189 | 0.000276 |
| interval-width-UnsignedInteger16-256 | after | 0.020272 | 0.000537 |
| interval-width-UnsignedInteger32-64 | before | 0.016653 | 0.001251 |
| interval-width-UnsignedInteger32-64 | after | 0.015750 | 0.000170 |
| interval-width-UnsignedInteger32-256 | before | 0.020103 | 0.000312 |
| interval-width-UnsignedInteger32-256 | after | 0.020149 | 0.000449 |
| interval-width-UnsignedInteger64-64 | before | 0.016314 | 0.000163 |
| interval-width-UnsignedInteger64-64 | after | 0.016336 | 0.000144 |
| interval-width-UnsignedInteger64-256 | before | 0.020146 | 0.000467 |
| interval-width-UnsignedInteger64-256 | after | 0.020072 | 0.000293 |
| property-seven-24-20-1000-all-ok | before | 0.045847 | 0.000873 |
| property-seven-24-20-1000-all-ok | after | 0.045818 | 0.000399 |
| property-seven-24-20-1000-always-error | before | 0.043457 | 0.000869 |
| property-seven-24-20-1000-always-error | after | 0.043760 | 0.000770 |
| property-distinct-24-20-1000-all-ok | before | 0.044735 | 0.000924 |
| property-distinct-24-20-1000-all-ok | after | 0.044199 | 0.000813 |
| property-distinct-24-20-1000-always-error | before | 0.044140 | 0.000293 |
| property-distinct-24-20-1000-always-error | after | 0.044145 | 0.000315 |
| property-zero-24-20-1000-all-ok | before | 0.045742 | 0.000426 |
| property-zero-24-20-1000-all-ok | after | 0.045707 | 0.000495 |
| property-zero-24-20-1000-always-error | before | 0.044667 | 0.000755 |
| property-zero-24-20-1000-always-error | after | 0.044787 | 0.000824 |
| property-max-24-20-1000-all-ok | before | 0.045380 | 0.000978 |
| property-max-24-20-1000-all-ok | after | 0.045492 | 0.001117 |
| property-max-24-20-1000-always-error | before | 0.043824 | 0.000389 |
| property-max-24-20-1000-always-error | after | 0.043836 | 0.000207 |
| order-string-candidates | before | 0.044003 | 0.000462 |
| order-string-candidates | after | 0.043692 | 0.000622 |
| order-string-all-ok | before | 0.044087 | 0.000372 |
| order-string-all-ok | after | 0.044081 | 0.000689 |
| order-string-always-error | before | 0.042648 | 0.000457 |
| order-string-always-error | after | 0.042922 | 0.000689 |
| order-map-candidates | before | 0.044387 | 0.000777 |
| order-map-candidates | after | 0.044279 | 0.000924 |
| order-map-all-ok | before | 0.045104 | 0.001180 |
| order-map-all-ok | after | 0.044359 | 0.000449 |
| order-map-always-error | before | 0.044462 | 0.001281 |
| order-map-always-error | after | 0.044468 | 0.000212 |
| order-record-candidates | before | 0.045289 | 0.001152 |
| order-record-candidates | after | 0.045314 | 0.000826 |
| order-record-all-ok | before | 0.046089 | 0.001220 |
| order-record-all-ok | after | 0.046737 | 0.000542 |
| order-record-always-error | before | 0.047367 | 0.001126 |
| order-record-always-error | after | 0.047379 | 0.003471 |
| build-string-builder-8-0 | before | 0.020247 | 0.001376 |
| build-string-builder-8-0 | after | 0.019553 | 0.000248 |
| build-string-builder-all-8-0 | before | 0.019608 | 0.000930 |
| build-string-builder-all-8-0 | after | 0.020332 | 0.000979 |
| build-string-concatenate-8-0 | before | 0.018648 | 0.000363 |
| build-string-concatenate-8-0 | after | 0.018955 | 0.000248 |
| build-string-join-8-0 | before | 0.018241 | 0.000282 |
| build-string-join-8-0 | after | 0.018305 | 0.000521 |
| build-list-builder-8-0 | before | 0.019086 | 0.000236 |
| build-list-builder-8-0 | after | 0.019240 | 0.000346 |
| build-list-builder-all-8-0 | before | 0.018908 | 0.000705 |
| build-list-builder-all-8-0 | after | 0.019379 | 0.000917 |
| build-list-concatenate-8-0 | before | 0.019579 | 0.000697 |
| build-list-concatenate-8-0 | after | 0.019777 | 0.000805 |
| build-list-fold-8-0 | before | 0.019027 | 0.000452 |
| build-list-fold-8-0 | after | 0.019087 | 0.000198 |
| build-bytes-builder-8-0 | before | 0.018821 | 0.000364 |
| build-bytes-builder-8-0 | after | 0.018837 | 0.000294 |
| build-bytes-builder-all-8-0 | before | 0.018555 | 0.000334 |
| build-bytes-builder-all-8-0 | after | 0.018745 | 0.000351 |
| build-bytes-concatenate-8-0 | before | 0.018755 | 0.000255 |
| build-bytes-concatenate-8-0 | after | 0.018946 | 0.000360 |
| patterns-integer-100 | before | 0.017014 | 0.000558 |
| patterns-integer-100 | after | 0.017172 | 0.000282 |
| codegen-let-100 | before | 0.020034 | 0.000269 |
| codegen-let-100 | after | 0.020006 | 0.000378 |
| bridge-shared-8 | before | 0.005669 | 0.000369 |
| bridge-shared-8 | after | 0.005496 | 0.000545 |
| external-tests-normal-1 | before | 0.020206 | 0.000778 |
| external-tests-normal-1 | after | 0.020541 | 0.000370 |
| runtime-fib-short | before | 0.020910 | 0.000399 |
| runtime-fib-short | after | 0.020881 | 0.000172 |
| runtime-loop-short | before | 0.026809 | 0.000524 |
| runtime-loop-short | after | 0.026386 | 0.000090 |
| runtime-list-short | before | 0.032145 | 0.000476 |
| runtime-list-short | after | 0.032038 | 0.000174 |
| runtime-tree-short | before | 0.021358 | 0.000341 |
| runtime-tree-short | after | 0.021273 | 0.000188 |
| runtime-eval-short | before | 0.025243 | 0.001330 |
| runtime-eval-short | after | 0.025655 | 0.000949 |
| runtime-string-short | before | 0.020331 | 0.001762 |
| runtime-string-short | after | 0.020421 | 0.000859 |
| runtime-println-short | before | 0.020193 | 0.001020 |
| runtime-println-short | after | 0.020491 | 0.000421 |
| runtime-lines-short | before | 0.021522 | 0.000547 |
| runtime-lines-short | after | 0.022419 | 0.001140 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 2.075e-05 | 1.209e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.916e-06 | 1.167e-06 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 2.5166e-05 | 1.083e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 2.0834e-05 | 1.167e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 4.208e-06 | 1.25e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 2.5042e-05 | 1.168e-06 |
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
    "before": "7b84a72f6ddea0a7143e28fefa4197163ffd8294",
    "after": "ced52e9f4b1939d0bb887a2fc4d3b6062f616bef"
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
| functions-main-1000-0 | 判定不能 | None | 0.0025793208999999708 |
| functions-main-1000-1 | 判定不能 | None | 0.0024907416999980117 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0032430957999991963 |
| functions-args-1000-1 | 判定不能 | None | 0.0032320875000010577 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.0024754291999983026 |
| functions-modules-1000-1 | 判定不能 | None | 0.0024526791999988974 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.0022812915999992356 |
| higher-0-300 | 判定不能 | None | 0.0034278249999999846 |
| higher-1-300 | 判定不能 | None | 0.003713962500000889 |
| classes-300 | 判定不能 | None | 0.004553374999997572 |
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
| interval-flow-256 | 判定不能 | None | 0.0020915457999990394 |
| interval-range-0 | 判定不能 | None | 0.002348887499999819 |
| interval-range-64 | 判定不能 | None | 0.0027969458999990596 |
| interval-range-256 | 判定不能 | None | 0.004337420799998881 |
| interval-http-0 | 判定不能 | None | 0.0025363417000022538 |
| interval-http-64 | 判定不能 | None | 0.002831720800000426 |
| interval-http-256 | 判定不能 | None | 0.003884966600000439 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002063087499999483 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.0020885708000008664 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.0020933916999979377 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.0021107292000010604 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002018933400000833 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.0020103458000022556 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002014566599999057 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004584687499999518 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004345704200000001 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.004473525000000223 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004413966699999605 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004574200000001838 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004466700000000401 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004537954200000627 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004382445799998891 |
| order-string-candidates | 判定不能 | None | 0.004400270799999362 |
| order-string-all-ok | 判定不能 | None | 0.004408741599999644 |
| order-string-always-error | 判定不能 | None | 0.004264795800000343 |
| order-map-candidates | 判定不能 | None | 0.004438733299997466 |
| order-map-all-ok | 判定不能 | None | 0.004510420799999792 |
| order-map-always-error | 判定不能 | None | 0.004446154199999342 |
| order-record-candidates | 判定不能 | None | 0.004528945800001338 |
| order-record-all-ok | 判定不能 | None | 0.0046089457999983095 |
| order-record-always-error | 判定不能 | None | 0.004736666599998785 |
| build-string-builder-8-0 | 判定不能 | None | 0.0020247334000004003 |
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
| runtime-fib-short | 判定不能 | None | 0.0020909875000000968 |
| runtime-loop-short | 判定不能 | None | 0.002680912499999977 |
| runtime-list-short | 判定不能 | None | 0.0032144667000011395 |
| runtime-tree-short | 判定不能 | None | 0.0021358332999994903 |
| runtime-eval-short | 判定不能 | None | 0.0025243291999998974 |
| runtime-string-short | 判定不能 | None | 0.002033129099999087 |
| runtime-println-short | 判定不能 | None | 0.0020193374999990968 |
| runtime-lines-short | 判定不能 | None | 0.0021521791999987274 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.0020033791999992446 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 判定不能 | None | 0.002020566699999904 |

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
    "verify": 2.3096704170000066,
    "cli": 6.043821121000093,
    "warmup": 0.6815566209999702,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.395601625000012,
    "cli": 13.836091208999989,
    "warmup": 1.617807666000033,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.5939789159999975,
    "cli": 10.742546582999836,
    "warmup": 1.524138960000073,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.4159517919999871,
    "cli": 4.181944082999934,
    "warmup": 0.434593456999977,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.11072962500000472,
    "cli": 0.3284733749999873,
    "warmup": 0.038420957999989014,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.039060999999975365,
    "cli": 0.3878415829999824,
    "warmup": 0.040499000000011165,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010423958999979277,
    "cli": 0.2350785000000144,
    "warmup": 0.011153541999988192,
    "probe_warmup": 0.011207124999998541,
    "rss": 0,
    "stages": 0.05851012499999797,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04504987499998947,
    "cli": 0.38816483400000834,
    "warmup": 0.04709579199999325,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.20245112600002813
  },
  "runtime": {
    "verify": 0.3687952500000051,
    "cli": 3.391173376000012,
    "warmup": 0.3737490419999574,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
