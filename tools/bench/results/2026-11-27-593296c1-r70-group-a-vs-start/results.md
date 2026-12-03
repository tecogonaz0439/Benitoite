# 版どうしの性能比較

候補: `593296c165f4541329748dfa03932f2c2f77617c`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009543 | 0.000357 |
| functions-main-0-0 | after | 0.009125 | 0.000288 |
| functions-main-0-1 | before | 0.009274 | 0.000317 |
| functions-main-0-1 | after | 0.009277 | 0.000069 |
| functions-main-64-0 | before | 0.009875 | 0.000198 |
| functions-main-64-0 | after | 0.009953 | 0.000151 |
| functions-main-256-0 | before | 0.011097 | 0.000162 |
| functions-main-256-0 | after | 0.011029 | 0.000229 |
| functions-main-1000-0 | before | 0.017723 | 0.000230 |
| functions-main-1000-0 | after | 0.017661 | 0.000305 |
| functions-main-1000-1 | before | 0.017188 | 0.000485 |
| functions-main-1000-1 | after | 0.017524 | 0.000309 |
| functions-args-0-0 | before | 0.009384 | 0.000385 |
| functions-args-0-0 | after | 0.009365 | 0.000234 |
| functions-args-0-1 | before | 0.009749 | 0.000361 |
| functions-args-0-1 | after | 0.009574 | 0.000201 |
| functions-args-1000-0 | before | 0.025739 | 0.000654 |
| functions-args-1000-0 | after | 0.026025 | 0.000778 |
| functions-args-1000-1 | before | 0.025389 | 0.000599 |
| functions-args-1000-1 | after | 0.025408 | 0.000736 |
| functions-modules-0-0 | before | 0.009706 | 0.000606 |
| functions-modules-0-0 | after | 0.009371 | 0.000627 |
| functions-modules-0-1 | before | 0.010458 | 0.000538 |
| functions-modules-0-1 | after | 0.010362 | 0.000453 |
| functions-modules-1000-0 | before | 0.018539 | 0.000287 |
| functions-modules-1000-0 | after | 0.019062 | 0.000353 |
| functions-modules-1000-1 | before | 0.018751 | 0.000772 |
| functions-modules-1000-1 | after | 0.019055 | 0.000645 |
| existing-fib | before | 0.011301 | 0.000669 |
| existing-fib | after | 0.011655 | 0.000516 |
| existing-loop | before | 0.011505 | 0.000293 |
| existing-loop | after | 0.011632 | 0.000507 |
| existing-string | before | 0.011254 | 0.000369 |
| existing-string | after | 0.011322 | 0.000401 |
| higher-0-0 | before | 0.009628 | 0.000156 |
| higher-0-0 | after | 0.009817 | 0.000373 |
| higher-1-0 | before | 0.009636 | 0.000741 |
| higher-1-0 | after | 0.009682 | 0.000264 |
| classes-0 | before | 0.012227 | 0.000347 |
| classes-0 | after | 0.012031 | 0.000296 |
| higher-0-300 | before | 0.030618 | 0.000783 |
| higher-0-300 | after | 0.030591 | 0.001740 |
| higher-1-300 | before | 0.032917 | 0.000787 |
| higher-1-300 | after | 0.032729 | 0.001634 |
| classes-300 | before | 0.038956 | 0.001572 |
| classes-300 | after | 0.039234 | 0.000853 |
| depth-0-8 | before | 0.010563 | 0.000387 |
| depth-0-8 | after | 0.010485 | 0.000249 |
| depth-1-8 | before | 0.010876 | 0.000125 |
| depth-1-8 | after | 0.011048 | 0.000242 |
| f1-nofail-call | before | 0.009897 | 0.000313 |
| f1-nofail-call | after | 0.009826 | 0.000208 |
| f1-join-effects | before | 0.009938 | 0.000506 |
| f1-join-effects | after | 0.010250 | 0.000710 |
| control-16.3 | before | 0.010216 | 0.000534 |
| control-16.3 | after | 0.010167 | 0.000387 |
| interval-bind-64 | before | 0.010409 | 0.000384 |
| interval-bind-64 | after | 0.010478 | 0.000537 |
| interval-bind-256 | before | 0.011442 | 0.000527 |
| interval-bind-256 | after | 0.011329 | 0.000393 |
| interval-add-64 | before | 0.010252 | 0.000289 |
| interval-add-64 | after | 0.010130 | 0.000473 |
| interval-add-256 | before | 0.012621 | 0.000492 |
| interval-add-256 | after | 0.012533 | 0.000428 |
| interval-flow-64 | before | 0.012040 | 0.000902 |
| interval-flow-64 | after | 0.011745 | 0.000855 |
| interval-flow-256 | before | 0.016198 | 0.000383 |
| interval-flow-256 | after | 0.016276 | 0.000362 |
| interval-range-0 | before | 0.012569 | 0.000449 |
| interval-range-0 | after | 0.013342 | 0.000741 |
| interval-range-64 | before | 0.026132 | 0.005689 |
| interval-range-64 | after | 0.027073 | 0.000479 |
| interval-range-256 | before | 0.068186 | 0.002726 |
| interval-range-256 | after | 0.066908 | 0.001924 |
| interval-http-0 | before | 0.012592 | 0.000605 |
| interval-http-0 | after | 0.012770 | 0.000306 |
| interval-http-64 | before | 0.017883 | 0.000281 |
| interval-http-64 | after | 0.017581 | 0.000797 |
| interval-http-256 | before | 0.028772 | 0.000718 |
| interval-http-256 | after | 0.029659 | 0.000664 |
| interval-width-Integer8-64 | before | 0.011180 | 0.000719 |
| interval-width-Integer8-64 | after | 0.011198 | 0.000607 |
| interval-width-Integer8-256 | before | 0.016610 | 0.000391 |
| interval-width-Integer8-256 | after | 0.016429 | 0.000225 |
| interval-width-Integer16-64 | before | 0.011369 | 0.000746 |
| interval-width-Integer16-64 | after | 0.011476 | 0.000394 |
| interval-width-Integer16-256 | before | 0.016285 | 0.000383 |
| interval-width-Integer16-256 | after | 0.016865 | 0.000457 |
| interval-width-Integer32-64 | before | 0.010911 | 0.000337 |
| interval-width-Integer32-64 | after | 0.011185 | 0.000434 |
| interval-width-Integer32-256 | before | 0.017260 | 0.003199 |
| interval-width-Integer32-256 | after | 0.017584 | 0.001131 |
| interval-width-Integer64-64 | before | 0.012311 | 0.001245 |
| interval-width-Integer64-64 | after | 0.012537 | 0.000694 |
| interval-width-Integer64-256 | before | 0.018433 | 0.000596 |
| interval-width-Integer64-256 | after | 0.018616 | 0.000683 |
| interval-width-UnsignedInteger16-64 | before | 0.013156 | 0.000614 |
| interval-width-UnsignedInteger16-64 | after | 0.013109 | 0.000300 |
| interval-width-UnsignedInteger16-256 | before | 0.015994 | 0.000465 |
| interval-width-UnsignedInteger16-256 | after | 0.016260 | 0.000157 |
| interval-width-UnsignedInteger32-64 | before | 0.010837 | 0.000348 |
| interval-width-UnsignedInteger32-64 | after | 0.011249 | 0.000409 |
| interval-width-UnsignedInteger32-256 | before | 0.015927 | 0.000577 |
| interval-width-UnsignedInteger32-256 | after | 0.016413 | 0.000456 |
| interval-width-UnsignedInteger64-64 | before | 0.011333 | 0.000305 |
| interval-width-UnsignedInteger64-64 | after | 0.011262 | 0.000229 |
| interval-width-UnsignedInteger64-256 | before | 0.016132 | 0.000490 |
| interval-width-UnsignedInteger64-256 | after | 0.016068 | 0.000257 |
| property-seven-24-20-1000-all-ok | before | 0.027140 | 0.000454 |
| property-seven-24-20-1000-all-ok | after | 0.026938 | 0.000397 |
| property-seven-24-20-1000-always-error | before | 0.025109 | 0.000623 |
| property-seven-24-20-1000-always-error | after | 0.025391 | 0.000253 |
| property-distinct-24-20-1000-all-ok | before | 0.025902 | 0.000516 |
| property-distinct-24-20-1000-all-ok | after | 0.025921 | 0.000580 |
| property-distinct-24-20-1000-always-error | before | 0.026093 | 0.000565 |
| property-distinct-24-20-1000-always-error | after | 0.026003 | 0.000755 |
| property-zero-24-20-1000-all-ok | before | 0.027777 | 0.000965 |
| property-zero-24-20-1000-all-ok | after | 0.026888 | 0.000708 |
| property-zero-24-20-1000-always-error | before | 0.027570 | 0.000968 |
| property-zero-24-20-1000-always-error | after | 0.027194 | 0.000861 |
| property-max-24-20-1000-all-ok | before | 0.028183 | 0.001146 |
| property-max-24-20-1000-all-ok | after | 0.028463 | 0.000436 |
| property-max-24-20-1000-always-error | before | 0.026537 | 0.000591 |
| property-max-24-20-1000-always-error | after | 0.026887 | 0.000951 |
| order-string-candidates | before | 0.023740 | 0.000578 |
| order-string-candidates | after | 0.024130 | 0.000881 |
| order-string-all-ok | before | 0.028382 | 0.002136 |
| order-string-all-ok | after | 0.027266 | 0.001622 |
| order-string-always-error | before | 0.025144 | 0.000859 |
| order-string-always-error | after | 0.025363 | 0.000383 |
| order-map-candidates | before | 0.026791 | 0.001339 |
| order-map-candidates | after | 0.027519 | 0.002180 |
| order-map-all-ok | before | 0.028131 | 0.001872 |
| order-map-all-ok | after | 0.026940 | 0.001238 |
| order-map-always-error | before | 0.028184 | 0.000941 |
| order-map-always-error | after | 0.027838 | 0.002139 |
| order-record-candidates | before | 0.022646 | 0.000680 |
| order-record-candidates | after | 0.023473 | 0.000905 |
| order-record-all-ok | before | 0.025720 | 0.001051 |
| order-record-all-ok | after | 0.024952 | 0.001630 |
| order-record-always-error | before | 0.023448 | 0.001009 |
| order-record-always-error | after | 0.023379 | 0.000605 |
| build-string-builder-8-0 | before | 0.011183 | 0.000122 |
| build-string-builder-8-0 | after | 0.011242 | 0.000389 |
| build-string-builder-all-8-0 | before | 0.011289 | 0.000063 |
| build-string-builder-all-8-0 | after | 0.011322 | 0.000068 |
| build-string-concatenate-8-0 | before | 0.011179 | 0.000176 |
| build-string-concatenate-8-0 | after | 0.011015 | 0.000313 |
| build-string-join-8-0 | before | 0.011023 | 0.000596 |
| build-string-join-8-0 | after | 0.011166 | 0.000237 |
| build-list-builder-8-0 | before | 0.011404 | 0.000348 |
| build-list-builder-8-0 | after | 0.011231 | 0.000254 |
| build-list-builder-all-8-0 | before | 0.011376 | 0.000165 |
| build-list-builder-all-8-0 | after | 0.011241 | 0.000178 |
| build-list-concatenate-8-0 | before | 0.011873 | 0.000561 |
| build-list-concatenate-8-0 | after | 0.012284 | 0.000664 |
| build-list-fold-8-0 | before | 0.012173 | 0.000436 |
| build-list-fold-8-0 | after | 0.011991 | 0.000302 |
| build-bytes-builder-8-0 | before | 0.011093 | 0.000279 |
| build-bytes-builder-8-0 | after | 0.011236 | 0.000196 |
| build-bytes-builder-all-8-0 | before | 0.011713 | 0.000343 |
| build-bytes-builder-all-8-0 | after | 0.011631 | 0.000167 |
| build-bytes-concatenate-8-0 | before | 0.011625 | 0.000432 |
| build-bytes-concatenate-8-0 | after | 0.012085 | 0.000058 |
| patterns-integer-100 | before | 0.011460 | 0.000437 |
| patterns-integer-100 | after | 0.011382 | 0.000195 |
| codegen-let-100 | before | 0.012530 | 0.000300 |
| codegen-let-100 | after | 0.012631 | 0.000171 |
| bridge-shared-8 | before | 0.004729 | 0.000381 |
| bridge-shared-8 | after | 0.004499 | 0.000312 |
| external-tests-normal-1 | before | 0.012716 | 0.000659 |
| external-tests-normal-1 | after | 0.012672 | 0.000288 |
| runtime-fib-short | before | 0.014281 | 0.000514 |
| runtime-fib-short | after | 0.014313 | 0.000193 |
| runtime-loop-short | before | 0.019491 | 0.000488 |
| runtime-loop-short | after | 0.019705 | 0.000366 |
| runtime-list-short | before | 0.031422 | 0.001454 |
| runtime-list-short | after | 0.031724 | 0.001470 |
| runtime-tree-short | before | 0.015195 | 0.001311 |
| runtime-tree-short | after | 0.015381 | 0.000948 |
| runtime-eval-short | before | 0.018311 | 0.001426 |
| runtime-eval-short | after | 0.017946 | 0.001118 |
| runtime-string-short | before | 0.013444 | 0.000323 |
| runtime-string-short | after | 0.013546 | 0.000375 |
| runtime-println-short | before | 0.013496 | 0.000257 |
| runtime-println-short | after | 0.013401 | 0.000313 |
| runtime-lines-short | before | 0.013056 | 0.000203 |
| runtime-lines-short | after | 0.013175 | 0.000323 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.45e-05 | 7.93e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 4.042e-06 | 3.74e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.825e-05 | 1.168e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.5833e-05 | 1.334e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.625e-06 | 2.5e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.9083e-05 | 1.376e-06 |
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
    "after": "593296c165f4541329748dfa03932f2c2f77617c"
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
| functions-args-1000-0 | 判定不能 | None | 0.0025739375000000566 |
| functions-args-1000-1 | 判定不能 | None | 0.0025389375000003157 |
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
| higher-0-300 | 判定不能 | None | 0.003061783300000798 |
| higher-1-300 | 判定不能 | None | 0.0032917082999972536 |
| classes-300 | 判定不能 | None | 0.003895604199999525 |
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
| interval-range-0 | 判定不能 | None | 0.002 |
| interval-range-64 | 判定不能 | None | 0.0026132042000000413 |
| interval-range-256 | 判定不能 | None | 0.006818612500001109 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.002877233399999568 |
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
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.0027139875000017355 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.002510891700001139 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.002590191699999878 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.002609341599998061 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.002777679199999739 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.0027570499999995945 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.002818341700000815 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.0026536999999990487 |
| order-string-candidates | 判定不能 | None | 0.002374025000000302 |
| order-string-all-ok | 判定不能 | None | 0.002838154100001589 |
| order-string-always-error | 判定不能 | None | 0.002514445799999976 |
| order-map-candidates | 判定不能 | None | 0.0026791166999998953 |
| order-map-all-ok | 判定不能 | None | 0.0028131291999983436 |
| order-map-always-error | 判定不能 | None | 0.0028184084000002943 |
| order-record-candidates | 判定不能 | None | 0.002264600000000883 |
| order-record-all-ok | 判定不能 | None | 0.0025719750000007483 |
| order-record-always-error | 判定不能 | None | 0.0023447959000009178 |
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
| runtime-list-short | 判定不能 | None | 0.003142195800000991 |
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
    "verify": 2.2224797080000087,
    "cli": 4.044640122999965,
    "warmup": 0.4845491250000009,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.3241396249999866,
    "cli": 9.983403374000034,
    "warmup": 1.2627792029999227,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8725315410000007,
    "cli": 6.450560082999971,
    "warmup": 0.8982435850000456,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.24874420800000507,
    "cli": 2.456705040999964,
    "warmup": 0.2561341250000737,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.089351999999991,
    "cli": 0.2131892920000098,
    "warmup": 0.023014208999995844,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.025076583000014807,
    "cli": 0.23421904199997812,
    "warmup": 0.025214333999997507,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.009860666999998102,
    "cli": 0.1456819580000115,
    "warmup": 0.010197625999978754,
    "probe_warmup": 0.008337999000019636,
    "rss": 0,
    "stages": 0.04038183399998729,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.030099625000019614,
    "cli": 0.23284487500001205,
    "warmup": 0.024539500000003045,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.12726954100000398
  },
  "runtime": {
    "verify": 0.27918466700000977,
    "cli": 2.2658062920000077,
    "warmup": 0.28645324999993704,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
