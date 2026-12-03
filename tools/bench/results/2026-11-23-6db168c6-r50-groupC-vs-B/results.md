# 版どうしの性能比較

候補: `6db168c60083ffdfd012f184eb6ec117a1fbbec7`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009514 | 0.000211 |
| functions-main-0-0 | after | 0.009513 | 0.000141 |
| functions-main-0-1 | before | 0.010025 | 0.000680 |
| functions-main-0-1 | after | 0.009922 | 0.000237 |
| functions-main-64-0 | before | 0.010460 | 0.000159 |
| functions-main-64-0 | after | 0.010533 | 0.000180 |
| functions-main-256-0 | before | 0.011909 | 0.000198 |
| functions-main-256-0 | after | 0.012032 | 0.000244 |
| functions-main-1000-0 | before | 0.017966 | 0.000684 |
| functions-main-1000-0 | after | 0.018134 | 0.000383 |
| functions-main-1000-1 | before | 0.017785 | 0.000251 |
| functions-main-1000-1 | after | 0.017779 | 0.000252 |
| functions-args-0-0 | before | 0.009662 | 0.000111 |
| functions-args-0-0 | after | 0.009735 | 0.000374 |
| functions-args-0-1 | before | 0.009656 | 0.000328 |
| functions-args-0-1 | after | 0.009566 | 0.000263 |
| functions-args-1000-0 | before | 0.025903 | 0.000741 |
| functions-args-1000-0 | after | 0.026388 | 0.000319 |
| functions-args-1000-1 | before | 0.026695 | 0.000342 |
| functions-args-1000-1 | after | 0.026878 | 0.000443 |
| functions-modules-0-0 | before | 0.009869 | 0.000298 |
| functions-modules-0-0 | after | 0.009822 | 0.000310 |
| functions-modules-0-1 | before | 0.009729 | 0.000410 |
| functions-modules-0-1 | after | 0.009621 | 0.000508 |
| functions-modules-1000-0 | before | 0.018974 | 0.000607 |
| functions-modules-1000-0 | after | 0.019010 | 0.000142 |
| functions-modules-1000-1 | before | 0.018613 | 0.000419 |
| functions-modules-1000-1 | after | 0.019054 | 0.000177 |
| existing-fib | before | 0.011620 | 0.000199 |
| existing-fib | after | 0.011788 | 0.000517 |
| existing-loop | before | 0.011678 | 0.000196 |
| existing-loop | after | 0.011538 | 0.000444 |
| existing-string | before | 0.011721 | 0.000333 |
| existing-string | after | 0.011771 | 0.000518 |
| higher-0-0 | before | 0.010557 | 0.000379 |
| higher-0-0 | after | 0.010686 | 0.000274 |
| higher-1-0 | before | 0.010881 | 0.002677 |
| higher-1-0 | after | 0.010498 | 0.000285 |
| classes-0 | before | 0.013191 | 0.000196 |
| classes-0 | after | 0.013291 | 0.000317 |
| higher-0-300 | before | 0.031314 | 0.000271 |
| higher-0-300 | after | 0.032030 | 0.001108 |
| higher-1-300 | before | 0.034184 | 0.000931 |
| higher-1-300 | after | 0.034287 | 0.000401 |
| classes-300 | before | 0.041870 | 0.000819 |
| classes-300 | after | 0.041498 | 0.000961 |
| depth-0-8 | before | 0.011429 | 0.000191 |
| depth-0-8 | after | 0.011292 | 0.000428 |
| depth-1-8 | before | 0.011504 | 0.000297 |
| depth-1-8 | after | 0.011952 | 0.000467 |
| f1-nofail-call | before | 0.010355 | 0.000277 |
| f1-nofail-call | after | 0.010260 | 0.000527 |
| f1-join-effects | before | 0.010119 | 0.000135 |
| f1-join-effects | after | 0.010148 | 0.000333 |
| control-16.3 | before | 0.010114 | 0.000301 |
| control-16.3 | after | 0.009821 | 0.000378 |
| interval-bind-64 | before | 0.010241 | 0.000063 |
| interval-bind-64 | after | 0.010019 | 0.000300 |
| interval-bind-256 | before | 0.010620 | 0.000168 |
| interval-bind-256 | after | 0.010720 | 0.000295 |
| interval-add-64 | before | 0.010318 | 0.000128 |
| interval-add-64 | after | 0.010379 | 0.000339 |
| interval-add-256 | before | 0.012479 | 0.000607 |
| interval-add-256 | after | 0.012831 | 0.000159 |
| interval-flow-64 | before | 0.011551 | 0.000123 |
| interval-flow-64 | after | 0.011864 | 0.000329 |
| interval-flow-256 | before | 0.016055 | 0.000561 |
| interval-flow-256 | after | 0.016276 | 0.000721 |
| interval-range-0 | before | 0.012964 | 0.000290 |
| interval-range-0 | after | 0.013038 | 0.000169 |
| interval-range-64 | before | 0.027555 | 0.000228 |
| interval-range-64 | after | 0.027303 | 0.000440 |
| interval-range-256 | before | 0.067458 | 0.000770 |
| interval-range-256 | after | 0.067014 | 0.001543 |
| interval-http-0 | before | 0.013516 | 0.000663 |
| interval-http-0 | after | 0.013664 | 0.000720 |
| interval-http-64 | before | 0.018132 | 0.000482 |
| interval-http-64 | after | 0.017949 | 0.000327 |
| interval-http-256 | before | 0.029842 | 0.000847 |
| interval-http-256 | after | 0.030187 | 0.000798 |
| interval-width-Integer8-64 | before | 0.011616 | 0.000388 |
| interval-width-Integer8-64 | after | 0.011505 | 0.000204 |
| interval-width-Integer8-256 | before | 0.016749 | 0.000187 |
| interval-width-Integer8-256 | after | 0.016834 | 0.000423 |
| interval-width-Integer16-64 | before | 0.011422 | 0.000240 |
| interval-width-Integer16-64 | after | 0.011575 | 0.000217 |
| interval-width-Integer16-256 | before | 0.016541 | 0.000366 |
| interval-width-Integer16-256 | after | 0.016709 | 0.000334 |
| interval-width-Integer32-64 | before | 0.011820 | 0.000106 |
| interval-width-Integer32-64 | after | 0.011286 | 0.000328 |
| interval-width-Integer32-256 | before | 0.016590 | 0.000622 |
| interval-width-Integer32-256 | after | 0.016789 | 0.000453 |
| interval-width-Integer64-64 | before | 0.010944 | 0.000286 |
| interval-width-Integer64-64 | after | 0.011115 | 0.000216 |
| interval-width-Integer64-256 | before | 0.016330 | 0.000095 |
| interval-width-Integer64-256 | after | 0.016290 | 0.000511 |
| interval-width-UnsignedInteger16-64 | before | 0.010878 | 0.000309 |
| interval-width-UnsignedInteger16-64 | after | 0.010815 | 0.000338 |
| interval-width-UnsignedInteger16-256 | before | 0.015722 | 0.000151 |
| interval-width-UnsignedInteger16-256 | after | 0.015977 | 0.000252 |
| interval-width-UnsignedInteger32-64 | before | 0.011452 | 0.000268 |
| interval-width-UnsignedInteger32-64 | after | 0.011483 | 0.000180 |
| interval-width-UnsignedInteger32-256 | before | 0.016232 | 0.000398 |
| interval-width-UnsignedInteger32-256 | after | 0.016141 | 0.000266 |
| interval-width-UnsignedInteger64-64 | before | 0.011301 | 0.000227 |
| interval-width-UnsignedInteger64-64 | after | 0.011355 | 0.000263 |
| interval-width-UnsignedInteger64-256 | before | 0.016127 | 0.000428 |
| interval-width-UnsignedInteger64-256 | after | 0.016306 | 0.000395 |
| property-seven-24-20-1000-all-ok | before | 0.027330 | 0.000489 |
| property-seven-24-20-1000-all-ok | after | 0.027226 | 0.000286 |
| property-seven-24-20-1000-always-error | before | 0.026022 | 0.000404 |
| property-seven-24-20-1000-always-error | after | 0.025372 | 0.001141 |
| property-distinct-24-20-1000-all-ok | before | 0.026358 | 0.000781 |
| property-distinct-24-20-1000-all-ok | after | 0.026319 | 0.000773 |
| property-distinct-24-20-1000-always-error | before | 0.026438 | 0.000547 |
| property-distinct-24-20-1000-always-error | after | 0.026102 | 0.000388 |
| property-zero-24-20-1000-all-ok | before | 0.026943 | 0.000308 |
| property-zero-24-20-1000-all-ok | after | 0.027156 | 0.000513 |
| property-zero-24-20-1000-always-error | before | 0.025374 | 0.000540 |
| property-zero-24-20-1000-always-error | after | 0.025630 | 0.000360 |
| property-max-24-20-1000-all-ok | before | 0.027451 | 0.000353 |
| property-max-24-20-1000-all-ok | after | 0.027541 | 0.000473 |
| property-max-24-20-1000-always-error | before | 0.025516 | 0.000455 |
| property-max-24-20-1000-always-error | after | 0.025559 | 0.000494 |
| order-string-candidates | before | 0.023420 | 0.000395 |
| order-string-candidates | after | 0.023515 | 0.000505 |
| order-string-all-ok | before | 0.026028 | 0.000347 |
| order-string-all-ok | after | 0.026316 | 0.000847 |
| order-string-always-error | before | 0.025449 | 0.000416 |
| order-string-always-error | after | 0.025685 | 0.000567 |
| order-map-candidates | before | 0.024497 | 0.000523 |
| order-map-candidates | after | 0.024290 | 0.000128 |
| order-map-all-ok | before | 0.027926 | 0.000596 |
| order-map-all-ok | after | 0.027620 | 0.001070 |
| order-map-always-error | before | 0.027055 | 0.000221 |
| order-map-always-error | after | 0.027181 | 0.000702 |
| order-record-candidates | before | 0.021985 | 0.000623 |
| order-record-candidates | after | 0.021875 | 0.000459 |
| order-record-all-ok | before | 0.024056 | 0.000343 |
| order-record-all-ok | after | 0.023993 | 0.000612 |
| order-record-always-error | before | 0.023591 | 0.000595 |
| order-record-always-error | after | 0.023782 | 0.000335 |
| build-string-builder-8-0 | before | 0.011756 | 0.000288 |
| build-string-builder-8-0 | after | 0.011590 | 0.000486 |
| build-string-builder-all-8-0 | before | 0.011732 | 0.000319 |
| build-string-builder-all-8-0 | after | 0.011647 | 0.000164 |
| build-string-concatenate-8-0 | before | 0.011645 | 0.000295 |
| build-string-concatenate-8-0 | after | 0.011615 | 0.000217 |
| build-string-join-8-0 | before | 0.011314 | 0.000264 |
| build-string-join-8-0 | after | 0.011163 | 0.000214 |
| build-list-builder-8-0 | before | 0.011831 | 0.000213 |
| build-list-builder-8-0 | after | 0.011838 | 0.000200 |
| build-list-builder-all-8-0 | before | 0.011894 | 0.000287 |
| build-list-builder-all-8-0 | after | 0.011752 | 0.000191 |
| build-list-concatenate-8-0 | before | 0.012304 | 0.000417 |
| build-list-concatenate-8-0 | after | 0.012539 | 0.000146 |
| build-list-fold-8-0 | before | 0.012292 | 0.000184 |
| build-list-fold-8-0 | after | 0.012408 | 0.000172 |
| build-bytes-builder-8-0 | before | 0.011809 | 0.000175 |
| build-bytes-builder-8-0 | after | 0.011678 | 0.000321 |
| build-bytes-builder-all-8-0 | before | 0.011960 | 0.000230 |
| build-bytes-builder-all-8-0 | after | 0.011979 | 0.000353 |
| build-bytes-concatenate-8-0 | before | 0.012264 | 0.000125 |
| build-bytes-concatenate-8-0 | after | 0.012148 | 0.000185 |
| patterns-integer-100 | before | 0.011662 | 0.000331 |
| patterns-integer-100 | after | 0.011533 | 0.000415 |
| codegen-let-100 | before | 0.012752 | 0.000175 |
| codegen-let-100 | after | 0.012881 | 0.000380 |
| external-tests-normal-1 | before | 0.013364 | 0.000546 |
| external-tests-normal-1 | after | 0.013355 | 0.000289 |
| runtime-fib-short | before | 0.015141 | 0.000319 |
| runtime-fib-short | after | 0.014973 | 0.000234 |
| runtime-loop-short | before | 0.020207 | 0.000164 |
| runtime-loop-short | after | 0.020154 | 0.000401 |
| runtime-list-short | before | 0.032168 | 0.000416 |
| runtime-list-short | after | 0.032547 | 0.000286 |
| runtime-tree-short | before | 0.014998 | 0.000382 |
| runtime-tree-short | after | 0.014805 | 0.000483 |
| runtime-eval-short | before | 0.018832 | 0.000907 |
| runtime-eval-short | after | 0.019230 | 0.000241 |
| runtime-string-short | before | 0.013663 | 0.000334 |
| runtime-string-short | after | 0.013689 | 0.000480 |
| runtime-println-short | before | 0.013964 | 0.000245 |
| runtime-println-short | after | 0.013982 | 0.000389 |
| runtime-lines-short | before | 0.013797 | 0.000199 |
| runtime-lines-short | after | 0.013607 | 0.000456 |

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
    "before": "29802d4a83ec95c40c7e43c067919c91b6da0174",
    "after": "6db168c60083ffdfd012f184eb6ec117a1fbbec7"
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
    "before": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite-r50u/target/bench/builds/29802d4a83ec95c40c7e43c067919c91b6da0174-default/build.log",
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite-r50u/target/bench/builds/6db168c60083ffdfd012f184eb6ec117a1fbbec7-default/build.log"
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
| functions-args-1000-0 | 判定不能 | None | 0.0025903207999988355 |
| functions-args-1000-1 | 判定不能 | None | 0.0026695332999992164 |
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
| higher-0-300 | 判定不能 | None | 0.0031313541000002943 |
| higher-1-300 | 判定不能 | None | 0.0034183667000007747 |
| classes-300 | 判定不能 | None | 0.0041870041999999335 |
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
| interval-range-64 | 判定不能 | None | 0.002755525000000603 |
| interval-range-256 | 判定不能 | None | 0.006745829100000833 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.0029842416000008145 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.002 |
| interval-width-Integer32-64 | 達成 | -0.0005339589999948657 | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.002 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.0027329667000003614 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.002602174999998397 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.0026357958000005513 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0026437874999999168 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.0026942625000003773 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.002537354099999334 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.002745129099997712 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.0025515624999997047 |
| order-string-candidates | 判定不能 | None | 0.0023419958999994607 |
| order-string-all-ok | 判定不能 | None | 0.00260276660000045 |
| order-string-always-error | 判定不能 | None | 0.002544904200001952 |
| order-map-candidates | 判定不能 | None | 0.0024497083999989403 |
| order-map-all-ok | 判定不能 | None | 0.0027926083000011205 |
| order-map-always-error | 判定不能 | None | 0.002705462500000522 |
| order-record-candidates | 判定不能 | None | 0.002198474999997302 |
| order-record-all-ok | 判定不能 | None | 0.0024056292000011583 |
| order-record-always-error | 判定不能 | None | 0.0023590667000007674 |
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
| runtime-loop-short | 判定不能 | None | 0.0020206666999996515 |
| runtime-list-short | 判定不能 | None | 0.003216762499999959 |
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
    "verify": 0.48341891700002293,
    "cli": 4.118532292000026,
    "warmup": 0.48972261899996283,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 1.2667658330000222,
    "cli": 10.056379997000022,
    "warmup": 1.277167499999905,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8709165409999855,
    "cli": 6.248911085000032,
    "warmup": 0.8761030430001142,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.25758541700000137,
    "cli": 2.5298777090000613,
    "warmup": 0.26250212499985537,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.047634917000010546,
    "cli": 0.22043566700000383,
    "warmup": 0.02289925000002313,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.02655212499999493,
    "cli": 0.23662441600001216,
    "warmup": 0.025957666000010704,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 1.0709000008546354e-05,
    "cli": 3.207999981214016e-06,
    "warmup": 0,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.031755540999995446,
    "cli": 0.24368674999999484,
    "warmup": 0.027176125000011098,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.13155749900002434
  },
  "runtime": {
    "verify": 0.28460862500000417,
    "cli": 2.3142259590000265,
    "warmup": 0.28783737599994197,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
