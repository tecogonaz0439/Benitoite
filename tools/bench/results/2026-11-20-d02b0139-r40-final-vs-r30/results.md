# 版どうしの性能比較

候補: `d02b013967d33f047e1fdf47d18fb071a9ef9bad`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009484 | 0.000321 |
| functions-main-0-0 | after | 0.010205 | 0.000247 |
| functions-main-0-1 | before | 0.009590 | 0.000179 |
| functions-main-0-1 | after | 0.010028 | 0.000246 |
| functions-main-64-0 | before | 0.010194 | 0.000300 |
| functions-main-64-0 | after | 0.010687 | 0.000283 |
| functions-main-256-0 | before | 0.011549 | 0.000390 |
| functions-main-256-0 | after | 0.012401 | 0.000410 |
| functions-main-1000-0 | before | 0.017215 | 0.000475 |
| functions-main-1000-0 | after | 0.018306 | 0.000416 |
| functions-main-1000-1 | before | 0.017727 | 0.000377 |
| functions-main-1000-1 | after | 0.018376 | 0.000543 |
| functions-args-0-0 | before | 0.009685 | 0.000137 |
| functions-args-0-0 | after | 0.009822 | 0.000470 |
| functions-args-0-1 | before | 0.009210 | 0.000262 |
| functions-args-0-1 | after | 0.009510 | 0.000252 |
| functions-args-1000-0 | before | 0.026120 | 0.000343 |
| functions-args-1000-0 | after | 0.027243 | 0.000521 |
| functions-args-1000-1 | before | 0.025525 | 0.000728 |
| functions-args-1000-1 | after | 0.026876 | 0.000688 |
| functions-modules-0-0 | before | 0.009430 | 0.000296 |
| functions-modules-0-0 | after | 0.009853 | 0.000563 |
| functions-modules-0-1 | before | 0.009891 | 0.000346 |
| functions-modules-0-1 | after | 0.010300 | 0.000426 |
| functions-modules-1000-0 | before | 0.017940 | 0.000439 |
| functions-modules-1000-0 | after | 0.018665 | 0.000616 |
| functions-modules-1000-1 | before | 0.018765 | 0.000402 |
| functions-modules-1000-1 | after | 0.019375 | 0.000355 |
| existing-fib | before | 0.011588 | 0.000269 |
| existing-fib | after | 0.012178 | 0.000204 |
| existing-loop | before | 0.011173 | 0.000333 |
| existing-loop | after | 0.011926 | 0.000528 |
| existing-string | before | 0.011301 | 0.000283 |
| existing-string | after | 0.012020 | 0.000277 |
| higher-0-0 | before | 0.009826 | 0.000225 |
| higher-0-0 | after | 0.010412 | 0.000342 |
| higher-1-0 | before | 0.009806 | 0.000339 |
| higher-1-0 | after | 0.010012 | 0.000295 |
| classes-0 | before | 0.012377 | 0.000239 |
| classes-0 | after | 0.012837 | 0.000217 |
| higher-0-300 | before | 0.031298 | 0.000407 |
| higher-0-300 | after | 0.031726 | 0.000644 |
| higher-1-300 | before | 0.033890 | 0.000695 |
| higher-1-300 | after | 0.034131 | 0.000540 |
| classes-300 | before | 0.040338 | 0.000630 |
| classes-300 | after | 0.041254 | 0.000964 |
| depth-0-8 | before | 0.010923 | 0.000337 |
| depth-0-8 | after | 0.011530 | 0.000285 |
| depth-1-8 | before | 0.011400 | 0.000456 |
| depth-1-8 | after | 0.011773 | 0.000431 |
| f1-nofail-call | before | 0.009472 | 0.000335 |
| f1-nofail-call | after | 0.010024 | 0.000263 |
| f1-join-effects | before | 0.009159 | 0.000196 |
| f1-join-effects | after | 0.009982 | 0.000357 |
| control-16.3 | before | 0.009757 | 0.000373 |
| control-16.3 | after | 0.010173 | 0.000121 |
| interval-bind-64 | before | 0.009502 | 0.000191 |
| interval-bind-64 | after | 0.009848 | 0.000273 |
| interval-bind-256 | before | 0.010068 | 0.000381 |
| interval-bind-256 | after | 0.010590 | 0.000480 |
| interval-add-64 | before | 0.009808 | 0.000610 |
| interval-add-64 | after | 0.010335 | 0.000640 |
| interval-add-256 | before | 0.012361 | 0.000256 |
| interval-add-256 | after | 0.012953 | 0.000338 |
| interval-flow-64 | before | 0.011297 | 0.000331 |
| interval-flow-64 | after | 0.011821 | 0.000541 |
| interval-flow-256 | before | 0.015642 | 0.000593 |
| interval-flow-256 | after | 0.016295 | 0.000385 |
| interval-range-0 | before | 0.012765 | 0.000200 |
| interval-range-0 | after | 0.013356 | 0.000268 |
| interval-range-64 | before | 0.019897 | 0.000594 |
| interval-range-64 | after | 0.027718 | 0.001252 |
| interval-range-256 | before | 0.041485 | 0.000513 |
| interval-range-256 | after | 0.068249 | 0.001663 |
| interval-http-0 | before | 0.012423 | 0.000300 |
| interval-http-0 | after | 0.013213 | 0.000362 |
| interval-http-64 | before | 0.019299 | 0.000723 |
| interval-http-64 | after | 0.018741 | 0.000475 |
| interval-http-256 | before | 0.034317 | 0.000579 |
| interval-http-256 | after | 0.030196 | 0.000702 |
| interval-width-Integer8-64 | before | 0.010846 | 0.000714 |
| interval-width-Integer8-64 | after | 0.011415 | 0.000496 |
| interval-width-Integer8-256 | before | 0.016167 | 0.000551 |
| interval-width-Integer8-256 | after | 0.016580 | 0.000583 |
| interval-width-Integer16-64 | before | 0.010701 | 0.000063 |
| interval-width-Integer16-64 | after | 0.011344 | 0.000267 |
| interval-width-Integer16-256 | before | 0.016638 | 0.000611 |
| interval-width-Integer16-256 | after | 0.016702 | 0.000613 |
| interval-width-Integer32-64 | before | 0.011218 | 0.000322 |
| interval-width-Integer32-64 | after | 0.011688 | 0.000223 |
| interval-width-Integer32-256 | before | 0.015953 | 0.000520 |
| interval-width-Integer32-256 | after | 0.016559 | 0.000417 |
| interval-width-Integer64-64 | before | 0.011074 | 0.000665 |
| interval-width-Integer64-64 | after | 0.011850 | 0.000514 |
| interval-width-Integer64-256 | before | 0.016666 | 0.000302 |
| interval-width-Integer64-256 | after | 0.017456 | 0.000521 |
| interval-width-UnsignedInteger16-64 | before | 0.010349 | 0.000143 |
| interval-width-UnsignedInteger16-64 | after | 0.011314 | 0.000573 |
| interval-width-UnsignedInteger16-256 | before | 0.015648 | 0.000423 |
| interval-width-UnsignedInteger16-256 | after | 0.016317 | 0.000460 |
| interval-width-UnsignedInteger32-64 | before | 0.011229 | 0.000212 |
| interval-width-UnsignedInteger32-64 | after | 0.011783 | 0.000225 |
| interval-width-UnsignedInteger32-256 | before | 0.016111 | 0.000245 |
| interval-width-UnsignedInteger32-256 | after | 0.016847 | 0.000172 |
| interval-width-UnsignedInteger64-64 | before | 0.011189 | 0.000308 |
| interval-width-UnsignedInteger64-64 | after | 0.011565 | 0.000270 |
| interval-width-UnsignedInteger64-256 | before | 0.016398 | 0.002552 |
| interval-width-UnsignedInteger64-256 | after | 0.016690 | 0.000510 |
| property-seven-24-20-1000-all-ok | before | 0.026765 | 0.000409 |
| property-seven-24-20-1000-all-ok | after | 0.027670 | 0.000591 |
| property-seven-24-20-1000-always-error | before | 0.024872 | 0.000261 |
| property-seven-24-20-1000-always-error | after | 0.025994 | 0.000413 |
| property-distinct-24-20-1000-all-ok | before | 0.025612 | 0.000563 |
| property-distinct-24-20-1000-all-ok | after | 0.026698 | 0.000693 |
| property-distinct-24-20-1000-always-error | before | 0.024781 | 0.000699 |
| property-distinct-24-20-1000-always-error | after | 0.025628 | 0.000509 |
| property-zero-24-20-1000-all-ok | before | 0.026201 | 0.000821 |
| property-zero-24-20-1000-all-ok | after | 0.027323 | 0.000648 |
| property-zero-24-20-1000-always-error | before | 0.024769 | 0.000515 |
| property-zero-24-20-1000-always-error | after | 0.025334 | 0.000611 |
| property-max-24-20-1000-all-ok | before | 0.026654 | 0.000771 |
| property-max-24-20-1000-all-ok | after | 0.027394 | 0.000720 |
| property-max-24-20-1000-always-error | before | 0.024585 | 0.001235 |
| property-max-24-20-1000-always-error | after | 0.026011 | 0.000853 |
| order-string-candidates | before | 0.021771 | 0.000228 |
| order-string-candidates | after | 0.023591 | 0.000704 |
| order-string-all-ok | before | 0.024704 | 0.000635 |
| order-string-all-ok | after | 0.025785 | 0.000698 |
| order-string-always-error | before | 0.024384 | 0.001099 |
| order-string-always-error | after | 0.025573 | 0.000567 |
| order-map-candidates | before | 0.022012 | 0.000639 |
| order-map-candidates | after | 0.024479 | 0.000906 |
| order-map-all-ok | before | 0.025263 | 0.000761 |
| order-map-all-ok | after | 0.026386 | 0.000969 |
| order-map-always-error | before | 0.025472 | 0.000568 |
| order-map-always-error | after | 0.026905 | 0.000599 |
| order-record-candidates | before | 0.019495 | 0.000738 |
| order-record-candidates | after | 0.021286 | 0.000576 |
| order-record-all-ok | before | 0.022706 | 0.000280 |
| order-record-all-ok | after | 0.023959 | 0.000648 |
| order-record-always-error | before | 0.022464 | 0.000410 |
| order-record-always-error | after | 0.023553 | 0.000437 |
| build-string-builder-8-0 | before | 0.010273 | 0.000371 |
| build-string-builder-8-0 | after | 0.010832 | 0.000199 |
| build-string-builder-all-8-0 | before | 0.010739 | 0.000278 |
| build-string-builder-all-8-0 | after | 0.011489 | 0.000247 |
| build-string-concatenate-8-0 | before | 0.010563 | 0.000554 |
| build-string-concatenate-8-0 | after | 0.011531 | 0.000407 |
| build-string-join-8-0 | before | 0.010265 | 0.000421 |
| build-string-join-8-0 | after | 0.010497 | 0.000184 |
| build-list-builder-8-0 | before | 0.010614 | 0.000312 |
| build-list-builder-8-0 | after | 0.011434 | 0.000413 |
| build-list-builder-all-8-0 | before | 0.010582 | 0.000400 |
| build-list-builder-all-8-0 | after | 0.011262 | 0.000528 |
| build-list-concatenate-8-0 | before | 0.010733 | 0.000360 |
| build-list-concatenate-8-0 | after | 0.011952 | 0.000299 |
| build-list-fold-8-0 | before | 0.011467 | 0.000515 |
| build-list-fold-8-0 | after | 0.012115 | 0.000471 |
| build-bytes-builder-8-0 | before | 0.010719 | 0.000327 |
| build-bytes-builder-8-0 | after | 0.010996 | 0.000349 |
| build-bytes-builder-all-8-0 | before | 0.010749 | 0.000398 |
| build-bytes-builder-all-8-0 | after | 0.011258 | 0.000400 |
| build-bytes-concatenate-8-0 | before | 0.011292 | 0.000431 |
| build-bytes-concatenate-8-0 | after | 0.011696 | 0.000537 |
| patterns-integer-100 | before | 0.010915 | 0.000331 |
| patterns-integer-100 | after | 0.011507 | 0.000239 |
| codegen-let-100 | before | 0.012081 | 0.000121 |
| codegen-let-100 | after | 0.012445 | 0.000204 |
| external-tests-normal-1 | before | 0.013056 | 0.000137 |
| external-tests-normal-1 | after | 0.013270 | 0.000146 |
| runtime-fib-short | before | 0.014591 | 0.000214 |
| runtime-fib-short | after | 0.014932 | 0.000181 |
| runtime-loop-short | before | 0.019683 | 0.000441 |
| runtime-loop-short | after | 0.019932 | 0.000380 |
| runtime-list-short | before | 0.027929 | 0.000448 |
| runtime-list-short | after | 0.032675 | 0.000192 |
| runtime-tree-short | before | 0.014326 | 0.000477 |
| runtime-tree-short | after | 0.014766 | 0.000534 |
| runtime-eval-short | before | 0.019201 | 0.000819 |
| runtime-eval-short | after | 0.018608 | 0.000320 |
| runtime-string-short | before | 0.013026 | 0.000812 |
| runtime-string-short | after | 0.013667 | 0.000372 |
| runtime-println-short | before | 0.012726 | 0.000372 |
| runtime-println-short | after | 0.013662 | 0.000440 |
| runtime-lines-short | before | 0.012491 | 0.000770 |
| runtime-lines-short | after | 0.013237 | 0.000538 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| runtime_compilations | count | external-tests-normal-1 | before | 5 | 1 | 0 |
| component_keys | count | external-tests-normal-1 | before | 5 | 1 | 0 |
| runtime_compilations | count | external-tests-normal-1 | after | 5 | 1 | 0 |
| component_keys | count | external-tests-normal-1 | after | 5 | 1 | 0 |

## 比較状態と機能

```json
{
  "commits": {
    "before": "922bfdd7b74d2c272055c44b7dbdd1f0f2c4b6d0",
    "after": "d02b013967d33f047e1fdf47d18fb071a9ef9bad"
  },
  "features": {
    "before": {
      "shrink_steps": true,
      "builders": true,
      "timing_probe": false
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
      "state": "before",
      "reason": "missing features: timing_probe"
    },
    {
      "case": "bridge-shared-8",
      "state": "after",
      "reason": "missing features: timing_probe"
    }
  ],
  "unavailable_probes": {
    "before": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite/target/bench/builds/922bfdd7b74d2c272055c44b7dbdd1f0f2c4b6d0-default/build.log",
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite/target/bench/builds/d02b013967d33f047e1fdf47d18fb071a9ef9bad-default/build.log"
  }
}
```

## 目標

| 目標 | 判定 | 値 | 上限 |
|---|---|---:|---:|
| functions-main-0-0 | 達成 | 0.0007206669999959558 | 0.002 |
| functions-main-0-1 | 達成 | 0.0004381250000022874 | 0.002 |
| functions-main-64-0 | 判定不能 | None | 0.002 |
| functions-main-256-0 | 達成 | 0.0008521250000086411 | 0.002 |
| functions-main-1000-0 | 達成 | 0.00109091699998487 | 0.002 |
| functions-main-1000-1 | 判定不能 | None | 0.002 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 達成 | 0.0011230000000068685 | 0.0026119624999992653 |
| functions-args-1000-1 | 判定不能 | None | 0.0025525040999994533 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002 |
| functions-modules-1000-1 | 判定不能 | None | 0.002 |
| existing-fib | 達成 | 0.0005891669999869009 | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 達成 | 0.0007189169999861633 | 0.002 |
| higher-0-0 | 達成 | 0.0005865419999935284 | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 達成 | 0.0004594999999767424 | 0.002 |
| higher-0-300 | 判定不能 | None | 0.0031297791000000075 |
| higher-1-300 | 判定不能 | None | 0.00338899590000068 |
| classes-300 | 判定不能 | None | 0.004033800000000554 |
| depth-0-8 | 判定不能 | None | 0.002 |
| depth-1-8 | 判定不能 | None | 0.002 |
| f1-nofail-call | 判定不能 | None | 0.002 |
| f1-join-effects | 達成 | 0.0008231250000108048 | 0.002 |
| control-16.3 | 判定不能 | None | 0.002 |
| interval-bind-64 | 判定不能 | None | 0.002 |
| interval-bind-256 | 判定不能 | None | 0.002 |
| interval-add-64 | 判定不能 | None | 0.002 |
| interval-add-256 | 判定不能 | None | 0.002 |
| interval-flow-64 | 判定不能 | None | 0.002 |
| interval-flow-256 | 判定不能 | None | 0.002 |
| interval-range-0 | 達成 | 0.0005906249999867441 | 0.002 |
| interval-range-64 | 退行の疑い | 0.007820459000001279 | 0.002 |
| interval-range-256 | 退行の疑い | 0.026763582999990376 | 0.004148500000000866 |
| interval-http-0 | 達成 | 0.0007897079999992229 | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 達成 | -0.0041207079999878715 | 0.0034316999999987278 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002 |
| interval-width-Integer16-64 | 達成 | 0.00064270800000088 | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.002 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.002 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-64 | 達成 | 0.0009647500000227183 | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-64 | 達成 | 0.0005541659999863668 | 0.002 |
| interval-width-UnsignedInteger32-256 | 達成 | 0.000736750000001507 | 0.002 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.002676516699999354 |
| property-seven-24-20-1000-always-error | 達成 | 0.0011219579999988127 | 0.002487212500000169 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.002561179199999231 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0024780625000005332 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.0026200583999994365 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.0024769292000001997 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.002665437499999257 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.002458450000000312 |
| order-string-candidates | 達成 | 0.00182049899999015 | 0.002177066699999841 |
| order-string-all-ok | 判定不能 | None | 0.0024704458999991632 |
| order-string-always-error | 判定不能 | None | 0.0024383708000002002 |
| order-map-candidates | 退行の疑い | 0.002467167000006043 | 0.002201212500000338 |
| order-map-all-ok | 判定不能 | None | 0.002526291700000627 |
| order-map-always-error | 達成 | 0.001433333999983688 | 0.0025471500000008975 |
| order-record-candidates | 達成 | 0.001791332999999895 | 0.002 |
| order-record-all-ok | 達成 | 0.0012527920000025006 | 0.0022706124999999134 |
| order-record-always-error | 達成 | 0.001089041999989604 | 0.0022464333000002056 |
| build-string-builder-8-0 | 判定不能 | None | 0.002 |
| build-string-builder-all-8-0 | 達成 | 0.0007502070000100503 | 0.002 |
| build-string-concatenate-8-0 | 達成 | 0.0009678320000006124 | 0.002 |
| build-string-join-8-0 | 判定不能 | None | 0.002 |
| build-list-builder-8-0 | 達成 | 0.0008202499999896418 | 0.002 |
| build-list-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-list-concatenate-8-0 | 達成 | 0.001218831999992176 | 0.002 |
| build-list-fold-8-0 | 判定不能 | None | 0.002 |
| build-bytes-builder-8-0 | 判定不能 | None | 0.002 |
| build-bytes-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-bytes-concatenate-8-0 | 判定不能 | None | 0.002 |
| runtime-fib-short | 判定不能 | None | 0.002 |
| runtime-loop-short | 判定不能 | None | 0.002 |
| runtime-list-short | 退行の疑い | 0.0047452920000097265 | 0.002792941699999574 |
| runtime-tree-short | 判定不能 | None | 0.002 |
| runtime-eval-short | 判定不能 | None | 0.002 |
| runtime-string-short | 判定不能 | None | 0.002 |
| runtime-println-short | 達成 | 0.0009357910000034053 | 0.002 |
| runtime-lines-short | 判定不能 | None | 0.002 |
| patterns-integer-100 | 達成 | 0.0005912910000063221 | 0.002 |
| codegen-let-100 | 達成 | 0.0003633740000026364 | 0.002 |
| bridge-shared-8 | 判定不能 | None | None |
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
    "verify": 0.49862591700001246,
    "cli": 4.121919709000011,
    "warmup": 0.49033928799997284,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 1.2610413749999907,
    "cli": 9.781518044999984,
    "warmup": 1.2422546600000288,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8693492499999991,
    "cli": 6.05897216599999,
    "warmup": 0.8536907879999518,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.2599577499999981,
    "cli": 2.3576137900000163,
    "warmup": 0.2410628349999797,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.04928479200000879,
    "cli": 0.20850058300000285,
    "warmup": 0.021892708000009975,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.024952499999997713,
    "cli": 0.22802741700000695,
    "warmup": 0.025747543000008477,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 9.541000011381584e-06,
    "cli": 4.042000000481494e-06,
    "warmup": 0,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.028992958000003455,
    "cli": 0.24008024999999122,
    "warmup": 0.026130124999994564,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.1321415820000169
  },
  "runtime": {
    "verify": 0.28866095799999414,
    "cli": 2.221696834000028,
    "warmup": 0.27864837700003875,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
