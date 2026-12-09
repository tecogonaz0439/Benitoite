# 版どうしの性能比較

候補: `ce4414891dad501f0a2ac951b96eb0ce79b4f5b9`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.010079 | 0.000449 |
| functions-main-0-0 | after | 0.010087 | 0.000531 |
| functions-main-0-1 | before | 0.010293 | 0.000267 |
| functions-main-0-1 | after | 0.010296 | 0.000206 |
| functions-main-64-0 | before | 0.010977 | 0.000193 |
| functions-main-64-0 | after | 0.010898 | 0.000337 |
| functions-main-256-0 | before | 0.012151 | 0.000182 |
| functions-main-256-0 | after | 0.012410 | 0.000589 |
| functions-main-1000-0 | before | 0.018216 | 0.000258 |
| functions-main-1000-0 | after | 0.018549 | 0.000240 |
| functions-main-1000-1 | before | 0.018614 | 0.000128 |
| functions-main-1000-1 | after | 0.018499 | 0.000211 |
| functions-args-0-0 | before | 0.010456 | 0.000189 |
| functions-args-0-0 | after | 0.010048 | 0.000252 |
| functions-args-0-1 | before | 0.010158 | 0.000268 |
| functions-args-0-1 | after | 0.010111 | 0.000136 |
| functions-args-1000-0 | before | 0.027112 | 0.000567 |
| functions-args-1000-0 | after | 0.027106 | 0.000523 |
| functions-args-1000-1 | before | 0.026943 | 0.000272 |
| functions-args-1000-1 | after | 0.027235 | 0.000234 |
| functions-modules-0-0 | before | 0.010260 | 0.000174 |
| functions-modules-0-0 | after | 0.009956 | 0.000199 |
| functions-modules-0-1 | before | 0.010276 | 0.000187 |
| functions-modules-0-1 | after | 0.010239 | 0.000226 |
| functions-modules-1000-0 | before | 0.019650 | 0.000307 |
| functions-modules-1000-0 | after | 0.019483 | 0.000486 |
| functions-modules-1000-1 | before | 0.019439 | 0.000393 |
| functions-modules-1000-1 | after | 0.019563 | 0.000441 |
| existing-fib | before | 0.011696 | 0.000286 |
| existing-fib | after | 0.011865 | 0.000356 |
| existing-loop | before | 0.011786 | 0.000389 |
| existing-loop | after | 0.012042 | 0.000224 |
| existing-string | before | 0.011993 | 0.000481 |
| existing-string | after | 0.012056 | 0.000312 |
| higher-0-0 | before | 0.010204 | 0.000555 |
| higher-0-0 | after | 0.010126 | 0.000505 |
| higher-1-0 | before | 0.009589 | 0.000396 |
| higher-1-0 | after | 0.009714 | 0.000260 |
| classes-0 | before | 0.012836 | 0.000213 |
| classes-0 | after | 0.012816 | 0.000377 |
| higher-0-300 | before | 0.030825 | 0.001049 |
| higher-0-300 | after | 0.031803 | 0.000390 |
| higher-1-300 | before | 0.034344 | 0.000705 |
| higher-1-300 | after | 0.033618 | 0.000416 |
| classes-300 | before | 0.041410 | 0.001310 |
| classes-300 | after | 0.040569 | 0.001198 |
| depth-0-8 | before | 0.010946 | 0.000265 |
| depth-0-8 | after | 0.011295 | 0.000467 |
| depth-1-8 | before | 0.011854 | 0.000340 |
| depth-1-8 | after | 0.011782 | 0.000495 |
| f1-nofail-call | before | 0.010451 | 0.000361 |
| f1-nofail-call | after | 0.010463 | 0.000114 |
| f1-join-effects | before | 0.009820 | 0.000301 |
| f1-join-effects | after | 0.010003 | 0.000344 |
| control-16.3 | before | 0.009572 | 0.000433 |
| control-16.3 | after | 0.009749 | 0.000205 |
| interval-bind-64 | before | 0.010396 | 0.000599 |
| interval-bind-64 | after | 0.010228 | 0.000436 |
| interval-bind-256 | before | 0.011138 | 0.000223 |
| interval-bind-256 | after | 0.010984 | 0.000157 |
| interval-add-64 | before | 0.010408 | 0.000208 |
| interval-add-64 | after | 0.010330 | 0.000366 |
| interval-add-256 | before | 0.012241 | 0.000403 |
| interval-add-256 | after | 0.012390 | 0.000068 |
| interval-flow-64 | before | 0.011519 | 0.000167 |
| interval-flow-64 | after | 0.011862 | 0.000198 |
| interval-flow-256 | before | 0.016400 | 0.000059 |
| interval-flow-256 | after | 0.016571 | 0.000322 |
| interval-range-0 | before | 0.013403 | 0.000239 |
| interval-range-0 | after | 0.013361 | 0.000270 |
| interval-range-64 | before | 0.026615 | 0.001241 |
| interval-range-64 | after | 0.027676 | 0.001040 |
| interval-range-256 | before | 0.068496 | 0.001371 |
| interval-range-256 | after | 0.067725 | 0.001407 |
| interval-http-0 | before | 0.012909 | 0.000234 |
| interval-http-0 | after | 0.013318 | 0.000212 |
| interval-http-64 | before | 0.018034 | 0.000294 |
| interval-http-64 | after | 0.017915 | 0.000513 |
| interval-http-256 | before | 0.029718 | 0.000390 |
| interval-http-256 | after | 0.029310 | 0.000626 |
| interval-width-Integer8-64 | before | 0.011632 | 0.000221 |
| interval-width-Integer8-64 | after | 0.011840 | 0.000433 |
| interval-width-Integer8-256 | before | 0.016921 | 0.000528 |
| interval-width-Integer8-256 | after | 0.016937 | 0.000279 |
| interval-width-Integer16-64 | before | 0.011451 | 0.000369 |
| interval-width-Integer16-64 | after | 0.011642 | 0.000136 |
| interval-width-Integer16-256 | before | 0.016763 | 0.000474 |
| interval-width-Integer16-256 | after | 0.016902 | 0.000282 |
| interval-width-Integer32-64 | before | 0.011633 | 0.000289 |
| interval-width-Integer32-64 | after | 0.011292 | 0.000302 |
| interval-width-Integer32-256 | before | 0.016986 | 0.000219 |
| interval-width-Integer32-256 | after | 0.017377 | 0.000211 |
| interval-width-Integer64-64 | before | 0.011740 | 0.000194 |
| interval-width-Integer64-64 | after | 0.012011 | 0.000282 |
| interval-width-Integer64-256 | before | 0.017076 | 0.000475 |
| interval-width-Integer64-256 | after | 0.017076 | 0.000700 |
| interval-width-UnsignedInteger16-64 | before | 0.011275 | 0.000124 |
| interval-width-UnsignedInteger16-64 | after | 0.011276 | 0.000338 |
| interval-width-UnsignedInteger16-256 | before | 0.015960 | 0.000433 |
| interval-width-UnsignedInteger16-256 | after | 0.016078 | 0.000434 |
| interval-width-UnsignedInteger32-64 | before | 0.010984 | 0.000371 |
| interval-width-UnsignedInteger32-64 | after | 0.011098 | 0.000281 |
| interval-width-UnsignedInteger32-256 | before | 0.015790 | 0.000232 |
| interval-width-UnsignedInteger32-256 | after | 0.015746 | 0.000225 |
| interval-width-UnsignedInteger64-64 | before | 0.011404 | 0.000045 |
| interval-width-UnsignedInteger64-64 | after | 0.011377 | 0.000407 |
| interval-width-UnsignedInteger64-256 | before | 0.015970 | 0.000338 |
| interval-width-UnsignedInteger64-256 | after | 0.016323 | 0.000429 |
| property-seven-24-20-1000-all-ok | before | 0.026850 | 0.000665 |
| property-seven-24-20-1000-all-ok | after | 0.027184 | 0.000646 |
| property-seven-24-20-1000-always-error | before | 0.025999 | 0.000580 |
| property-seven-24-20-1000-always-error | after | 0.025669 | 0.000633 |
| property-distinct-24-20-1000-all-ok | before | 0.026927 | 0.000776 |
| property-distinct-24-20-1000-all-ok | after | 0.026590 | 0.000615 |
| property-distinct-24-20-1000-always-error | before | 0.026069 | 0.000316 |
| property-distinct-24-20-1000-always-error | after | 0.025765 | 0.000526 |
| property-zero-24-20-1000-all-ok | before | 0.027325 | 0.000296 |
| property-zero-24-20-1000-all-ok | after | 0.027591 | 0.000443 |
| property-zero-24-20-1000-always-error | before | 0.026563 | 0.000508 |
| property-zero-24-20-1000-always-error | after | 0.026079 | 0.000355 |
| property-max-24-20-1000-all-ok | before | 0.027751 | 0.000338 |
| property-max-24-20-1000-all-ok | after | 0.027622 | 0.000389 |
| property-max-24-20-1000-always-error | before | 0.026330 | 0.000409 |
| property-max-24-20-1000-always-error | after | 0.026069 | 0.000656 |
| order-string-candidates | before | 0.023799 | 0.000426 |
| order-string-candidates | after | 0.024083 | 0.000537 |
| order-string-all-ok | before | 0.026719 | 0.000524 |
| order-string-all-ok | after | 0.026776 | 0.000544 |
| order-string-always-error | before | 0.025891 | 0.000499 |
| order-string-always-error | after | 0.025881 | 0.000292 |
| order-map-candidates | before | 0.024812 | 0.000766 |
| order-map-candidates | after | 0.024542 | 0.000422 |
| order-map-all-ok | before | 0.027198 | 0.000535 |
| order-map-all-ok | after | 0.027205 | 0.000142 |
| order-map-always-error | before | 0.027100 | 0.000358 |
| order-map-always-error | after | 0.026967 | 0.000851 |
| order-record-candidates | before | 0.021919 | 0.000462 |
| order-record-candidates | after | 0.021787 | 0.000531 |
| order-record-all-ok | before | 0.024466 | 0.000463 |
| order-record-all-ok | after | 0.024067 | 0.000398 |
| order-record-always-error | before | 0.024062 | 0.000468 |
| order-record-always-error | after | 0.024115 | 0.000699 |
| build-string-builder-8-0 | before | 0.011727 | 0.000320 |
| build-string-builder-8-0 | after | 0.011524 | 0.000260 |
| build-string-builder-all-8-0 | before | 0.011699 | 0.000292 |
| build-string-builder-all-8-0 | after | 0.011561 | 0.000132 |
| build-string-concatenate-8-0 | before | 0.011529 | 0.000265 |
| build-string-concatenate-8-0 | after | 0.011615 | 0.000316 |
| build-string-join-8-0 | before | 0.011475 | 0.000108 |
| build-string-join-8-0 | after | 0.011680 | 0.000391 |
| build-list-builder-8-0 | before | 0.011741 | 0.000249 |
| build-list-builder-8-0 | after | 0.011990 | 0.000214 |
| build-list-builder-all-8-0 | before | 0.011767 | 0.000443 |
| build-list-builder-all-8-0 | after | 0.011753 | 0.000229 |
| build-list-concatenate-8-0 | before | 0.012431 | 0.000253 |
| build-list-concatenate-8-0 | after | 0.012602 | 0.000377 |
| build-list-fold-8-0 | before | 0.012325 | 0.000353 |
| build-list-fold-8-0 | after | 0.012099 | 0.000454 |
| build-bytes-builder-8-0 | before | 0.011357 | 0.000656 |
| build-bytes-builder-8-0 | after | 0.011505 | 0.000243 |
| build-bytes-builder-all-8-0 | before | 0.011753 | 0.000385 |
| build-bytes-builder-all-8-0 | after | 0.011759 | 0.000269 |
| build-bytes-concatenate-8-0 | before | 0.012025 | 0.000498 |
| build-bytes-concatenate-8-0 | after | 0.012047 | 0.000087 |
| patterns-integer-100 | before | 0.011649 | 0.000172 |
| patterns-integer-100 | after | 0.011478 | 0.000326 |
| codegen-let-100 | before | 0.012582 | 0.000385 |
| codegen-let-100 | after | 0.012569 | 0.000346 |
| external-tests-normal-1 | before | 0.013504 | 0.000333 |
| external-tests-normal-1 | after | 0.013531 | 0.000416 |
| runtime-fib-short | before | 0.014970 | 0.000370 |
| runtime-fib-short | after | 0.015136 | 0.000421 |
| runtime-loop-short | before | 0.020052 | 0.000369 |
| runtime-loop-short | after | 0.020471 | 0.000671 |
| runtime-list-short | before | 0.032470 | 0.000220 |
| runtime-list-short | after | 0.032833 | 0.000698 |
| runtime-tree-short | before | 0.014735 | 0.000448 |
| runtime-tree-short | after | 0.014791 | 0.000177 |
| runtime-eval-short | before | 0.019324 | 0.000127 |
| runtime-eval-short | after | 0.018886 | 0.000377 |
| runtime-string-short | before | 0.013945 | 0.000304 |
| runtime-string-short | after | 0.013702 | 0.000322 |
| runtime-println-short | before | 0.013768 | 0.000103 |
| runtime-println-short | after | 0.013781 | 0.000237 |
| runtime-lines-short | before | 0.013235 | 0.000450 |
| runtime-lines-short | after | 0.013277 | 0.000385 |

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
    "before": "13e4be4ae6213dfbbb8c1bd5cb4f85d577836d40",
    "after": "ce4414891dad501f0a2ac951b96eb0ce79b4f5b9"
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
    "before": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite-r50u/target/bench/builds/13e4be4ae6213dfbbb8c1bd5cb4f85d577836d40-default/build.log",
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite-r50u/target/bench/builds/ce4414891dad501f0a2ac951b96eb0ce79b4f5b9-default/build.log"
  }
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
| functions-args-1000-0 | 判定不能 | None | 0.0027111582999992836 |
| functions-args-1000-1 | 判定不能 | None | 0.002694258400001104 |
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
| higher-0-300 | 判定不能 | None | 0.0030825167000017475 |
| higher-1-300 | 判定不能 | None | 0.0034343666000012265 |
| classes-300 | 判定不能 | None | 0.004140987499999938 |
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
| interval-range-64 | 判定不能 | None | 0.002661454200000435 |
| interval-range-256 | 判定不能 | None | 0.006849620799999912 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.002971845900000858 |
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
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.0026850125000009942 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.0025999291999994514 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.0026926957999990012 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0026068750000007414 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.0027324708999998393 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.0026562834000003477 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.002775091699999166 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.0026329833000005467 |
| order-string-candidates | 判定不能 | None | 0.002379937499998164 |
| order-string-all-ok | 判定不能 | None | 0.002671933400000626 |
| order-string-always-error | 判定不能 | None | 0.0025890750000002074 |
| order-map-candidates | 判定不能 | None | 0.0024811833000001116 |
| order-map-all-ok | 判定不能 | None | 0.002719845799998666 |
| order-map-always-error | 判定不能 | None | 0.002710045800000671 |
| order-record-candidates | 判定不能 | None | 0.002191929200000686 |
| order-record-all-ok | 判定不能 | None | 0.002446641700001351 |
| order-record-always-error | 判定不能 | None | 0.00240616669999838 |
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
| runtime-loop-short | 判定不能 | None | 0.0020052124999978107 |
| runtime-list-short | 判定不能 | None | 0.0032470332999992024 |
| runtime-tree-short | 判定不能 | None | 0.002 |
| runtime-eval-short | 判定不能 | None | 0.002 |
| runtime-string-short | 判定不能 | None | 0.002 |
| runtime-println-short | 判定不能 | None | 0.002 |
| runtime-lines-short | 判定不能 | None | 0.002 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.002 |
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
    "verify": 0.49585120900002266,
    "cli": 4.263262415000014,
    "warmup": 0.5048576649999461,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 1.2873173749999864,
    "cli": 10.02143733500003,
    "warmup": 1.2763382900000124,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8958375839999917,
    "cli": 6.311173835999966,
    "warmup": 0.8794983309999509,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.26631908299998486,
    "cli": 2.517134709000004,
    "warmup": 0.2615014590000442,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.0509888750000016,
    "cli": 0.21742595899999628,
    "warmup": 0.023553458000037608,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.026365292000008367,
    "cli": 0.2341482910000252,
    "warmup": 0.02474908400000686,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 8.666000013590747e-06,
    "cli": 3.249999991794539e-06,
    "warmup": 0,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.03279866700000866,
    "cli": 0.2457998749999888,
    "warmup": 0.026678208000021186,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.13579512300006513
  },
  "runtime": {
    "verify": 0.2933581659999902,
    "cli": 2.3047623750000525,
    "warmup": 0.28858125099998233,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
