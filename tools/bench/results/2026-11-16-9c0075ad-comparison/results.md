# 版どうしの性能比較

候補: `9c0075adc5e2d7132f0abdbba10a9b2d8ef48d42`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.015144 | 0.000456 |
| functions-main-0-0 | after | 0.014897 | 0.000293 |
| functions-main-0-1 | before | 0.015048 | 0.000325 |
| functions-main-0-1 | after | 0.015233 | 0.000283 |
| functions-main-64-0 | before | 0.015460 | 0.000200 |
| functions-main-64-0 | after | 0.015342 | 0.000155 |
| functions-main-256-0 | before | 0.017307 | 0.000584 |
| functions-main-256-0 | after | 0.017114 | 0.000758 |
| functions-main-1000-0 | before | 0.024073 | 0.000445 |
| functions-main-1000-0 | after | 0.023272 | 0.000424 |
| functions-main-1000-1 | before | 0.023567 | 0.000615 |
| functions-main-1000-1 | after | 0.023593 | 0.000388 |
| functions-args-0-0 | before | 0.015217 | 0.000230 |
| functions-args-0-0 | after | 0.014973 | 0.000204 |
| functions-args-0-1 | before | 0.014909 | 0.000469 |
| functions-args-0-1 | after | 0.014732 | 0.000345 |
| functions-args-1000-0 | before | 0.031392 | 0.000477 |
| functions-args-1000-0 | after | 0.031693 | 0.000193 |
| functions-args-1000-1 | before | 0.031496 | 0.000582 |
| functions-args-1000-1 | after | 0.031026 | 0.000382 |
| functions-modules-0-0 | before | 0.015078 | 0.000235 |
| functions-modules-0-0 | after | 0.015070 | 0.000317 |
| functions-modules-0-1 | before | 0.014828 | 0.000229 |
| functions-modules-0-1 | after | 0.014998 | 0.000224 |
| functions-modules-1000-0 | before | 0.024552 | 0.000320 |
| functions-modules-1000-0 | after | 0.024018 | 0.000460 |
| functions-modules-1000-1 | before | 0.023907 | 0.000250 |
| functions-modules-1000-1 | after | 0.023549 | 0.000388 |
| existing-fib | before | 0.015719 | 0.000103 |
| existing-fib | after | 0.016123 | 0.000332 |
| existing-loop | before | 0.015390 | 0.000198 |
| existing-loop | after | 0.015762 | 0.000378 |
| existing-string | before | 0.015442 | 0.000281 |
| existing-string | after | 0.015726 | 0.000330 |
| higher-0-0 | before | 0.015271 | 0.000361 |
| higher-0-0 | after | 0.015091 | 0.000322 |
| higher-1-0 | before | 0.015795 | 0.000217 |
| higher-1-0 | after | 0.015836 | 0.000144 |
| classes-0 | before | 0.021609 | 0.000654 |
| classes-0 | after | 0.021840 | 0.000312 |
| higher-0-300 | before | 0.032311 | 0.000351 |
| higher-0-300 | after | 0.035137 | 0.000806 |
| higher-1-300 | before | 0.037298 | 0.000845 |
| higher-1-300 | after | 0.040263 | 0.001990 |
| classes-300 | before | 0.044938 | 0.001304 |
| classes-300 | after | 0.048188 | 0.001197 |
| depth-0-8 | before | 0.016395 | 0.000433 |
| depth-0-8 | after | 0.016933 | 0.000619 |
| depth-1-8 | before | 0.016861 | 0.000479 |
| depth-1-8 | after | 0.017069 | 0.000686 |
| f1-nofail-call | before | 0.015740 | 0.000228 |
| f1-nofail-call | after | 0.015582 | 0.000354 |
| f1-join-effects | before | 0.016241 | 0.000173 |
| f1-join-effects | after | 0.015857 | 0.000498 |
| control-16.3 | before | 0.015057 | 0.001024 |
| control-16.3 | after | 0.014802 | 0.001117 |
| interval-bind-64 | before | 0.014708 | 0.000247 |
| interval-bind-64 | after | 0.014903 | 0.000413 |
| interval-bind-256 | before | 0.015966 | 0.000323 |
| interval-bind-256 | after | 0.016040 | 0.000521 |
| interval-add-64 | before | 0.014985 | 0.000444 |
| interval-add-64 | after | 0.014824 | 0.000618 |
| interval-add-256 | before | 0.017498 | 0.000377 |
| interval-add-256 | after | 0.017467 | 0.000294 |
| interval-flow-64 | before | 0.016044 | 0.000148 |
| interval-flow-64 | after | 0.016053 | 0.000191 |
| interval-flow-256 | before | 0.019748 | 0.000132 |
| interval-flow-256 | after | 0.020660 | 0.000399 |
| interval-range-0 | before | 0.022796 | 0.000428 |
| interval-range-0 | after | 0.022416 | 0.000314 |
| interval-range-64 | before | 0.028197 | 0.000532 |
| interval-range-64 | after | 0.028787 | 0.000606 |
| interval-range-256 | before | 0.043318 | 0.000542 |
| interval-range-256 | after | 0.046950 | 0.000371 |
| interval-http-0 | before | 0.023719 | 0.000483 |
| interval-http-0 | after | 0.023278 | 0.000166 |
| interval-http-64 | before | 0.027286 | 0.000125 |
| interval-http-64 | after | 0.028443 | 0.000510 |
| interval-http-256 | before | 0.037171 | 0.000995 |
| interval-http-256 | after | 0.042433 | 0.000504 |
| interval-width-Integer8-64 | before | 0.016283 | 0.000429 |
| interval-width-Integer8-64 | after | 0.016401 | 0.000236 |
| interval-width-Integer8-256 | before | 0.020421 | 0.000282 |
| interval-width-Integer8-256 | after | 0.020817 | 0.000066 |
| interval-width-Integer16-64 | before | 0.015920 | 0.000222 |
| interval-width-Integer16-64 | after | 0.016288 | 0.000199 |
| interval-width-Integer16-256 | before | 0.020283 | 0.000641 |
| interval-width-Integer16-256 | after | 0.020882 | 0.000625 |
| interval-width-Integer32-64 | before | 0.015746 | 0.000607 |
| interval-width-Integer32-64 | after | 0.016107 | 0.000255 |
| interval-width-Integer32-256 | before | 0.020341 | 0.000691 |
| interval-width-Integer32-256 | after | 0.021068 | 0.001093 |
| interval-width-Integer64-64 | before | 0.015706 | 0.000393 |
| interval-width-Integer64-64 | after | 0.015764 | 0.000184 |
| interval-width-Integer64-256 | before | 0.020571 | 0.000454 |
| interval-width-Integer64-256 | after | 0.020992 | 0.000519 |
| interval-width-UnsignedInteger16-64 | before | 0.015986 | 0.000418 |
| interval-width-UnsignedInteger16-64 | after | 0.015986 | 0.000452 |
| interval-width-UnsignedInteger16-256 | before | 0.020391 | 0.000711 |
| interval-width-UnsignedInteger16-256 | after | 0.020572 | 0.000433 |
| interval-width-UnsignedInteger32-64 | before | 0.016301 | 0.000519 |
| interval-width-UnsignedInteger32-64 | after | 0.016519 | 0.000259 |
| interval-width-UnsignedInteger32-256 | before | 0.019839 | 0.000229 |
| interval-width-UnsignedInteger32-256 | after | 0.020490 | 0.000464 |
| interval-width-UnsignedInteger64-64 | before | 0.015950 | 0.000138 |
| interval-width-UnsignedInteger64-64 | after | 0.016244 | 0.000292 |
| interval-width-UnsignedInteger64-256 | before | 0.019832 | 0.000445 |
| interval-width-UnsignedInteger64-256 | after | 0.020646 | 0.000343 |
| property-seven-24-20-1000-all-ok | before | 0.045613 | 0.000413 |
| property-seven-24-20-1000-all-ok | after | 0.045614 | 0.000802 |
| property-seven-24-20-1000-always-error | before | 0.044356 | 0.000539 |
| property-seven-24-20-1000-always-error | after | 0.043839 | 0.000570 |
| property-distinct-24-20-1000-all-ok | before | 0.044092 | 0.001034 |
| property-distinct-24-20-1000-all-ok | after | 0.044260 | 0.000416 |
| property-distinct-24-20-1000-always-error | before | 0.043622 | 0.000776 |
| property-distinct-24-20-1000-always-error | after | 0.043929 | 0.001328 |
| property-zero-24-20-1000-all-ok | before | 0.044731 | 0.001170 |
| property-zero-24-20-1000-all-ok | after | 0.045622 | 0.001055 |
| property-zero-24-20-1000-always-error | before | 0.043267 | 0.000895 |
| property-zero-24-20-1000-always-error | after | 0.043404 | 0.000625 |
| property-max-24-20-1000-all-ok | before | 0.044442 | 0.000247 |
| property-max-24-20-1000-all-ok | after | 0.044947 | 0.000791 |
| property-max-24-20-1000-always-error | before | 0.043891 | 0.000819 |
| property-max-24-20-1000-always-error | after | 0.043509 | 0.000541 |
| order-string-candidates | before | 0.043081 | 0.000606 |
| order-string-candidates | after | 0.044024 | 0.000703 |
| order-string-all-ok | before | 0.045294 | 0.001294 |
| order-string-all-ok | after | 0.044644 | 0.000811 |
| order-string-always-error | before | 0.043391 | 0.000599 |
| order-string-always-error | after | 0.043284 | 0.000619 |
| order-map-candidates | before | 0.043502 | 0.000242 |
| order-map-candidates | after | 0.044179 | 0.001009 |
| order-map-all-ok | before | 0.044235 | 0.000980 |
| order-map-all-ok | after | 0.043711 | 0.000564 |
| order-map-always-error | before | 0.043035 | 0.000800 |
| order-map-always-error | after | 0.043450 | 0.000658 |
| order-record-candidates | before | 0.044167 | 0.000660 |
| order-record-candidates | after | 0.044176 | 0.000414 |
| order-record-all-ok | before | 0.044263 | 0.000732 |
| order-record-all-ok | after | 0.044284 | 0.000527 |
| order-record-always-error | before | 0.044233 | 0.000934 |
| order-record-always-error | after | 0.044200 | 0.000577 |
| build-string-builder-8-0 | before | 0.018200 | 0.000682 |
| build-string-builder-8-0 | after | 0.018051 | 0.000425 |
| build-string-builder-all-8-0 | before | 0.017972 | 0.000500 |
| build-string-builder-all-8-0 | after | 0.017503 | 0.000421 |
| build-string-concatenate-8-0 | before | 0.017909 | 0.000252 |
| build-string-concatenate-8-0 | after | 0.018060 | 0.000276 |
| build-string-join-8-0 | before | 0.017579 | 0.000300 |
| build-string-join-8-0 | after | 0.017844 | 0.000528 |
| build-list-builder-8-0 | before | 0.017955 | 0.000268 |
| build-list-builder-8-0 | after | 0.017726 | 0.000155 |
| build-list-builder-all-8-0 | before | 0.018315 | 0.000500 |
| build-list-builder-all-8-0 | after | 0.018088 | 0.000270 |
| build-list-concatenate-8-0 | before | 0.017911 | 0.000275 |
| build-list-concatenate-8-0 | after | 0.018033 | 0.000429 |
| build-list-fold-8-0 | before | 0.017982 | 0.000400 |
| build-list-fold-8-0 | after | 0.017882 | 0.000173 |
| build-bytes-builder-8-0 | before | 0.018140 | 0.000142 |
| build-bytes-builder-8-0 | after | 0.017569 | 0.000281 |
| build-bytes-builder-all-8-0 | before | 0.018127 | 0.000308 |
| build-bytes-builder-all-8-0 | after | 0.017945 | 0.000189 |
| build-bytes-concatenate-8-0 | before | 0.018180 | 0.000273 |
| build-bytes-concatenate-8-0 | after | 0.018074 | 0.000126 |
| patterns-integer-100 | before | 0.015869 | 0.000413 |
| patterns-integer-100 | after | 0.015751 | 0.000558 |
| codegen-let-100 | before | 0.018848 | 0.000489 |
| codegen-let-100 | after | 0.018998 | 0.000418 |
| bridge-shared-8 | before | 0.004887 | 0.000211 |
| bridge-shared-8 | after | 0.004922 | 0.000691 |
| external-tests-normal-1 | before | 0.019609 | 0.000174 |
| external-tests-normal-1 | after | 0.019595 | 0.000249 |
| runtime-fib-short | before | 0.019963 | 0.000415 |
| runtime-fib-short | after | 0.020185 | 0.000349 |
| runtime-loop-short | before | 0.025944 | 0.000799 |
| runtime-loop-short | after | 0.026060 | 0.001004 |
| runtime-list-short | before | 0.031090 | 0.000333 |
| runtime-list-short | after | 0.031579 | 0.000288 |
| runtime-tree-short | before | 0.020199 | 0.000214 |
| runtime-tree-short | after | 0.020861 | 0.000459 |
| runtime-eval-short | before | 0.023749 | 0.000233 |
| runtime-eval-short | after | 0.024446 | 0.000373 |
| runtime-string-short | before | 0.018850 | 0.000255 |
| runtime-string-short | after | 0.018700 | 0.000203 |
| runtime-println-short | before | 0.019017 | 0.000473 |
| runtime-println-short | after | 0.019296 | 0.000437 |
| runtime-lines-short | before | 0.020497 | 0.000584 |
| runtime-lines-short | after | 0.020299 | 0.000175 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.575e-05 | 1.709e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.75e-06 | 5e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.95e-05 | 2.251e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.5625e-05 | 1.041e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.417e-06 | 3.34e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.9209e-05 | 1.208e-06 |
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
    "after": "9c0075adc5e2d7132f0abdbba10a9b2d8ef48d42"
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
| functions-main-1000-0 | 判定不能 | None | 0.0024072500000002607 |
| functions-main-1000-1 | 判定不能 | None | 0.0023566792000011107 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0031392374999995813 |
| functions-args-1000-1 | 判定不能 | None | 0.003149620799999298 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.0024552499999998647 |
| functions-modules-1000-1 | 判定不能 | None | 0.0023906625000009287 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.0021608708000002254 |
| higher-0-300 | 達成 | 0.0028264160000048832 | 0.0032310834000000457 |
| higher-1-300 | 達成 | 0.002965250000002584 | 0.003729795899999999 |
| classes-300 | 達成 | 0.0032499169999908872 | 0.004493816699999798 |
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
| interval-flow-256 | 達成 | 0.0009123330000164742 | 0.002 |
| interval-range-0 | 判定不能 | None | 0.002279583300000354 |
| interval-range-64 | 判定不能 | None | 0.0028197458999997594 |
| interval-range-256 | 達成 | 0.0036320829999993975 | 0.004331754199999693 |
| interval-http-0 | 判定不能 | None | 0.002371866599999351 |
| interval-http-64 | 達成 | 0.001157457999994449 | 0.00272860000000037 |
| interval-http-256 | 退行の疑い | 0.005262083000005191 | 0.0037171334000007054 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 達成 | 0.0003957489999919517 | 0.0020421084000005864 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.0020282624999993005 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.0020340540999995937 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.002057062500000484 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.0020390750000004233 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 達成 | 0.0008140000000054215 | 0.002 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004561250000000428 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004435566700000493 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.004409229200000198 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0043622291999994905 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004473062499999969 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004326683300000411 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004444204100001059 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004389133399999423 |
| order-string-candidates | 判定不能 | None | 0.004308075000000145 |
| order-string-all-ok | 判定不能 | None | 0.004529420900000503 |
| order-string-always-error | 判定不能 | None | 0.004339141600000574 |
| order-map-candidates | 判定不能 | None | 0.0043502332999992175 |
| order-map-all-ok | 判定不能 | None | 0.004423487500000079 |
| order-map-always-error | 判定不能 | None | 0.004303545800000564 |
| order-record-candidates | 判定不能 | None | 0.004416658299999199 |
| order-record-all-ok | 判定不能 | None | 0.004426262500000178 |
| order-record-always-error | 判定不能 | None | 0.004423258299999589 |
| build-string-builder-8-0 | 判定不能 | None | 0.002 |
| build-string-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-string-concatenate-8-0 | 判定不能 | None | 0.002 |
| build-string-join-8-0 | 判定不能 | None | 0.002 |
| build-list-builder-8-0 | 判定不能 | None | 0.002 |
| build-list-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-list-concatenate-8-0 | 判定不能 | None | 0.002 |
| build-list-fold-8-0 | 判定不能 | None | 0.002 |
| build-bytes-builder-8-0 | 達成 | -0.0005705009999985577 | 0.002 |
| build-bytes-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-bytes-concatenate-8-0 | 判定不能 | None | 0.002 |
| runtime-fib-short | 判定不能 | None | 0.002 |
| runtime-loop-short | 判定不能 | None | 0.0025944499999980054 |
| runtime-list-short | 判定不能 | None | 0.003108983399999943 |
| runtime-tree-short | 判定不能 | None | 0.0020198957999980395 |
| runtime-eval-short | 達成 | 0.0006979170000249724 | 0.0023748541999992767 |
| runtime-string-short | 判定不能 | None | 0.002 |
| runtime-println-short | 判定不能 | None | 0.002 |
| runtime-lines-short | 判定不能 | None | 0.0020497208999984196 |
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
    "verify": 1.852535291999999,
    "cli": 5.857721831999996,
    "warmup": 0.6599174180000347,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.373073500000004,
    "cli": 13.525410165000011,
    "warmup": 1.60503445599997,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.5266737500000005,
    "cli": 10.561641459000029,
    "warmup": 1.5053034600000217,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.41098762499999,
    "cli": 3.9009781229999874,
    "warmup": 0.3955508320000263,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.1103536250000019,
    "cli": 0.3033369579999885,
    "warmup": 0.032638291999973035,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03939612499999612,
    "cli": 0.364786166000016,
    "warmup": 0.037231166000026406,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.01068533400000149,
    "cli": 0.216403750000012,
    "warmup": 0.00928708400002165,
    "probe_warmup": 0.008711375000018506,
    "rss": 0,
    "stages": 0.04286729099996478,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04361912500000642,
    "cli": 0.3707107080000185,
    "warmup": 0.038966748999968104,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.194242542999973
  },
  "runtime": {
    "verify": 0.3757387080000001,
    "cli": 3.207846916000051,
    "warmup": 0.3606772509999985,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
