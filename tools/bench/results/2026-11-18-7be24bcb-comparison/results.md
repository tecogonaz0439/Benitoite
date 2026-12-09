# 版どうしの性能比較

候補: `7be24bcb7819ca80443692dd7b7eab89fc14e1ab`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014784 | 0.000245 |
| functions-main-0-0 | after | 0.009220 | 0.000182 |
| functions-main-0-1 | before | 0.014941 | 0.000505 |
| functions-main-0-1 | after | 0.009392 | 0.000329 |
| functions-main-64-0 | before | 0.015458 | 0.000502 |
| functions-main-64-0 | after | 0.009770 | 0.000167 |
| functions-main-256-0 | before | 0.016734 | 0.000263 |
| functions-main-256-0 | after | 0.011221 | 0.000166 |
| functions-main-1000-0 | before | 0.023388 | 0.000213 |
| functions-main-1000-0 | after | 0.017229 | 0.000327 |
| functions-main-1000-1 | before | 0.023597 | 0.000348 |
| functions-main-1000-1 | after | 0.017510 | 0.001241 |
| functions-args-0-0 | before | 0.015048 | 0.000391 |
| functions-args-0-0 | after | 0.009454 | 0.000182 |
| functions-args-0-1 | before | 0.014956 | 0.000436 |
| functions-args-0-1 | after | 0.009135 | 0.000236 |
| functions-args-1000-0 | before | 0.032215 | 0.000343 |
| functions-args-1000-0 | after | 0.025881 | 0.000769 |
| functions-args-1000-1 | before | 0.032290 | 0.007018 |
| functions-args-1000-1 | after | 0.025906 | 0.000315 |
| functions-modules-0-0 | before | 0.015010 | 0.000373 |
| functions-modules-0-0 | after | 0.009301 | 0.000377 |
| functions-modules-0-1 | before | 0.015132 | 0.000226 |
| functions-modules-0-1 | after | 0.009224 | 0.000143 |
| functions-modules-1000-0 | before | 0.023838 | 0.000257 |
| functions-modules-1000-0 | after | 0.018384 | 0.000398 |
| functions-modules-1000-1 | before | 0.023760 | 0.000225 |
| functions-modules-1000-1 | after | 0.018276 | 0.000495 |
| existing-fib | before | 0.015984 | 0.000366 |
| existing-fib | after | 0.011200 | 0.000287 |
| existing-loop | before | 0.015915 | 0.000280 |
| existing-loop | after | 0.011180 | 0.000112 |
| existing-string | before | 0.015972 | 0.000146 |
| existing-string | after | 0.011402 | 0.000591 |
| higher-0-0 | before | 0.014814 | 0.000254 |
| higher-0-0 | after | 0.009325 | 0.000217 |
| higher-1-0 | before | 0.016009 | 0.000092 |
| higher-1-0 | after | 0.009442 | 0.000196 |
| classes-0 | before | 0.022134 | 0.000884 |
| classes-0 | after | 0.012518 | 0.000494 |
| higher-0-300 | before | 0.035836 | 0.000505 |
| higher-0-300 | after | 0.030689 | 0.000340 |
| higher-1-300 | before | 0.040662 | 0.000531 |
| higher-1-300 | after | 0.033725 | 0.000895 |
| classes-300 | before | 0.048897 | 0.001123 |
| classes-300 | after | 0.039858 | 0.001089 |
| depth-0-8 | before | 0.016500 | 0.000259 |
| depth-0-8 | after | 0.010286 | 0.000460 |
| depth-1-8 | before | 0.017237 | 0.000383 |
| depth-1-8 | after | 0.010909 | 0.000338 |
| f1-nofail-call | before | 0.016086 | 0.000767 |
| f1-nofail-call | after | 0.009761 | 0.000341 |
| f1-join-effects | before | 0.016142 | 0.000338 |
| f1-join-effects | after | 0.009474 | 0.000262 |
| control-16.3 | before | 0.015044 | 0.000413 |
| control-16.3 | after | 0.009389 | 0.000096 |
| interval-bind-64 | before | 0.014976 | 0.000343 |
| interval-bind-64 | after | 0.009365 | 0.000154 |
| interval-bind-256 | before | 0.015805 | 0.000387 |
| interval-bind-256 | after | 0.010114 | 0.000242 |
| interval-add-64 | before | 0.016072 | 0.000583 |
| interval-add-64 | after | 0.010601 | 0.000892 |
| interval-add-256 | before | 0.017484 | 0.000256 |
| interval-add-256 | after | 0.011797 | 0.000218 |
| interval-flow-64 | before | 0.016612 | 0.000437 |
| interval-flow-64 | after | 0.011076 | 0.000167 |
| interval-flow-256 | before | 0.021194 | 0.000528 |
| interval-flow-256 | after | 0.015877 | 0.000586 |
| interval-range-0 | before | 0.022822 | 0.000187 |
| interval-range-0 | after | 0.012424 | 0.000165 |
| interval-range-64 | before | 0.029734 | 0.000762 |
| interval-range-64 | after | 0.019826 | 0.000346 |
| interval-range-256 | before | 0.050997 | 0.000840 |
| interval-range-256 | after | 0.041085 | 0.000372 |
| interval-http-0 | before | 0.023572 | 0.000532 |
| interval-http-0 | after | 0.012767 | 0.000204 |
| interval-http-64 | before | 0.029839 | 0.002059 |
| interval-http-64 | after | 0.019287 | 0.006609 |
| interval-http-256 | before | 0.044799 | 0.001023 |
| interval-http-256 | after | 0.034424 | 0.000393 |
| interval-width-Integer8-64 | before | 0.016809 | 0.000401 |
| interval-width-Integer8-64 | after | 0.011112 | 0.000443 |
| interval-width-Integer8-256 | before | 0.021843 | 0.000437 |
| interval-width-Integer8-256 | after | 0.016245 | 0.000337 |
| interval-width-Integer16-64 | before | 0.016435 | 0.000220 |
| interval-width-Integer16-64 | after | 0.010569 | 0.000248 |
| interval-width-Integer16-256 | before | 0.021720 | 0.000340 |
| interval-width-Integer16-256 | after | 0.016278 | 0.000580 |
| interval-width-Integer32-64 | before | 0.016433 | 0.000229 |
| interval-width-Integer32-64 | after | 0.011005 | 0.000099 |
| interval-width-Integer32-256 | before | 0.021507 | 0.000539 |
| interval-width-Integer32-256 | after | 0.016109 | 0.000575 |
| interval-width-Integer64-64 | before | 0.016906 | 0.000573 |
| interval-width-Integer64-64 | after | 0.011154 | 0.000460 |
| interval-width-Integer64-256 | before | 0.021704 | 0.000566 |
| interval-width-Integer64-256 | after | 0.016144 | 0.000224 |
| interval-width-UnsignedInteger16-64 | before | 0.016342 | 0.000584 |
| interval-width-UnsignedInteger16-64 | after | 0.010726 | 0.001017 |
| interval-width-UnsignedInteger16-256 | before | 0.021485 | 0.000651 |
| interval-width-UnsignedInteger16-256 | after | 0.015815 | 0.000447 |
| interval-width-UnsignedInteger32-64 | before | 0.016440 | 0.000279 |
| interval-width-UnsignedInteger32-64 | after | 0.010537 | 0.000385 |
| interval-width-UnsignedInteger32-256 | before | 0.021322 | 0.004509 |
| interval-width-UnsignedInteger32-256 | after | 0.015983 | 0.000503 |
| interval-width-UnsignedInteger64-64 | before | 0.016655 | 0.000250 |
| interval-width-UnsignedInteger64-64 | after | 0.011180 | 0.000481 |
| interval-width-UnsignedInteger64-256 | before | 0.020727 | 0.000348 |
| interval-width-UnsignedInteger64-256 | after | 0.015413 | 0.000206 |
| property-seven-24-20-1000-all-ok | before | 0.046906 | 0.000916 |
| property-seven-24-20-1000-all-ok | after | 0.026406 | 0.000805 |
| property-seven-24-20-1000-always-error | before | 0.044062 | 0.001192 |
| property-seven-24-20-1000-always-error | after | 0.024539 | 0.000397 |
| property-distinct-24-20-1000-all-ok | before | 0.044687 | 0.001076 |
| property-distinct-24-20-1000-all-ok | after | 0.025120 | 0.000296 |
| property-distinct-24-20-1000-always-error | before | 0.044251 | 0.000892 |
| property-distinct-24-20-1000-always-error | after | 0.024342 | 0.000421 |
| property-zero-24-20-1000-all-ok | before | 0.046084 | 0.001129 |
| property-zero-24-20-1000-all-ok | after | 0.025697 | 0.000629 |
| property-zero-24-20-1000-always-error | before | 0.044702 | 0.001456 |
| property-zero-24-20-1000-always-error | after | 0.025413 | 0.007907 |
| property-max-24-20-1000-all-ok | before | 0.045184 | 0.000996 |
| property-max-24-20-1000-all-ok | after | 0.025981 | 0.000444 |
| property-max-24-20-1000-always-error | before | 0.044077 | 0.000605 |
| property-max-24-20-1000-always-error | after | 0.024275 | 0.000462 |
| order-string-candidates | before | 0.043551 | 0.000440 |
| order-string-candidates | after | 0.021909 | 0.000597 |
| order-string-all-ok | before | 0.044588 | 0.000490 |
| order-string-all-ok | after | 0.024952 | 0.000344 |
| order-string-always-error | before | 0.044045 | 0.000673 |
| order-string-always-error | after | 0.023968 | 0.000296 |
| order-map-candidates | before | 0.044061 | 0.000529 |
| order-map-candidates | after | 0.021986 | 0.000420 |
| order-map-all-ok | before | 0.044287 | 0.000733 |
| order-map-all-ok | after | 0.024797 | 0.000329 |
| order-map-always-error | before | 0.044796 | 0.000734 |
| order-map-always-error | after | 0.024804 | 0.000747 |
| order-record-candidates | before | 0.045333 | 0.001011 |
| order-record-candidates | after | 0.020075 | 0.000613 |
| order-record-all-ok | before | 0.044976 | 0.001014 |
| order-record-all-ok | after | 0.021685 | 0.000570 |
| order-record-always-error | before | 0.044980 | 0.000689 |
| order-record-always-error | after | 0.022314 | 0.001309 |
| build-string-builder-8-0 | before | 0.017991 | 0.000378 |
| build-string-builder-8-0 | after | 0.010510 | 0.000959 |
| build-string-builder-all-8-0 | before | 0.018172 | 0.000337 |
| build-string-builder-all-8-0 | after | 0.010244 | 0.000241 |
| build-string-concatenate-8-0 | before | 0.018347 | 0.001170 |
| build-string-concatenate-8-0 | after | 0.010434 | 0.000599 |
| build-string-join-8-0 | before | 0.019034 | 0.004988 |
| build-string-join-8-0 | after | 0.010571 | 0.000648 |
| build-list-builder-8-0 | before | 0.018940 | 0.000499 |
| build-list-builder-8-0 | after | 0.011367 | 0.000589 |
| build-list-builder-all-8-0 | before | 0.018175 | 0.000342 |
| build-list-builder-all-8-0 | after | 0.010558 | 0.000189 |
| build-list-concatenate-8-0 | before | 0.018659 | 0.000288 |
| build-list-concatenate-8-0 | after | 0.010955 | 0.000249 |
| build-list-fold-8-0 | before | 0.018489 | 0.000386 |
| build-list-fold-8-0 | after | 0.010949 | 0.000154 |
| build-bytes-builder-8-0 | before | 0.018241 | 0.000369 |
| build-bytes-builder-8-0 | after | 0.010778 | 0.000129 |
| build-bytes-builder-all-8-0 | before | 0.018529 | 0.000365 |
| build-bytes-builder-all-8-0 | after | 0.010838 | 0.000108 |
| build-bytes-concatenate-8-0 | before | 0.018901 | 0.000480 |
| build-bytes-concatenate-8-0 | after | 0.011045 | 0.000528 |
| patterns-integer-100 | before | 0.016077 | 0.000549 |
| patterns-integer-100 | after | 0.010585 | 0.000719 |
| codegen-let-100 | before | 0.019192 | 0.000393 |
| codegen-let-100 | after | 0.011556 | 0.000256 |
| bridge-shared-8 | before | 0.005174 | 0.000638 |
| external-tests-normal-1 | before | 0.020696 | 0.000425 |
| external-tests-normal-1 | after | 0.012435 | 0.000294 |
| runtime-fib-short | before | 0.020660 | 0.000185 |
| runtime-fib-short | after | 0.014129 | 0.000499 |
| runtime-loop-short | before | 0.026428 | 0.000306 |
| runtime-loop-short | after | 0.019439 | 0.000284 |
| runtime-list-short | before | 0.032372 | 0.000389 |
| runtime-list-short | after | 0.027282 | 0.000410 |
| runtime-tree-short | before | 0.022423 | 0.009341 |
| runtime-tree-short | after | 0.015341 | 0.002140 |
| runtime-eval-short | before | 0.025403 | 0.000470 |
| runtime-eval-short | after | 0.019186 | 0.000266 |
| runtime-string-short | before | 0.019718 | 0.000448 |
| runtime-string-short | after | 0.012825 | 0.000149 |
| runtime-println-short | before | 0.019441 | 0.000232 |
| runtime-println-short | after | 0.012749 | 0.000240 |
| runtime-lines-short | before | 0.021004 | 0.000150 |
| runtime-lines-short | after | 0.012674 | 0.000145 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.4541e-05 | 3.74e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.375e-06 | 8.4e-08 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.7916e-05 | 3.32e-07 |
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
    "before": "46f3ff1ea104039c1a1cb777f94b91e864ab0f91",
    "after": "7be24bcb7819ca80443692dd7b7eab89fc14e1ab"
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
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite/target/bench/builds/7be24bcb7819ca80443692dd7b7eab89fc14e1ab-default/build.log"
  }
}
```

## 目標

| 目標 | 判定 | 値 | 上限 |
|---|---|---:|---:|
| functions-main-0-0 | 達成 | -0.005564165999999204 | 0.002 |
| functions-main-0-1 | 達成 | -0.005548582999992391 | 0.002 |
| functions-main-64-0 | 達成 | -0.0056873340000009875 | 0.002 |
| functions-main-256-0 | 達成 | -0.005512374999995018 | 0.002 |
| functions-main-1000-0 | 達成 | -0.00615904100000364 | 0.0023388457999999447 |
| functions-main-1000-1 | 達成 | -0.006087292000003686 | 0.0023597250000008787 |
| functions-args-0-0 | 達成 | -0.005593957999991517 | 0.002 |
| functions-args-0-1 | 達成 | -0.005821124999997096 | 0.002 |
| functions-args-1000-0 | 達成 | -0.006333458000014502 | 0.003221495800001151 |
| functions-args-1000-1 | 判定不能 | None | 0.0032290458999995053 |
| functions-modules-0-0 | 達成 | -0.005709167000006232 | 0.002 |
| functions-modules-0-1 | 達成 | -0.005908584000010819 | 0.002 |
| functions-modules-1000-0 | 達成 | -0.005453666999997608 | 0.002383754199999544 |
| functions-modules-1000-1 | 達成 | -0.005484417000005237 | 0.0023760000000009997 |
| existing-fib | 達成 | -0.004783541999984209 | 0.002 |
| existing-loop | 達成 | -0.00473475100000087 | 0.002 |
| existing-string | 達成 | -0.004570333000003757 | 0.002 |
| higher-0-0 | 達成 | -0.00548929200000714 | 0.002 |
| higher-1-0 | 達成 | -0.0065670840000109365 | 0.002 |
| classes-0 | 達成 | -0.00961558299999865 | 0.0022133707999998364 |
| higher-0-300 | 達成 | -0.005147042000004376 | 0.003583570799999336 |
| higher-1-300 | 達成 | -0.006937084000014693 | 0.004066191700000843 |
| classes-300 | 達成 | -0.009039624999999774 | 0.004889716600000327 |
| depth-0-8 | 達成 | -0.00621416599999236 | 0.002 |
| depth-1-8 | 達成 | -0.00632820899998876 | 0.002 |
| f1-nofail-call | 達成 | -0.0063247079999939615 | 0.002 |
| f1-join-effects | 達成 | -0.0066685419999998885 | 0.002 |
| control-16.3 | 達成 | -0.005655083999997146 | 0.002 |
| interval-bind-64 | 達成 | -0.005610500999992496 | 0.002 |
| interval-bind-256 | 達成 | -0.00569104199999515 | 0.002 |
| interval-add-64 | 達成 | -0.0054711260000033235 | 0.002 |
| interval-add-256 | 達成 | -0.005687833999999725 | 0.002 |
| interval-flow-64 | 達成 | -0.0055360829999955286 | 0.002 |
| interval-flow-256 | 達成 | -0.005317209000011758 | 0.00211944170000038 |
| interval-range-0 | 達成 | -0.010397749999995654 | 0.0022821624999991743 |
| interval-range-64 | 達成 | -0.009907540999989806 | 0.002973383299999455 |
| interval-range-256 | 達成 | -0.009911126000005765 | 0.005099654200000714 |
| interval-http-0 | 達成 | -0.01080437399998857 | 0.0023571832999991216 |
| interval-http-64 | 達成 | -0.010551583999998115 | 0.002983874999999614 |
| interval-http-256 | 達成 | -0.010375292000006198 | 0.0044798834000005176 |
| interval-width-Integer8-64 | 達成 | -0.005697333000000526 | 0.002 |
| interval-width-Integer8-256 | 達成 | -0.005597624999992945 | 0.0021842707999994103 |
| interval-width-Integer16-64 | 達成 | -0.0058655830000020615 | 0.002 |
| interval-width-Integer16-256 | 達成 | -0.005442041000009112 | 0.002172041600000796 |
| interval-width-Integer32-64 | 達成 | -0.005427915999987931 | 0.002 |
| interval-width-Integer32-256 | 達成 | -0.005398248999995303 | 0.002150745799998788 |
| interval-width-Integer64-64 | 達成 | -0.00575204200001167 | 0.002 |
| interval-width-Integer64-256 | 達成 | -0.005560457999990831 | 0.0021704041999996092 |
| interval-width-UnsignedInteger16-64 | 達成 | -0.00561620899999582 | 0.002 |
| interval-width-UnsignedInteger16-256 | 達成 | -0.005669917000005853 | 0.0021484792000009633 |
| interval-width-UnsignedInteger32-64 | 達成 | -0.005903333000006228 | 0.002 |
| interval-width-UnsignedInteger32-256 | 達成 | -0.005339250000005791 | 0.002132212500001174 |
| interval-width-UnsignedInteger64-64 | 達成 | -0.005474875999993856 | 0.002 |
| interval-width-UnsignedInteger64-256 | 達成 | -0.005314832999985697 | 0.002072733299999641 |
| property-seven-24-20-1000-all-ok | 達成 | -0.02049974999999904 | 0.004690612499999247 |
| property-seven-24-20-1000-always-error | 達成 | -0.019523249999991776 | 0.0044062249999996085 |
| property-distinct-24-20-1000-all-ok | 達成 | -0.019567292000004954 | 0.004468691700000704 |
| property-distinct-24-20-1000-always-error | 達成 | -0.019909125000012295 | 0.004425087500000302 |
| property-zero-24-20-1000-all-ok | 達成 | -0.02038695800000312 | 0.004608379200000456 |
| property-zero-24-20-1000-always-error | 達成 | -0.019288916000007816 | 0.004470208300000423 |
| property-max-24-20-1000-all-ok | 達成 | -0.0192032500000181 | 0.004518425000000548 |
| property-max-24-20-1000-always-error | 達成 | -0.019802124999998227 | 0.004407704199999785 |
| order-string-candidates | 達成 | -0.021641958999992994 | 0.0043550541999991315 |
| order-string-all-ok | 達成 | -0.019635917999991648 | 0.00445877089999982 |
| order-string-always-error | 達成 | -0.020076082999992195 | 0.0044044541999994635 |
| order-map-candidates | 達成 | -0.02207508300000427 | 0.004406083300000319 |
| order-map-all-ok | 達成 | -0.019489375999995673 | 0.004428670900000498 |
| order-map-always-error | 達成 | -0.019992000999991433 | 0.004479570899999885 |
| order-record-candidates | 達成 | -0.025258166000000415 | 0.004533349999999814 |
| order-record-all-ok | 達成 | -0.023290374000012548 | 0.004497558300001004 |
| order-record-always-error | 達成 | -0.02266566699999828 | 0.004497987499999567 |
| build-string-builder-8-0 | 達成 | -0.007480790999991882 | 0.002 |
| build-string-builder-all-8-0 | 達成 | -0.007928125000006503 | 0.002 |
| build-string-concatenate-8-0 | 達成 | -0.00791362500001469 | 0.002 |
| build-string-join-8-0 | 達成 | -0.008463083999998844 | 0.002 |
| build-list-builder-8-0 | 達成 | -0.007572917000004509 | 0.002 |
| build-list-builder-all-8-0 | 達成 | -0.0076164589999905274 | 0.002 |
| build-list-concatenate-8-0 | 達成 | -0.0077038319999900295 | 0.002 |
| build-list-fold-8-0 | 達成 | -0.007539623999988976 | 0.002 |
| build-bytes-builder-8-0 | 達成 | -0.007462916999998015 | 0.002 |
| build-bytes-builder-all-8-0 | 達成 | -0.007690124999996328 | 0.002 |
| build-bytes-concatenate-8-0 | 達成 | -0.007856125000003544 | 0.002 |
| runtime-fib-short | 達成 | -0.006531290999987505 | 0.0020660082999995667 |
| runtime-loop-short | 達成 | -0.006989041999986512 | 0.002642824999999505 |
| runtime-list-short | 達成 | -0.005089874999995914 | 0.0032372291999990923 |
| runtime-tree-short | 判定不能 | None | 0.0022422791999986203 |
| runtime-eval-short | 達成 | -0.0062166249999791034 | 0.0025402790999976333 |
| runtime-string-short | 達成 | -0.006893584000010833 | 0.002 |
| runtime-println-short | 達成 | -0.006691207999978133 | 0.002 |
| runtime-lines-short | 達成 | -0.00833012499998631 | 0.002100441700000033 |
| patterns-integer-100 | 達成 | -0.005492167000028303 | 0.002 |
| codegen-let-100 | 達成 | -0.0076358340000126645 | 0.002 |
| bridge-shared-8 | 判定不能 | None | None |
| external-tests-normal-1 | 達成 | -0.008261208999982728 | 0.002069604199999731 |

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
    "verify": 0.963632000000004,
    "cli": 4.949626832999982,
    "warmup": 0.5735643349999862,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 2.4132357079999878,
    "cli": 11.756465293999995,
    "warmup": 1.4981454159999856,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.206187958000001,
    "cli": 8.310912040000005,
    "warmup": 1.1762383750000112,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.33038287499999797,
    "cli": 3.209199625000025,
    "warmup": 0.33860574900000984,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.08063891699998749,
    "cli": 0.25689758400000073,
    "warmup": 0.02838187599999742,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03236762500000623,
    "cli": 0.2943804999999884,
    "warmup": 0.032821208000029856,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.005588625000001457,
    "cli": 0.11299391600002195,
    "warmup": 0.005502499999977317,
    "probe_warmup": 0.004598042000026226,
    "rss": 0,
    "stages": 0.02181099800000652,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.03858420900000681,
    "cli": 0.31024804099999415,
    "warmup": 0.03233191699999338,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.16580249900002286
  },
  "runtime": {
    "verify": 0.3256820409999932,
    "cli": 2.7739226229999474,
    "warmup": 0.3332318760000277,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
