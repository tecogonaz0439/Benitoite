# 版どうしの性能比較

候補: `551db9c4fbff60e6da70fe4de0266308d26c98d7`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009751 | 0.000330 |
| functions-main-0-0 | after | 0.009643 | 0.000343 |
| functions-main-0-1 | before | 0.009655 | 0.000317 |
| functions-main-0-1 | after | 0.009524 | 0.000344 |
| functions-main-64-0 | before | 0.010074 | 0.000153 |
| functions-main-64-0 | after | 0.009814 | 0.000077 |
| functions-main-256-0 | before | 0.011284 | 0.000243 |
| functions-main-256-0 | after | 0.011375 | 0.000133 |
| functions-main-1000-0 | before | 0.017336 | 0.000331 |
| functions-main-1000-0 | after | 0.017863 | 0.000414 |
| functions-main-1000-1 | before | 0.017910 | 0.000405 |
| functions-main-1000-1 | after | 0.017692 | 0.000371 |
| functions-args-0-0 | before | 0.009764 | 0.000236 |
| functions-args-0-0 | after | 0.009843 | 0.000380 |
| functions-args-0-1 | before | 0.009723 | 0.000206 |
| functions-args-0-1 | after | 0.009605 | 0.000190 |
| functions-args-1000-0 | before | 0.026463 | 0.000601 |
| functions-args-1000-0 | after | 0.026744 | 0.000475 |
| functions-args-1000-1 | before | 0.026729 | 0.001047 |
| functions-args-1000-1 | after | 0.025931 | 0.000960 |
| functions-modules-0-0 | before | 0.009595 | 0.000266 |
| functions-modules-0-0 | after | 0.009114 | 0.000122 |
| functions-modules-0-1 | before | 0.009595 | 0.000354 |
| functions-modules-0-1 | after | 0.010148 | 0.001116 |
| functions-modules-1000-0 | before | 0.018665 | 0.000211 |
| functions-modules-1000-0 | after | 0.018619 | 0.000654 |
| functions-modules-1000-1 | before | 0.019127 | 0.001035 |
| functions-modules-1000-1 | after | 0.019016 | 0.000266 |
| existing-fib | before | 0.011677 | 0.000316 |
| existing-fib | after | 0.011470 | 0.000413 |
| existing-loop | before | 0.011497 | 0.000094 |
| existing-loop | after | 0.011384 | 0.000388 |
| existing-string | before | 0.011510 | 0.000331 |
| existing-string | after | 0.011228 | 0.000393 |
| higher-0-0 | before | 0.009558 | 0.000516 |
| higher-0-0 | after | 0.009478 | 0.000203 |
| higher-1-0 | before | 0.009540 | 0.000293 |
| higher-1-0 | after | 0.009440 | 0.000188 |
| classes-0 | before | 0.012150 | 0.000715 |
| classes-0 | after | 0.011950 | 0.000278 |
| higher-0-300 | before | 0.031538 | 0.000852 |
| higher-0-300 | after | 0.031378 | 0.000637 |
| higher-1-300 | before | 0.033859 | 0.000648 |
| higher-1-300 | after | 0.033515 | 0.000567 |
| classes-300 | before | 0.039933 | 0.001340 |
| classes-300 | after | 0.041465 | 0.001360 |
| depth-0-8 | before | 0.010545 | 0.000149 |
| depth-0-8 | after | 0.010342 | 0.000172 |
| depth-1-8 | before | 0.010662 | 0.000321 |
| depth-1-8 | after | 0.010761 | 0.000302 |
| f1-nofail-call | before | 0.010077 | 0.000242 |
| f1-nofail-call | after | 0.009894 | 0.000280 |
| f1-join-effects | before | 0.009789 | 0.000449 |
| f1-join-effects | after | 0.010037 | 0.000304 |
| control-16.3 | before | 0.009788 | 0.000268 |
| control-16.3 | after | 0.009633 | 0.000326 |
| interval-bind-64 | before | 0.010052 | 0.000267 |
| interval-bind-64 | after | 0.009825 | 0.000420 |
| interval-bind-256 | before | 0.010485 | 0.000081 |
| interval-bind-256 | after | 0.010340 | 0.000276 |
| interval-add-64 | before | 0.009902 | 0.000320 |
| interval-add-64 | after | 0.009532 | 0.000327 |
| interval-add-256 | before | 0.011717 | 0.000240 |
| interval-add-256 | after | 0.011915 | 0.000301 |
| interval-flow-64 | before | 0.010832 | 0.000119 |
| interval-flow-64 | after | 0.010759 | 0.000129 |
| interval-flow-256 | before | 0.015702 | 0.000350 |
| interval-flow-256 | after | 0.016040 | 0.000437 |
| interval-range-0 | before | 0.012663 | 0.000120 |
| interval-range-0 | after | 0.013053 | 0.000259 |
| interval-range-64 | before | 0.026320 | 0.001016 |
| interval-range-64 | after | 0.026671 | 0.000412 |
| interval-range-256 | before | 0.066053 | 0.001659 |
| interval-range-256 | after | 0.067496 | 0.001576 |
| interval-http-0 | before | 0.012724 | 0.000205 |
| interval-http-0 | after | 0.012771 | 0.000320 |
| interval-http-64 | before | 0.017933 | 0.000270 |
| interval-http-64 | after | 0.017730 | 0.000846 |
| interval-http-256 | before | 0.029820 | 0.000256 |
| interval-http-256 | after | 0.030057 | 0.000663 |
| interval-width-Integer8-64 | before | 0.011478 | 0.000288 |
| interval-width-Integer8-64 | after | 0.011419 | 0.000528 |
| interval-width-Integer8-256 | before | 0.016851 | 0.000122 |
| interval-width-Integer8-256 | after | 0.016893 | 0.000265 |
| interval-width-Integer16-64 | before | 0.012478 | 0.001304 |
| interval-width-Integer16-64 | after | 0.012063 | 0.004002 |
| interval-width-Integer16-256 | before | 0.016465 | 0.000406 |
| interval-width-Integer16-256 | after | 0.016252 | 0.000622 |
| interval-width-Integer32-64 | before | 0.010834 | 0.000282 |
| interval-width-Integer32-64 | after | 0.010901 | 0.000553 |
| interval-width-Integer32-256 | before | 0.016710 | 0.000359 |
| interval-width-Integer32-256 | after | 0.016174 | 0.000510 |
| interval-width-Integer64-64 | before | 0.011547 | 0.000299 |
| interval-width-Integer64-64 | after | 0.011573 | 0.000206 |
| interval-width-Integer64-256 | before | 0.016516 | 0.000543 |
| interval-width-Integer64-256 | after | 0.016822 | 0.000515 |
| interval-width-UnsignedInteger16-64 | before | 0.011423 | 0.000410 |
| interval-width-UnsignedInteger16-64 | after | 0.011569 | 0.000383 |
| interval-width-UnsignedInteger16-256 | before | 0.016029 | 0.000450 |
| interval-width-UnsignedInteger16-256 | after | 0.016087 | 0.000389 |
| interval-width-UnsignedInteger32-64 | before | 0.011019 | 0.000485 |
| interval-width-UnsignedInteger32-64 | after | 0.011071 | 0.000184 |
| interval-width-UnsignedInteger32-256 | before | 0.015560 | 0.000321 |
| interval-width-UnsignedInteger32-256 | after | 0.015716 | 0.000495 |
| interval-width-UnsignedInteger64-64 | before | 0.011513 | 0.000224 |
| interval-width-UnsignedInteger64-64 | after | 0.011215 | 0.000385 |
| interval-width-UnsignedInteger64-256 | before | 0.016467 | 0.000296 |
| interval-width-UnsignedInteger64-256 | after | 0.016297 | 0.000355 |
| property-seven-24-20-1000-all-ok | before | 0.026775 | 0.000590 |
| property-seven-24-20-1000-all-ok | after | 0.027160 | 0.000411 |
| property-seven-24-20-1000-always-error | before | 0.025508 | 0.001254 |
| property-seven-24-20-1000-always-error | after | 0.025386 | 0.000661 |
| property-distinct-24-20-1000-all-ok | before | 0.025841 | 0.001267 |
| property-distinct-24-20-1000-all-ok | after | 0.025693 | 0.000651 |
| property-distinct-24-20-1000-always-error | before | 0.024935 | 0.000469 |
| property-distinct-24-20-1000-always-error | after | 0.024961 | 0.000870 |
| property-zero-24-20-1000-all-ok | before | 0.026665 | 0.000489 |
| property-zero-24-20-1000-all-ok | after | 0.026962 | 0.000692 |
| property-zero-24-20-1000-always-error | before | 0.025556 | 0.000412 |
| property-zero-24-20-1000-always-error | after | 0.025220 | 0.000565 |
| property-max-24-20-1000-all-ok | before | 0.026798 | 0.000467 |
| property-max-24-20-1000-all-ok | after | 0.027172 | 0.000491 |
| property-max-24-20-1000-always-error | before | 0.024657 | 0.000664 |
| property-max-24-20-1000-always-error | after | 0.024754 | 0.000344 |
| order-string-candidates | before | 0.022436 | 0.000201 |
| order-string-candidates | after | 0.022732 | 0.000412 |
| order-string-all-ok | before | 0.025545 | 0.000390 |
| order-string-all-ok | after | 0.025636 | 0.000280 |
| order-string-always-error | before | 0.024998 | 0.000338 |
| order-string-always-error | after | 0.024572 | 0.000750 |
| order-map-candidates | before | 0.023531 | 0.000421 |
| order-map-candidates | after | 0.023302 | 0.000460 |
| order-map-all-ok | before | 0.026517 | 0.000404 |
| order-map-all-ok | after | 0.026236 | 0.000418 |
| order-map-always-error | before | 0.026634 | 0.000489 |
| order-map-always-error | after | 0.027013 | 0.000721 |
| order-record-candidates | before | 0.021091 | 0.000466 |
| order-record-candidates | after | 0.021497 | 0.000635 |
| order-record-all-ok | before | 0.024242 | 0.000523 |
| order-record-all-ok | after | 0.023764 | 0.000219 |
| order-record-always-error | before | 0.023765 | 0.001104 |
| order-record-always-error | after | 0.023373 | 0.000331 |
| build-string-builder-8-0 | before | 0.010900 | 0.000129 |
| build-string-builder-8-0 | after | 0.010912 | 0.000139 |
| build-string-builder-all-8-0 | before | 0.011344 | 0.000453 |
| build-string-builder-all-8-0 | after | 0.011087 | 0.000304 |
| build-string-concatenate-8-0 | before | 0.011509 | 0.008865 |
| build-string-concatenate-8-0 | after | 0.011530 | 0.000910 |
| build-string-join-8-0 | before | 0.011349 | 0.000496 |
| build-string-join-8-0 | after | 0.011235 | 0.000225 |
| build-list-builder-8-0 | before | 0.010820 | 0.000308 |
| build-list-builder-8-0 | after | 0.011027 | 0.000357 |
| build-list-builder-all-8-0 | before | 0.011047 | 0.000318 |
| build-list-builder-all-8-0 | after | 0.010934 | 0.000430 |
| build-list-concatenate-8-0 | before | 0.012235 | 0.000209 |
| build-list-concatenate-8-0 | after | 0.012380 | 0.000267 |
| build-list-fold-8-0 | before | 0.012083 | 0.000441 |
| build-list-fold-8-0 | after | 0.012073 | 0.000194 |
| build-bytes-builder-8-0 | before | 0.011484 | 0.000403 |
| build-bytes-builder-8-0 | after | 0.011563 | 0.000269 |
| build-bytes-builder-all-8-0 | before | 0.011855 | 0.000480 |
| build-bytes-builder-all-8-0 | after | 0.011926 | 0.000245 |
| build-bytes-concatenate-8-0 | before | 0.012013 | 0.000336 |
| build-bytes-concatenate-8-0 | after | 0.012142 | 0.000469 |
| patterns-integer-100 | before | 0.011184 | 0.000197 |
| patterns-integer-100 | after | 0.011000 | 0.000476 |
| codegen-let-100 | before | 0.012532 | 0.000601 |
| codegen-let-100 | after | 0.012320 | 0.000421 |
| external-tests-normal-1 | before | 0.013004 | 0.000476 |
| external-tests-normal-1 | after | 0.012863 | 0.000216 |
| runtime-fib-short | before | 0.014554 | 0.000332 |
| runtime-fib-short | after | 0.014415 | 0.000173 |
| runtime-loop-short | before | 0.019355 | 0.000245 |
| runtime-loop-short | after | 0.019377 | 0.000398 |
| runtime-list-short | before | 0.031792 | 0.000905 |
| runtime-list-short | after | 0.032004 | 0.000449 |
| runtime-tree-short | before | 0.015307 | 0.000454 |
| runtime-tree-short | after | 0.015318 | 0.000230 |
| runtime-eval-short | before | 0.019181 | 0.000158 |
| runtime-eval-short | after | 0.019111 | 0.000309 |
| runtime-string-short | before | 0.013698 | 0.000641 |
| runtime-string-short | after | 0.013848 | 0.000469 |
| runtime-println-short | before | 0.013150 | 0.000272 |
| runtime-println-short | after | 0.013227 | 0.000236 |
| runtime-lines-short | before | 0.012558 | 0.000290 |
| runtime-lines-short | after | 0.012324 | 0.000459 |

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
    "before": "8cfa96f4326542dfc0a6030a11f73c2702348afb",
    "after": "551db9c4fbff60e6da70fe4de0266308d26c98d7"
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
    "before": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite-r50u/target/bench/builds/8cfa96f4326542dfc0a6030a11f73c2702348afb-default/build.log",
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite-r50u/target/bench/builds/551db9c4fbff60e6da70fe4de0266308d26c98d7-default/build.log"
  }
}
```

## 目標

| 目標 | 判定 | 値 | 上限 |
|---|---|---:|---:|
| functions-main-0-0 | 判定不能 | None | 0.002 |
| functions-main-0-1 | 判定不能 | None | 0.002 |
| functions-main-64-0 | 達成 | -0.0002601669999933165 | 0.002 |
| functions-main-256-0 | 判定不能 | None | 0.002 |
| functions-main-1000-0 | 判定不能 | None | 0.002 |
| functions-main-1000-1 | 判定不能 | None | 0.002 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0026463459000012793 |
| functions-args-1000-1 | 判定不能 | None | 0.002672858299999348 |
| functions-modules-0-0 | 達成 | -0.00048099900001830065 | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002 |
| functions-modules-1000-1 | 判定不能 | None | 0.002 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.002 |
| higher-0-300 | 判定不能 | None | 0.0031537582999987992 |
| higher-1-300 | 判定不能 | None | 0.003385945900001275 |
| classes-300 | 判定不能 | None | 0.003993349999998941 |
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
| interval-range-0 | 達成 | 0.00039041700000552737 | 0.002 |
| interval-range-64 | 判定不能 | None | 0.0026320083999991084 |
| interval-range-256 | 判定不能 | None | 0.006605312499999627 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.0029820334000021376 |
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
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.0026774541999998293 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.002550775000000272 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.0025841124999999468 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0024934666000007155 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.002666504199999054 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.0025556292000004535 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.002679787499999975 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.0024656583000023605 |
| order-string-candidates | 判定不能 | None | 0.0022435916999995697 |
| order-string-all-ok | 判定不能 | None | 0.0025544749999994567 |
| order-string-always-error | 判定不能 | None | 0.0024998332999985 |
| order-map-candidates | 判定不能 | None | 0.0023530958000009153 |
| order-map-all-ok | 判定不能 | None | 0.0026516874999998664 |
| order-map-always-error | 判定不能 | None | 0.0026633583000005958 |
| order-record-candidates | 判定不能 | None | 0.0021090958999991473 |
| order-record-all-ok | 判定不能 | None | 0.002424220899999341 |
| order-record-always-error | 判定不能 | None | 0.002376533300000006 |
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
| runtime-list-short | 判定不能 | None | 0.003179204100001698 |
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
    "verify": 0.4838024999999959,
    "cli": 4.074037626999967,
    "warmup": 0.486273583000127,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 1.310798209000012,
    "cli": 9.853964083000136,
    "warmup": 1.2589266649999047,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8622474999999952,
    "cli": 6.121836789000042,
    "warmup": 0.863874960000004,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.2563822080000193,
    "cli": 2.4916633740000407,
    "warmup": 0.27971916699993926,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.05004074999999375,
    "cli": 0.20665754099999845,
    "warmup": 0.022181541999998444,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.025309749999991027,
    "cli": 0.23281091600000536,
    "warmup": 0.02493395800001963,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 9.333000008382442e-06,
    "cli": 3.415999998424013e-06,
    "warmup": 0,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.031898166000019046,
    "cli": 0.23736179200000151,
    "warmup": 0.026497500000004948,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.13113479200004008
  },
  "runtime": {
    "verify": 0.28561445799999774,
    "cli": 2.2488204579999547,
    "warmup": 0.282595165999993,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
