# 版どうしの性能比較

候補: `df80cb1054ea6ee138c913ec3a04cf6f0359cb1e`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009889 | 0.000263 |
| functions-main-0-0 | after | 0.009701 | 0.000840 |
| functions-main-0-1 | before | 0.009745 | 0.000974 |
| functions-main-0-1 | after | 0.009555 | 0.000681 |
| functions-main-64-0 | before | 0.010265 | 0.000122 |
| functions-main-64-0 | after | 0.010429 | 0.000460 |
| functions-main-256-0 | before | 0.011495 | 0.000279 |
| functions-main-256-0 | after | 0.011909 | 0.000174 |
| functions-main-1000-0 | before | 0.017784 | 0.001279 |
| functions-main-1000-0 | after | 0.018436 | 0.001714 |
| functions-main-1000-1 | before | 0.017480 | 0.000446 |
| functions-main-1000-1 | after | 0.017982 | 0.000279 |
| functions-args-0-0 | before | 0.009526 | 0.000803 |
| functions-args-0-0 | after | 0.009399 | 0.000160 |
| functions-args-0-1 | before | 0.009746 | 0.000146 |
| functions-args-0-1 | after | 0.009541 | 0.000198 |
| functions-args-1000-0 | before | 0.025519 | 0.000588 |
| functions-args-1000-0 | after | 0.026308 | 0.000584 |
| functions-args-1000-1 | before | 0.026293 | 0.001313 |
| functions-args-1000-1 | after | 0.025928 | 0.000474 |
| functions-modules-0-0 | before | 0.009573 | 0.000187 |
| functions-modules-0-0 | after | 0.009684 | 0.000115 |
| functions-modules-0-1 | before | 0.009689 | 0.000130 |
| functions-modules-0-1 | after | 0.009749 | 0.000414 |
| functions-modules-1000-0 | before | 0.018675 | 0.000359 |
| functions-modules-1000-0 | after | 0.019132 | 0.000295 |
| functions-modules-1000-1 | before | 0.018750 | 0.000145 |
| functions-modules-1000-1 | after | 0.019176 | 0.000506 |
| existing-fib | before | 0.011582 | 0.000296 |
| existing-fib | after | 0.011492 | 0.000169 |
| existing-loop | before | 0.011579 | 0.000168 |
| existing-loop | after | 0.011281 | 0.000318 |
| existing-string | before | 0.011763 | 0.000536 |
| existing-string | after | 0.012113 | 0.000974 |
| higher-0-0 | before | 0.009576 | 0.000556 |
| higher-0-0 | after | 0.009660 | 0.000622 |
| higher-1-0 | before | 0.010596 | 0.000506 |
| higher-1-0 | after | 0.010527 | 0.009467 |
| classes-0 | before | 0.012614 | 0.000989 |
| classes-0 | after | 0.012931 | 0.000596 |
| higher-0-300 | before | 0.030929 | 0.000938 |
| higher-0-300 | after | 0.031035 | 0.000928 |
| higher-1-300 | before | 0.033238 | 0.001544 |
| higher-1-300 | after | 0.033543 | 0.001257 |
| classes-300 | before | 0.039566 | 0.000796 |
| classes-300 | after | 0.039435 | 0.001733 |
| depth-0-8 | before | 0.010678 | 0.000455 |
| depth-0-8 | after | 0.010508 | 0.000457 |
| depth-1-8 | before | 0.010548 | 0.000299 |
| depth-1-8 | after | 0.010637 | 0.000186 |
| f1-nofail-call | before | 0.010081 | 0.000294 |
| f1-nofail-call | after | 0.010065 | 0.000239 |
| f1-join-effects | before | 0.009981 | 0.000364 |
| f1-join-effects | after | 0.009849 | 0.000243 |
| control-16.3 | before | 0.009379 | 0.000334 |
| control-16.3 | after | 0.009512 | 0.000392 |
| interval-bind-64 | before | 0.009442 | 0.000346 |
| interval-bind-64 | after | 0.009202 | 0.000537 |
| interval-bind-256 | before | 0.010464 | 0.000283 |
| interval-bind-256 | after | 0.010600 | 0.000325 |
| interval-add-64 | before | 0.010044 | 0.000286 |
| interval-add-64 | after | 0.010015 | 0.000432 |
| interval-add-256 | before | 0.012218 | 0.000358 |
| interval-add-256 | after | 0.012046 | 0.000386 |
| interval-flow-64 | before | 0.011430 | 0.000332 |
| interval-flow-64 | after | 0.011264 | 0.000251 |
| interval-flow-256 | before | 0.016104 | 0.000311 |
| interval-flow-256 | after | 0.016335 | 0.000273 |
| interval-range-0 | before | 0.012415 | 0.000336 |
| interval-range-0 | after | 0.012459 | 0.000215 |
| interval-range-64 | before | 0.027294 | 0.000700 |
| interval-range-64 | after | 0.026836 | 0.000305 |
| interval-range-256 | before | 0.066173 | 0.002107 |
| interval-range-256 | after | 0.066598 | 0.004140 |
| interval-http-0 | before | 0.012920 | 0.000313 |
| interval-http-0 | after | 0.012839 | 0.000213 |
| interval-http-64 | before | 0.017783 | 0.000624 |
| interval-http-64 | after | 0.018112 | 0.000419 |
| interval-http-256 | before | 0.029852 | 0.000715 |
| interval-http-256 | after | 0.030865 | 0.000721 |
| interval-width-Integer8-64 | before | 0.011004 | 0.000640 |
| interval-width-Integer8-64 | after | 0.011139 | 0.000145 |
| interval-width-Integer8-256 | before | 0.016422 | 0.000368 |
| interval-width-Integer8-256 | after | 0.016709 | 0.000451 |
| interval-width-Integer16-64 | before | 0.011756 | 0.000894 |
| interval-width-Integer16-64 | after | 0.011621 | 0.000583 |
| interval-width-Integer16-256 | before | 0.016582 | 0.000516 |
| interval-width-Integer16-256 | after | 0.016611 | 0.000367 |
| interval-width-Integer32-64 | before | 0.011471 | 0.000364 |
| interval-width-Integer32-64 | after | 0.011512 | 0.000286 |
| interval-width-Integer32-256 | before | 0.016265 | 0.000214 |
| interval-width-Integer32-256 | after | 0.016671 | 0.000621 |
| interval-width-Integer64-64 | before | 0.011100 | 0.000216 |
| interval-width-Integer64-64 | after | 0.011167 | 0.000397 |
| interval-width-Integer64-256 | before | 0.016707 | 0.000410 |
| interval-width-Integer64-256 | after | 0.016700 | 0.000380 |
| interval-width-UnsignedInteger16-64 | before | 0.011843 | 0.001147 |
| interval-width-UnsignedInteger16-64 | after | 0.012636 | 0.007287 |
| interval-width-UnsignedInteger16-256 | before | 0.016151 | 0.000957 |
| interval-width-UnsignedInteger16-256 | after | 0.016162 | 0.000341 |
| interval-width-UnsignedInteger32-64 | before | 0.011242 | 0.000233 |
| interval-width-UnsignedInteger32-64 | after | 0.010940 | 0.000100 |
| interval-width-UnsignedInteger32-256 | before | 0.016440 | 0.000600 |
| interval-width-UnsignedInteger32-256 | after | 0.016407 | 0.000348 |
| interval-width-UnsignedInteger64-64 | before | 0.011019 | 0.000519 |
| interval-width-UnsignedInteger64-64 | after | 0.010984 | 0.000319 |
| interval-width-UnsignedInteger64-256 | before | 0.016235 | 0.000429 |
| interval-width-UnsignedInteger64-256 | after | 0.015849 | 0.000389 |
| property-seven-24-20-1000-all-ok | before | 0.026274 | 0.000189 |
| property-seven-24-20-1000-all-ok | after | 0.026581 | 0.000451 |
| property-seven-24-20-1000-always-error | before | 0.025333 | 0.000356 |
| property-seven-24-20-1000-always-error | after | 0.025711 | 0.000481 |
| property-distinct-24-20-1000-all-ok | before | 0.026526 | 0.001208 |
| property-distinct-24-20-1000-all-ok | after | 0.026195 | 0.000496 |
| property-distinct-24-20-1000-always-error | before | 0.025742 | 0.001679 |
| property-distinct-24-20-1000-always-error | after | 0.025299 | 0.000815 |
| property-zero-24-20-1000-all-ok | before | 0.026529 | 0.000543 |
| property-zero-24-20-1000-all-ok | after | 0.026147 | 0.000912 |
| property-zero-24-20-1000-always-error | before | 0.025056 | 0.000575 |
| property-zero-24-20-1000-always-error | after | 0.025224 | 0.000413 |
| property-max-24-20-1000-all-ok | before | 0.026236 | 0.000535 |
| property-max-24-20-1000-all-ok | after | 0.026825 | 0.000511 |
| property-max-24-20-1000-always-error | before | 0.025615 | 0.000590 |
| property-max-24-20-1000-always-error | after | 0.026041 | 0.001107 |
| order-string-candidates | before | 0.022444 | 0.000633 |
| order-string-candidates | after | 0.023155 | 0.000431 |
| order-string-all-ok | before | 0.025091 | 0.000695 |
| order-string-all-ok | after | 0.025633 | 0.000592 |
| order-string-always-error | before | 0.024836 | 0.000470 |
| order-string-always-error | after | 0.025519 | 0.001226 |
| order-map-candidates | before | 0.023157 | 0.000360 |
| order-map-candidates | after | 0.023032 | 0.000403 |
| order-map-all-ok | before | 0.026168 | 0.001130 |
| order-map-all-ok | after | 0.026363 | 0.000935 |
| order-map-always-error | before | 0.026080 | 0.000810 |
| order-map-always-error | after | 0.026169 | 0.000516 |
| order-record-candidates | before | 0.021080 | 0.000654 |
| order-record-candidates | after | 0.021262 | 0.000460 |
| order-record-all-ok | before | 0.023438 | 0.000567 |
| order-record-all-ok | after | 0.022822 | 0.000244 |
| order-record-always-error | before | 0.023286 | 0.000454 |
| order-record-always-error | after | 0.023358 | 0.003760 |
| build-string-builder-8-0 | before | 0.011045 | 0.000256 |
| build-string-builder-8-0 | after | 0.010879 | 0.000418 |
| build-string-builder-all-8-0 | before | 0.010963 | 0.000326 |
| build-string-builder-all-8-0 | after | 0.011024 | 0.000125 |
| build-string-concatenate-8-0 | before | 0.010687 | 0.000342 |
| build-string-concatenate-8-0 | after | 0.011204 | 0.000337 |
| build-string-join-8-0 | before | 0.010966 | 0.000402 |
| build-string-join-8-0 | after | 0.010937 | 0.000132 |
| build-list-builder-8-0 | before | 0.011158 | 0.000235 |
| build-list-builder-8-0 | after | 0.011036 | 0.000186 |
| build-list-builder-all-8-0 | before | 0.011147 | 0.000263 |
| build-list-builder-all-8-0 | after | 0.011118 | 0.000201 |
| build-list-concatenate-8-0 | before | 0.011661 | 0.000238 |
| build-list-concatenate-8-0 | after | 0.011729 | 0.000149 |
| build-list-fold-8-0 | before | 0.011781 | 0.000367 |
| build-list-fold-8-0 | after | 0.011795 | 0.000289 |
| build-bytes-builder-8-0 | before | 0.010828 | 0.000174 |
| build-bytes-builder-8-0 | after | 0.011009 | 0.000145 |
| build-bytes-builder-all-8-0 | before | 0.011430 | 0.000291 |
| build-bytes-builder-all-8-0 | after | 0.011178 | 0.000255 |
| build-bytes-concatenate-8-0 | before | 0.011908 | 0.000115 |
| build-bytes-concatenate-8-0 | after | 0.011649 | 0.000186 |
| patterns-integer-100 | before | 0.011157 | 0.000905 |
| patterns-integer-100 | after | 0.011553 | 0.000624 |
| codegen-let-100 | before | 0.013201 | 0.000421 |
| codegen-let-100 | after | 0.012555 | 0.000367 |
| bridge-shared-8 | before | 0.005189 | 0.000281 |
| bridge-shared-8 | after | 0.004990 | 0.000391 |
| external-tests-normal-1 | before | 0.012642 | 0.000569 |
| external-tests-normal-1 | after | 0.012691 | 0.000985 |
| runtime-fib-short | before | 0.014012 | 0.000487 |
| runtime-fib-short | after | 0.014115 | 0.000465 |
| runtime-loop-short | before | 0.019438 | 0.000495 |
| runtime-loop-short | after | 0.019385 | 0.000406 |
| runtime-list-short | before | 0.031321 | 0.001272 |
| runtime-list-short | after | 0.031482 | 0.000517 |
| runtime-tree-short | before | 0.015133 | 0.000977 |
| runtime-tree-short | after | 0.015341 | 0.000334 |
| runtime-eval-short | before | 0.018835 | 0.000553 |
| runtime-eval-short | after | 0.018876 | 0.000463 |
| runtime-string-short | before | 0.012871 | 0.000282 |
| runtime-string-short | after | 0.012805 | 0.000269 |
| runtime-println-short | before | 0.013152 | 0.000331 |
| runtime-println-short | after | 0.013352 | 0.000427 |
| runtime-lines-short | before | 0.012883 | 0.002833 |
| runtime-lines-short | after | 0.012911 | 0.002768 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.5417e-05 | 1.375e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.791e-06 | 4.58e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.9333e-05 | 1.083e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.4917e-05 | 7.07e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 4.375e-06 | 5.42e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.9666e-05 | 8.75e-07 |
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
    "after": "df80cb1054ea6ee138c913ec3a04cf6f0359cb1e"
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
| functions-args-1000-0 | 判定不能 | None | 0.0025518500000004 |
| functions-args-1000-1 | 判定不能 | None | 0.0026292666000003353 |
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
| higher-0-300 | 判定不能 | None | 0.00309292499999998 |
| higher-1-300 | 判定不能 | None | 0.003323837499999627 |
| classes-300 | 判定不能 | None | 0.003956608299999687 |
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
| interval-range-64 | 判定不能 | None | 0.002729358300000229 |
| interval-range-256 | 判定不能 | None | 0.006617283399999963 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.002985245800000769 |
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
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.002627366600000869 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.002533329199999912 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.00265263750000031 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0025741832999997883 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.002652904100000342 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.0025055915999999457 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.002623637499999632 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.002561508300000526 |
| order-string-candidates | 判定不能 | None | 0.0022443917000003924 |
| order-string-all-ok | 判定不能 | None | 0.0025090915999996357 |
| order-string-always-error | 判定不能 | None | 0.0024835708000011895 |
| order-map-candidates | 判定不能 | None | 0.00231568330000016 |
| order-map-all-ok | 判定不能 | None | 0.00261683330000011 |
| order-map-always-error | 判定不能 | None | 0.002607991700000412 |
| order-record-candidates | 判定不能 | None | 0.0021079999999997767 |
| order-record-all-ok | 判定不能 | None | 0.0023438124999998425 |
| order-record-always-error | 判定不能 | None | 0.002328599999999881 |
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
| runtime-list-short | 判定不能 | None | 0.0031321374999990327 |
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
    "verify": 1.7697299999999956,
    "cli": 4.128135414000013,
    "warmup": 0.4921787930000079,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.2986415000000022,
    "cli": 9.94496808300002,
    "warmup": 1.251114209999983,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8682098329999945,
    "cli": 6.10222958199995,
    "warmup": 0.8606751640000283,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.2552528749999965,
    "cli": 2.395959418000004,
    "warmup": 0.2494255409999937,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.08814658299999678,
    "cli": 0.24215399999999931,
    "warmup": 0.04813145899998972,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.02560362500000224,
    "cli": 0.2408206249999978,
    "warmup": 0.02483170800000778,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.011200166999998373,
    "cli": 0.15204558300000315,
    "warmup": 0.010100125999997545,
    "probe_warmup": 0.009248500000012427,
    "rss": 0,
    "stages": 0.04384537499998942,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.033732749999998646,
    "cli": 0.23498829199999705,
    "warmup": 0.025773916999995095,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.1264256250000244
  },
  "runtime": {
    "verify": 0.2830118749999997,
    "cli": 2.284119206999975,
    "warmup": 0.28092275100000563,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
