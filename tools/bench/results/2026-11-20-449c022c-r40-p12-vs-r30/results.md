# 版どうしの性能比較

候補: `449c022c82cca171be153fa39c0c02cd3ba5bd9f`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009542 | 0.000364 |
| functions-main-0-0 | after | 0.010072 | 0.000110 |
| functions-main-0-1 | before | 0.009596 | 0.000486 |
| functions-main-0-1 | after | 0.010450 | 0.000408 |
| functions-main-64-0 | before | 0.010488 | 0.000481 |
| functions-main-64-0 | after | 0.010882 | 0.000116 |
| functions-main-256-0 | before | 0.011869 | 0.000221 |
| functions-main-256-0 | after | 0.012436 | 0.000316 |
| functions-main-1000-0 | before | 0.017923 | 0.002180 |
| functions-main-1000-0 | after | 0.018619 | 0.000167 |
| functions-main-1000-1 | before | 0.017921 | 0.000243 |
| functions-main-1000-1 | after | 0.018459 | 0.000549 |
| functions-args-0-0 | before | 0.009483 | 0.000667 |
| functions-args-0-0 | after | 0.010151 | 0.000248 |
| functions-args-0-1 | before | 0.009364 | 0.000235 |
| functions-args-0-1 | after | 0.009950 | 0.000200 |
| functions-args-1000-0 | before | 0.026606 | 0.000257 |
| functions-args-1000-0 | after | 0.027513 | 0.000250 |
| functions-args-1000-1 | before | 0.026240 | 0.000417 |
| functions-args-1000-1 | after | 0.027393 | 0.000560 |
| functions-modules-0-0 | before | 0.010118 | 0.000445 |
| functions-modules-0-0 | after | 0.010227 | 0.000263 |
| functions-modules-0-1 | before | 0.009759 | 0.000325 |
| functions-modules-0-1 | after | 0.010107 | 0.000324 |
| functions-modules-1000-0 | before | 0.018309 | 0.000159 |
| functions-modules-1000-0 | after | 0.019612 | 0.000368 |
| functions-modules-1000-1 | before | 0.019000 | 0.000528 |
| functions-modules-1000-1 | after | 0.019661 | 0.000369 |
| existing-fib | before | 0.011549 | 0.000367 |
| existing-fib | after | 0.011959 | 0.000122 |
| existing-loop | before | 0.011322 | 0.000314 |
| existing-loop | after | 0.011751 | 0.000334 |
| existing-string | before | 0.011874 | 0.000383 |
| existing-string | after | 0.012317 | 0.000112 |
| higher-0-0 | before | 0.009373 | 0.000266 |
| higher-0-0 | after | 0.010002 | 0.000442 |
| higher-1-0 | before | 0.009557 | 0.000160 |
| higher-1-0 | after | 0.010139 | 0.000142 |
| classes-0 | before | 0.012695 | 0.000173 |
| classes-0 | after | 0.013364 | 0.000322 |
| higher-0-300 | before | 0.031206 | 0.000658 |
| higher-0-300 | after | 0.031608 | 0.001119 |
| higher-1-300 | before | 0.033871 | 0.000727 |
| higher-1-300 | after | 0.035214 | 0.000923 |
| classes-300 | before | 0.040399 | 0.001387 |
| classes-300 | after | 0.042332 | 0.000514 |
| depth-0-8 | before | 0.010895 | 0.000212 |
| depth-0-8 | after | 0.011592 | 0.000288 |
| depth-1-8 | before | 0.011611 | 0.000341 |
| depth-1-8 | after | 0.011705 | 0.000272 |
| f1-nofail-call | before | 0.009588 | 0.000108 |
| f1-nofail-call | after | 0.010153 | 0.000352 |
| f1-join-effects | before | 0.009336 | 0.000355 |
| f1-join-effects | after | 0.010184 | 0.000351 |
| control-16.3 | before | 0.009861 | 0.000402 |
| control-16.3 | after | 0.010333 | 0.000307 |
| interval-bind-64 | before | 0.010088 | 0.000327 |
| interval-bind-64 | after | 0.010482 | 0.000223 |
| interval-bind-256 | before | 0.010716 | 0.000244 |
| interval-bind-256 | after | 0.010653 | 0.000143 |
| interval-add-64 | before | 0.009864 | 0.000262 |
| interval-add-64 | after | 0.010504 | 0.000583 |
| interval-add-256 | before | 0.012406 | 0.000257 |
| interval-add-256 | after | 0.013190 | 0.000396 |
| interval-flow-64 | before | 0.011385 | 0.000394 |
| interval-flow-64 | after | 0.011668 | 0.000488 |
| interval-flow-256 | before | 0.015852 | 0.000556 |
| interval-flow-256 | after | 0.016583 | 0.000335 |
| interval-range-0 | before | 0.013104 | 0.000395 |
| interval-range-0 | after | 0.013914 | 0.000428 |
| interval-range-64 | before | 0.020255 | 0.000552 |
| interval-range-64 | after | 0.027546 | 0.000423 |
| interval-range-256 | before | 0.041862 | 0.000447 |
| interval-range-256 | after | 0.069247 | 0.001001 |
| interval-http-0 | before | 0.012824 | 0.000315 |
| interval-http-0 | after | 0.013637 | 0.000266 |
| interval-http-64 | before | 0.019164 | 0.000214 |
| interval-http-64 | after | 0.018521 | 0.000370 |
| interval-http-256 | before | 0.035643 | 0.000250 |
| interval-http-256 | after | 0.030406 | 0.000638 |
| interval-width-Integer8-64 | before | 0.011234 | 0.000296 |
| interval-width-Integer8-64 | after | 0.011938 | 0.000418 |
| interval-width-Integer8-256 | before | 0.016864 | 0.000464 |
| interval-width-Integer8-256 | after | 0.017795 | 0.002288 |
| interval-width-Integer16-64 | before | 0.011035 | 0.000317 |
| interval-width-Integer16-64 | after | 0.011732 | 0.000434 |
| interval-width-Integer16-256 | before | 0.016623 | 0.000485 |
| interval-width-Integer16-256 | after | 0.017380 | 0.000282 |
| interval-width-Integer32-64 | before | 0.011511 | 0.000294 |
| interval-width-Integer32-64 | after | 0.011985 | 0.000521 |
| interval-width-Integer32-256 | before | 0.016677 | 0.000280 |
| interval-width-Integer32-256 | after | 0.017081 | 0.000326 |
| interval-width-Integer64-64 | before | 0.011336 | 0.000094 |
| interval-width-Integer64-64 | after | 0.011840 | 0.000399 |
| interval-width-Integer64-256 | before | 0.016950 | 0.000260 |
| interval-width-Integer64-256 | after | 0.017686 | 0.000316 |
| interval-width-UnsignedInteger16-64 | before | 0.010634 | 0.000257 |
| interval-width-UnsignedInteger16-64 | after | 0.011408 | 0.000303 |
| interval-width-UnsignedInteger16-256 | before | 0.016087 | 0.000376 |
| interval-width-UnsignedInteger16-256 | after | 0.016892 | 0.000268 |
| interval-width-UnsignedInteger32-64 | before | 0.011574 | 0.000296 |
| interval-width-UnsignedInteger32-64 | after | 0.012185 | 0.000405 |
| interval-width-UnsignedInteger32-256 | before | 0.015701 | 0.000536 |
| interval-width-UnsignedInteger32-256 | after | 0.016614 | 0.000486 |
| interval-width-UnsignedInteger64-64 | before | 0.010813 | 0.002280 |
| interval-width-UnsignedInteger64-64 | after | 0.011326 | 0.000343 |
| interval-width-UnsignedInteger64-256 | before | 0.016468 | 0.000359 |
| interval-width-UnsignedInteger64-256 | after | 0.017035 | 0.000431 |
| property-seven-24-20-1000-all-ok | before | 0.027093 | 0.000392 |
| property-seven-24-20-1000-all-ok | after | 0.028159 | 0.000118 |
| property-seven-24-20-1000-always-error | before | 0.025465 | 0.000388 |
| property-seven-24-20-1000-always-error | after | 0.026190 | 0.000500 |
| property-distinct-24-20-1000-all-ok | before | 0.025842 | 0.000060 |
| property-distinct-24-20-1000-all-ok | after | 0.026946 | 0.000596 |
| property-distinct-24-20-1000-always-error | before | 0.025421 | 0.000218 |
| property-distinct-24-20-1000-always-error | after | 0.026735 | 0.000592 |
| property-zero-24-20-1000-all-ok | before | 0.026107 | 0.000526 |
| property-zero-24-20-1000-all-ok | after | 0.027459 | 0.000672 |
| property-zero-24-20-1000-always-error | before | 0.025075 | 0.000468 |
| property-zero-24-20-1000-always-error | after | 0.026195 | 0.000772 |
| property-max-24-20-1000-all-ok | before | 0.026454 | 0.000767 |
| property-max-24-20-1000-all-ok | after | 0.027764 | 0.000182 |
| property-max-24-20-1000-always-error | before | 0.025439 | 0.000787 |
| property-max-24-20-1000-always-error | after | 0.026488 | 0.000660 |
| order-string-candidates | before | 0.021807 | 0.000523 |
| order-string-candidates | after | 0.023268 | 0.000861 |
| order-string-all-ok | before | 0.025398 | 0.000622 |
| order-string-all-ok | after | 0.025972 | 0.000373 |
| order-string-always-error | before | 0.024023 | 0.000655 |
| order-string-always-error | after | 0.025681 | 0.001290 |
| order-map-candidates | before | 0.022101 | 0.000701 |
| order-map-candidates | after | 0.024268 | 0.000590 |
| order-map-all-ok | before | 0.025530 | 0.000960 |
| order-map-all-ok | after | 0.027046 | 0.000788 |
| order-map-always-error | before | 0.025846 | 0.000556 |
| order-map-always-error | after | 0.027119 | 0.000750 |
| order-record-candidates | before | 0.019864 | 0.000242 |
| order-record-candidates | after | 0.021567 | 0.000797 |
| order-record-all-ok | before | 0.022975 | 0.000358 |
| order-record-all-ok | after | 0.023863 | 0.000631 |
| order-record-always-error | before | 0.022827 | 0.000647 |
| order-record-always-error | after | 0.023581 | 0.000732 |
| build-string-builder-8-0 | before | 0.010854 | 0.000307 |
| build-string-builder-8-0 | after | 0.011506 | 0.000454 |
| build-string-builder-all-8-0 | before | 0.011396 | 0.000347 |
| build-string-builder-all-8-0 | after | 0.012029 | 0.000176 |
| build-string-concatenate-8-0 | before | 0.010493 | 0.000330 |
| build-string-concatenate-8-0 | after | 0.011055 | 0.000434 |
| build-string-join-8-0 | before | 0.010744 | 0.000508 |
| build-string-join-8-0 | after | 0.011084 | 0.000254 |
| build-list-builder-8-0 | before | 0.011096 | 0.000422 |
| build-list-builder-8-0 | after | 0.011794 | 0.000112 |
| build-list-builder-all-8-0 | before | 0.010858 | 0.000343 |
| build-list-builder-all-8-0 | after | 0.011709 | 0.000280 |
| build-list-concatenate-8-0 | before | 0.011355 | 0.000626 |
| build-list-concatenate-8-0 | after | 0.012349 | 0.000192 |
| build-list-fold-8-0 | before | 0.011627 | 0.000330 |
| build-list-fold-8-0 | after | 0.012539 | 0.000322 |
| build-bytes-builder-8-0 | before | 0.010700 | 0.000208 |
| build-bytes-builder-8-0 | after | 0.011331 | 0.000248 |
| build-bytes-builder-all-8-0 | before | 0.010815 | 0.000227 |
| build-bytes-builder-all-8-0 | after | 0.011765 | 0.000279 |
| build-bytes-concatenate-8-0 | before | 0.011220 | 0.000184 |
| build-bytes-concatenate-8-0 | after | 0.012171 | 0.000302 |
| patterns-integer-100 | before | 0.011093 | 0.000372 |
| patterns-integer-100 | after | 0.011350 | 0.000071 |
| codegen-let-100 | before | 0.012165 | 0.000384 |
| codegen-let-100 | after | 0.012548 | 0.000453 |
| external-tests-normal-1 | before | 0.012965 | 0.000167 |
| external-tests-normal-1 | after | 0.013648 | 0.000268 |
| runtime-fib-short | before | 0.014418 | 0.000548 |
| runtime-fib-short | after | 0.015089 | 0.000424 |
| runtime-loop-short | before | 0.019775 | 0.000411 |
| runtime-loop-short | after | 0.019919 | 0.000282 |
| runtime-list-short | before | 0.027915 | 0.000215 |
| runtime-list-short | after | 0.055281 | 0.000312 |
| runtime-tree-short | before | 0.014609 | 0.000653 |
| runtime-tree-short | after | 0.014949 | 0.001003 |
| runtime-eval-short | before | 0.019902 | 0.000193 |
| runtime-eval-short | after | 0.019524 | 0.000288 |
| runtime-string-short | before | 0.013020 | 0.000603 |
| runtime-string-short | after | 0.013539 | 0.000448 |
| runtime-println-short | before | 0.013560 | 0.000651 |
| runtime-println-short | after | 0.014020 | 0.000343 |
| runtime-lines-short | before | 0.012756 | 0.000494 |
| runtime-lines-short | after | 0.014141 | 0.000438 |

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
    "after": "449c022c82cca171be153fa39c0c02cd3ba5bd9f"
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
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite/target/bench/builds/449c022c82cca171be153fa39c0c02cd3ba5bd9f-default/build.log"
  }
}
```

## 目標

| 目標 | 判定 | 値 | 上限 |
|---|---|---:|---:|
| functions-main-0-0 | 達成 | 0.0005302079999864873 | 0.002 |
| functions-main-0-1 | 判定不能 | None | 0.002 |
| functions-main-64-0 | 判定不能 | None | 0.002 |
| functions-main-256-0 | 達成 | 0.000567041000010704 | 0.002 |
| functions-main-1000-0 | 判定不能 | None | 0.002 |
| functions-main-1000-1 | 判定不能 | None | 0.002 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 達成 | 0.0005861660000050506 | 0.002 |
| functions-args-1000-0 | 達成 | 0.0009069159999910426 | 0.00266058340000086 |
| functions-args-1000-1 | 達成 | 0.0011523760000073935 | 0.0026240165999993795 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 達成 | 0.00130283400000053 | 0.002 |
| functions-modules-1000-1 | 判定不能 | None | 0.002 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 達成 | 0.0005820420000048898 | 0.002 |
| classes-0 | 達成 | 0.0006691669999980832 | 0.002 |
| higher-0-300 | 判定不能 | None | 0.0031206374999996457 |
| higher-1-300 | 判定不能 | None | 0.0033870542000002503 |
| classes-300 | 達成 | 0.0019333750000072314 | 0.004039883400000122 |
| depth-0-8 | 達成 | 0.000696208000007914 | 0.002 |
| depth-1-8 | 判定不能 | None | 0.002 |
| f1-nofail-call | 達成 | 0.0005643329999998059 | 0.002 |
| f1-join-effects | 達成 | 0.0008484160000108432 | 0.002 |
| control-16.3 | 判定不能 | None | 0.002 |
| interval-bind-64 | 判定不能 | None | 0.002 |
| interval-bind-256 | 判定不能 | None | 0.002 |
| interval-add-64 | 判定不能 | None | 0.002 |
| interval-add-256 | 達成 | 0.0007843759999985878 | 0.002 |
| interval-flow-64 | 判定不能 | None | 0.002 |
| interval-flow-256 | 判定不能 | None | 0.002 |
| interval-range-0 | 判定不能 | None | 0.002 |
| interval-range-64 | 退行の疑い | 0.007290332999986049 | 0.0020255209000012543 |
| interval-range-256 | 退行の疑い | 0.02738491600000259 | 0.004186241700000437 |
| interval-http-0 | 達成 | 0.0008131660000003649 | 0.002 |
| interval-http-64 | 達成 | -0.0006425830000011956 | 0.002 |
| interval-http-256 | 達成 | -0.005237209000014786 | 0.0035643459000013426 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.002 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.002 |
| interval-width-Integer64-64 | 達成 | 0.0005038319999925989 | 0.002 |
| interval-width-Integer64-256 | 達成 | 0.0007361249999888742 | 0.002 |
| interval-width-UnsignedInteger16-64 | 達成 | 0.0007739179999930457 | 0.002 |
| interval-width-UnsignedInteger16-256 | 達成 | 0.0008047500000003538 | 0.002 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002 |
| property-seven-24-20-1000-all-ok | 達成 | 0.0010663750000077243 | 0.002709274999999423 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.0025464541999994598 |
| property-distinct-24-20-1000-all-ok | 達成 | 0.0011047500000103128 | 0.0025841666999994574 |
| property-distinct-24-20-1000-always-error | 達成 | 0.0013142500000071777 | 0.0025420749999995 |
| property-zero-24-20-1000-all-ok | 達成 | 0.0013519999999829224 | 0.002610712500001 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.002507491599999412 |
| property-max-24-20-1000-all-ok | 達成 | 0.0013102089999961208 | 0.002645370800000535 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.00254390409999985 |
| order-string-candidates | 達成 | 0.0014611249999916254 | 0.0021806583000000047 |
| order-string-all-ok | 判定不能 | None | 0.0025397999999995594 |
| order-string-always-error | 判定不能 | None | 0.002402262500000063 |
| order-map-candidates | 達成 | 0.0021674159999918174 | 0.0022100500000007627 |
| order-map-all-ok | 判定不能 | None | 0.0025529957999992805 |
| order-map-always-error | 判定不能 | None | 0.0025846333000004054 |
| order-record-candidates | 達成 | 0.0017029579999956468 | 0.002 |
| order-record-all-ok | 判定不能 | None | 0.002297529199999815 |
| order-record-always-error | 判定不能 | None | 0.0022827417000002015 |
| build-string-builder-8-0 | 判定不能 | None | 0.002 |
| build-string-builder-all-8-0 | 達成 | 0.0006339579999945499 | 0.002 |
| build-string-concatenate-8-0 | 判定不能 | None | 0.002 |
| build-string-join-8-0 | 判定不能 | None | 0.002 |
| build-list-builder-8-0 | 達成 | 0.0006974589999941827 | 0.002 |
| build-list-builder-all-8-0 | 達成 | 0.0008508749999975862 | 0.002 |
| build-list-concatenate-8-0 | 達成 | 0.000994458999997505 | 0.002 |
| build-list-fold-8-0 | 達成 | 0.0009112490000120488 | 0.002 |
| build-bytes-builder-8-0 | 達成 | 0.000631251000015709 | 0.002 |
| build-bytes-builder-all-8-0 | 達成 | 0.0009494989999723202 | 0.002 |
| build-bytes-concatenate-8-0 | 達成 | 0.0009509580000042206 | 0.002 |
| runtime-fib-short | 判定不能 | None | 0.002 |
| runtime-loop-short | 判定不能 | None | 0.002 |
| runtime-list-short | 退行の疑い | 0.02736645899997825 | 0.002791487500002177 |
| runtime-tree-short | 判定不能 | None | 0.002 |
| runtime-eval-short | 判定不能 | None | 0.002 |
| runtime-string-short | 判定不能 | None | 0.002 |
| runtime-println-short | 判定不能 | None | 0.002 |
| runtime-lines-short | 達成 | 0.001385042000009662 | 0.002 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.002 |
| bridge-shared-8 | 判定不能 | None | None |
| external-tests-normal-1 | 達成 | 0.0006835830000113674 | 0.002 |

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
    "verify": 0.5047810419999905,
    "cli": 4.185562876000006,
    "warmup": 0.49856129000004046,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 1.2733096250000102,
    "cli": 9.94611558500003,
    "warmup": 1.2554109179999529,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8694880420000004,
    "cli": 6.151019876000035,
    "warmup": 0.8646692539999918,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.25580570900000055,
    "cli": 2.4320383760000652,
    "warmup": 0.2532107099999763,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.05010383399999796,
    "cli": 0.2095672499999921,
    "warmup": 0.022615375000015092,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.025111250000009022,
    "cli": 0.22988004199999068,
    "warmup": 0.024450542000010955,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 8.749999992119228e-06,
    "cli": 3.958000007742157e-06,
    "warmup": 0,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.03243041700000049,
    "cli": 0.24288754099998755,
    "warmup": 0.02754462499999022,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.13428583300003538
  },
  "runtime": {
    "verify": 0.3135293329999911,
    "cli": 2.3771352919999913,
    "warmup": 0.304780041000015,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
