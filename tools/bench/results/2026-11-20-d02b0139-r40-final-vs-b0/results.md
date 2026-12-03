# 版どうしの性能比較

候補: `d02b013967d33f047e1fdf47d18fb071a9ef9bad`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.013654 | 0.000371 |
| functions-main-0-0 | after | 0.009373 | 0.000476 |
| functions-main-0-1 | before | 0.013853 | 0.000369 |
| functions-main-0-1 | after | 0.009405 | 0.000245 |
| functions-main-64-0 | before | 0.014148 | 0.000213 |
| functions-main-64-0 | after | 0.009521 | 0.000256 |
| functions-main-256-0 | before | 0.015634 | 0.000204 |
| functions-main-256-0 | after | 0.011359 | 0.000376 |
| functions-main-1000-0 | before | 0.022036 | 0.000336 |
| functions-main-1000-0 | after | 0.017851 | 0.000559 |
| functions-main-1000-1 | before | 0.022308 | 0.000433 |
| functions-main-1000-1 | after | 0.017602 | 0.000266 |
| functions-args-0-0 | before | 0.014280 | 0.000220 |
| functions-args-0-0 | after | 0.009644 | 0.000526 |
| functions-args-0-1 | before | 0.013656 | 0.000312 |
| functions-args-0-1 | after | 0.009427 | 0.000321 |
| functions-args-1000-0 | before | 0.028970 | 0.000449 |
| functions-args-1000-0 | after | 0.025824 | 0.000886 |
| functions-args-1000-1 | before | 0.029218 | 0.000832 |
| functions-args-1000-1 | after | 0.026545 | 0.000313 |
| functions-modules-0-0 | before | 0.014219 | 0.000516 |
| functions-modules-0-0 | after | 0.009516 | 0.000447 |
| functions-modules-0-1 | before | 0.013946 | 0.000243 |
| functions-modules-0-1 | after | 0.009675 | 0.000374 |
| functions-modules-1000-0 | before | 0.022155 | 0.000472 |
| functions-modules-1000-0 | after | 0.018814 | 0.000330 |
| functions-modules-1000-1 | before | 0.022489 | 0.000464 |
| functions-modules-1000-1 | after | 0.018669 | 0.000385 |
| existing-fib | before | 0.014653 | 0.000194 |
| existing-fib | after | 0.011235 | 0.000277 |
| existing-loop | before | 0.014616 | 0.000200 |
| existing-loop | after | 0.011308 | 0.000228 |
| existing-string | before | 0.014739 | 0.000298 |
| existing-string | after | 0.011598 | 0.000258 |
| higher-0-0 | before | 0.014117 | 0.000501 |
| higher-0-0 | after | 0.009837 | 0.000633 |
| higher-1-0 | before | 0.015087 | 0.000177 |
| higher-1-0 | after | 0.009547 | 0.000189 |
| classes-0 | before | 0.021380 | 0.000588 |
| classes-0 | after | 0.012390 | 0.000066 |
| higher-0-300 | before | 0.031328 | 0.000542 |
| higher-0-300 | after | 0.031118 | 0.000689 |
| higher-1-300 | before | 0.033865 | 0.001399 |
| higher-1-300 | after | 0.032969 | 0.000564 |
| classes-300 | before | 0.043222 | 0.000919 |
| classes-300 | after | 0.040660 | 0.000678 |
| depth-0-8 | before | 0.015799 | 0.000563 |
| depth-0-8 | after | 0.010824 | 0.000291 |
| depth-1-8 | before | 0.016184 | 0.000385 |
| depth-1-8 | after | 0.011291 | 0.000411 |
| f1-nofail-call | before | 0.015257 | 0.000321 |
| f1-nofail-call | after | 0.010263 | 0.000162 |
| f1-join-effects | before | 0.015588 | 0.000050 |
| f1-join-effects | after | 0.009923 | 0.000154 |
| control-16.3 | before | 0.014530 | 0.000462 |
| control-16.3 | after | 0.009893 | 0.000243 |
| interval-bind-64 | before | 0.014811 | 0.000421 |
| interval-bind-64 | after | 0.010050 | 0.000115 |
| interval-bind-256 | before | 0.015262 | 0.000685 |
| interval-bind-256 | after | 0.010822 | 0.000193 |
| interval-add-64 | before | 0.014606 | 0.000538 |
| interval-add-64 | after | 0.010533 | 0.000314 |
| interval-add-256 | before | 0.016528 | 0.000346 |
| interval-add-256 | after | 0.012443 | 0.000556 |
| interval-flow-64 | before | 0.015572 | 0.000478 |
| interval-flow-64 | after | 0.011627 | 0.000289 |
| interval-flow-256 | before | 0.018507 | 0.000359 |
| interval-flow-256 | after | 0.016724 | 0.000403 |
| interval-range-0 | before | 0.022041 | 0.000385 |
| interval-range-0 | after | 0.013040 | 0.000470 |
| interval-range-64 | before | 0.027002 | 0.000386 |
| interval-range-64 | after | 0.026999 | 0.000610 |
| interval-range-256 | before | 0.041176 | 0.000596 |
| interval-range-256 | after | 0.069240 | 0.001176 |
| interval-http-0 | before | 0.022437 | 0.000411 |
| interval-http-0 | after | 0.013393 | 0.000381 |
| interval-http-64 | before | 0.026134 | 0.000423 |
| interval-http-64 | after | 0.018230 | 0.001049 |
| interval-http-256 | before | 0.034265 | 0.000709 |
| interval-http-256 | after | 0.029451 | 0.000250 |
| interval-width-Integer8-64 | before | 0.015120 | 0.000175 |
| interval-width-Integer8-64 | after | 0.011641 | 0.000217 |
| interval-width-Integer8-256 | before | 0.018251 | 0.000576 |
| interval-width-Integer8-256 | after | 0.016727 | 0.000384 |
| interval-width-Integer16-64 | before | 0.015128 | 0.000257 |
| interval-width-Integer16-64 | after | 0.011599 | 0.000165 |
| interval-width-Integer16-256 | before | 0.018292 | 0.000195 |
| interval-width-Integer16-256 | after | 0.016789 | 0.000676 |
| interval-width-Integer32-64 | before | 0.014972 | 0.000283 |
| interval-width-Integer32-64 | after | 0.010989 | 0.000219 |
| interval-width-Integer32-256 | before | 0.018175 | 0.000500 |
| interval-width-Integer32-256 | after | 0.016437 | 0.000614 |
| interval-width-Integer64-64 | before | 0.015553 | 0.000304 |
| interval-width-Integer64-64 | after | 0.011503 | 0.000312 |
| interval-width-Integer64-256 | before | 0.018277 | 0.000711 |
| interval-width-Integer64-256 | after | 0.016992 | 0.000887 |
| interval-width-UnsignedInteger16-64 | before | 0.014983 | 0.000233 |
| interval-width-UnsignedInteger16-64 | after | 0.010950 | 0.000257 |
| interval-width-UnsignedInteger16-256 | before | 0.018155 | 0.000396 |
| interval-width-UnsignedInteger16-256 | after | 0.016342 | 0.000284 |
| interval-width-UnsignedInteger32-64 | before | 0.015006 | 0.000716 |
| interval-width-UnsignedInteger32-64 | after | 0.011024 | 0.000162 |
| interval-width-UnsignedInteger32-256 | before | 0.017902 | 0.000477 |
| interval-width-UnsignedInteger32-256 | after | 0.016069 | 0.000162 |
| interval-width-UnsignedInteger64-64 | before | 0.015326 | 0.000421 |
| interval-width-UnsignedInteger64-64 | after | 0.011259 | 0.000354 |
| interval-width-UnsignedInteger64-256 | before | 0.017930 | 0.000554 |
| interval-width-UnsignedInteger64-256 | after | 0.016256 | 0.000436 |
| property-seven-24-20-1000-all-ok | before | 0.043048 | 0.000592 |
| property-seven-24-20-1000-all-ok | after | 0.026154 | 0.000757 |
| property-seven-24-20-1000-always-error | before | 0.041961 | 0.000654 |
| property-seven-24-20-1000-always-error | after | 0.025527 | 0.000792 |
| property-distinct-24-20-1000-all-ok | before | 0.042721 | 0.001142 |
| property-distinct-24-20-1000-all-ok | after | 0.026138 | 0.000399 |
| property-distinct-24-20-1000-always-error | before | 0.041249 | 0.000637 |
| property-distinct-24-20-1000-always-error | after | 0.025740 | 0.000539 |
| property-zero-24-20-1000-all-ok | before | 0.042388 | 0.001281 |
| property-zero-24-20-1000-all-ok | after | 0.026212 | 0.000804 |
| property-zero-24-20-1000-always-error | before | 0.042168 | 0.000531 |
| property-zero-24-20-1000-always-error | after | 0.025937 | 0.000711 |
| property-max-24-20-1000-all-ok | before | 0.042866 | 0.000502 |
| property-max-24-20-1000-all-ok | after | 0.027370 | 0.000537 |
| property-max-24-20-1000-always-error | before | 0.042083 | 0.000498 |
| property-max-24-20-1000-always-error | after | 0.025926 | 0.000169 |
| order-string-candidates | before | 0.040596 | 0.001138 |
| order-string-candidates | after | 0.023321 | 0.000674 |
| order-string-all-ok | before | 0.040962 | 0.000915 |
| order-string-all-ok | after | 0.025293 | 0.000602 |
| order-string-always-error | before | 0.040269 | 0.000795 |
| order-string-always-error | after | 0.024428 | 0.000388 |
| order-map-candidates | before | 0.041402 | 0.000967 |
| order-map-candidates | after | 0.023145 | 0.000533 |
| order-map-all-ok | before | 0.041935 | 0.000926 |
| order-map-all-ok | after | 0.025669 | 0.000436 |
| order-map-always-error | before | 0.041479 | 0.001042 |
| order-map-always-error | after | 0.026370 | 0.000684 |
| order-record-candidates | before | 0.041125 | 0.000410 |
| order-record-candidates | after | 0.020583 | 0.000718 |
| order-record-all-ok | before | 0.041820 | 0.000501 |
| order-record-all-ok | after | 0.022966 | 0.000193 |
| order-record-always-error | before | 0.040969 | 0.000598 |
| order-record-always-error | after | 0.022318 | 0.000259 |
| build-string-builder-8-0 | before | 0.016842 | 0.000460 |
| build-string-builder-8-0 | after | 0.010675 | 0.000448 |
| build-string-builder-all-8-0 | before | 0.016699 | 0.000224 |
| build-string-builder-all-8-0 | after | 0.010552 | 0.000395 |
| build-string-concatenate-8-0 | before | 0.016804 | 0.000611 |
| build-string-concatenate-8-0 | after | 0.010362 | 0.000143 |
| build-string-join-8-0 | before | 0.016947 | 0.000656 |
| build-string-join-8-0 | after | 0.010288 | 0.000292 |
| build-list-builder-8-0 | before | 0.016824 | 0.000549 |
| build-list-builder-8-0 | after | 0.010865 | 0.000237 |
| build-list-builder-all-8-0 | before | 0.017061 | 0.000397 |
| build-list-builder-all-8-0 | after | 0.010569 | 0.000259 |
| build-list-concatenate-8-0 | before | 0.016815 | 0.000430 |
| build-list-concatenate-8-0 | after | 0.011172 | 0.000390 |
| build-list-fold-8-0 | before | 0.017177 | 0.000491 |
| build-list-fold-8-0 | after | 0.011099 | 0.000323 |
| build-bytes-builder-8-0 | before | 0.017034 | 0.000659 |
| build-bytes-builder-8-0 | after | 0.010658 | 0.000359 |
| build-bytes-builder-all-8-0 | before | 0.016799 | 0.000318 |
| build-bytes-builder-all-8-0 | after | 0.010998 | 0.000414 |
| build-bytes-concatenate-8-0 | before | 0.017095 | 0.000335 |
| build-bytes-concatenate-8-0 | after | 0.011549 | 0.000323 |
| patterns-integer-100 | before | 0.015212 | 0.000492 |
| patterns-integer-100 | after | 0.010886 | 0.000360 |
| codegen-let-100 | before | 0.017681 | 0.000462 |
| codegen-let-100 | after | 0.011666 | 0.000165 |
| bridge-shared-8 | before | 0.004896 | 0.000685 |
| external-tests-normal-1 | before | 0.018556 | 0.000306 |
| external-tests-normal-1 | after | 0.012456 | 0.000330 |
| runtime-fib-short | before | 0.018662 | 0.000450 |
| runtime-fib-short | after | 0.014045 | 0.000183 |
| runtime-loop-short | before | 0.023922 | 0.000314 |
| runtime-loop-short | after | 0.019296 | 0.000127 |
| runtime-list-short | before | 0.029867 | 0.000346 |
| runtime-list-short | after | 0.031271 | 0.000148 |
| runtime-tree-short | before | 0.019184 | 0.000109 |
| runtime-tree-short | after | 0.014469 | 0.000276 |
| runtime-eval-short | before | 0.022685 | 0.000185 |
| runtime-eval-short | after | 0.018173 | 0.000595 |
| runtime-string-short | before | 0.017599 | 0.000383 |
| runtime-string-short | after | 0.012840 | 0.000428 |
| runtime-println-short | before | 0.018046 | 0.000477 |
| runtime-println-short | after | 0.013096 | 0.000490 |
| runtime-lines-short | before | 0.019314 | 0.000605 |
| runtime-lines-short | after | 0.012501 | 0.000229 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.1708e-05 | 1e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.167e-06 | 5.84e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.525e-05 | 7.9e-07 |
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
    "after": "d02b013967d33f047e1fdf47d18fb071a9ef9bad"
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
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite/target/bench/builds/d02b013967d33f047e1fdf47d18fb071a9ef9bad-default/build.log"
  }
}
```

## 目標

| 目標 | 判定 | 値 | 上限 |
|---|---|---:|---:|
| functions-main-0-0 | 達成 | -0.004280542000000054 | 0.002 |
| functions-main-0-1 | 達成 | -0.004448541999999556 | 0.002 |
| functions-main-64-0 | 達成 | -0.00462745800000075 | 0.002 |
| functions-main-256-0 | 達成 | -0.004274624999999865 | 0.002 |
| functions-main-1000-0 | 達成 | -0.004185125999999428 | 0.0022035791999999613 |
| functions-main-1000-1 | 達成 | -0.004705916999999893 | 0.002230812499999946 |
| functions-args-0-0 | 達成 | -0.004636000000000529 | 0.002 |
| functions-args-0-1 | 達成 | -0.004228042000001153 | 0.002 |
| functions-args-1000-0 | 達成 | -0.003146041000000821 | 0.00289702080000005 |
| functions-args-1000-1 | 達成 | -0.0026729580000015574 | 0.0029217833000000585 |
| functions-modules-0-0 | 達成 | -0.004703208999998765 | 0.002 |
| functions-modules-0-1 | 達成 | -0.004270625000000194 | 0.002 |
| functions-modules-1000-0 | 達成 | -0.0033405829999999526 | 0.002215466600000049 |
| functions-modules-1000-1 | 達成 | -0.003820624999999467 | 0.0022489291999999495 |
| existing-fib | 達成 | -0.003417375000001499 | 0.002 |
| existing-loop | 達成 | -0.003308209000000062 | 0.002 |
| existing-string | 達成 | -0.0031417079999993547 | 0.002 |
| higher-0-0 | 達成 | -0.004280125000001078 | 0.002 |
| higher-1-0 | 達成 | -0.005540584000000237 | 0.002 |
| classes-0 | 達成 | -0.008990625000002694 | 0.0021380416000001293 |
| higher-0-300 | 判定不能 | None | 0.003132795800000032 |
| higher-1-300 | 判定不能 | None | 0.003386495799999878 |
| classes-300 | 達成 | -0.0025622920000003546 | 0.004322224999999946 |
| depth-0-8 | 達成 | -0.004974834000000428 | 0.002 |
| depth-1-8 | 達成 | -0.00489287500000124 | 0.002 |
| f1-nofail-call | 達成 | -0.0049938750000002585 | 0.002 |
| f1-join-effects | 達成 | -0.005664958000000553 | 0.002 |
| control-16.3 | 達成 | -0.004637208000000115 | 0.002 |
| interval-bind-64 | 達成 | -0.004760834000000713 | 0.002 |
| interval-bind-256 | 達成 | -0.004439791999999443 | 0.002 |
| interval-add-64 | 達成 | -0.0040731670000013764 | 0.002 |
| interval-add-256 | 達成 | -0.004085873999997602 | 0.002 |
| interval-flow-64 | 達成 | -0.003945126000001409 | 0.002 |
| interval-flow-256 | 達成 | -0.0017821669999982248 | 0.002 |
| interval-range-0 | 達成 | -0.009000542000002554 | 0.002204062500000248 |
| interval-range-64 | 判定不能 | None | 0.0027001708000000237 |
| interval-range-256 | 退行の疑い | 0.028064084000000378 | 0.004117575000000074 |
| interval-http-0 | 達成 | -0.009043584000000493 | 0.0022436959000000202 |
| interval-http-64 | 達成 | -0.007903958000003541 | 0.00261339160000027 |
| interval-http-256 | 達成 | -0.0048148750000009954 | 0.0034265458000000137 |
| interval-width-Integer8-64 | 達成 | -0.0034791250000019147 | 0.002 |
| interval-width-Integer8-256 | 達成 | -0.0015243739999988293 | 0.002 |
| interval-width-Integer16-64 | 達成 | -0.003529125000000022 | 0.002 |
| interval-width-Integer16-256 | 達成 | -0.0015027499999966665 | 0.002 |
| interval-width-Integer32-64 | 達成 | -0.0039825000000028865 | 0.002 |
| interval-width-Integer32-256 | 達成 | -0.0017384579999983885 | 0.002 |
| interval-width-Integer64-64 | 達成 | -0.0040494160000008605 | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-64 | 達成 | -0.004032790999996649 | 0.002 |
| interval-width-UnsignedInteger16-256 | 達成 | -0.0018127919999990638 | 0.002 |
| interval-width-UnsignedInteger32-64 | 達成 | -0.00398270799999878 | 0.002 |
| interval-width-UnsignedInteger32-256 | 達成 | -0.0018330830000010678 | 0.002 |
| interval-width-UnsignedInteger64-64 | 達成 | -0.004067500000001445 | 0.002 |
| interval-width-UnsignedInteger64-256 | 達成 | -0.0016733750000028635 | 0.002 |
| property-seven-24-20-1000-all-ok | 達成 | -0.016894249999996447 | 0.004304812499999855 |
| property-seven-24-20-1000-always-error | 達成 | -0.01643341699999823 | 0.004196054199999822 |
| property-distinct-24-20-1000-all-ok | 達成 | -0.016582541999998313 | 0.0042720874999996996 |
| property-distinct-24-20-1000-always-error | 達成 | -0.015508582999999021 | 0.004124854199999817 |
| property-zero-24-20-1000-all-ok | 達成 | -0.01617629199999726 | 0.0042388041999998904 |
| property-zero-24-20-1000-always-error | 達成 | -0.016231208999997193 | 0.00421682919999995 |
| property-max-24-20-1000-all-ok | 達成 | -0.015495875999999242 | 0.004286629199999936 |
| property-max-24-20-1000-always-error | 達成 | -0.016157373999995173 | 0.004208333299999723 |
| order-string-candidates | 達成 | -0.017275250000000852 | 0.004059575000000137 |
| order-string-all-ok | 達成 | -0.01566987500000039 | 0.0040962499999999125 |
| order-string-always-error | 達成 | -0.01584141599999711 | 0.004026891599999871 |
| order-map-candidates | 達成 | -0.018257625999996918 | 0.004140233399999716 |
| order-map-all-ok | 達成 | -0.01626608399999796 | 0.004193462499999967 |
| order-map-always-error | 達成 | -0.015109292000001773 | 0.004147904200000241 |
| order-record-candidates | 達成 | -0.02054195800000258 | 0.004112454100000207 |
| order-record-all-ok | 達成 | -0.018854332999993062 | 0.004182029199999704 |
| order-record-always-error | 達成 | -0.018651333999997632 | 0.004096945899999582 |
| build-string-builder-8-0 | 達成 | -0.0061660410000001775 | 0.002 |
| build-string-builder-all-8-0 | 達成 | -0.006146624999999517 | 0.002 |
| build-string-concatenate-8-0 | 達成 | -0.006442042000003312 | 0.002 |
| build-string-join-8-0 | 達成 | -0.006658583999993084 | 0.002 |
| build-list-builder-8-0 | 達成 | -0.005959374999996214 | 0.002 |
| build-list-builder-all-8-0 | 達成 | -0.006492332999997075 | 0.002 |
| build-list-concatenate-8-0 | 達成 | -0.005642749999999808 | 0.002 |
| build-list-fold-8-0 | 達成 | -0.006077707999992299 | 0.002 |
| build-bytes-builder-8-0 | 達成 | -0.006376000000010151 | 0.002 |
| build-bytes-builder-all-8-0 | 達成 | -0.005800583999999276 | 0.002 |
| build-bytes-concatenate-8-0 | 達成 | -0.005545374000000436 | 0.002 |
| runtime-fib-short | 達成 | -0.004617750999990733 | 0.002 |
| runtime-loop-short | 達成 | -0.004626373999990108 | 0.0023922207999994786 |
| runtime-list-short | 達成 | 0.0014047079999954803 | 0.0029866709000003766 |
| runtime-tree-short | 達成 | -0.0047149580000009905 | 0.002 |
| runtime-eval-short | 達成 | -0.004512041999994665 | 0.0022684749999996256 |
| runtime-string-short | 達成 | -0.004758792000004064 | 0.002 |
| runtime-println-short | 達成 | -0.004950000000000898 | 0.002 |
| runtime-lines-short | 達成 | -0.006812666000001855 | 0.002 |
| patterns-integer-100 | 達成 | -0.004325582999989308 | 0.002 |
| codegen-let-100 | 達成 | -0.006015791999992359 | 0.002 |
| bridge-shared-8 | 判定不能 | None | None |
| external-tests-normal-1 | 達成 | -0.006099749999989967 | 0.002 |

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
    "verify": 0.8979302499999999,
    "cli": 4.740493707000004,
    "warmup": 0.5472794190000005,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 2.171386791,
    "cli": 11.345829583999997,
    "warmup": 1.381241375000009,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.142449875,
    "cli": 8.010393583999985,
    "warmup": 1.1371091689999844,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.3147623749999999,
    "cli": 3.0039134160000174,
    "warmup": 0.3079289159999945,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.07444258299999973,
    "cli": 0.24505670900000354,
    "warmup": 0.027377291999997055,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.030252166999999552,
    "cli": 0.28034133399999916,
    "warmup": 0.029536374999999282,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.005125749999999485,
    "cli": 0.10250587499999853,
    "warmup": 0.00455974999999853,
    "probe_warmup": 0.004594832999998744,
    "rss": 0,
    "stages": 0.019732832999991956,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.033708542000000286,
    "cli": 0.2891515410000025,
    "warmup": 0.030687415999999246,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.1559350399999957
  },
  "runtime": {
    "verify": 0.31148874999999965,
    "cli": 2.606003417000011,
    "warmup": 0.30874962499999015,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
