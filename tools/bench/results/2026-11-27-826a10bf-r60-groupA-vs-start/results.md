# 版どうしの性能比較

候補: `826a10bf1ce4635d7794a642d0ce0fea6268f59c`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009663 | 0.000305 |
| functions-main-0-0 | after | 0.009490 | 0.000346 |
| functions-main-0-1 | before | 0.009707 | 0.000166 |
| functions-main-0-1 | after | 0.009651 | 0.000543 |
| functions-main-64-0 | before | 0.010732 | 0.009117 |
| functions-main-64-0 | after | 0.009943 | 0.000681 |
| functions-main-256-0 | before | 0.011611 | 0.000123 |
| functions-main-256-0 | after | 0.011527 | 0.000205 |
| functions-main-1000-0 | before | 0.017753 | 0.000389 |
| functions-main-1000-0 | after | 0.017810 | 0.000447 |
| functions-main-1000-1 | before | 0.018166 | 0.000708 |
| functions-main-1000-1 | after | 0.017993 | 0.000453 |
| functions-args-0-0 | before | 0.009576 | 0.000086 |
| functions-args-0-0 | after | 0.009453 | 0.000381 |
| functions-args-0-1 | before | 0.009539 | 0.000377 |
| functions-args-0-1 | after | 0.009457 | 0.000193 |
| functions-args-1000-0 | before | 0.026139 | 0.000523 |
| functions-args-1000-0 | after | 0.026407 | 0.000641 |
| functions-args-1000-1 | before | 0.026683 | 0.000595 |
| functions-args-1000-1 | after | 0.026589 | 0.000755 |
| functions-modules-0-0 | before | 0.009904 | 0.000228 |
| functions-modules-0-0 | after | 0.009641 | 0.000218 |
| functions-modules-0-1 | before | 0.009759 | 0.000090 |
| functions-modules-0-1 | after | 0.009671 | 0.000240 |
| functions-modules-1000-0 | before | 0.018693 | 0.000397 |
| functions-modules-1000-0 | after | 0.018530 | 0.000379 |
| functions-modules-1000-1 | before | 0.019034 | 0.000275 |
| functions-modules-1000-1 | after | 0.018945 | 0.000894 |
| existing-fib | before | 0.011281 | 0.000212 |
| existing-fib | after | 0.011516 | 0.008533 |
| existing-loop | before | 0.013279 | 0.001268 |
| existing-loop | after | 0.013260 | 0.001892 |
| existing-string | before | 0.012673 | 0.000395 |
| existing-string | after | 0.012667 | 0.000281 |
| higher-0-0 | before | 0.010601 | 0.000279 |
| higher-0-0 | after | 0.010573 | 0.000161 |
| higher-1-0 | before | 0.010846 | 0.000084 |
| higher-1-0 | after | 0.010604 | 0.000489 |
| classes-0 | before | 0.013539 | 0.000209 |
| classes-0 | after | 0.013759 | 0.000172 |
| higher-0-300 | before | 0.030765 | 0.000972 |
| higher-0-300 | after | 0.031148 | 0.001810 |
| higher-1-300 | before | 0.034567 | 0.004663 |
| higher-1-300 | after | 0.034332 | 0.000861 |
| classes-300 | before | 0.039675 | 0.001306 |
| classes-300 | after | 0.040407 | 0.001845 |
| depth-0-8 | before | 0.011091 | 0.000490 |
| depth-0-8 | after | 0.011006 | 0.000166 |
| depth-1-8 | before | 0.011733 | 0.000327 |
| depth-1-8 | after | 0.011607 | 0.000395 |
| f1-nofail-call | before | 0.010200 | 0.000112 |
| f1-nofail-call | after | 0.010056 | 0.000208 |
| f1-join-effects | before | 0.010271 | 0.000268 |
| f1-join-effects | after | 0.010031 | 0.000254 |
| control-16.3 | before | 0.009938 | 0.000335 |
| control-16.3 | after | 0.009859 | 0.000254 |
| interval-bind-64 | before | 0.010298 | 0.000356 |
| interval-bind-64 | after | 0.010092 | 0.000466 |
| interval-bind-256 | before | 0.010641 | 0.000211 |
| interval-bind-256 | after | 0.010870 | 0.000208 |
| interval-add-64 | before | 0.010498 | 0.000770 |
| interval-add-64 | after | 0.010812 | 0.007755 |
| interval-add-256 | before | 0.012450 | 0.000271 |
| interval-add-256 | after | 0.012525 | 0.000106 |
| interval-flow-64 | before | 0.011262 | 0.000229 |
| interval-flow-64 | after | 0.011096 | 0.000457 |
| interval-flow-256 | before | 0.016396 | 0.000389 |
| interval-flow-256 | after | 0.016405 | 0.000204 |
| interval-range-0 | before | 0.012867 | 0.000463 |
| interval-range-0 | after | 0.013514 | 0.000562 |
| interval-range-64 | before | 0.027184 | 0.000418 |
| interval-range-64 | after | 0.026792 | 0.000860 |
| interval-range-256 | before | 0.066925 | 0.002836 |
| interval-range-256 | after | 0.067489 | 0.005580 |
| interval-http-0 | before | 0.014376 | 0.000464 |
| interval-http-0 | after | 0.013812 | 0.000465 |
| interval-http-64 | before | 0.017927 | 0.000286 |
| interval-http-64 | after | 0.018177 | 0.000544 |
| interval-http-256 | before | 0.029768 | 0.000359 |
| interval-http-256 | after | 0.030380 | 0.000415 |
| interval-width-Integer8-64 | before | 0.011417 | 0.000344 |
| interval-width-Integer8-64 | after | 0.011334 | 0.000217 |
| interval-width-Integer8-256 | before | 0.016505 | 0.000222 |
| interval-width-Integer8-256 | after | 0.016552 | 0.000383 |
| interval-width-Integer16-64 | before | 0.011641 | 0.000676 |
| interval-width-Integer16-64 | after | 0.011529 | 0.000159 |
| interval-width-Integer16-256 | before | 0.016547 | 0.000401 |
| interval-width-Integer16-256 | after | 0.016349 | 0.000134 |
| interval-width-Integer32-64 | before | 0.011060 | 0.000805 |
| interval-width-Integer32-64 | after | 0.011244 | 0.000185 |
| interval-width-Integer32-256 | before | 0.016617 | 0.000338 |
| interval-width-Integer32-256 | after | 0.016627 | 0.000341 |
| interval-width-Integer64-64 | before | 0.011505 | 0.000332 |
| interval-width-Integer64-64 | after | 0.011887 | 0.003078 |
| interval-width-Integer64-256 | before | 0.016609 | 0.000431 |
| interval-width-Integer64-256 | after | 0.016896 | 0.000535 |
| interval-width-UnsignedInteger16-64 | before | 0.011330 | 0.000447 |
| interval-width-UnsignedInteger16-64 | after | 0.011403 | 0.000369 |
| interval-width-UnsignedInteger16-256 | before | 0.016243 | 0.000302 |
| interval-width-UnsignedInteger16-256 | after | 0.016187 | 0.000374 |
| interval-width-UnsignedInteger32-64 | before | 0.011063 | 0.000601 |
| interval-width-UnsignedInteger32-64 | after | 0.011323 | 0.000145 |
| interval-width-UnsignedInteger32-256 | before | 0.016045 | 0.000177 |
| interval-width-UnsignedInteger32-256 | after | 0.015850 | 0.000493 |
| interval-width-UnsignedInteger64-64 | before | 0.011495 | 0.000378 |
| interval-width-UnsignedInteger64-64 | after | 0.011921 | 0.008397 |
| interval-width-UnsignedInteger64-256 | before | 0.017007 | 0.000335 |
| interval-width-UnsignedInteger64-256 | after | 0.017077 | 0.003999 |
| property-seven-24-20-1000-all-ok | before | 0.027042 | 0.000415 |
| property-seven-24-20-1000-all-ok | after | 0.026600 | 0.000221 |
| property-seven-24-20-1000-always-error | before | 0.025240 | 0.000479 |
| property-seven-24-20-1000-always-error | after | 0.025566 | 0.000459 |
| property-distinct-24-20-1000-all-ok | before | 0.025688 | 0.000490 |
| property-distinct-24-20-1000-all-ok | after | 0.026029 | 0.000340 |
| property-distinct-24-20-1000-always-error | before | 0.025296 | 0.000453 |
| property-distinct-24-20-1000-always-error | after | 0.025395 | 0.000363 |
| property-zero-24-20-1000-all-ok | before | 0.026920 | 0.000628 |
| property-zero-24-20-1000-all-ok | after | 0.026675 | 0.000352 |
| property-zero-24-20-1000-always-error | before | 0.025465 | 0.000259 |
| property-zero-24-20-1000-always-error | after | 0.025807 | 0.000440 |
| property-max-24-20-1000-all-ok | before | 0.027752 | 0.001199 |
| property-max-24-20-1000-all-ok | after | 0.027038 | 0.000954 |
| property-max-24-20-1000-always-error | before | 0.025715 | 0.000571 |
| property-max-24-20-1000-always-error | after | 0.025673 | 0.000569 |
| order-string-candidates | before | 0.022994 | 0.000452 |
| order-string-candidates | after | 0.023197 | 0.000632 |
| order-string-all-ok | before | 0.025828 | 0.000761 |
| order-string-all-ok | after | 0.026098 | 0.000604 |
| order-string-always-error | before | 0.025299 | 0.000389 |
| order-string-always-error | after | 0.025564 | 0.000425 |
| order-map-candidates | before | 0.024106 | 0.000487 |
| order-map-candidates | after | 0.023984 | 0.000309 |
| order-map-all-ok | before | 0.027336 | 0.001649 |
| order-map-all-ok | after | 0.026951 | 0.000558 |
| order-map-always-error | before | 0.026261 | 0.000388 |
| order-map-always-error | after | 0.025913 | 0.000291 |
| order-record-candidates | before | 0.021535 | 0.000672 |
| order-record-candidates | after | 0.022005 | 0.000517 |
| order-record-all-ok | before | 0.023418 | 0.000257 |
| order-record-all-ok | after | 0.023620 | 0.000586 |
| order-record-always-error | before | 0.023677 | 0.000417 |
| order-record-always-error | after | 0.023330 | 0.000314 |
| build-string-builder-8-0 | before | 0.011425 | 0.000226 |
| build-string-builder-8-0 | after | 0.011402 | 0.000701 |
| build-string-builder-all-8-0 | before | 0.011359 | 0.000148 |
| build-string-builder-all-8-0 | after | 0.011522 | 0.000184 |
| build-string-concatenate-8-0 | before | 0.011300 | 0.000144 |
| build-string-concatenate-8-0 | after | 0.011253 | 0.000255 |
| build-string-join-8-0 | before | 0.011236 | 0.000292 |
| build-string-join-8-0 | after | 0.011113 | 0.000459 |
| build-list-builder-8-0 | before | 0.011435 | 0.000147 |
| build-list-builder-8-0 | after | 0.011383 | 0.000213 |
| build-list-builder-all-8-0 | before | 0.011404 | 0.000179 |
| build-list-builder-all-8-0 | after | 0.011465 | 0.000284 |
| build-list-concatenate-8-0 | before | 0.012044 | 0.000144 |
| build-list-concatenate-8-0 | after | 0.011796 | 0.000128 |
| build-list-fold-8-0 | before | 0.011854 | 0.000245 |
| build-list-fold-8-0 | after | 0.011712 | 0.000191 |
| build-bytes-builder-8-0 | before | 0.011151 | 0.000187 |
| build-bytes-builder-8-0 | after | 0.011269 | 0.000219 |
| build-bytes-builder-all-8-0 | before | 0.011837 | 0.000573 |
| build-bytes-builder-all-8-0 | after | 0.011543 | 0.000230 |
| build-bytes-concatenate-8-0 | before | 0.011861 | 0.000183 |
| build-bytes-concatenate-8-0 | after | 0.011845 | 0.000275 |
| patterns-integer-100 | before | 0.011489 | 0.000506 |
| patterns-integer-100 | after | 0.011217 | 0.000268 |
| codegen-let-100 | before | 0.012698 | 0.000337 |
| codegen-let-100 | after | 0.012519 | 0.000084 |
| bridge-shared-8 | before | 0.005190 | 0.000157 |
| bridge-shared-8 | after | 0.004999 | 0.000549 |
| external-tests-normal-1 | before | 0.013313 | 0.000382 |
| external-tests-normal-1 | after | 0.013175 | 0.000317 |
| runtime-fib-short | before | 0.014691 | 0.001028 |
| runtime-fib-short | after | 0.014667 | 0.000170 |
| runtime-loop-short | before | 0.019743 | 0.000311 |
| runtime-loop-short | after | 0.019308 | 0.000350 |
| runtime-list-short | before | 0.033897 | 0.009080 |
| runtime-list-short | after | 0.033420 | 0.031222 |
| runtime-tree-short | before | 0.015727 | 0.000189 |
| runtime-tree-short | after | 0.015582 | 0.000730 |
| runtime-eval-short | before | 0.018620 | 0.000220 |
| runtime-eval-short | after | 0.018799 | 0.000506 |
| runtime-string-short | before | 0.013204 | 0.000203 |
| runtime-string-short | after | 0.013432 | 0.000610 |
| runtime-println-short | before | 0.013865 | 0.000561 |
| runtime-println-short | after | 0.013757 | 0.000247 |
| runtime-lines-short | before | 0.012967 | 0.000175 |
| runtime-lines-short | after | 0.012935 | 0.000551 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.6458e-05 | 5e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.667e-06 | 1.67e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 2.0208e-05 | 8.75e-07 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.5625e-05 | 6.25e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.917e-06 | 5.01e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.9125e-05 | 7.92e-07 |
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
    "before": "3c0d927c651fc4a6e2bd5dffdaab73eeed68234c",
    "after": "826a10bf1ce4635d7794a642d0ce0fea6268f59c"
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
| functions-args-1000-0 | 判定不能 | None | 0.002613920799998937 |
| functions-args-1000-1 | 判定不能 | None | 0.002668341699998678 |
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
| higher-0-300 | 判定不能 | None | 0.003076520899998059 |
| higher-1-300 | 判定不能 | None | 0.003456691699997805 |
| classes-300 | 判定不能 | None | 0.003967495799997778 |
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
| interval-range-64 | 判定不能 | None | 0.00271838339999988 |
| interval-range-256 | 判定不能 | None | 0.006692541699999311 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.0029767915999997286 |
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
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.0027041666999991776 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.0025240332999999283 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.002568750000000364 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.002529649999999606 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.0026919625000005 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.002546524999999633 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.0027752040999985184 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.0025714790999984416 |
| order-string-candidates | 判定不能 | None | 0.00229939580000007 |
| order-string-all-ok | 判定不能 | None | 0.0025827584000012397 |
| order-string-always-error | 判定不能 | None | 0.002529937500000301 |
| order-map-candidates | 判定不能 | None | 0.002410620800000629 |
| order-map-all-ok | 判定不能 | None | 0.0027335666999988464 |
| order-map-always-error | 判定不能 | None | 0.0026261290999997303 |
| order-record-candidates | 判定不能 | None | 0.0021535416999995506 |
| order-record-all-ok | 判定不能 | None | 0.002341808399998513 |
| order-record-always-error | 判定不能 | None | 0.002367654200000402 |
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
| runtime-list-short | 判定不能 | None | 0.003389720799998486 |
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
    "verify": 2.2109974999999906,
    "cli": 4.226174584000034,
    "warmup": 0.49358237599994936,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.263788582999979,
    "cli": 10.17360237600002,
    "warmup": 1.2840100430001087,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8604915420000054,
    "cli": 6.194511500000004,
    "warmup": 0.8653249969999877,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.255056374999981,
    "cli": 2.4627273730000354,
    "warmup": 0.259414707000019,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.08749241699999288,
    "cli": 0.21273637499999154,
    "warmup": 0.022773416999996243,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.025415374999994356,
    "cli": 0.23544241700000157,
    "warmup": 0.02553491799997687,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010354374999991478,
    "cli": 0.15651116600000137,
    "warmup": 0.010624125000020967,
    "probe_warmup": 0.008944748999965668,
    "rss": 0,
    "stages": 0.04464249999992376,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.03247004199999992,
    "cli": 0.24422883299999398,
    "warmup": 0.025956583000009914,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.13439274899999987
  },
  "runtime": {
    "verify": 0.285269416999995,
    "cli": 2.3933733309999923,
    "warmup": 0.2838898750000567,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
