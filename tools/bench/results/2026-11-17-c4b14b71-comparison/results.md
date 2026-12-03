# 版どうしの性能比較

候補: `c4b14b71beed0fb57820c4f30f77d17ced7182bb`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.015533 | 0.000120 |
| functions-main-0-0 | after | 0.015119 | 0.000610 |
| functions-main-0-1 | before | 0.015429 | 0.000238 |
| functions-main-0-1 | after | 0.015291 | 0.000385 |
| functions-main-64-0 | before | 0.015810 | 0.000202 |
| functions-main-64-0 | after | 0.015916 | 0.000361 |
| functions-main-256-0 | before | 0.017194 | 0.000153 |
| functions-main-256-0 | after | 0.017269 | 0.000173 |
| functions-main-1000-0 | before | 0.023281 | 0.000576 |
| functions-main-1000-0 | after | 0.022929 | 0.000416 |
| functions-main-1000-1 | before | 0.023061 | 0.000336 |
| functions-main-1000-1 | after | 0.023198 | 0.000537 |
| functions-args-0-0 | before | 0.015405 | 0.000531 |
| functions-args-0-0 | after | 0.014980 | 0.000329 |
| functions-args-0-1 | before | 0.015248 | 0.000294 |
| functions-args-0-1 | after | 0.015310 | 0.000341 |
| functions-args-1000-0 | before | 0.032091 | 0.000325 |
| functions-args-1000-0 | after | 0.031934 | 0.000328 |
| functions-args-1000-1 | before | 0.032034 | 0.000370 |
| functions-args-1000-1 | after | 0.031823 | 0.000296 |
| functions-modules-0-0 | before | 0.015401 | 0.000430 |
| functions-modules-0-0 | after | 0.015349 | 0.000510 |
| functions-modules-0-1 | before | 0.014965 | 0.000291 |
| functions-modules-0-1 | after | 0.014657 | 0.000245 |
| functions-modules-1000-0 | before | 0.023933 | 0.000383 |
| functions-modules-1000-0 | after | 0.023671 | 0.000244 |
| functions-modules-1000-1 | before | 0.024447 | 0.000397 |
| functions-modules-1000-1 | after | 0.024268 | 0.000369 |
| existing-fib | before | 0.016203 | 0.000243 |
| existing-fib | after | 0.016317 | 0.000269 |
| existing-loop | before | 0.015729 | 0.000350 |
| existing-loop | after | 0.016030 | 0.000290 |
| existing-string | before | 0.016107 | 0.000114 |
| existing-string | after | 0.016395 | 0.000389 |
| higher-0-0 | before | 0.015545 | 0.000185 |
| higher-0-0 | after | 0.015352 | 0.000145 |
| higher-1-0 | before | 0.016604 | 0.000323 |
| higher-1-0 | after | 0.016608 | 0.000178 |
| classes-0 | before | 0.022193 | 0.000369 |
| classes-0 | after | 0.021710 | 0.000565 |
| higher-0-300 | before | 0.032816 | 0.000228 |
| higher-0-300 | after | 0.036022 | 0.000767 |
| higher-1-300 | before | 0.037607 | 0.002815 |
| higher-1-300 | after | 0.040307 | 0.000784 |
| classes-300 | before | 0.045753 | 0.000700 |
| classes-300 | after | 0.049162 | 0.000491 |
| depth-0-8 | before | 0.017051 | 0.000338 |
| depth-0-8 | after | 0.017225 | 0.000359 |
| depth-1-8 | before | 0.017645 | 0.000356 |
| depth-1-8 | after | 0.017679 | 0.000569 |
| f1-nofail-call | before | 0.016316 | 0.000605 |
| f1-nofail-call | after | 0.016191 | 0.000337 |
| f1-join-effects | before | 0.016321 | 0.000176 |
| f1-join-effects | after | 0.016367 | 0.000343 |
| control-16.3 | before | 0.015550 | 0.000438 |
| control-16.3 | after | 0.015350 | 0.000138 |
| interval-bind-64 | before | 0.015733 | 0.000170 |
| interval-bind-64 | after | 0.015996 | 0.000208 |
| interval-bind-256 | before | 0.016449 | 0.000050 |
| interval-bind-256 | after | 0.016316 | 0.000364 |
| interval-add-64 | before | 0.016029 | 0.000305 |
| interval-add-64 | after | 0.015842 | 0.000278 |
| interval-add-256 | before | 0.017885 | 0.000211 |
| interval-add-256 | after | 0.017894 | 0.000156 |
| interval-flow-64 | before | 0.016826 | 0.000390 |
| interval-flow-64 | after | 0.016855 | 0.000237 |
| interval-flow-256 | before | 0.020192 | 0.000230 |
| interval-flow-256 | after | 0.020681 | 0.000711 |
| interval-range-0 | before | 0.023288 | 0.000764 |
| interval-range-0 | after | 0.022750 | 0.000482 |
| interval-range-64 | before | 0.029089 | 0.000342 |
| interval-range-64 | after | 0.030155 | 0.000539 |
| interval-range-256 | before | 0.045209 | 0.000967 |
| interval-range-256 | after | 0.051815 | 0.000312 |
| interval-http-0 | before | 0.024476 | 0.000222 |
| interval-http-0 | after | 0.024132 | 0.000376 |
| interval-http-64 | before | 0.028573 | 0.000501 |
| interval-http-64 | after | 0.030371 | 0.000161 |
| interval-http-256 | before | 0.037262 | 0.000649 |
| interval-http-256 | after | 0.044738 | 0.000571 |
| interval-width-Integer8-64 | before | 0.016888 | 0.000308 |
| interval-width-Integer8-64 | after | 0.016460 | 0.000355 |
| interval-width-Integer8-256 | before | 0.021263 | 0.000357 |
| interval-width-Integer8-256 | after | 0.021656 | 0.000336 |
| interval-width-Integer16-64 | before | 0.016757 | 0.000274 |
| interval-width-Integer16-64 | after | 0.016950 | 0.000273 |
| interval-width-Integer16-256 | before | 0.021123 | 0.000615 |
| interval-width-Integer16-256 | after | 0.021880 | 0.000381 |
| interval-width-Integer32-64 | before | 0.016700 | 0.000350 |
| interval-width-Integer32-64 | after | 0.016683 | 0.000286 |
| interval-width-Integer32-256 | before | 0.021134 | 0.000504 |
| interval-width-Integer32-256 | after | 0.021671 | 0.000719 |
| interval-width-Integer64-64 | before | 0.016588 | 0.000229 |
| interval-width-Integer64-64 | after | 0.016349 | 0.000292 |
| interval-width-Integer64-256 | before | 0.020258 | 0.000150 |
| interval-width-Integer64-256 | after | 0.020735 | 0.000262 |
| interval-width-UnsignedInteger16-64 | before | 0.016396 | 0.000631 |
| interval-width-UnsignedInteger16-64 | after | 0.016202 | 0.000882 |
| interval-width-UnsignedInteger16-256 | before | 0.020535 | 0.000875 |
| interval-width-UnsignedInteger16-256 | after | 0.022256 | 0.000938 |
| interval-width-UnsignedInteger32-64 | before | 0.017053 | 0.000502 |
| interval-width-UnsignedInteger32-64 | after | 0.016868 | 0.000201 |
| interval-width-UnsignedInteger32-256 | before | 0.020572 | 0.000496 |
| interval-width-UnsignedInteger32-256 | after | 0.021065 | 0.000801 |
| interval-width-UnsignedInteger64-64 | before | 0.016421 | 0.000112 |
| interval-width-UnsignedInteger64-64 | after | 0.016775 | 0.000200 |
| interval-width-UnsignedInteger64-256 | before | 0.020252 | 0.000216 |
| interval-width-UnsignedInteger64-256 | after | 0.020799 | 0.000243 |
| property-seven-24-20-1000-all-ok | before | 0.044804 | 0.000543 |
| property-seven-24-20-1000-all-ok | after | 0.045108 | 0.000572 |
| property-seven-24-20-1000-always-error | before | 0.044183 | 0.000919 |
| property-seven-24-20-1000-always-error | after | 0.044073 | 0.000265 |
| property-distinct-24-20-1000-all-ok | before | 0.044709 | 0.000277 |
| property-distinct-24-20-1000-all-ok | after | 0.044594 | 0.000542 |
| property-distinct-24-20-1000-always-error | before | 0.045006 | 0.001187 |
| property-distinct-24-20-1000-always-error | after | 0.045104 | 0.001536 |
| property-zero-24-20-1000-all-ok | before | 0.044866 | 0.000765 |
| property-zero-24-20-1000-all-ok | after | 0.044707 | 0.000911 |
| property-zero-24-20-1000-always-error | before | 0.043836 | 0.001174 |
| property-zero-24-20-1000-always-error | after | 0.044501 | 0.001042 |
| property-max-24-20-1000-all-ok | before | 0.045508 | 0.000735 |
| property-max-24-20-1000-all-ok | after | 0.045833 | 0.000405 |
| property-max-24-20-1000-always-error | before | 0.043884 | 0.000442 |
| property-max-24-20-1000-always-error | after | 0.044314 | 0.000863 |
| order-string-candidates | before | 0.043389 | 0.000361 |
| order-string-candidates | after | 0.043176 | 0.000650 |
| order-string-all-ok | before | 0.043468 | 0.001613 |
| order-string-all-ok | after | 0.044375 | 0.002171 |
| order-string-always-error | before | 0.044170 | 0.000322 |
| order-string-always-error | after | 0.043824 | 0.000241 |
| order-map-candidates | before | 0.044534 | 0.000334 |
| order-map-candidates | after | 0.044524 | 0.001385 |
| order-map-all-ok | before | 0.045139 | 0.000484 |
| order-map-all-ok | after | 0.045067 | 0.000403 |
| order-map-always-error | before | 0.044681 | 0.000885 |
| order-map-always-error | after | 0.044888 | 0.000592 |
| order-record-candidates | before | 0.045019 | 0.000335 |
| order-record-candidates | after | 0.045483 | 0.000325 |
| order-record-all-ok | before | 0.044937 | 0.000445 |
| order-record-all-ok | after | 0.045752 | 0.000499 |
| order-record-always-error | before | 0.044672 | 0.001077 |
| order-record-always-error | after | 0.045447 | 0.000350 |
| build-string-builder-8-0 | before | 0.018327 | 0.000661 |
| build-string-builder-8-0 | after | 0.018343 | 0.000219 |
| build-string-builder-all-8-0 | before | 0.018608 | 0.000466 |
| build-string-builder-all-8-0 | after | 0.018726 | 0.000146 |
| build-string-concatenate-8-0 | before | 0.018638 | 0.000309 |
| build-string-concatenate-8-0 | after | 0.018747 | 0.000255 |
| build-string-join-8-0 | before | 0.018597 | 0.000321 |
| build-string-join-8-0 | after | 0.018197 | 0.000336 |
| build-list-builder-8-0 | before | 0.018331 | 0.000138 |
| build-list-builder-8-0 | after | 0.018488 | 0.000290 |
| build-list-builder-all-8-0 | before | 0.018493 | 0.000243 |
| build-list-builder-all-8-0 | after | 0.018647 | 0.000200 |
| build-list-concatenate-8-0 | before | 0.018682 | 0.000615 |
| build-list-concatenate-8-0 | after | 0.018740 | 0.000727 |
| build-list-fold-8-0 | before | 0.018328 | 0.000284 |
| build-list-fold-8-0 | after | 0.017746 | 0.000642 |
| build-bytes-builder-8-0 | before | 0.017995 | 0.000257 |
| build-bytes-builder-8-0 | after | 0.018092 | 0.000260 |
| build-bytes-builder-all-8-0 | before | 0.018988 | 0.000317 |
| build-bytes-builder-all-8-0 | after | 0.019012 | 0.000566 |
| build-bytes-concatenate-8-0 | before | 0.019478 | 0.000391 |
| build-bytes-concatenate-8-0 | after | 0.019407 | 0.000442 |
| patterns-integer-100 | before | 0.016846 | 0.000190 |
| patterns-integer-100 | after | 0.017031 | 0.000113 |
| codegen-let-100 | before | 0.020079 | 0.000678 |
| codegen-let-100 | after | 0.020087 | 0.000647 |
| bridge-shared-8 | before | 0.005710 | 0.000246 |
| bridge-shared-8 | after | 0.005527 | 0.000632 |
| external-tests-normal-1 | before | 0.020403 | 0.000877 |
| external-tests-normal-1 | after | 0.020547 | 0.000640 |
| runtime-fib-short | before | 0.021379 | 0.000666 |
| runtime-fib-short | after | 0.021516 | 0.000567 |
| runtime-loop-short | before | 0.026800 | 0.000113 |
| runtime-loop-short | after | 0.026856 | 0.000220 |
| runtime-list-short | before | 0.032182 | 0.000550 |
| runtime-list-short | after | 0.032748 | 0.000501 |
| runtime-tree-short | before | 0.020919 | 0.000324 |
| runtime-tree-short | after | 0.021346 | 0.000093 |
| runtime-eval-short | before | 0.024856 | 0.000428 |
| runtime-eval-short | after | 0.026079 | 0.000521 |
| runtime-string-short | before | 0.019996 | 0.000023 |
| runtime-string-short | after | 0.020519 | 0.000038 |
| runtime-println-short | before | 0.020351 | 0.000297 |
| runtime-println-short | after | 0.021253 | 0.000487 |
| runtime-lines-short | before | 0.021523 | 0.000246 |
| runtime-lines-short | after | 0.021597 | 0.000175 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.6542e-05 | 1.709e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.625e-06 | 2.92e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 2.0334e-05 | 1.959e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.6875e-05 | 1.418e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.375e-06 | 6.66e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 2.0793e-05 | 1.791e-06 |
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
    "before": "35f7b097bb7558431b2318bb09d61988b30e250f",
    "after": "c4b14b71beed0fb57820c4f30f77d17ced7182bb"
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
| functions-main-1000-0 | 判定不能 | None | 0.0023281375000010485 |
| functions-main-1000-1 | 判定不能 | None | 0.002306083299998818 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0032091124999993783 |
| functions-args-1000-1 | 判定不能 | None | 0.0032034124999995583 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002393337499998438 |
| functions-modules-1000-1 | 判定不能 | None | 0.002444679100000258 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.0022192708000005725 |
| higher-0-300 | 達成 | 0.003205583999999817 | 0.003281633299999953 |
| higher-1-300 | 判定不能 | None | 0.0037606584000002387 |
| classes-300 | 達成 | 0.0034091259999797785 | 0.004575266600002692 |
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
| interval-flow-256 | 判定不能 | None | 0.002019245899998623 |
| interval-range-0 | 判定不能 | None | 0.002328825000000734 |
| interval-range-64 | 達成 | 0.0010660000000086711 | 0.0029088500000000296 |
| interval-range-256 | 退行の疑い | 0.00660537600001021 | 0.004520929099999194 |
| interval-http-0 | 判定不能 | None | 0.0024476332999995524 |
| interval-http-64 | 達成 | 0.0017977079999980106 | 0.002857329200000436 |
| interval-http-256 | 退行の疑い | 0.007476541999977826 | 0.003726162500001351 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002126337499998954 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.002112266599999657 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.002113383400001112 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 達成 | 0.0004772919999709302 | 0.0020258000000012545 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.0020534667000021048 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002057208400000832 |
| interval-width-UnsignedInteger64-64 | 達成 | 0.00035433300001841417 | 0.002 |
| interval-width-UnsignedInteger64-256 | 達成 | 0.0005471249999970951 | 0.0020251666000007163 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.0044804457999987335 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004418345900000987 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.0044709042000022235 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.00450064169999962 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004486579199999597 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004383587499998498 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.00455080420000229 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004388445799997954 |
| order-string-candidates | 判定不能 | None | 0.004338891700001568 |
| order-string-all-ok | 判定不能 | None | 0.004346812500000396 |
| order-string-always-error | 判定不能 | None | 0.004416950000000953 |
| order-map-candidates | 判定不能 | None | 0.004453374999999937 |
| order-map-all-ok | 判定不能 | None | 0.004513875000000667 |
| order-map-always-error | 判定不能 | None | 0.0044681125000010985 |
| order-record-candidates | 判定不能 | None | 0.004501858300000094 |
| order-record-all-ok | 判定不能 | None | 0.004493749999997476 |
| order-record-always-error | 判定不能 | None | 0.004467150000002107 |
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
| runtime-fib-short | 判定不能 | None | 0.0021378667000021777 |
| runtime-loop-short | 判定不能 | None | 0.0026800207999997383 |
| runtime-list-short | 判定不能 | None | 0.0032181583999999932 |
| runtime-tree-short | 達成 | 0.00042733399999406174 | 0.0020918750000021194 |
| runtime-eval-short | 達成 | 0.0012225010000008751 | 0.002485641600000577 |
| runtime-string-short | 達成 | 0.0005229999999869506 | 0.002 |
| runtime-println-short | 達成 | 0.0009022510000136208 | 0.0020350915999983953 |
| runtime-lines-short | 判定不能 | None | 0.002152295799999138 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.0020078667000007046 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 判定不能 | None | 0.00204033329999902 |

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
    "verify": 2.2895306669999798,
    "cli": 5.918824166000036,
    "warmup": 0.6687612439998247,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.4312573750000013,
    "cli": 13.98117141700007,
    "warmup": 1.6526150389999543,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.5303416250000055,
    "cli": 10.717996872000015,
    "warmup": 1.517079333000055,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.409808374999983,
    "cli": 4.0434177520000105,
    "warmup": 0.4105877509999232,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.11273362500000417,
    "cli": 0.32635062500000345,
    "warmup": 0.03452458399999614,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03963637500001482,
    "cli": 0.3881257909999931,
    "warmup": 0.04031500000002097,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010918208000020968,
    "cli": 0.23151045800000247,
    "warmup": 0.011007791999986694,
    "probe_warmup": 0.01008708300000194,
    "rss": 0,
    "stages": 0.04644879099998889,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04658137499998816,
    "cli": 0.3908643329999961,
    "warmup": 0.040829042000012805,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.21140483300004576
  },
  "runtime": {
    "verify": 0.37794066600000065,
    "cli": 3.393891999999994,
    "warmup": 0.3792140829999937,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
