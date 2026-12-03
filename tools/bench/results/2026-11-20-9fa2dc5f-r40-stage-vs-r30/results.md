# 版どうしの性能比較

候補: `9fa2dc5fe3a896760feab61f025ea25b88ba25fd`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.008994 | 0.000282 |
| functions-main-0-0 | after | 0.009576 | 0.000310 |
| functions-main-0-1 | before | 0.009170 | 0.000297 |
| functions-main-0-1 | after | 0.009302 | 0.000342 |
| functions-main-64-0 | before | 0.009684 | 0.000243 |
| functions-main-64-0 | after | 0.010146 | 0.000421 |
| functions-main-256-0 | before | 0.011200 | 0.000202 |
| functions-main-256-0 | after | 0.011759 | 0.000448 |
| functions-main-1000-0 | before | 0.017123 | 0.000184 |
| functions-main-1000-0 | after | 0.018257 | 0.000640 |
| functions-main-1000-1 | before | 0.017029 | 0.000380 |
| functions-main-1000-1 | after | 0.017758 | 0.000363 |
| functions-args-0-0 | before | 0.009102 | 0.000205 |
| functions-args-0-0 | after | 0.009715 | 0.000365 |
| functions-args-0-1 | before | 0.008995 | 0.000166 |
| functions-args-0-1 | after | 0.009869 | 0.000542 |
| functions-args-1000-0 | before | 0.025470 | 0.000355 |
| functions-args-1000-0 | after | 0.026444 | 0.000409 |
| functions-args-1000-1 | before | 0.025018 | 0.000508 |
| functions-args-1000-1 | after | 0.026245 | 0.000801 |
| functions-modules-0-0 | before | 0.008821 | 0.000467 |
| functions-modules-0-0 | after | 0.009657 | 0.000270 |
| functions-modules-0-1 | before | 0.009009 | 0.000285 |
| functions-modules-0-1 | after | 0.009618 | 0.000291 |
| functions-modules-1000-0 | before | 0.018077 | 0.000121 |
| functions-modules-1000-0 | after | 0.019195 | 0.000458 |
| functions-modules-1000-1 | before | 0.018221 | 0.000385 |
| functions-modules-1000-1 | after | 0.019220 | 0.000347 |
| existing-fib | before | 0.011004 | 0.000309 |
| existing-fib | after | 0.011615 | 0.000179 |
| existing-loop | before | 0.011001 | 0.000303 |
| existing-loop | after | 0.011975 | 0.000476 |
| existing-string | before | 0.011514 | 0.000278 |
| existing-string | after | 0.012414 | 0.000446 |
| higher-0-0 | before | 0.009499 | 0.000403 |
| higher-0-0 | after | 0.010178 | 0.000311 |
| higher-1-0 | before | 0.009890 | 0.000074 |
| higher-1-0 | after | 0.010223 | 0.000207 |
| classes-0 | before | 0.012014 | 0.000231 |
| classes-0 | after | 0.012740 | 0.000225 |
| higher-0-300 | before | 0.030119 | 0.000805 |
| higher-0-300 | after | 0.033551 | 0.000625 |
| higher-1-300 | before | 0.033145 | 0.000508 |
| higher-1-300 | after | 0.035946 | 0.000491 |
| classes-300 | before | 0.039601 | 0.000519 |
| classes-300 | after | 0.046208 | 0.001535 |
| depth-0-8 | before | 0.010415 | 0.000489 |
| depth-0-8 | after | 0.011109 | 0.000321 |
| depth-1-8 | before | 0.011073 | 0.000270 |
| depth-1-8 | after | 0.011638 | 0.000281 |
| f1-nofail-call | before | 0.009771 | 0.000256 |
| f1-nofail-call | after | 0.010357 | 0.000313 |
| f1-join-effects | before | 0.009663 | 0.000295 |
| f1-join-effects | after | 0.010178 | 0.000295 |
| control-16.3 | before | 0.009343 | 0.000147 |
| control-16.3 | after | 0.009634 | 0.000375 |
| interval-bind-64 | before | 0.009525 | 0.000191 |
| interval-bind-64 | after | 0.009697 | 0.000592 |
| interval-bind-256 | before | 0.010225 | 0.000281 |
| interval-bind-256 | after | 0.010290 | 0.000403 |
| interval-add-64 | before | 0.009818 | 0.000442 |
| interval-add-64 | after | 0.010218 | 0.000243 |
| interval-add-256 | before | 0.012067 | 0.000470 |
| interval-add-256 | after | 0.012520 | 0.000105 |
| interval-flow-64 | before | 0.010847 | 0.000343 |
| interval-flow-64 | after | 0.011476 | 0.000384 |
| interval-flow-256 | before | 0.015734 | 0.000392 |
| interval-flow-256 | after | 0.016533 | 0.000532 |
| interval-range-0 | before | 0.012486 | 0.000399 |
| interval-range-0 | after | 0.013653 | 0.000560 |
| interval-range-64 | before | 0.019701 | 0.000785 |
| interval-range-64 | after | 0.039194 | 0.000868 |
| interval-range-256 | before | 0.040969 | 0.000479 |
| interval-range-256 | after | 0.119421 | 0.001095 |
| interval-http-0 | before | 0.013312 | 0.000086 |
| interval-http-0 | after | 0.013905 | 0.000236 |
| interval-http-64 | before | 0.019671 | 0.000315 |
| interval-http-64 | after | 0.020076 | 0.000175 |
| interval-http-256 | before | 0.036373 | 0.000636 |
| interval-http-256 | after | 0.036619 | 0.000723 |
| interval-width-Integer8-64 | before | 0.011260 | 0.000363 |
| interval-width-Integer8-64 | after | 0.011948 | 0.000369 |
| interval-width-Integer8-256 | before | 0.016337 | 0.000340 |
| interval-width-Integer8-256 | after | 0.017307 | 0.000402 |
| interval-width-Integer16-64 | before | 0.011238 | 0.000305 |
| interval-width-Integer16-64 | after | 0.012048 | 0.000200 |
| interval-width-Integer16-256 | before | 0.016878 | 0.000161 |
| interval-width-Integer16-256 | after | 0.017522 | 0.000569 |
| interval-width-Integer32-64 | before | 0.011674 | 0.000097 |
| interval-width-Integer32-64 | after | 0.012089 | 0.000210 |
| interval-width-Integer32-256 | before | 0.016823 | 0.000252 |
| interval-width-Integer32-256 | after | 0.017445 | 0.000250 |
| interval-width-Integer64-64 | before | 0.011469 | 0.000232 |
| interval-width-Integer64-64 | after | 0.012294 | 0.000279 |
| interval-width-Integer64-256 | before | 0.016859 | 0.000511 |
| interval-width-Integer64-256 | after | 0.017568 | 0.000570 |
| interval-width-UnsignedInteger16-64 | before | 0.011403 | 0.000143 |
| interval-width-UnsignedInteger16-64 | after | 0.011924 | 0.000149 |
| interval-width-UnsignedInteger16-256 | before | 0.016480 | 0.002749 |
| interval-width-UnsignedInteger16-256 | after | 0.017152 | 0.000246 |
| interval-width-UnsignedInteger32-64 | before | 0.011222 | 0.000153 |
| interval-width-UnsignedInteger32-64 | after | 0.011920 | 0.000278 |
| interval-width-UnsignedInteger32-256 | before | 0.016300 | 0.000338 |
| interval-width-UnsignedInteger32-256 | after | 0.016837 | 0.000187 |
| interval-width-UnsignedInteger64-64 | before | 0.011256 | 0.000362 |
| interval-width-UnsignedInteger64-64 | after | 0.011985 | 0.000191 |
| interval-width-UnsignedInteger64-256 | before | 0.016225 | 0.000147 |
| interval-width-UnsignedInteger64-256 | after | 0.016848 | 0.000300 |
| property-seven-24-20-1000-all-ok | before | 0.026374 | 0.000652 |
| property-seven-24-20-1000-all-ok | after | 0.028313 | 0.000526 |
| property-seven-24-20-1000-always-error | before | 0.025264 | 0.000490 |
| property-seven-24-20-1000-always-error | after | 0.026718 | 0.000677 |
| property-distinct-24-20-1000-all-ok | before | 0.025017 | 0.000142 |
| property-distinct-24-20-1000-all-ok | after | 0.026819 | 0.000261 |
| property-distinct-24-20-1000-always-error | before | 0.024843 | 0.000553 |
| property-distinct-24-20-1000-always-error | after | 0.026269 | 0.000543 |
| property-zero-24-20-1000-all-ok | before | 0.026022 | 0.000592 |
| property-zero-24-20-1000-all-ok | after | 0.027760 | 0.000400 |
| property-zero-24-20-1000-always-error | before | 0.024246 | 0.000497 |
| property-zero-24-20-1000-always-error | after | 0.026320 | 0.000838 |
| property-max-24-20-1000-all-ok | before | 0.026378 | 0.000320 |
| property-max-24-20-1000-all-ok | after | 0.028268 | 0.000502 |
| property-max-24-20-1000-always-error | before | 0.024643 | 0.000568 |
| property-max-24-20-1000-always-error | after | 0.026101 | 0.000416 |
| order-string-candidates | before | 0.022100 | 0.000265 |
| order-string-candidates | after | 0.024450 | 0.000339 |
| order-string-all-ok | before | 0.024945 | 0.000628 |
| order-string-all-ok | after | 0.026800 | 0.000667 |
| order-string-always-error | before | 0.024236 | 0.000485 |
| order-string-always-error | after | 0.026016 | 0.000454 |
| order-map-candidates | before | 0.022293 | 0.000269 |
| order-map-candidates | after | 0.024962 | 0.000606 |
| order-map-all-ok | before | 0.025957 | 0.000583 |
| order-map-all-ok | after | 0.027650 | 0.000788 |
| order-map-always-error | before | 0.025052 | 0.000598 |
| order-map-always-error | after | 0.026467 | 0.000371 |
| order-record-candidates | before | 0.019636 | 0.001347 |
| order-record-candidates | after | 0.022326 | 0.000515 |
| order-record-all-ok | before | 0.022174 | 0.000498 |
| order-record-all-ok | after | 0.023866 | 0.000563 |
| order-record-always-error | before | 0.022245 | 0.000366 |
| order-record-always-error | after | 0.023735 | 0.000346 |
| build-string-builder-8-0 | before | 0.010745 | 0.000213 |
| build-string-builder-8-0 | after | 0.011397 | 0.000543 |
| build-string-builder-all-8-0 | before | 0.011061 | 0.000224 |
| build-string-builder-all-8-0 | after | 0.012037 | 0.000351 |
| build-string-concatenate-8-0 | before | 0.010879 | 0.000249 |
| build-string-concatenate-8-0 | after | 0.011690 | 0.000182 |
| build-string-join-8-0 | before | 0.011045 | 0.000231 |
| build-string-join-8-0 | after | 0.011584 | 0.000255 |
| build-list-builder-8-0 | before | 0.010683 | 0.000340 |
| build-list-builder-8-0 | after | 0.011421 | 0.000525 |
| build-list-builder-all-8-0 | before | 0.010340 | 0.000490 |
| build-list-builder-all-8-0 | after | 0.011090 | 0.000400 |
| build-list-concatenate-8-0 | before | 0.010703 | 0.000320 |
| build-list-concatenate-8-0 | after | 0.012557 | 0.000431 |
| build-list-fold-8-0 | before | 0.010954 | 0.000156 |
| build-list-fold-8-0 | after | 0.011785 | 0.000336 |
| build-bytes-builder-8-0 | before | 0.010653 | 0.000344 |
| build-bytes-builder-8-0 | after | 0.011182 | 0.000387 |
| build-bytes-builder-all-8-0 | before | 0.010768 | 0.000133 |
| build-bytes-builder-all-8-0 | after | 0.011890 | 0.000303 |
| build-bytes-concatenate-8-0 | before | 0.011224 | 0.000182 |
| build-bytes-concatenate-8-0 | after | 0.012432 | 0.000460 |
| patterns-integer-100 | before | 0.010905 | 0.000427 |
| patterns-integer-100 | after | 0.011706 | 0.000265 |
| codegen-let-100 | before | 0.012261 | 0.000382 |
| codegen-let-100 | after | 0.012784 | 0.000214 |
| external-tests-normal-1 | before | 0.012793 | 0.000335 |
| external-tests-normal-1 | after | 0.013591 | 0.000284 |
| runtime-fib-short | before | 0.014019 | 0.000298 |
| runtime-fib-short | after | 0.014597 | 0.000266 |
| runtime-loop-short | before | 0.019653 | 0.000212 |
| runtime-loop-short | after | 0.019936 | 0.000461 |
| runtime-list-short | before | 0.027116 | 0.000480 |
| runtime-list-short | after | 0.055176 | 0.000656 |
| runtime-tree-short | before | 0.014678 | 0.000165 |
| runtime-tree-short | after | 0.015534 | 0.000244 |
| runtime-eval-short | before | 0.019492 | 0.000243 |
| runtime-eval-short | after | 0.020076 | 0.000350 |
| runtime-string-short | before | 0.013038 | 0.000234 |
| runtime-string-short | after | 0.014125 | 0.000187 |
| runtime-println-short | before | 0.013529 | 0.000200 |
| runtime-println-short | after | 0.014007 | 0.000285 |
| runtime-lines-short | before | 0.012656 | 0.000202 |
| runtime-lines-short | after | 0.013456 | 0.000248 |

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
    "after": "9fa2dc5fe3a896760feab61f025ea25b88ba25fd"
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
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite/target/bench/builds/9fa2dc5fe3a896760feab61f025ea25b88ba25fd-default/build.log"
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
| functions-main-1000-0 | 達成 | 0.001133207999998831 | 0.002 |
| functions-main-1000-1 | 判定不能 | None | 0.002 |
| functions-args-0-0 | 達成 | 0.0006124169999850437 | 0.002 |
| functions-args-0-1 | 達成 | 0.0008741670000063095 | 0.002 |
| functions-args-1000-0 | 達成 | 0.0009740829999884681 | 0.0025469958000002182 |
| functions-args-1000-1 | 判定不能 | None | 0.002501799999998866 |
| functions-modules-0-0 | 達成 | 0.0008358739999891895 | 0.002 |
| functions-modules-0-1 | 達成 | 0.0006093750000104592 | 0.002 |
| functions-modules-1000-0 | 達成 | 0.0011180000000194923 | 0.002 |
| functions-modules-1000-1 | 達成 | 0.0009989589999861437 | 0.002 |
| existing-fib | 達成 | 0.0006105409999861422 | 0.002 |
| existing-loop | 達成 | 0.0009740829999884681 | 0.002 |
| existing-string | 達成 | 0.0009000000000298769 | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 達成 | 0.00033379199999217235 | 0.002 |
| classes-0 | 達成 | 0.0007261670000389131 | 0.002 |
| higher-0-300 | 退行の疑い | 0.0034320839999963937 | 0.0030119041000006065 |
| higher-1-300 | 達成 | 0.002800540999999157 | 0.0033145084000011597 |
| classes-300 | 退行の疑い | 0.00660741600000847 | 0.003960091700000135 |
| depth-0-8 | 判定不能 | None | 0.002 |
| depth-1-8 | 達成 | 0.0005649579999840171 | 0.002 |
| f1-nofail-call | 達成 | 0.0005860419999805799 | 0.002 |
| f1-join-effects | 判定不能 | None | 0.002 |
| control-16.3 | 判定不能 | None | 0.002 |
| interval-bind-64 | 判定不能 | None | 0.002 |
| interval-bind-256 | 判定不能 | None | 0.002 |
| interval-add-64 | 判定不能 | None | 0.002 |
| interval-add-256 | 判定不能 | None | 0.002 |
| interval-flow-64 | 判定不能 | None | 0.002 |
| interval-flow-256 | 判定不能 | None | 0.002 |
| interval-range-0 | 達成 | 0.001167041000030622 | 0.002 |
| interval-range-64 | 退行の疑い | 0.019492541000033725 | 0.002 |
| interval-range-256 | 退行の疑い | 0.07845204199998079 | 0.004096937500000309 |
| interval-http-0 | 達成 | 0.000593541999990066 | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.003637279199998034 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 達成 | 0.0009697920000064641 | 0.002 |
| interval-width-Integer16-64 | 達成 | 0.000809999999972888 | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.002 |
| interval-width-Integer32-64 | 達成 | 0.0004152920000137783 | 0.002 |
| interval-width-Integer32-256 | 達成 | 0.0006220409999855292 | 0.002 |
| interval-width-Integer64-64 | 達成 | 0.00082520800000907 | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-64 | 達成 | 0.0005217499999901065 | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-64 | 達成 | 0.0006984579999880225 | 0.002 |
| interval-width-UnsignedInteger32-256 | 達成 | 0.0005367080000269198 | 0.002 |
| interval-width-UnsignedInteger64-64 | 達成 | 0.0007283759999836548 | 0.002 |
| interval-width-UnsignedInteger64-256 | 達成 | 0.0006233750000035343 | 0.002 |
| property-seven-24-20-1000-all-ok | 達成 | 0.0019390420000036102 | 0.0026373624999990854 |
| property-seven-24-20-1000-always-error | 達成 | 0.0014534159999755047 | 0.00252642920000028 |
| property-distinct-24-20-1000-all-ok | 達成 | 0.0018024999999965985 | 0.00250167920000024 |
| property-distinct-24-20-1000-always-error | 達成 | 0.0014261249999947267 | 0.0024843167000000222 |
| property-zero-24-20-1000-all-ok | 達成 | 0.0017383750000021791 | 0.002602175000001239 |
| property-zero-24-20-1000-always-error | 達成 | 0.002073582999997825 | 0.0024246167000001153 |
| property-max-24-20-1000-all-ok | 達成 | 0.001890457999991213 | 0.002637779200000523 |
| property-max-24-20-1000-always-error | 達成 | 0.0014579999999853044 | 0.0024643249999996898 |
| order-string-candidates | 退行の疑い | 0.0023498749999930624 | 0.0022100375000007944 |
| order-string-all-ok | 達成 | 0.001855041999988316 | 0.0024945166999998493 |
| order-string-always-error | 達成 | 0.0017801250000104574 | 0.002423633300000461 |
| order-map-candidates | 退行の疑い | 0.002669375000010632 | 0.0022292875000005097 |
| order-map-all-ok | 達成 | 0.0016927910000106294 | 0.0025956917000002026 |
| order-map-always-error | 達成 | 0.0014150819999940722 | 0.002505183400000988 |
| order-record-candidates | 退行の疑い | 0.0026901669999972455 | 0.002 |
| order-record-all-ok | 達成 | 0.0016913329999965754 | 0.002217429200001675 |
| order-record-always-error | 達成 | 0.0014899580000076185 | 0.0022244791999980864 |
| build-string-builder-8-0 | 判定不能 | None | 0.002 |
| build-string-builder-all-8-0 | 達成 | 0.0009753749999958927 | 0.002 |
| build-string-concatenate-8-0 | 達成 | 0.0008107499999709944 | 0.002 |
| build-string-join-8-0 | 達成 | 0.0005387079999934485 | 0.002 |
| build-list-builder-8-0 | 判定不能 | None | 0.002 |
| build-list-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-list-concatenate-8-0 | 達成 | 0.0018547499999783668 | 0.002 |
| build-list-fold-8-0 | 達成 | 0.0008304169999746591 | 0.002 |
| build-bytes-builder-8-0 | 判定不能 | None | 0.002 |
| build-bytes-builder-all-8-0 | 達成 | 0.001121208999990131 | 0.002 |
| build-bytes-concatenate-8-0 | 達成 | 0.0012087919999714813 | 0.002 |
| runtime-fib-short | 達成 | 0.0005774159999987205 | 0.002 |
| runtime-loop-short | 判定不能 | None | 0.002 |
| runtime-list-short | 退行の疑い | 0.02805987399997889 | 0.0027115667000003896 |
| runtime-tree-short | 達成 | 0.0008557089999783329 | 0.002 |
| runtime-eval-short | 判定不能 | None | 0.002 |
| runtime-string-short | 達成 | 0.0010874580000006517 | 0.002 |
| runtime-println-short | 判定不能 | None | 0.002 |
| runtime-lines-short | 達成 | 0.0008002910000186603 | 0.002 |
| patterns-integer-100 | 達成 | 0.0008013329999982943 | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.002 |
| bridge-shared-8 | 判定不能 | None | None |
| external-tests-normal-1 | 達成 | 0.0007980830000349215 | 0.002 |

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
    "verify": 0.481741583999991,
    "cli": 4.0024394189999555,
    "warmup": 0.4822412899998767,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 1.300080500000007,
    "cli": 10.271546041999898,
    "warmup": 1.3214721249998718,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8534467919999997,
    "cli": 6.111854128000118,
    "warmup": 0.8581959989999461,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.25112016599999265,
    "cli": 2.406420332000067,
    "warmup": 0.24890591799993445,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.046851040999996485,
    "cli": 0.2138006669999868,
    "warmup": 0.022883207999996102,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.02531979200000478,
    "cli": 0.23418387500001359,
    "warmup": 0.024934250000001157,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 8.000000008223651e-06,
    "cli": 3.6670000156391325e-06,
    "warmup": 0,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.03177508300001364,
    "cli": 0.24060787499999492,
    "warmup": 0.0266685419999817,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.1334323339999628
  },
  "runtime": {
    "verify": 0.3030417090000128,
    "cli": 2.363888083000063,
    "warmup": 0.30419970799991347,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
