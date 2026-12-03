# 版どうしの性能比較

候補: `5871f4c75d97095467d8206bb4dd4396d9b26716`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014981 | 0.000463 |
| functions-main-0-0 | after | 0.014659 | 0.000423 |
| functions-main-0-1 | before | 0.014292 | 0.000465 |
| functions-main-0-1 | after | 0.014143 | 0.000261 |
| functions-main-64-0 | before | 0.014867 | 0.000278 |
| functions-main-64-0 | after | 0.014980 | 0.000542 |
| functions-main-256-0 | before | 0.016149 | 0.000331 |
| functions-main-256-0 | after | 0.016211 | 0.000251 |
| functions-main-1000-0 | before | 0.023039 | 0.000236 |
| functions-main-1000-0 | after | 0.022756 | 0.000621 |
| functions-main-1000-1 | before | 0.022827 | 0.000206 |
| functions-main-1000-1 | after | 0.022493 | 0.000501 |
| functions-args-0-0 | before | 0.014164 | 0.000162 |
| functions-args-0-0 | after | 0.014089 | 0.000406 |
| functions-args-0-1 | before | 0.014349 | 0.000576 |
| functions-args-0-1 | after | 0.014323 | 0.000836 |
| functions-args-1000-0 | before | 0.030177 | 0.000105 |
| functions-args-1000-0 | after | 0.030203 | 0.000666 |
| functions-args-1000-1 | before | 0.030550 | 0.000497 |
| functions-args-1000-1 | after | 0.030529 | 0.000659 |
| functions-modules-0-0 | before | 0.014229 | 0.000654 |
| functions-modules-0-0 | after | 0.013922 | 0.000129 |
| functions-modules-0-1 | before | 0.013963 | 0.000081 |
| functions-modules-0-1 | after | 0.013670 | 0.000139 |
| functions-modules-1000-0 | before | 0.023570 | 0.000549 |
| functions-modules-1000-0 | after | 0.023013 | 0.000509 |
| functions-modules-1000-1 | before | 0.023087 | 0.000364 |
| functions-modules-1000-1 | after | 0.022771 | 0.000243 |
| existing-fib | before | 0.014560 | 0.000493 |
| existing-fib | after | 0.015114 | 0.000211 |
| existing-loop | before | 0.015175 | 0.000427 |
| existing-loop | after | 0.015481 | 0.000264 |
| existing-string | before | 0.015154 | 0.000254 |
| existing-string | after | 0.015489 | 0.000218 |
| higher-0-0 | before | 0.014256 | 0.000188 |
| higher-0-0 | after | 0.014144 | 0.000213 |
| higher-1-0 | before | 0.015308 | 0.000290 |
| higher-1-0 | after | 0.015256 | 0.000278 |
| classes-0 | before | 0.021518 | 0.000441 |
| classes-0 | after | 0.021426 | 0.000903 |
| higher-0-300 | before | 0.033603 | 0.000694 |
| higher-0-300 | after | 0.054131 | 0.001024 |
| higher-1-300 | before | 0.037404 | 0.000485 |
| higher-1-300 | after | 0.058311 | 0.000269 |
| classes-300 | before | 0.045159 | 0.000920 |
| classes-300 | after | 0.055209 | 0.000246 |
| depth-0-8 | before | 0.016540 | 0.000180 |
| depth-0-8 | after | 0.016262 | 0.000102 |
| depth-1-8 | before | 0.016754 | 0.000286 |
| depth-1-8 | after | 0.016904 | 0.000433 |
| f1-nofail-call | before | 0.015315 | 0.000353 |
| f1-nofail-call | after | 0.015311 | 0.000109 |
| f1-join-effects | before | 0.014974 | 0.000246 |
| f1-join-effects | after | 0.015021 | 0.000480 |
| control-16.3 | before | 0.014166 | 0.000381 |
| control-16.3 | after | 0.014035 | 0.000158 |
| interval-bind-64 | before | 0.014360 | 0.000476 |
| interval-bind-64 | after | 0.014531 | 0.000711 |
| interval-bind-256 | before | 0.014910 | 0.000349 |
| interval-bind-256 | after | 0.014937 | 0.000327 |
| interval-add-64 | before | 0.014453 | 0.000144 |
| interval-add-64 | after | 0.014263 | 0.000296 |
| interval-add-256 | before | 0.016465 | 0.000511 |
| interval-add-256 | after | 0.017113 | 0.000256 |
| interval-flow-64 | before | 0.015577 | 0.000572 |
| interval-flow-64 | after | 0.023613 | 0.001161 |
| interval-flow-256 | before | 0.019679 | 0.000662 |
| interval-flow-256 | after | 0.052005 | 0.000251 |
| interval-range-0 | before | 0.022535 | 0.000381 |
| interval-range-0 | after | 0.021998 | 0.000636 |
| interval-range-64 | before | 0.027269 | 0.000632 |
| interval-range-64 | after | 0.028417 | 0.000286 |
| interval-range-256 | before | 0.043543 | 0.001502 |
| interval-range-256 | after | 0.049161 | 0.000945 |
| interval-http-0 | before | 0.022814 | 0.000459 |
| interval-http-0 | after | 0.022707 | 0.000229 |
| interval-http-64 | before | 0.027115 | 0.000322 |
| interval-http-64 | after | 0.029522 | 0.000118 |
| interval-http-256 | before | 0.036479 | 0.000589 |
| interval-http-256 | after | 0.049538 | 0.000188 |
| interval-width-Integer8-64 | before | 0.015505 | 0.000543 |
| interval-width-Integer8-64 | after | 0.016906 | 0.000303 |
| interval-width-Integer8-256 | before | 0.019587 | 0.000432 |
| interval-width-Integer8-256 | after | 0.025683 | 0.000368 |
| interval-width-Integer16-64 | before | 0.015311 | 0.000517 |
| interval-width-Integer16-64 | after | 0.016841 | 0.000289 |
| interval-width-Integer16-256 | before | 0.019367 | 0.000242 |
| interval-width-Integer16-256 | after | 0.025469 | 0.000648 |
| interval-width-Integer32-64 | before | 0.015291 | 0.000254 |
| interval-width-Integer32-64 | after | 0.016826 | 0.000247 |
| interval-width-Integer32-256 | before | 0.019623 | 0.000508 |
| interval-width-Integer32-256 | after | 0.025707 | 0.000694 |
| interval-width-Integer64-64 | before | 0.015286 | 0.000209 |
| interval-width-Integer64-64 | after | 0.016714 | 0.000189 |
| interval-width-Integer64-256 | before | 0.019804 | 0.000253 |
| interval-width-Integer64-256 | after | 0.025308 | 0.000385 |
| interval-width-UnsignedInteger16-64 | before | 0.015271 | 0.000301 |
| interval-width-UnsignedInteger16-64 | after | 0.016692 | 0.000277 |
| interval-width-UnsignedInteger16-256 | before | 0.018802 | 0.000138 |
| interval-width-UnsignedInteger16-256 | after | 0.024436 | 0.000422 |
| interval-width-UnsignedInteger32-64 | before | 0.015451 | 0.000438 |
| interval-width-UnsignedInteger32-64 | after | 0.016461 | 0.000456 |
| interval-width-UnsignedInteger32-256 | before | 0.019232 | 0.000303 |
| interval-width-UnsignedInteger32-256 | after | 0.024585 | 0.000246 |
| interval-width-UnsignedInteger64-64 | before | 0.015300 | 0.000385 |
| interval-width-UnsignedInteger64-64 | after | 0.016538 | 0.000381 |
| interval-width-UnsignedInteger64-256 | before | 0.018954 | 0.000713 |
| interval-width-UnsignedInteger64-256 | after | 0.024070 | 0.000465 |
| property-seven-24-20-1000-all-ok | before | 0.043846 | 0.000413 |
| property-seven-24-20-1000-all-ok | after | 0.044562 | 0.000336 |
| property-seven-24-20-1000-always-error | before | 0.043261 | 0.001203 |
| property-seven-24-20-1000-always-error | after | 0.042944 | 0.000334 |
| property-distinct-24-20-1000-all-ok | before | 0.043337 | 0.000393 |
| property-distinct-24-20-1000-all-ok | after | 0.043056 | 0.000654 |
| property-distinct-24-20-1000-always-error | before | 0.042436 | 0.000803 |
| property-distinct-24-20-1000-always-error | after | 0.042268 | 0.000420 |
| property-zero-24-20-1000-all-ok | before | 0.044009 | 0.000334 |
| property-zero-24-20-1000-all-ok | after | 0.043874 | 0.001168 |
| property-zero-24-20-1000-always-error | before | 0.042510 | 0.001022 |
| property-zero-24-20-1000-always-error | after | 0.042696 | 0.000175 |
| property-max-24-20-1000-all-ok | before | 0.043924 | 0.000291 |
| property-max-24-20-1000-all-ok | after | 0.044148 | 0.000550 |
| property-max-24-20-1000-always-error | before | 0.042851 | 0.000682 |
| property-max-24-20-1000-always-error | after | 0.042839 | 0.000516 |
| order-string-candidates | before | 0.042751 | 0.000496 |
| order-string-candidates | after | 0.041970 | 0.000475 |
| order-string-all-ok | before | 0.042817 | 0.001013 |
| order-string-all-ok | after | 0.042882 | 0.000643 |
| order-string-always-error | before | 0.042039 | 0.000836 |
| order-string-always-error | after | 0.042744 | 0.000680 |
| order-map-candidates | before | 0.042452 | 0.000227 |
| order-map-candidates | after | 0.042769 | 0.000629 |
| order-map-all-ok | before | 0.042735 | 0.000791 |
| order-map-all-ok | after | 0.042926 | 0.000275 |
| order-map-always-error | before | 0.042628 | 0.000911 |
| order-map-always-error | after | 0.043225 | 0.000924 |
| order-record-candidates | before | 0.042831 | 0.000394 |
| order-record-candidates | after | 0.042968 | 0.000411 |
| order-record-all-ok | before | 0.043399 | 0.000505 |
| order-record-all-ok | after | 0.044098 | 0.000518 |
| order-record-always-error | before | 0.043727 | 0.001294 |
| order-record-always-error | after | 0.044057 | 0.000615 |
| build-string-builder-8-0 | before | 0.017171 | 0.000079 |
| build-string-builder-8-0 | after | 0.017131 | 0.000609 |
| build-string-builder-all-8-0 | before | 0.017310 | 0.000322 |
| build-string-builder-all-8-0 | after | 0.017322 | 0.000452 |
| build-string-concatenate-8-0 | before | 0.017185 | 0.000146 |
| build-string-concatenate-8-0 | after | 0.017194 | 0.000202 |
| build-string-join-8-0 | before | 0.017090 | 0.000492 |
| build-string-join-8-0 | after | 0.017379 | 0.000327 |
| build-list-builder-8-0 | before | 0.017334 | 0.000381 |
| build-list-builder-8-0 | after | 0.017331 | 0.000532 |
| build-list-builder-all-8-0 | before | 0.017121 | 0.000320 |
| build-list-builder-all-8-0 | after | 0.017198 | 0.000147 |
| build-list-concatenate-8-0 | before | 0.017556 | 0.000260 |
| build-list-concatenate-8-0 | after | 0.017441 | 0.000220 |
| build-list-fold-8-0 | before | 0.017539 | 0.000656 |
| build-list-fold-8-0 | after | 0.017266 | 0.000197 |
| build-bytes-builder-8-0 | before | 0.017532 | 0.000267 |
| build-bytes-builder-8-0 | after | 0.017092 | 0.000301 |
| build-bytes-builder-all-8-0 | before | 0.017630 | 0.000306 |
| build-bytes-builder-all-8-0 | after | 0.017494 | 0.000223 |
| build-bytes-concatenate-8-0 | before | 0.017860 | 0.000670 |
| build-bytes-concatenate-8-0 | after | 0.017961 | 0.000229 |
| patterns-integer-100 | before | 0.015078 | 0.000391 |
| patterns-integer-100 | after | 0.015285 | 0.000112 |
| codegen-let-100 | before | 0.018578 | 0.000337 |
| codegen-let-100 | after | 0.018258 | 0.000064 |
| bridge-shared-8 | before | 0.004654 | 0.000154 |
| bridge-shared-8 | after | 0.004537 | 0.000355 |
| external-tests-normal-1 | before | 0.019020 | 0.000238 |
| external-tests-normal-1 | after | 0.018926 | 0.000381 |
| runtime-fib-short | before | 0.019508 | 0.000513 |
| runtime-fib-short | after | 0.019417 | 0.000306 |
| runtime-loop-short | before | 0.025364 | 0.000119 |
| runtime-loop-short | after | 0.025368 | 0.000533 |
| runtime-list-short | before | 0.030944 | 0.000736 |
| runtime-list-short | after | 0.031450 | 0.000405 |
| runtime-tree-short | before | 0.019763 | 0.000184 |
| runtime-tree-short | after | 0.020094 | 0.000314 |
| runtime-eval-short | before | 0.023558 | 0.000328 |
| runtime-eval-short | after | 0.024496 | 0.000204 |
| runtime-string-short | before | 0.017959 | 0.000358 |
| runtime-string-short | after | 0.018562 | 0.000244 |
| runtime-println-short | before | 0.018496 | 0.000072 |
| runtime-println-short | after | 0.018968 | 0.000830 |
| runtime-lines-short | before | 0.019946 | 0.000173 |
| runtime-lines-short | after | 0.019758 | 0.000249 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.525e-05 | 1.25e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.459e-06 | 5.84e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.8709e-05 | 2.084e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.4167e-05 | 1.333e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 2.791e-06 | 3.33e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.6958e-05 | 1.708e-06 |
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
    "after": "5871f4c75d97095467d8206bb4dd4396d9b26716"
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
| functions-main-1000-0 | 判定不能 | None | 0.0023038999999998922 |
| functions-main-1000-1 | 判定不能 | None | 0.002282716600000079 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0030176875000000438 |
| functions-args-1000-1 | 判定不能 | None | 0.0030549834000000334 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 達成 | -0.0002927909999996814 | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002357004199999935 |
| functions-modules-1000-1 | 判定不能 | None | 0.002308679199999908 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.0021517750000001 |
| higher-0-300 | 退行の疑い | 0.020528000000000546 | 0.0033603374999998437 |
| higher-1-300 | 退行の疑い | 0.020906707999998275 | 0.0037404417000001192 |
| classes-300 | 退行の疑い | 0.010050250999999122 | 0.004515870799999888 |
| depth-0-8 | 判定不能 | None | 0.002 |
| depth-1-8 | 判定不能 | None | 0.002 |
| f1-nofail-call | 判定不能 | None | 0.002 |
| f1-join-effects | 判定不能 | None | 0.002 |
| control-16.3 | 判定不能 | None | 0.002 |
| interval-bind-64 | 判定不能 | None | 0.002 |
| interval-bind-256 | 判定不能 | None | 0.002 |
| interval-add-64 | 判定不能 | None | 0.002 |
| interval-add-256 | 判定不能 | None | 0.002 |
| interval-flow-64 | 退行の疑い | 0.008036374999999651 | 0.002 |
| interval-flow-256 | 退行の疑い | 0.032325875000005055 | 0.002 |
| interval-range-0 | 判定不能 | None | 0.0022535041999997675 |
| interval-range-64 | 達成 | 0.0011479580000006706 | 0.0027268792000000987 |
| interval-range-256 | 退行の疑い | 0.005618125000001584 | 0.004354270800000038 |
| interval-http-0 | 判定不能 | None | 0.0022813917000000573 |
| interval-http-64 | 達成 | 0.002406791000002073 | 0.0027115249999997816 |
| interval-http-256 | 退行の疑い | 0.013059416000000823 | 0.0036479041999999853 |
| interval-width-Integer8-64 | 達成 | 0.0014008329999981584 | 0.002 |
| interval-width-Integer8-256 | 退行の疑い | 0.00609612499999912 | 0.002 |
| interval-width-Integer16-64 | 達成 | 0.0015297499999995523 | 0.002 |
| interval-width-Integer16-256 | 退行の疑い | 0.0061019169999987355 | 0.002 |
| interval-width-Integer32-64 | 達成 | 0.0015354169999994838 | 0.002 |
| interval-width-Integer32-256 | 退行の疑い | 0.006084291000000519 | 0.002 |
| interval-width-Integer64-64 | 達成 | 0.0014282079999965447 | 0.002 |
| interval-width-Integer64-256 | 退行の疑い | 0.00550429100000116 | 0.002 |
| interval-width-UnsignedInteger16-64 | 達成 | 0.001420500000001823 | 0.002 |
| interval-width-UnsignedInteger16-256 | 退行の疑い | 0.005633708999997822 | 0.002 |
| interval-width-UnsignedInteger32-64 | 達成 | 0.0010097500000014747 | 0.002 |
| interval-width-UnsignedInteger32-256 | 退行の疑い | 0.005352750000000128 | 0.002 |
| interval-width-UnsignedInteger64-64 | 達成 | 0.001238042000000661 | 0.002 |
| interval-width-UnsignedInteger64-256 | 退行の疑い | 0.0051152499999993495 | 0.002 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004384625000000142 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004326083299999795 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.004333691699999776 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004243637499999409 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004400929200000548 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004251033300000273 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004392449999999571 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004285066700000328 |
| order-string-candidates | 判定不能 | None | 0.0042750541000003755 |
| order-string-all-ok | 判定不能 | None | 0.004281662500000039 |
| order-string-always-error | 判定不能 | None | 0.0042039459000001505 |
| order-map-candidates | 判定不能 | None | 0.0042452042000000745 |
| order-map-all-ok | 判定不能 | None | 0.004273512500000009 |
| order-map-always-error | 判定不能 | None | 0.004262833300000324 |
| order-record-candidates | 判定不能 | None | 0.004283112499999931 |
| order-record-all-ok | 判定不能 | None | 0.004339895799999738 |
| order-record-always-error | 判定不能 | None | 0.004372704200000044 |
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
| runtime-loop-short | 判定不能 | None | 0.0025363708000000432 |
| runtime-list-short | 判定不能 | None | 0.0030943790999998556 |
| runtime-tree-short | 判定不能 | None | 0.002 |
| runtime-eval-short | 達成 | 0.0009382920000007289 | 0.0023557875000001617 |
| runtime-string-short | 達成 | 0.0006032499999975016 | 0.002 |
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
    "verify": 1.3858092499999999,
    "cli": 5.601596417000007,
    "warmup": 0.6382157510000077,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.6164383749999995,
    "cli": 13.777035250000004,
    "warmup": 1.7044055420000053,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.490392291,
    "cli": 10.284471081000007,
    "warmup": 1.4745049150000042,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.3923377920000002,
    "cli": 3.7824610819999904,
    "warmup": 0.3855053300000293,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.10953266699999986,
    "cli": 0.29384545899999637,
    "warmup": 0.031817708000005496,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03880700000000026,
    "cli": 0.35313579199999623,
    "warmup": 0.037388040999999816,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010325665999999956,
    "cli": 0.2089922919999978,
    "warmup": 0.008830125000002909,
    "probe_warmup": 0.00851045799999639,
    "rss": 0,
    "stages": 0.039813748000007365,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04299379200000075,
    "cli": 0.36089970799999804,
    "warmup": 0.03762116699999751,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.19426629399999484
  },
  "runtime": {
    "verify": 0.36750366700000114,
    "cli": 3.135492125000013,
    "warmup": 0.3539020010000087,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
