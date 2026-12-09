# 版どうしの性能比較

候補: `9fa2dc5fe3a896760feab61f025ea25b88ba25fd`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014685 | 0.000501 |
| functions-main-0-0 | after | 0.010293 | 0.000406 |
| functions-main-0-1 | before | 0.014546 | 0.000271 |
| functions-main-0-1 | after | 0.009925 | 0.000569 |
| functions-main-64-0 | before | 0.015337 | 0.000500 |
| functions-main-64-0 | after | 0.010718 | 0.000192 |
| functions-main-256-0 | before | 0.016826 | 0.000370 |
| functions-main-256-0 | after | 0.012505 | 0.000368 |
| functions-main-1000-0 | before | 0.023210 | 0.000676 |
| functions-main-1000-0 | after | 0.018730 | 0.000259 |
| functions-main-1000-1 | before | 0.022683 | 0.000470 |
| functions-main-1000-1 | after | 0.018725 | 0.000364 |
| functions-args-0-0 | before | 0.014434 | 0.000181 |
| functions-args-0-0 | after | 0.010025 | 0.000311 |
| functions-args-0-1 | before | 0.014710 | 0.000632 |
| functions-args-0-1 | after | 0.010169 | 0.000179 |
| functions-args-1000-0 | before | 0.030136 | 0.000610 |
| functions-args-1000-0 | after | 0.027335 | 0.000468 |
| functions-args-1000-1 | before | 0.029614 | 0.000664 |
| functions-args-1000-1 | after | 0.027020 | 0.000168 |
| functions-modules-0-0 | before | 0.014825 | 0.000399 |
| functions-modules-0-0 | after | 0.010163 | 0.000227 |
| functions-modules-0-1 | before | 0.014355 | 0.000239 |
| functions-modules-0-1 | after | 0.009996 | 0.000335 |
| functions-modules-1000-0 | before | 0.023000 | 0.000413 |
| functions-modules-1000-0 | after | 0.019620 | 0.000480 |
| functions-modules-1000-1 | before | 0.022742 | 0.000165 |
| functions-modules-1000-1 | after | 0.019182 | 0.000647 |
| existing-fib | before | 0.015278 | 0.000581 |
| existing-fib | after | 0.012022 | 0.000292 |
| existing-loop | before | 0.015214 | 0.000398 |
| existing-loop | after | 0.012069 | 0.000155 |
| existing-string | before | 0.015043 | 0.000506 |
| existing-string | after | 0.012205 | 0.000406 |
| higher-0-0 | before | 0.014682 | 0.000528 |
| higher-0-0 | after | 0.010282 | 0.000333 |
| higher-1-0 | before | 0.015454 | 0.000397 |
| higher-1-0 | after | 0.010300 | 0.000295 |
| classes-0 | before | 0.021275 | 0.000230 |
| classes-0 | after | 0.012933 | 0.000220 |
| higher-0-300 | before | 0.031302 | 0.000828 |
| higher-0-300 | after | 0.033966 | 0.000629 |
| higher-1-300 | before | 0.034367 | 0.000914 |
| higher-1-300 | after | 0.037213 | 0.001088 |
| classes-300 | before | 0.043496 | 0.000935 |
| classes-300 | after | 0.045264 | 0.001073 |
| depth-0-8 | before | 0.016804 | 0.000310 |
| depth-0-8 | after | 0.011704 | 0.000233 |
| depth-1-8 | before | 0.016272 | 0.000412 |
| depth-1-8 | after | 0.011718 | 0.000206 |
| f1-nofail-call | before | 0.015471 | 0.000521 |
| f1-nofail-call | after | 0.010173 | 0.000331 |
| f1-join-effects | before | 0.016104 | 0.000476 |
| f1-join-effects | after | 0.010291 | 0.000460 |
| control-16.3 | before | 0.014336 | 0.000256 |
| control-16.3 | after | 0.009960 | 0.000256 |
| interval-bind-64 | before | 0.014608 | 0.000418 |
| interval-bind-64 | after | 0.010118 | 0.000167 |
| interval-bind-256 | before | 0.015276 | 0.000475 |
| interval-bind-256 | after | 0.011117 | 0.000249 |
| interval-add-64 | before | 0.014956 | 0.000356 |
| interval-add-64 | after | 0.010323 | 0.000318 |
| interval-add-256 | before | 0.016328 | 0.000802 |
| interval-add-256 | after | 0.012644 | 0.000374 |
| interval-flow-64 | before | 0.015850 | 0.000274 |
| interval-flow-64 | after | 0.012009 | 0.000098 |
| interval-flow-256 | before | 0.018437 | 0.000325 |
| interval-flow-256 | after | 0.016021 | 0.000284 |
| interval-range-0 | before | 0.022771 | 0.000549 |
| interval-range-0 | after | 0.013746 | 0.000286 |
| interval-range-64 | before | 0.026814 | 0.000380 |
| interval-range-64 | after | 0.039339 | 0.000609 |
| interval-range-256 | before | 0.041803 | 0.000849 |
| interval-range-256 | after | 0.120724 | 0.001746 |
| interval-http-0 | before | 0.023181 | 0.000476 |
| interval-http-0 | after | 0.014030 | 0.000274 |
| interval-http-64 | before | 0.026035 | 0.000755 |
| interval-http-64 | after | 0.019366 | 0.000627 |
| interval-http-256 | before | 0.034967 | 0.000675 |
| interval-http-256 | after | 0.035960 | 0.000951 |
| interval-width-Integer8-64 | before | 0.015476 | 0.000643 |
| interval-width-Integer8-64 | after | 0.011476 | 0.000221 |
| interval-width-Integer8-256 | before | 0.018389 | 0.000715 |
| interval-width-Integer8-256 | after | 0.016979 | 0.000604 |
| interval-width-Integer16-64 | before | 0.015656 | 0.000748 |
| interval-width-Integer16-64 | after | 0.011851 | 0.000647 |
| interval-width-Integer16-256 | before | 0.018003 | 0.000257 |
| interval-width-Integer16-256 | after | 0.016667 | 0.000202 |
| interval-width-Integer32-64 | before | 0.015645 | 0.000348 |
| interval-width-Integer32-64 | after | 0.012052 | 0.000331 |
| interval-width-Integer32-256 | before | 0.018171 | 0.000772 |
| interval-width-Integer32-256 | after | 0.016636 | 0.000473 |
| interval-width-Integer64-64 | before | 0.015465 | 0.000322 |
| interval-width-Integer64-64 | after | 0.011983 | 0.000656 |
| interval-width-Integer64-256 | before | 0.018660 | 0.000690 |
| interval-width-Integer64-256 | after | 0.017231 | 0.000643 |
| interval-width-UnsignedInteger16-64 | before | 0.015075 | 0.000417 |
| interval-width-UnsignedInteger16-64 | after | 0.011291 | 0.000427 |
| interval-width-UnsignedInteger16-256 | before | 0.018397 | 0.000336 |
| interval-width-UnsignedInteger16-256 | after | 0.017137 | 0.000427 |
| interval-width-UnsignedInteger32-64 | before | 0.015509 | 0.000184 |
| interval-width-UnsignedInteger32-64 | after | 0.011644 | 0.000199 |
| interval-width-UnsignedInteger32-256 | before | 0.018483 | 0.000241 |
| interval-width-UnsignedInteger32-256 | after | 0.016629 | 0.000327 |
| interval-width-UnsignedInteger64-64 | before | 0.015714 | 0.000353 |
| interval-width-UnsignedInteger64-64 | after | 0.011808 | 0.000191 |
| interval-width-UnsignedInteger64-256 | before | 0.018723 | 0.000283 |
| interval-width-UnsignedInteger64-256 | after | 0.016881 | 0.000323 |
| property-seven-24-20-1000-all-ok | before | 0.043085 | 0.001492 |
| property-seven-24-20-1000-all-ok | after | 0.027790 | 0.000633 |
| property-seven-24-20-1000-always-error | before | 0.042275 | 0.001127 |
| property-seven-24-20-1000-always-error | after | 0.026163 | 0.001204 |
| property-distinct-24-20-1000-all-ok | before | 0.042731 | 0.001061 |
| property-distinct-24-20-1000-all-ok | after | 0.027942 | 0.000723 |
| property-distinct-24-20-1000-always-error | before | 0.042285 | 0.001116 |
| property-distinct-24-20-1000-always-error | after | 0.026423 | 0.000533 |
| property-zero-24-20-1000-all-ok | before | 0.042209 | 0.000614 |
| property-zero-24-20-1000-all-ok | after | 0.027472 | 0.000675 |
| property-zero-24-20-1000-always-error | before | 0.042312 | 0.001511 |
| property-zero-24-20-1000-always-error | after | 0.026834 | 0.000517 |
| property-max-24-20-1000-all-ok | before | 0.044156 | 0.001234 |
| property-max-24-20-1000-all-ok | after | 0.028225 | 0.000448 |
| property-max-24-20-1000-always-error | before | 0.041638 | 0.000702 |
| property-max-24-20-1000-always-error | after | 0.026347 | 0.000817 |
| order-string-candidates | before | 0.041892 | 0.000619 |
| order-string-candidates | after | 0.024232 | 0.000547 |
| order-string-all-ok | before | 0.042773 | 0.001010 |
| order-string-all-ok | after | 0.026770 | 0.000438 |
| order-string-always-error | before | 0.041982 | 0.000502 |
| order-string-always-error | after | 0.025822 | 0.000877 |
| order-map-candidates | before | 0.041794 | 0.000849 |
| order-map-candidates | after | 0.024933 | 0.000522 |
| order-map-all-ok | before | 0.043152 | 0.000936 |
| order-map-all-ok | after | 0.028362 | 0.001097 |
| order-map-always-error | before | 0.042549 | 0.001006 |
| order-map-always-error | after | 0.027288 | 0.000923 |
| order-record-candidates | before | 0.042421 | 0.001146 |
| order-record-candidates | after | 0.021933 | 0.000387 |
| order-record-all-ok | before | 0.043532 | 0.001179 |
| order-record-all-ok | after | 0.024266 | 0.000895 |
| order-record-always-error | before | 0.042950 | 0.000771 |
| order-record-always-error | after | 0.023634 | 0.000660 |
| build-string-builder-8-0 | before | 0.017722 | 0.000361 |
| build-string-builder-8-0 | after | 0.011665 | 0.000180 |
| build-string-builder-all-8-0 | before | 0.017398 | 0.000554 |
| build-string-builder-all-8-0 | after | 0.011342 | 0.000283 |
| build-string-concatenate-8-0 | before | 0.017395 | 0.000482 |
| build-string-concatenate-8-0 | after | 0.011233 | 0.000359 |
| build-string-join-8-0 | before | 0.017761 | 0.000716 |
| build-string-join-8-0 | after | 0.011872 | 0.000532 |
| build-list-builder-8-0 | before | 0.017724 | 0.000449 |
| build-list-builder-8-0 | after | 0.011189 | 0.000229 |
| build-list-builder-all-8-0 | before | 0.017245 | 0.000172 |
| build-list-builder-all-8-0 | after | 0.011314 | 0.000160 |
| build-list-concatenate-8-0 | before | 0.018013 | 0.000623 |
| build-list-concatenate-8-0 | after | 0.013457 | 0.000539 |
| build-list-fold-8-0 | before | 0.017851 | 0.000226 |
| build-list-fold-8-0 | after | 0.012293 | 0.000363 |
| build-bytes-builder-8-0 | before | 0.017766 | 0.000290 |
| build-bytes-builder-8-0 | after | 0.011645 | 0.000244 |
| build-bytes-builder-all-8-0 | before | 0.018037 | 0.000436 |
| build-bytes-builder-all-8-0 | after | 0.012216 | 0.000298 |
| build-bytes-concatenate-8-0 | before | 0.018176 | 0.000431 |
| build-bytes-concatenate-8-0 | after | 0.012923 | 0.000440 |
| patterns-integer-100 | before | 0.015559 | 0.000240 |
| patterns-integer-100 | after | 0.010877 | 0.000375 |
| codegen-let-100 | before | 0.018335 | 0.000814 |
| codegen-let-100 | after | 0.012441 | 0.000198 |
| bridge-shared-8 | before | 0.005054 | 0.000533 |
| external-tests-normal-1 | before | 0.019016 | 0.000371 |
| external-tests-normal-1 | after | 0.013213 | 0.000306 |
| runtime-fib-short | before | 0.019784 | 0.000673 |
| runtime-fib-short | after | 0.015129 | 0.000517 |
| runtime-loop-short | before | 0.025274 | 0.000214 |
| runtime-loop-short | after | 0.020351 | 0.000458 |
| runtime-list-short | before | 0.031258 | 0.000496 |
| runtime-list-short | after | 0.055744 | 0.000830 |
| runtime-tree-short | before | 0.020520 | 0.000137 |
| runtime-tree-short | after | 0.015924 | 0.000225 |
| runtime-eval-short | before | 0.023175 | 0.000231 |
| runtime-eval-short | after | 0.019495 | 0.000413 |
| runtime-string-short | before | 0.018472 | 0.000313 |
| runtime-string-short | after | 0.013304 | 0.000197 |
| runtime-println-short | before | 0.018364 | 0.000515 |
| runtime-println-short | after | 0.013653 | 0.000078 |
| runtime-lines-short | before | 0.019594 | 0.000902 |
| runtime-lines-short | after | 0.013207 | 0.000460 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.3041e-05 | 8.34e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 4.167e-06 | 5.83e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.725e-05 | 7.93e-07 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| runtime_compilations | count | external-tests-normal-1 | before | 5 | 1 | 0 |
| component_keys | count | external-tests-normal-1 | before | 5 | 1 | 0 |
| runtime_compilations | count | external-tests-normal-1 | after | 5 | 1 | 0 |
| component_keys | count | external-tests-normal-1 | after | 5 | 1 | 0 |

## 比較状態と機能

```json
{
  "commits": {
    "before": "80e8127a4f7edff946529153b2002666cc35edc1",
    "after": "9fa2dc5fe3a896760feab61f025ea25b88ba25fd"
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
      "timing_probe": false
    }
  },
  "skipped": [
    {
      "case": "bridge-shared-8",
      "state": "after",
      "reason": "missing features: timing_probe"
    }
  ],
  "unavailable_probes": {
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite/target/bench/builds/9fa2dc5fe3a896760feab61f025ea25b88ba25fd-default/build.log"
  }
}
```

## 目標

| 目標 | 判定 | 値 | 上限 |
|---|---|---:|---:|
| functions-main-0-0 | 達成 | -0.004392624999994155 | 0.002 |
| functions-main-0-1 | 達成 | -0.004621333999992316 | 0.002 |
| functions-main-64-0 | 達成 | -0.004618333999999891 | 0.002 |
| functions-main-256-0 | 達成 | -0.004320958000022301 | 0.002 |
| functions-main-1000-0 | 達成 | -0.004480333000003611 | 0.002321004200000232 |
| functions-main-1000-1 | 達成 | -0.0039576659999909225 | 0.0022682750000001307 |
| functions-args-0-0 | 達成 | -0.004409041999991814 | 0.002 |
| functions-args-0-1 | 達成 | -0.004541250000002606 | 0.002 |
| functions-args-1000-0 | 達成 | -0.002800500000006423 | 0.0030135500000000094 |
| functions-args-1000-1 | 達成 | -0.0025941670000122485 | 0.0029614042000005725 |
| functions-modules-0-0 | 達成 | -0.004661999999996169 | 0.002 |
| functions-modules-0-1 | 達成 | -0.004359333999985893 | 0.002 |
| functions-modules-1000-0 | 達成 | -0.0033800420000034137 | 0.0023000042000006714 |
| functions-modules-1000-1 | 達成 | -0.003559667999994076 | 0.0022741834000001406 |
| existing-fib | 達成 | -0.0032563749999923175 | 0.002 |
| existing-loop | 達成 | -0.003145540999994978 | 0.002 |
| existing-string | 達成 | -0.0028377510000012762 | 0.002 |
| higher-0-0 | 達成 | -0.004400167000014221 | 0.002 |
| higher-1-0 | 達成 | -0.0051546259999923905 | 0.002 |
| classes-0 | 達成 | -0.0083422919999947 | 0.0021275082999991923 |
| higher-0-300 | 達成 | 0.002664041000002726 | 0.0031302416999992033 |
| higher-1-300 | 達成 | 0.0028462490000009666 | 0.003436654200000078 |
| classes-300 | 判定不能 | None | 0.0043496374999989484 |
| depth-0-8 | 達成 | -0.005099249999986455 | 0.002 |
| depth-1-8 | 達成 | -0.004553666000006729 | 0.002 |
| f1-nofail-call | 達成 | -0.005297917000007146 | 0.002 |
| f1-join-effects | 達成 | -0.005813375000002452 | 0.002 |
| control-16.3 | 達成 | -0.004375917000004392 | 0.002 |
| interval-bind-64 | 達成 | -0.004489458999998419 | 0.002 |
| interval-bind-256 | 達成 | -0.004158583999995358 | 0.002 |
| interval-add-64 | 達成 | -0.004632333000003541 | 0.002 |
| interval-add-256 | 達成 | -0.0036833740000048465 | 0.002 |
| interval-flow-64 | 達成 | -0.0038408749999945258 | 0.002 |
| interval-flow-256 | 達成 | -0.0024166259999987005 | 0.002 |
| interval-range-0 | 達成 | -0.009025582999996118 | 0.002277124999999103 |
| interval-range-64 | 退行の疑い | 0.012524792999997203 | 0.0026813790999995037 |
| interval-range-256 | 退行の疑い | 0.07892145799999639 | 0.004180262500000254 |
| interval-http-0 | 達成 | -0.009150457999993478 | 0.002318058299999848 |
| interval-http-64 | 達成 | -0.006669041999984415 | 0.0026034666999990466 |
| interval-http-256 | 判定不能 | None | 0.003496720800001185 |
| interval-width-Integer8-64 | 達成 | -0.003999875999994629 | 0.002 |
| interval-width-Integer8-256 | 達成 | -0.0014095420000188597 | 0.002 |
| interval-width-Integer16-64 | 達成 | -0.0038048329999895714 | 0.002 |
| interval-width-Integer16-256 | 達成 | -0.0013361660000015263 | 0.002 |
| interval-width-Integer32-64 | 達成 | -0.0035923330000002807 | 0.002 |
| interval-width-Integer32-256 | 達成 | -0.0015343750000056389 | 0.002 |
| interval-width-Integer64-64 | 達成 | -0.00348270799999284 | 0.002 |
| interval-width-Integer64-256 | 達成 | -0.0014287079999917296 | 0.002 |
| interval-width-UnsignedInteger16-64 | 達成 | -0.00378358300000059 | 0.002 |
| interval-width-UnsignedInteger16-256 | 達成 | -0.0012595009999785134 | 0.002 |
| interval-width-UnsignedInteger32-64 | 達成 | -0.003864583999998672 | 0.002 |
| interval-width-UnsignedInteger32-256 | 達成 | -0.0018541669999905253 | 0.002 |
| interval-width-UnsignedInteger64-64 | 達成 | -0.003905833000004577 | 0.002 |
| interval-width-UnsignedInteger64-256 | 達成 | -0.0018416249999972933 | 0.002 |
| property-seven-24-20-1000-all-ok | 達成 | -0.015294709000002626 | 0.004308475000000556 |
| property-seven-24-20-1000-always-error | 達成 | -0.016112083999999527 | 0.004227470899999731 |
| property-distinct-24-20-1000-all-ok | 達成 | -0.014789541000013173 | 0.004273141600000941 |
| property-distinct-24-20-1000-always-error | 達成 | -0.015861459000007017 | 0.004228454200000442 |
| property-zero-24-20-1000-all-ok | 達成 | -0.014736167000009459 | 0.004220850000000098 |
| property-zero-24-20-1000-always-error | 達成 | -0.015478500000000395 | 0.004231208299999878 |
| property-max-24-20-1000-all-ok | 達成 | -0.015930500000010284 | 0.004415550000000224 |
| property-max-24-20-1000-always-error | 達成 | -0.0152915409999963 | 0.0041638290999998166 |
| order-string-candidates | 達成 | -0.017660040999999183 | 0.004189166599999794 |
| order-string-all-ok | 達成 | -0.01600216700001056 | 0.0042772625000012 |
| order-string-always-error | 達成 | -0.016160582999987128 | 0.004198216599999682 |
| order-map-candidates | 達成 | -0.016860833999984948 | 0.004179354199999353 |
| order-map-all-ok | 達成 | -0.01479004099998349 | 0.004315212499999177 |
| order-map-always-error | 達成 | -0.01526037600001473 | 0.0042548709000001855 |
| order-record-candidates | 達成 | -0.020487166999984652 | 0.004242058299999485 |
| order-record-all-ok | 達成 | -0.01926616800000147 | 0.004353220900000565 |
| order-record-always-error | 達成 | -0.0193166260000055 | 0.004295016700000077 |
| build-string-builder-8-0 | 達成 | -0.0060572089999908485 | 0.002 |
| build-string-builder-all-8-0 | 達成 | -0.006056041999997319 | 0.002 |
| build-string-concatenate-8-0 | 達成 | -0.006162333000020226 | 0.002 |
| build-string-join-8-0 | 達成 | -0.005889125000010154 | 0.002 |
| build-list-builder-8-0 | 達成 | -0.006535540999990985 | 0.002 |
| build-list-builder-all-8-0 | 達成 | -0.005930875000004221 | 0.002 |
| build-list-concatenate-8-0 | 達成 | -0.004555833999987158 | 0.002 |
| build-list-fold-8-0 | 達成 | -0.005558582999981354 | 0.002 |
| build-bytes-builder-8-0 | 達成 | -0.006120207999998684 | 0.002 |
| build-bytes-builder-all-8-0 | 達成 | -0.005821126000014942 | 0.002 |
| build-bytes-concatenate-8-0 | 達成 | -0.0052525419999938094 | 0.002 |
| runtime-fib-short | 達成 | -0.004655124999999316 | 0.002 |
| runtime-loop-short | 達成 | -0.004922790999998483 | 0.002527408299999934 |
| runtime-list-short | 退行の疑い | 0.024485875000010537 | 0.003125845799999638 |
| runtime-tree-short | 達成 | -0.004596332000005532 | 0.002052004099999749 |
| runtime-eval-short | 達成 | -0.003679874999988897 | 0.002317499999999484 |
| runtime-string-short | 達成 | -0.0051675820000127715 | 0.002 |
| runtime-println-short | 達成 | -0.004711000000000354 | 0.002 |
| runtime-lines-short | 達成 | -0.006386707000004321 | 0.002 |
| patterns-integer-100 | 達成 | -0.004681833000006463 | 0.002 |
| codegen-let-100 | 達成 | -0.005894291000004159 | 0.002 |
| bridge-shared-8 | 判定不能 | None | None |
| external-tests-normal-1 | 達成 | -0.005803501000002598 | 0.002 |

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
    "verify": 1.3732985420000006,
    "cli": 4.9742861670000025,
    "warmup": 0.5699436220000536,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 2.320774583000002,
    "cli": 11.970653624000036,
    "warmup": 1.4812615849999986,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.1864473340000075,
    "cli": 8.272742793999996,
    "warmup": 1.173853784999963,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.3367598749999985,
    "cli": 3.200552789999989,
    "warmup": 0.32820179199998734,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.07956166699999301,
    "cli": 0.25285345800000414,
    "warmup": 0.027537459000001263,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.032780625000000896,
    "cli": 0.2921054170000019,
    "warmup": 0.031202833000008923,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.005447500000002492,
    "cli": 0.10811666699999023,
    "warmup": 0.005139791000004834,
    "probe_warmup": 0.004474500000000603,
    "rss": 0,
    "stages": 0.021755041999995228,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.036788000000001375,
    "cli": 0.30027124999999444,
    "warmup": 0.030590667000012672,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.16159628999997722
  },
  "runtime": {
    "verify": 0.3548253749999901,
    "cli": 2.850299917000015,
    "warmup": 0.34610129099999654,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
