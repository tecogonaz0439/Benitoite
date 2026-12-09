# 版どうしの性能比較

候補: `1720806e2b111ad4c4cdd8d73cbb31473ac9729e`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.015017 | 0.000298 |
| functions-main-0-0 | after | 0.014993 | 0.000271 |
| functions-main-0-1 | before | 0.014871 | 0.000261 |
| functions-main-0-1 | after | 0.014547 | 0.000179 |
| functions-main-64-0 | before | 0.015492 | 0.000104 |
| functions-main-64-0 | after | 0.015502 | 0.000207 |
| functions-main-256-0 | before | 0.016933 | 0.000362 |
| functions-main-256-0 | after | 0.016615 | 0.000296 |
| functions-main-1000-0 | before | 0.023682 | 0.000264 |
| functions-main-1000-0 | after | 0.023453 | 0.000380 |
| functions-main-1000-1 | before | 0.023600 | 0.000202 |
| functions-main-1000-1 | after | 0.023502 | 0.000558 |
| functions-args-0-0 | before | 0.015001 | 0.000254 |
| functions-args-0-0 | after | 0.014859 | 0.000158 |
| functions-args-0-1 | before | 0.015079 | 0.000248 |
| functions-args-0-1 | after | 0.014778 | 0.000164 |
| functions-args-1000-0 | before | 0.031119 | 0.001178 |
| functions-args-1000-0 | after | 0.030840 | 0.000619 |
| functions-args-1000-1 | before | 0.031221 | 0.000890 |
| functions-args-1000-1 | after | 0.031153 | 0.000280 |
| functions-modules-0-0 | before | 0.014710 | 0.000294 |
| functions-modules-0-0 | after | 0.014635 | 0.000241 |
| functions-modules-0-1 | before | 0.014970 | 0.000299 |
| functions-modules-0-1 | after | 0.014753 | 0.000257 |
| functions-modules-1000-0 | before | 0.023812 | 0.000531 |
| functions-modules-1000-0 | after | 0.023408 | 0.000256 |
| functions-modules-1000-1 | before | 0.024221 | 0.000835 |
| functions-modules-1000-1 | after | 0.023538 | 0.000244 |
| existing-fib | before | 0.015262 | 0.000358 |
| existing-fib | after | 0.015276 | 0.000256 |
| existing-loop | before | 0.015620 | 0.000616 |
| existing-loop | after | 0.015974 | 0.000738 |
| existing-string | before | 0.015512 | 0.000366 |
| existing-string | after | 0.015635 | 0.000349 |
| higher-0-0 | before | 0.014531 | 0.000274 |
| higher-0-0 | after | 0.014729 | 0.000284 |
| higher-1-0 | before | 0.015879 | 0.000295 |
| higher-1-0 | after | 0.015618 | 0.000282 |
| classes-0 | before | 0.022125 | 0.000452 |
| classes-0 | after | 0.021571 | 0.000300 |
| higher-0-300 | before | 0.033379 | 0.000865 |
| higher-0-300 | after | 0.035070 | 0.001138 |
| higher-1-300 | before | 0.038298 | 0.000952 |
| higher-1-300 | after | 0.039738 | 0.000781 |
| classes-300 | before | 0.045536 | 0.000883 |
| classes-300 | after | 0.048231 | 0.000608 |
| depth-0-8 | before | 0.016902 | 0.002507 |
| depth-0-8 | after | 0.016323 | 0.000265 |
| depth-1-8 | before | 0.016740 | 0.000469 |
| depth-1-8 | after | 0.016869 | 0.000179 |
| f1-nofail-call | before | 0.016072 | 0.000495 |
| f1-nofail-call | after | 0.015835 | 0.000408 |
| f1-join-effects | before | 0.015474 | 0.000298 |
| f1-join-effects | after | 0.015459 | 0.000362 |
| control-16.3 | before | 0.015112 | 0.000517 |
| control-16.3 | after | 0.014830 | 0.000243 |
| interval-bind-64 | before | 0.014645 | 0.000420 |
| interval-bind-64 | after | 0.014669 | 0.000215 |
| interval-bind-256 | before | 0.015490 | 0.000390 |
| interval-bind-256 | after | 0.015428 | 0.000300 |
| interval-add-64 | before | 0.015189 | 0.000379 |
| interval-add-64 | after | 0.015253 | 0.000247 |
| interval-add-256 | before | 0.017103 | 0.000271 |
| interval-add-256 | after | 0.017041 | 0.000433 |
| interval-flow-64 | before | 0.016132 | 0.000237 |
| interval-flow-64 | after | 0.016265 | 0.000226 |
| interval-flow-256 | before | 0.020050 | 0.000283 |
| interval-flow-256 | after | 0.020230 | 0.000304 |
| interval-range-0 | before | 0.022703 | 0.000463 |
| interval-range-0 | after | 0.022531 | 0.000270 |
| interval-range-64 | before | 0.028059 | 0.000366 |
| interval-range-64 | after | 0.029339 | 0.000333 |
| interval-range-256 | before | 0.043708 | 0.000878 |
| interval-range-256 | after | 0.049942 | 0.000496 |
| interval-http-0 | before | 0.023001 | 0.000423 |
| interval-http-0 | after | 0.022809 | 0.000530 |
| interval-http-64 | before | 0.027501 | 0.000854 |
| interval-http-64 | after | 0.030110 | 0.000507 |
| interval-http-256 | before | 0.036900 | 0.001079 |
| interval-http-256 | after | 0.050813 | 0.001619 |
| interval-width-Integer8-64 | before | 0.015896 | 0.000725 |
| interval-width-Integer8-64 | after | 0.015482 | 0.000415 |
| interval-width-Integer8-256 | before | 0.020653 | 0.000289 |
| interval-width-Integer8-256 | after | 0.020997 | 0.000498 |
| interval-width-Integer16-64 | before | 0.016370 | 0.000618 |
| interval-width-Integer16-64 | after | 0.016278 | 0.000692 |
| interval-width-Integer16-256 | before | 0.020846 | 0.000779 |
| interval-width-Integer16-256 | after | 0.021113 | 0.000507 |
| interval-width-Integer32-64 | before | 0.016061 | 0.000386 |
| interval-width-Integer32-64 | after | 0.016064 | 0.000285 |
| interval-width-Integer32-256 | before | 0.020785 | 0.000517 |
| interval-width-Integer32-256 | after | 0.020991 | 0.000389 |
| interval-width-Integer64-64 | before | 0.016329 | 0.000253 |
| interval-width-Integer64-64 | after | 0.016250 | 0.001024 |
| interval-width-Integer64-256 | before | 0.020370 | 0.000231 |
| interval-width-Integer64-256 | after | 0.020801 | 0.000265 |
| interval-width-UnsignedInteger16-64 | before | 0.016033 | 0.000233 |
| interval-width-UnsignedInteger16-64 | after | 0.016137 | 0.000216 |
| interval-width-UnsignedInteger16-256 | before | 0.020014 | 0.000317 |
| interval-width-UnsignedInteger16-256 | after | 0.020428 | 0.000060 |
| interval-width-UnsignedInteger32-64 | before | 0.016041 | 0.000145 |
| interval-width-UnsignedInteger32-64 | after | 0.016008 | 0.000329 |
| interval-width-UnsignedInteger32-256 | before | 0.019837 | 0.000281 |
| interval-width-UnsignedInteger32-256 | after | 0.020384 | 0.000811 |
| interval-width-UnsignedInteger64-64 | before | 0.015867 | 0.000306 |
| interval-width-UnsignedInteger64-64 | after | 0.016212 | 0.000363 |
| interval-width-UnsignedInteger64-256 | before | 0.019793 | 0.000323 |
| interval-width-UnsignedInteger64-256 | after | 0.020412 | 0.000525 |
| property-seven-24-20-1000-all-ok | before | 0.045546 | 0.000700 |
| property-seven-24-20-1000-all-ok | after | 0.045473 | 0.000820 |
| property-seven-24-20-1000-always-error | before | 0.043602 | 0.001237 |
| property-seven-24-20-1000-always-error | after | 0.044019 | 0.001263 |
| property-distinct-24-20-1000-all-ok | before | 0.044003 | 0.000839 |
| property-distinct-24-20-1000-all-ok | after | 0.043787 | 0.000418 |
| property-distinct-24-20-1000-always-error | before | 0.043125 | 0.000749 |
| property-distinct-24-20-1000-always-error | after | 0.043733 | 0.000732 |
| property-zero-24-20-1000-all-ok | before | 0.043761 | 0.001025 |
| property-zero-24-20-1000-all-ok | after | 0.044680 | 0.000639 |
| property-zero-24-20-1000-always-error | before | 0.044009 | 0.000691 |
| property-zero-24-20-1000-always-error | after | 0.043394 | 0.000925 |
| property-max-24-20-1000-all-ok | before | 0.045587 | 0.000936 |
| property-max-24-20-1000-all-ok | after | 0.045249 | 0.000839 |
| property-max-24-20-1000-always-error | before | 0.043605 | 0.000782 |
| property-max-24-20-1000-always-error | after | 0.043812 | 0.000470 |
| order-string-candidates | before | 0.043179 | 0.000656 |
| order-string-candidates | after | 0.043129 | 0.000498 |
| order-string-all-ok | before | 0.043799 | 0.000982 |
| order-string-all-ok | after | 0.044151 | 0.000532 |
| order-string-always-error | before | 0.043652 | 0.000701 |
| order-string-always-error | after | 0.043704 | 0.000953 |
| order-map-candidates | before | 0.043565 | 0.000378 |
| order-map-candidates | after | 0.043567 | 0.000887 |
| order-map-all-ok | before | 0.044400 | 0.000889 |
| order-map-all-ok | after | 0.043932 | 0.000970 |
| order-map-always-error | before | 0.043276 | 0.000365 |
| order-map-always-error | after | 0.043264 | 0.000611 |
| order-record-candidates | before | 0.043756 | 0.000856 |
| order-record-candidates | after | 0.043481 | 0.000554 |
| order-record-all-ok | before | 0.043744 | 0.000388 |
| order-record-all-ok | after | 0.044587 | 0.000514 |
| order-record-always-error | before | 0.043497 | 0.000595 |
| order-record-always-error | after | 0.044444 | 0.000639 |
| build-string-builder-8-0 | before | 0.017478 | 0.000120 |
| build-string-builder-8-0 | after | 0.017458 | 0.000213 |
| build-string-builder-all-8-0 | before | 0.017619 | 0.000150 |
| build-string-builder-all-8-0 | after | 0.017602 | 0.000164 |
| build-string-concatenate-8-0 | before | 0.017627 | 0.000174 |
| build-string-concatenate-8-0 | after | 0.017310 | 0.000166 |
| build-string-join-8-0 | before | 0.017473 | 0.000319 |
| build-string-join-8-0 | after | 0.017448 | 0.000375 |
| build-list-builder-8-0 | before | 0.017732 | 0.000289 |
| build-list-builder-8-0 | after | 0.017505 | 0.000246 |
| build-list-builder-all-8-0 | before | 0.017613 | 0.000389 |
| build-list-builder-all-8-0 | after | 0.017603 | 0.000323 |
| build-list-concatenate-8-0 | before | 0.017730 | 0.000646 |
| build-list-concatenate-8-0 | after | 0.017849 | 0.000291 |
| build-list-fold-8-0 | before | 0.017558 | 0.000507 |
| build-list-fold-8-0 | after | 0.017499 | 0.000217 |
| build-bytes-builder-8-0 | before | 0.017729 | 0.000318 |
| build-bytes-builder-8-0 | after | 0.017722 | 0.000083 |
| build-bytes-builder-all-8-0 | before | 0.017970 | 0.000361 |
| build-bytes-builder-all-8-0 | after | 0.017767 | 0.000178 |
| build-bytes-concatenate-8-0 | before | 0.017935 | 0.000196 |
| build-bytes-concatenate-8-0 | after | 0.018147 | 0.000817 |
| patterns-integer-100 | before | 0.015610 | 0.000354 |
| patterns-integer-100 | after | 0.015628 | 0.000303 |
| codegen-let-100 | before | 0.018816 | 0.000244 |
| codegen-let-100 | after | 0.018849 | 0.000170 |
| bridge-shared-8 | before | 0.004814 | 0.000207 |
| bridge-shared-8 | after | 0.004984 | 0.000460 |
| external-tests-normal-1 | before | 0.019273 | 0.000452 |
| external-tests-normal-1 | after | 0.019255 | 0.000538 |
| runtime-fib-short | before | 0.019829 | 0.000347 |
| runtime-fib-short | after | 0.019871 | 0.000335 |
| runtime-loop-short | before | 0.025508 | 0.000370 |
| runtime-loop-short | after | 0.025921 | 0.000123 |
| runtime-list-short | before | 0.030939 | 0.000510 |
| runtime-list-short | after | 0.031567 | 0.000405 |
| runtime-tree-short | before | 0.020285 | 0.000347 |
| runtime-tree-short | after | 0.020418 | 0.000344 |
| runtime-eval-short | before | 0.023857 | 0.000356 |
| runtime-eval-short | after | 0.024880 | 0.000409 |
| runtime-string-short | before | 0.018524 | 0.000388 |
| runtime-string-short | after | 0.018653 | 0.000071 |
| runtime-println-short | before | 0.018869 | 0.000286 |
| runtime-println-short | after | 0.019389 | 0.000325 |
| runtime-lines-short | before | 0.020018 | 0.000338 |
| runtime-lines-short | after | 0.019700 | 0.000146 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.5834e-05 | 1.709e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.667e-06 | 3.34e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.9501e-05 | 2.085e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.4084e-05 | 8.32e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.375e-06 | 5e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.7751e-05 | 1.248e-06 |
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
    "after": "1720806e2b111ad4c4cdd8d73cbb31473ac9729e"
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
| functions-main-1000-0 | 判定不能 | None | 0.002368212499999345 |
| functions-main-1000-1 | 判定不能 | None | 0.00236001669999979 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.003111945800000626 |
| functions-args-1000-1 | 判定不能 | None | 0.0031221292000012113 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002381179099999997 |
| functions-modules-1000-1 | 判定不能 | None | 0.002422133299999985 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.002212458299999298 |
| higher-0-300 | 判定不能 | None | 0.0033378709000004394 |
| higher-1-300 | 判定不能 | None | 0.0038298375000010766 |
| classes-300 | 達成 | 0.00269462599999315 | 0.004553629100000478 |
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
| interval-flow-256 | 判定不能 | None | 0.0020050499999996418 |
| interval-range-0 | 判定不能 | None | 0.002270345799999518 |
| interval-range-64 | 達成 | 0.0012803759999968634 | 0.0028058540999992944 |
| interval-range-256 | 退行の疑い | 0.006234625000004712 | 0.004370770799999946 |
| interval-http-0 | 判定不能 | None | 0.002300108400000056 |
| interval-http-64 | 達成 | 0.0026092089999991686 | 0.002750095800000452 |
| interval-http-256 | 退行の疑い | 0.01391283300000623 | 0.003690025000000219 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.0020652708000000078 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.002084637500000497 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.00207854589999954 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.0020369875000000094 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 達成 | 0.00041387499999245847 | 0.002001433300000599 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004554629099999374 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004360249999999156 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.004400262500000452 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004312541699999883 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004376112500000318 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004400937500000169 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.0045587041999993975 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004360491700001035 |
| order-string-candidates | 判定不能 | None | 0.00431786670000065 |
| order-string-all-ok | 判定不能 | None | 0.004379929200000277 |
| order-string-always-error | 判定不能 | None | 0.004365162499999542 |
| order-map-candidates | 判定不能 | None | 0.004356525000000034 |
| order-map-all-ok | 判定不能 | None | 0.004440033299999868 |
| order-map-always-error | 判定不能 | None | 0.004327629099999797 |
| order-record-candidates | 判定不能 | None | 0.004375579100000949 |
| order-record-all-ok | 判定不能 | None | 0.0043743833999997156 |
| order-record-always-error | 判定不能 | None | 0.004349716599999454 |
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
| runtime-loop-short | 判定不能 | None | 0.002550758299997824 |
| runtime-list-short | 判定不能 | None | 0.003093908299999271 |
| runtime-tree-short | 判定不能 | None | 0.0020284708000019693 |
| runtime-eval-short | 達成 | 0.001022665999983019 | 0.002385704200000305 |
| runtime-string-short | 判定不能 | None | 0.002 |
| runtime-println-short | 判定不能 | None | 0.002 |
| runtime-lines-short | 判定不能 | None | 0.002001841699998863 |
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
    "verify": 1.8590821250000005,
    "cli": 5.807092248000018,
    "warmup": 0.6579312070000043,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.399795541000003,
    "cli": 13.575466211999952,
    "warmup": 1.608075246999988,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.5214374159999977,
    "cli": 10.527765377000094,
    "warmup": 1.500602502000035,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.41081008400000485,
    "cli": 3.852877497999941,
    "warmup": 0.39090225100011367,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.10827604099999633,
    "cli": 0.2995784589999744,
    "warmup": 0.03126562500000318,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03915645899999731,
    "cli": 0.3613885830000072,
    "warmup": 0.03906508399998643,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010863458000002879,
    "cli": 0.21544716699997934,
    "warmup": 0.00953958299999158,
    "probe_warmup": 0.008453582999976561,
    "rss": 0,
    "stages": 0.04047495800003276,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04734229100000675,
    "cli": 0.3648572920000106,
    "warmup": 0.03835312499998622,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.1948087509999823
  },
  "runtime": {
    "verify": 0.3709262080000002,
    "cli": 3.1857000420000077,
    "warmup": 0.3592496640000036,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
