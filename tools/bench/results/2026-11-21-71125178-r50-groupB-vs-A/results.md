# 版どうしの性能比較

候補: `71125178276ef134fe297b2d227c401a4e42368e`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009496 | 0.000327 |
| functions-main-0-0 | after | 0.009148 | 0.000151 |
| functions-main-0-1 | before | 0.009696 | 0.000656 |
| functions-main-0-1 | after | 0.009648 | 0.000270 |
| functions-main-64-0 | before | 0.009966 | 0.000401 |
| functions-main-64-0 | after | 0.009919 | 0.000226 |
| functions-main-256-0 | before | 0.011214 | 0.000341 |
| functions-main-256-0 | after | 0.011445 | 0.000162 |
| functions-main-1000-0 | before | 0.017732 | 0.000538 |
| functions-main-1000-0 | after | 0.017855 | 0.000647 |
| functions-main-1000-1 | before | 0.017895 | 0.000445 |
| functions-main-1000-1 | after | 0.018023 | 0.000593 |
| functions-args-0-0 | before | 0.009315 | 0.000241 |
| functions-args-0-0 | after | 0.009103 | 0.000375 |
| functions-args-0-1 | before | 0.009481 | 0.000252 |
| functions-args-0-1 | after | 0.009141 | 0.000073 |
| functions-args-1000-0 | before | 0.025804 | 0.000473 |
| functions-args-1000-0 | after | 0.025388 | 0.000274 |
| functions-args-1000-1 | before | 0.025932 | 0.000535 |
| functions-args-1000-1 | after | 0.026108 | 0.000799 |
| functions-modules-0-0 | before | 0.009451 | 0.000249 |
| functions-modules-0-0 | after | 0.009573 | 0.000262 |
| functions-modules-0-1 | before | 0.009427 | 0.000541 |
| functions-modules-0-1 | after | 0.009596 | 0.000180 |
| functions-modules-1000-0 | before | 0.018771 | 0.000303 |
| functions-modules-1000-0 | after | 0.018863 | 0.000586 |
| functions-modules-1000-1 | before | 0.018258 | 0.000262 |
| functions-modules-1000-1 | after | 0.018468 | 0.000215 |
| existing-fib | before | 0.010825 | 0.000242 |
| existing-fib | after | 0.010852 | 0.000066 |
| existing-loop | before | 0.010898 | 0.000159 |
| existing-loop | after | 0.010863 | 0.000180 |
| existing-string | before | 0.011197 | 0.000061 |
| existing-string | after | 0.011539 | 0.000172 |
| higher-0-0 | before | 0.009397 | 0.000312 |
| higher-0-0 | after | 0.009560 | 0.000251 |
| higher-1-0 | before | 0.009553 | 0.000144 |
| higher-1-0 | after | 0.009482 | 0.000259 |
| classes-0 | before | 0.012231 | 0.000155 |
| classes-0 | after | 0.012548 | 0.000337 |
| higher-0-300 | before | 0.030775 | 0.000655 |
| higher-0-300 | after | 0.030974 | 0.000572 |
| higher-1-300 | before | 0.032491 | 0.000846 |
| higher-1-300 | after | 0.032320 | 0.000482 |
| classes-300 | before | 0.040342 | 0.000297 |
| classes-300 | after | 0.040054 | 0.001544 |
| depth-0-8 | before | 0.010743 | 0.000268 |
| depth-0-8 | after | 0.010594 | 0.000136 |
| depth-1-8 | before | 0.011120 | 0.000433 |
| depth-1-8 | after | 0.010900 | 0.000398 |
| f1-nofail-call | before | 0.009602 | 0.000559 |
| f1-nofail-call | after | 0.009832 | 0.000259 |
| f1-join-effects | before | 0.009649 | 0.000356 |
| f1-join-effects | after | 0.009703 | 0.000372 |
| control-16.3 | before | 0.009324 | 0.000269 |
| control-16.3 | after | 0.009010 | 0.000064 |
| interval-bind-64 | before | 0.009238 | 0.000195 |
| interval-bind-64 | after | 0.009429 | 0.000314 |
| interval-bind-256 | before | 0.009893 | 0.000289 |
| interval-bind-256 | after | 0.009892 | 0.000291 |
| interval-add-64 | before | 0.010000 | 0.000351 |
| interval-add-64 | after | 0.009967 | 0.000388 |
| interval-add-256 | before | 0.011933 | 0.000451 |
| interval-add-256 | after | 0.011961 | 0.000262 |
| interval-flow-64 | before | 0.010650 | 0.000211 |
| interval-flow-64 | after | 0.010903 | 0.000227 |
| interval-flow-256 | before | 0.016380 | 0.000673 |
| interval-flow-256 | after | 0.016055 | 0.000469 |
| interval-range-0 | before | 0.012904 | 0.000345 |
| interval-range-0 | after | 0.012745 | 0.000260 |
| interval-range-64 | before | 0.025968 | 0.000728 |
| interval-range-64 | after | 0.026155 | 0.000892 |
| interval-range-256 | before | 0.068348 | 0.001667 |
| interval-range-256 | after | 0.067804 | 0.002122 |
| interval-http-0 | before | 0.013255 | 0.000212 |
| interval-http-0 | after | 0.013160 | 0.000253 |
| interval-http-64 | before | 0.017998 | 0.000354 |
| interval-http-64 | after | 0.018209 | 0.000359 |
| interval-http-256 | before | 0.029141 | 0.000997 |
| interval-http-256 | after | 0.029598 | 0.000543 |
| interval-width-Integer8-64 | before | 0.010631 | 0.000232 |
| interval-width-Integer8-64 | after | 0.010488 | 0.000263 |
| interval-width-Integer8-256 | before | 0.015917 | 0.000321 |
| interval-width-Integer8-256 | after | 0.015927 | 0.000325 |
| interval-width-Integer16-64 | before | 0.011390 | 0.000199 |
| interval-width-Integer16-64 | after | 0.011010 | 0.000252 |
| interval-width-Integer16-256 | before | 0.016713 | 0.000496 |
| interval-width-Integer16-256 | after | 0.016637 | 0.000300 |
| interval-width-Integer32-64 | before | 0.011353 | 0.000289 |
| interval-width-Integer32-64 | after | 0.011232 | 0.000215 |
| interval-width-Integer32-256 | before | 0.016556 | 0.000580 |
| interval-width-Integer32-256 | after | 0.016604 | 0.000155 |
| interval-width-Integer64-64 | before | 0.011421 | 0.000578 |
| interval-width-Integer64-64 | after | 0.011434 | 0.000417 |
| interval-width-Integer64-256 | before | 0.016140 | 0.000403 |
| interval-width-Integer64-256 | after | 0.016158 | 0.000518 |
| interval-width-UnsignedInteger16-64 | before | 0.010799 | 0.000177 |
| interval-width-UnsignedInteger16-64 | after | 0.010637 | 0.000172 |
| interval-width-UnsignedInteger16-256 | before | 0.015542 | 0.000324 |
| interval-width-UnsignedInteger16-256 | after | 0.015676 | 0.000584 |
| interval-width-UnsignedInteger32-64 | before | 0.011042 | 0.000358 |
| interval-width-UnsignedInteger32-64 | after | 0.011337 | 0.000090 |
| interval-width-UnsignedInteger32-256 | before | 0.016158 | 0.000135 |
| interval-width-UnsignedInteger32-256 | after | 0.016153 | 0.000381 |
| interval-width-UnsignedInteger64-64 | before | 0.011156 | 0.000188 |
| interval-width-UnsignedInteger64-64 | after | 0.011377 | 0.002280 |
| interval-width-UnsignedInteger64-256 | before | 0.016148 | 0.000231 |
| interval-width-UnsignedInteger64-256 | after | 0.015967 | 0.000290 |
| property-seven-24-20-1000-all-ok | before | 0.026187 | 0.000606 |
| property-seven-24-20-1000-all-ok | after | 0.026519 | 0.000540 |
| property-seven-24-20-1000-always-error | before | 0.024619 | 0.000153 |
| property-seven-24-20-1000-always-error | after | 0.025027 | 0.000662 |
| property-distinct-24-20-1000-all-ok | before | 0.025600 | 0.000772 |
| property-distinct-24-20-1000-all-ok | after | 0.026200 | 0.000723 |
| property-distinct-24-20-1000-always-error | before | 0.025406 | 0.000690 |
| property-distinct-24-20-1000-always-error | after | 0.025342 | 0.000734 |
| property-zero-24-20-1000-all-ok | before | 0.026671 | 0.000424 |
| property-zero-24-20-1000-all-ok | after | 0.026730 | 0.000341 |
| property-zero-24-20-1000-always-error | before | 0.024678 | 0.000653 |
| property-zero-24-20-1000-always-error | after | 0.024908 | 0.000593 |
| property-max-24-20-1000-all-ok | before | 0.026096 | 0.000327 |
| property-max-24-20-1000-all-ok | after | 0.026382 | 0.000196 |
| property-max-24-20-1000-always-error | before | 0.025646 | 0.000268 |
| property-max-24-20-1000-always-error | after | 0.025978 | 0.000375 |
| order-string-candidates | before | 0.023510 | 0.000504 |
| order-string-candidates | after | 0.023252 | 0.000241 |
| order-string-all-ok | before | 0.026170 | 0.000365 |
| order-string-all-ok | after | 0.026287 | 0.000217 |
| order-string-always-error | before | 0.024555 | 0.000521 |
| order-string-always-error | after | 0.024866 | 0.000271 |
| order-map-candidates | before | 0.023296 | 0.000137 |
| order-map-candidates | after | 0.023135 | 0.000716 |
| order-map-all-ok | before | 0.026521 | 0.001175 |
| order-map-all-ok | after | 0.027057 | 0.000719 |
| order-map-always-error | before | 0.026452 | 0.000790 |
| order-map-always-error | after | 0.025926 | 0.000722 |
| order-record-candidates | before | 0.021233 | 0.000094 |
| order-record-candidates | after | 0.021475 | 0.000407 |
| order-record-all-ok | before | 0.022580 | 0.000920 |
| order-record-all-ok | after | 0.022985 | 0.000732 |
| order-record-always-error | before | 0.022645 | 0.000381 |
| order-record-always-error | after | 0.022512 | 0.000411 |
| build-string-builder-8-0 | before | 0.010599 | 0.000225 |
| build-string-builder-8-0 | after | 0.010335 | 0.000107 |
| build-string-builder-all-8-0 | before | 0.010360 | 0.000138 |
| build-string-builder-all-8-0 | after | 0.010290 | 0.000129 |
| build-string-concatenate-8-0 | before | 0.010361 | 0.000246 |
| build-string-concatenate-8-0 | after | 0.010408 | 0.000329 |
| build-string-join-8-0 | before | 0.010396 | 0.000322 |
| build-string-join-8-0 | after | 0.010469 | 0.000192 |
| build-list-builder-8-0 | before | 0.010597 | 0.000739 |
| build-list-builder-8-0 | after | 0.010603 | 0.000601 |
| build-list-builder-all-8-0 | before | 0.011010 | 0.000453 |
| build-list-builder-all-8-0 | after | 0.011096 | 0.000257 |
| build-list-concatenate-8-0 | before | 0.011858 | 0.000466 |
| build-list-concatenate-8-0 | after | 0.011999 | 0.000288 |
| build-list-fold-8-0 | before | 0.011530 | 0.000269 |
| build-list-fold-8-0 | after | 0.011618 | 0.000123 |
| build-bytes-builder-8-0 | before | 0.011025 | 0.000308 |
| build-bytes-builder-8-0 | after | 0.011072 | 0.000199 |
| build-bytes-builder-all-8-0 | before | 0.011498 | 0.000260 |
| build-bytes-builder-all-8-0 | after | 0.011242 | 0.000288 |
| build-bytes-concatenate-8-0 | before | 0.011430 | 0.000194 |
| build-bytes-concatenate-8-0 | after | 0.011346 | 0.000279 |
| patterns-integer-100 | before | 0.010895 | 0.000507 |
| patterns-integer-100 | after | 0.011044 | 0.000406 |
| codegen-let-100 | before | 0.011842 | 0.000346 |
| codegen-let-100 | after | 0.012048 | 0.000253 |
| external-tests-normal-1 | before | 0.012862 | 0.000219 |
| external-tests-normal-1 | after | 0.012941 | 0.000209 |
| runtime-fib-short | before | 0.013777 | 0.000187 |
| runtime-fib-short | after | 0.013693 | 0.000112 |
| runtime-loop-short | before | 0.018963 | 0.000221 |
| runtime-loop-short | after | 0.019277 | 0.000247 |
| runtime-list-short | before | 0.031549 | 0.000630 |
| runtime-list-short | after | 0.032018 | 0.000426 |
| runtime-tree-short | before | 0.014653 | 0.000484 |
| runtime-tree-short | after | 0.014508 | 0.000231 |
| runtime-eval-short | before | 0.019005 | 0.000527 |
| runtime-eval-short | after | 0.018894 | 0.000267 |
| runtime-string-short | before | 0.013139 | 0.000613 |
| runtime-string-short | after | 0.013071 | 0.000372 |
| runtime-println-short | before | 0.013091 | 0.000316 |
| runtime-println-short | after | 0.013181 | 0.000324 |
| runtime-lines-short | before | 0.012692 | 0.000361 |
| runtime-lines-short | after | 0.012567 | 0.000214 |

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
    "before": "561e7da2de02e51953c7762392b5edadd6fcefee",
    "after": "71125178276ef134fe297b2d227c401a4e42368e"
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
    "before": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite/target/bench/builds/561e7da2de02e51953c7762392b5edadd6fcefee-default/build.log",
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite/target/bench/builds/71125178276ef134fe297b2d227c401a4e42368e-default/build.log"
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
| functions-args-0-1 | 達成 | -0.0003397090000021308 | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0025803542000005565 |
| functions-args-1000-1 | 判定不能 | None | 0.0025932000000011613 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002 |
| functions-modules-1000-1 | 判定不能 | None | 0.002 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 達成 | 0.00034212500000307955 | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.002 |
| higher-0-300 | 判定不能 | None | 0.003077450000000681 |
| higher-1-300 | 判定不能 | None | 0.0032490540999987163 |
| classes-300 | 判定不能 | None | 0.0040341666999978544 |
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
| interval-range-64 | 判定不能 | None | 0.0025968041999988147 |
| interval-range-256 | 判定不能 | None | 0.006834816700001057 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.0029141041000002588 |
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
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.0026186916999989766 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.0024619374999986124 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.002559966700002292 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.0025406000000003817 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.0026670541000015646 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.0024677958000012268 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.0026095625000010616 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.0025646166999990783 |
| order-string-candidates | 判定不能 | None | 0.0023510207999976277 |
| order-string-all-ok | 判定不能 | None | 0.002617016700000363 |
| order-string-always-error | 判定不能 | None | 0.002455491699998902 |
| order-map-candidates | 判定不能 | None | 0.0023295542000028036 |
| order-map-all-ok | 判定不能 | None | 0.002652125000000183 |
| order-map-always-error | 判定不能 | None | 0.0026451624999992876 |
| order-record-candidates | 判定不能 | None | 0.0021233041000016327 |
| order-record-all-ok | 判定不能 | None | 0.002258037499998977 |
| order-record-always-error | 判定不能 | None | 0.0022645374999996195 |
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
| runtime-list-short | 判定不能 | None | 0.0031548958000001907 |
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
    "verify": 0.4891254169999968,
    "cli": 3.98407550099995,
    "warmup": 0.479782331999985,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 1.2420083330000011,
    "cli": 9.68657587599995,
    "warmup": 1.252040213000157,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8594557500000235,
    "cli": 6.061796167000068,
    "warmup": 0.8591943790001153,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.24449795800001084,
    "cli": 2.3376194159999955,
    "warmup": 0.24380649999997672,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.047984208999992006,
    "cli": 0.20457691699999714,
    "warmup": 0.022764499000004434,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.025227875000013,
    "cli": 0.22461054199999353,
    "warmup": 0.024723833000024342,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 8.334000000331798e-06,
    "cli": 3.4589999984291353e-06,
    "warmup": 0,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.03092104099999915,
    "cli": 0.23577045800001883,
    "warmup": 0.025279291999993347,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.13024704200006454
  },
  "runtime": {
    "verify": 0.2765484580000077,
    "cli": 2.2032783749999396,
    "warmup": 0.2773424170000567,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
