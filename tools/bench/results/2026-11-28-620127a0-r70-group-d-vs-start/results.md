# 版どうしの性能比較

候補: `620127a0c91e34c79b0c8d179ec1f33bbc48a8f5`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.010061 | 0.000648 |
| functions-main-0-0 | after | 0.010093 | 0.011231 |
| functions-main-0-1 | before | 0.009651 | 0.000184 |
| functions-main-0-1 | after | 0.009231 | 0.000273 |
| functions-main-64-0 | before | 0.009859 | 0.000233 |
| functions-main-64-0 | after | 0.009950 | 0.000230 |
| functions-main-256-0 | before | 0.011361 | 0.000241 |
| functions-main-256-0 | after | 0.011242 | 0.000271 |
| functions-main-1000-0 | before | 0.017689 | 0.000329 |
| functions-main-1000-0 | after | 0.017424 | 0.000580 |
| functions-main-1000-1 | before | 0.017268 | 0.000223 |
| functions-main-1000-1 | after | 0.017506 | 0.000272 |
| functions-args-0-0 | before | 0.009368 | 0.000131 |
| functions-args-0-0 | after | 0.009261 | 0.000271 |
| functions-args-0-1 | before | 0.009417 | 0.000288 |
| functions-args-0-1 | after | 0.009252 | 0.000231 |
| functions-args-1000-0 | before | 0.026118 | 0.000705 |
| functions-args-1000-0 | after | 0.025753 | 0.000591 |
| functions-args-1000-1 | before | 0.026112 | 0.000505 |
| functions-args-1000-1 | after | 0.025861 | 0.000567 |
| functions-modules-0-0 | before | 0.009374 | 0.000505 |
| functions-modules-0-0 | after | 0.009273 | 0.000222 |
| functions-modules-0-1 | before | 0.009382 | 0.000229 |
| functions-modules-0-1 | after | 0.009309 | 0.000231 |
| functions-modules-1000-0 | before | 0.018821 | 0.001090 |
| functions-modules-1000-0 | after | 0.019032 | 0.000482 |
| functions-modules-1000-1 | before | 0.018507 | 0.001032 |
| functions-modules-1000-1 | after | 0.020083 | 0.009537 |
| existing-fib | before | 0.011288 | 0.000185 |
| existing-fib | after | 0.011296 | 0.000571 |
| existing-loop | before | 0.011174 | 0.000248 |
| existing-loop | after | 0.011318 | 0.000267 |
| existing-string | before | 0.011097 | 0.000271 |
| existing-string | after | 0.011228 | 0.000292 |
| higher-0-0 | before | 0.009460 | 0.000216 |
| higher-0-0 | after | 0.009494 | 0.000213 |
| higher-1-0 | before | 0.009918 | 0.000319 |
| higher-1-0 | after | 0.009553 | 0.000144 |
| classes-0 | before | 0.012201 | 0.000158 |
| classes-0 | after | 0.012486 | 0.000756 |
| higher-0-300 | before | 0.029878 | 0.000257 |
| higher-0-300 | after | 0.029952 | 0.000755 |
| higher-1-300 | before | 0.032536 | 0.000787 |
| higher-1-300 | after | 0.033277 | 0.000814 |
| classes-300 | before | 0.038888 | 0.000403 |
| classes-300 | after | 0.039994 | 0.000891 |
| depth-0-8 | before | 0.010639 | 0.000183 |
| depth-0-8 | after | 0.010538 | 0.000189 |
| depth-1-8 | before | 0.010929 | 0.000262 |
| depth-1-8 | after | 0.011084 | 0.000305 |
| f1-nofail-call | before | 0.009517 | 0.000198 |
| f1-nofail-call | after | 0.009486 | 0.000215 |
| f1-join-effects | before | 0.009312 | 0.000188 |
| f1-join-effects | after | 0.009244 | 0.000234 |
| control-16.3 | before | 0.009513 | 0.000168 |
| control-16.3 | after | 0.009383 | 0.000187 |
| interval-bind-64 | before | 0.009590 | 0.000223 |
| interval-bind-64 | after | 0.009596 | 0.000219 |
| interval-bind-256 | before | 0.010205 | 0.000130 |
| interval-bind-256 | after | 0.010163 | 0.000230 |
| interval-add-64 | before | 0.009608 | 0.000276 |
| interval-add-64 | after | 0.009429 | 0.000079 |
| interval-add-256 | before | 0.012088 | 0.000373 |
| interval-add-256 | after | 0.011998 | 0.000206 |
| interval-flow-64 | before | 0.010973 | 0.000208 |
| interval-flow-64 | after | 0.010754 | 0.001040 |
| interval-flow-256 | before | 0.015622 | 0.000309 |
| interval-flow-256 | after | 0.015766 | 0.000182 |
| interval-range-0 | before | 0.012171 | 0.000500 |
| interval-range-0 | after | 0.012263 | 0.000472 |
| interval-range-64 | before | 0.025860 | 0.000303 |
| interval-range-64 | after | 0.026033 | 0.000960 |
| interval-range-256 | before | 0.067161 | 0.002409 |
| interval-range-256 | after | 0.071285 | 0.023097 |
| interval-http-0 | before | 0.012501 | 0.000237 |
| interval-http-0 | after | 0.012391 | 0.000245 |
| interval-http-64 | before | 0.017567 | 0.000213 |
| interval-http-64 | after | 0.017208 | 0.000275 |
| interval-http-256 | before | 0.029073 | 0.000671 |
| interval-http-256 | after | 0.029755 | 0.000298 |
| interval-width-Integer8-64 | before | 0.011148 | 0.000103 |
| interval-width-Integer8-64 | after | 0.010750 | 0.000209 |
| interval-width-Integer8-256 | before | 0.016394 | 0.000488 |
| interval-width-Integer8-256 | after | 0.016193 | 0.000357 |
| interval-width-Integer16-64 | before | 0.010731 | 0.000465 |
| interval-width-Integer16-64 | after | 0.010928 | 0.000240 |
| interval-width-Integer16-256 | before | 0.016452 | 0.000184 |
| interval-width-Integer16-256 | after | 0.016265 | 0.000541 |
| interval-width-Integer32-64 | before | 0.011166 | 0.000112 |
| interval-width-Integer32-64 | after | 0.011400 | 0.000298 |
| interval-width-Integer32-256 | before | 0.016373 | 0.000657 |
| interval-width-Integer32-256 | after | 0.016889 | 0.001065 |
| interval-width-Integer64-64 | before | 0.011015 | 0.003085 |
| interval-width-Integer64-64 | after | 0.011424 | 0.000458 |
| interval-width-Integer64-256 | before | 0.016390 | 0.002713 |
| interval-width-Integer64-256 | after | 0.016688 | 0.000920 |
| interval-width-UnsignedInteger16-64 | before | 0.010792 | 0.000225 |
| interval-width-UnsignedInteger16-64 | after | 0.010856 | 0.000385 |
| interval-width-UnsignedInteger16-256 | before | 0.015413 | 0.000426 |
| interval-width-UnsignedInteger16-256 | after | 0.015326 | 0.000181 |
| interval-width-UnsignedInteger32-64 | before | 0.010942 | 0.000127 |
| interval-width-UnsignedInteger32-64 | after | 0.010953 | 0.000157 |
| interval-width-UnsignedInteger32-256 | before | 0.015588 | 0.000366 |
| interval-width-UnsignedInteger32-256 | after | 0.015497 | 0.000510 |
| interval-width-UnsignedInteger64-64 | before | 0.010401 | 0.000529 |
| interval-width-UnsignedInteger64-64 | after | 0.010512 | 0.000206 |
| interval-width-UnsignedInteger64-256 | before | 0.015640 | 0.000433 |
| interval-width-UnsignedInteger64-256 | after | 0.015389 | 0.000322 |
| property-seven-24-20-1000-all-ok | before | 0.027003 | 0.000393 |
| property-seven-24-20-1000-all-ok | after | 0.026324 | 0.000385 |
| property-seven-24-20-1000-always-error | before | 0.024661 | 0.000441 |
| property-seven-24-20-1000-always-error | after | 0.024766 | 0.000305 |
| property-distinct-24-20-1000-all-ok | before | 0.025477 | 0.000382 |
| property-distinct-24-20-1000-all-ok | after | 0.025394 | 0.000564 |
| property-distinct-24-20-1000-always-error | before | 0.024734 | 0.000678 |
| property-distinct-24-20-1000-always-error | after | 0.024860 | 0.000459 |
| property-zero-24-20-1000-all-ok | before | 0.025961 | 0.000374 |
| property-zero-24-20-1000-all-ok | after | 0.026125 | 0.000291 |
| property-zero-24-20-1000-always-error | before | 0.025677 | 0.000554 |
| property-zero-24-20-1000-always-error | after | 0.024907 | 0.000592 |
| property-max-24-20-1000-all-ok | before | 0.025815 | 0.000770 |
| property-max-24-20-1000-all-ok | after | 0.025840 | 0.000550 |
| property-max-24-20-1000-always-error | before | 0.024815 | 0.000579 |
| property-max-24-20-1000-always-error | after | 0.025185 | 0.000952 |
| order-string-candidates | before | 0.022002 | 0.000503 |
| order-string-candidates | after | 0.022125 | 0.000236 |
| order-string-all-ok | before | 0.024582 | 0.000437 |
| order-string-all-ok | after | 0.024695 | 0.000802 |
| order-string-always-error | before | 0.024203 | 0.000887 |
| order-string-always-error | after | 0.023940 | 0.000244 |
| order-map-candidates | before | 0.023371 | 0.000647 |
| order-map-candidates | after | 0.023083 | 0.000528 |
| order-map-all-ok | before | 0.025504 | 0.000445 |
| order-map-all-ok | after | 0.025541 | 0.000444 |
| order-map-always-error | before | 0.025789 | 0.000327 |
| order-map-always-error | after | 0.025537 | 0.000367 |
| order-record-candidates | before | 0.019840 | 0.000469 |
| order-record-candidates | after | 0.020314 | 0.000468 |
| order-record-all-ok | before | 0.022816 | 0.000747 |
| order-record-all-ok | after | 0.022463 | 0.000530 |
| order-record-always-error | before | 0.022257 | 0.000174 |
| order-record-always-error | after | 0.022880 | 0.000365 |
| build-string-builder-8-0 | before | 0.010577 | 0.000394 |
| build-string-builder-8-0 | after | 0.010076 | 0.000504 |
| build-string-builder-all-8-0 | before | 0.010702 | 0.000153 |
| build-string-builder-all-8-0 | after | 0.010674 | 0.000196 |
| build-string-concatenate-8-0 | before | 0.010640 | 0.000187 |
| build-string-concatenate-8-0 | after | 0.010643 | 0.000270 |
| build-string-join-8-0 | before | 0.010459 | 0.000170 |
| build-string-join-8-0 | after | 0.010408 | 0.000293 |
| build-list-builder-8-0 | before | 0.011012 | 0.000886 |
| build-list-builder-8-0 | after | 0.010973 | 0.000573 |
| build-list-builder-all-8-0 | before | 0.010889 | 0.000180 |
| build-list-builder-all-8-0 | after | 0.011014 | 0.000255 |
| build-list-concatenate-8-0 | before | 0.011743 | 0.000234 |
| build-list-concatenate-8-0 | after | 0.011488 | 0.000653 |
| build-list-fold-8-0 | before | 0.011217 | 0.000195 |
| build-list-fold-8-0 | after | 0.011242 | 0.000349 |
| build-bytes-builder-8-0 | before | 0.010822 | 0.000252 |
| build-bytes-builder-8-0 | after | 0.010710 | 0.000175 |
| build-bytes-builder-all-8-0 | before | 0.011076 | 0.000114 |
| build-bytes-builder-all-8-0 | after | 0.011209 | 0.000333 |
| build-bytes-concatenate-8-0 | before | 0.011132 | 0.000159 |
| build-bytes-concatenate-8-0 | after | 0.011273 | 0.000260 |
| patterns-integer-100 | before | 0.011016 | 0.000099 |
| patterns-integer-100 | after | 0.010957 | 0.000436 |
| codegen-let-100 | before | 0.011695 | 0.000289 |
| codegen-let-100 | after | 0.011434 | 0.000121 |
| bridge-shared-8 | before | 0.004650 | 0.000138 |
| bridge-shared-8 | after | 0.004639 | 0.000339 |
| external-tests-normal-1 | before | 0.012608 | 0.000390 |
| external-tests-normal-1 | after | 0.012296 | 0.000372 |
| runtime-fib-short | before | 0.014009 | 0.000317 |
| runtime-fib-short | after | 0.014289 | 0.000343 |
| runtime-loop-short | before | 0.019128 | 0.000119 |
| runtime-loop-short | after | 0.019024 | 0.000512 |
| runtime-list-short | before | 0.030872 | 0.000236 |
| runtime-list-short | after | 0.030783 | 0.000495 |
| runtime-tree-short | before | 0.014173 | 0.000812 |
| runtime-tree-short | after | 0.014016 | 0.000460 |
| runtime-eval-short | before | 0.018530 | 0.011881 |
| runtime-eval-short | after | 0.018207 | 0.006899 |
| runtime-string-short | before | 0.013017 | 0.000244 |
| runtime-string-short | after | 0.012847 | 0.000136 |
| runtime-println-short | before | 0.013009 | 0.000293 |
| runtime-println-short | after | 0.013139 | 0.000236 |
| runtime-lines-short | before | 0.012648 | 0.000363 |
| runtime-lines-short | after | 0.012564 | 0.000717 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.5792e-05 | 1.75e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.417e-06 | 2.08e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.9292e-05 | 1.875e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.5458e-05 | 2.25e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.541e-06 | 4.59e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.8999e-05 | 2.917e-06 |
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
    "after": "620127a0c91e34c79b0c8d179ec1f33bbc48a8f5"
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
| functions-args-1000-0 | 判定不能 | None | 0.0026118207999999755 |
| functions-args-1000-1 | 判定不能 | None | 0.002611241700000733 |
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
| higher-0-300 | 判定不能 | None | 0.002987770800000078 |
| higher-1-300 | 判定不能 | None | 0.003253641700000287 |
| classes-300 | 判定不能 | None | 0.00388875000000013 |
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
| interval-range-64 | 判定不能 | None | 0.002585962499999539 |
| interval-range-256 | 判定不能 | None | 0.006716108300000201 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.0029073499999995537 |
| interval-width-Integer8-64 | 達成 | -0.0003984159999959047 | 0.002 |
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
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.002700295799999708 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.0024661250000008296 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.002547695799999872 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0024734167000005415 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.0025960708999988925 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.002567670800000599 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.0025815125000008265 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.0024814582999994174 |
| order-string-candidates | 判定不能 | None | 0.00220015830000051 |
| order-string-all-ok | 判定不能 | None | 0.002458200000000943 |
| order-string-always-error | 判定不能 | None | 0.002420337499999903 |
| order-map-candidates | 判定不能 | None | 0.0023371333999989475 |
| order-map-all-ok | 判定不能 | None | 0.0025503833999991343 |
| order-map-always-error | 判定不能 | None | 0.0025789416999998597 |
| order-record-candidates | 判定不能 | None | 0.002 |
| order-record-all-ok | 判定不能 | None | 0.0022816374999990786 |
| order-record-always-error | 達成 | 0.00062312400000053 | 0.002225654199999383 |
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
| runtime-list-short | 判定不能 | None | 0.0030872417000011865 |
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
    "verify": 1.7569795,
    "cli": 4.107182085000005,
    "warmup": 0.4832602929999723,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.2559838749999983,
    "cli": 9.702332502000061,
    "warmup": 1.232150292999961,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8558055829999915,
    "cli": 5.921857459999998,
    "warmup": 0.8365684140000411,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.24883741700000428,
    "cli": 2.3379116229999823,
    "warmup": 0.24394533700002796,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.08988033299999643,
    "cli": 0.20418579100000045,
    "warmup": 0.022304041000012376,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.02608245800000475,
    "cli": 0.21415712499999984,
    "warmup": 0.02359949899999947,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010216916999993941,
    "cli": 0.1434842500000002,
    "warmup": 0.009179083999995896,
    "probe_warmup": 0.008157999999994558,
    "rss": 0,
    "stages": 0.040085123000025646,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.029869291000011344,
    "cli": 0.22867866699999695,
    "warmup": 0.024848125999980653,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.1256855859999746
  },
  "runtime": {
    "verify": 0.27871600000000285,
    "cli": 2.2265344999999996,
    "warmup": 0.27291258400001084,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
