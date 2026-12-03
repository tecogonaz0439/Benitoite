# 版どうしの性能比較

候補: `e7b91b40647d9663de41c41bf1896aa55ccf94de`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014602 | 0.000236 |
| functions-main-0-0 | after | 0.014766 | 0.000351 |
| functions-main-0-1 | before | 0.014888 | 0.000607 |
| functions-main-0-1 | after | 0.014870 | 0.000525 |
| functions-main-64-0 | before | 0.015315 | 0.000452 |
| functions-main-64-0 | after | 0.015189 | 0.000525 |
| functions-main-256-0 | before | 0.016919 | 0.000293 |
| functions-main-256-0 | after | 0.017183 | 0.000301 |
| functions-main-1000-0 | before | 0.023328 | 0.000327 |
| functions-main-1000-0 | after | 0.023880 | 0.000584 |
| functions-main-1000-1 | before | 0.023583 | 0.000449 |
| functions-main-1000-1 | after | 0.023718 | 0.000355 |
| functions-args-0-0 | before | 0.014973 | 0.000313 |
| functions-args-0-0 | after | 0.014944 | 0.000276 |
| functions-args-0-1 | before | 0.015132 | 0.000197 |
| functions-args-0-1 | after | 0.014992 | 0.000140 |
| functions-args-1000-0 | before | 0.032254 | 0.000857 |
| functions-args-1000-0 | after | 0.031933 | 0.001305 |
| functions-args-1000-1 | before | 0.031678 | 0.000190 |
| functions-args-1000-1 | after | 0.032066 | 0.000655 |
| functions-modules-0-0 | before | 0.015232 | 0.000287 |
| functions-modules-0-0 | after | 0.014955 | 0.000360 |
| functions-modules-0-1 | before | 0.014808 | 0.000370 |
| functions-modules-0-1 | after | 0.014956 | 0.000178 |
| functions-modules-1000-0 | before | 0.023850 | 0.000859 |
| functions-modules-1000-0 | after | 0.023912 | 0.000630 |
| functions-modules-1000-1 | before | 0.023980 | 0.000618 |
| functions-modules-1000-1 | after | 0.023761 | 0.000883 |
| existing-fib | before | 0.015789 | 0.000310 |
| existing-fib | after | 0.017156 | 0.000362 |
| existing-loop | before | 0.016189 | 0.000365 |
| existing-loop | after | 0.017313 | 0.000202 |
| existing-string | before | 0.016083 | 0.000273 |
| existing-string | after | 0.017230 | 0.000213 |
| higher-0-0 | before | 0.015448 | 0.000897 |
| higher-0-0 | after | 0.015031 | 0.000299 |
| higher-1-0 | before | 0.016250 | 0.000139 |
| higher-1-0 | after | 0.015887 | 0.000350 |
| classes-0 | before | 0.021783 | 0.000414 |
| classes-0 | after | 0.024257 | 0.000451 |
| higher-0-300 | before | 0.035623 | 0.000624 |
| higher-0-300 | after | 0.036084 | 0.000962 |
| higher-1-300 | before | 0.040335 | 0.000999 |
| higher-1-300 | after | 0.040237 | 0.000744 |
| classes-300 | before | 0.049616 | 0.001587 |
| classes-300 | after | 0.051182 | 0.001212 |
| depth-0-8 | before | 0.016949 | 0.000404 |
| depth-0-8 | after | 0.017203 | 0.000955 |
| depth-1-8 | before | 0.017411 | 0.000490 |
| depth-1-8 | after | 0.017388 | 0.000198 |
| f1-nofail-call | before | 0.016244 | 0.000254 |
| f1-nofail-call | after | 0.016243 | 0.000567 |
| f1-join-effects | before | 0.016066 | 0.000464 |
| f1-join-effects | after | 0.015950 | 0.000281 |
| control-16.3 | before | 0.014914 | 0.000198 |
| control-16.3 | after | 0.014970 | 0.000347 |
| interval-bind-64 | before | 0.015043 | 0.000286 |
| interval-bind-64 | after | 0.015102 | 0.000313 |
| interval-bind-256 | before | 0.015708 | 0.000287 |
| interval-bind-256 | after | 0.015659 | 0.000114 |
| interval-add-64 | before | 0.015294 | 0.002722 |
| interval-add-64 | after | 0.015032 | 0.000425 |
| interval-add-256 | before | 0.017662 | 0.000303 |
| interval-add-256 | after | 0.017298 | 0.000370 |
| interval-flow-64 | before | 0.016414 | 0.000319 |
| interval-flow-64 | after | 0.016192 | 0.000505 |
| interval-flow-256 | before | 0.021170 | 0.000451 |
| interval-flow-256 | after | 0.021211 | 0.000421 |
| interval-range-0 | before | 0.022754 | 0.000383 |
| interval-range-0 | after | 0.024768 | 0.000246 |
| interval-range-64 | before | 0.029328 | 0.000432 |
| interval-range-64 | after | 0.031500 | 0.000523 |
| interval-range-256 | before | 0.050359 | 0.000528 |
| interval-range-256 | after | 0.052904 | 0.000944 |
| interval-http-0 | before | 0.023311 | 0.000221 |
| interval-http-0 | after | 0.025671 | 0.000437 |
| interval-http-64 | before | 0.029306 | 0.000577 |
| interval-http-64 | after | 0.031887 | 0.000642 |
| interval-http-256 | before | 0.045160 | 0.000782 |
| interval-http-256 | after | 0.047346 | 0.000262 |
| interval-width-Integer8-64 | before | 0.016556 | 0.000124 |
| interval-width-Integer8-64 | after | 0.016467 | 0.000224 |
| interval-width-Integer8-256 | before | 0.021578 | 0.000181 |
| interval-width-Integer8-256 | after | 0.021498 | 0.000334 |
| interval-width-Integer16-64 | before | 0.016515 | 0.000214 |
| interval-width-Integer16-64 | after | 0.016581 | 0.000335 |
| interval-width-Integer16-256 | before | 0.021474 | 0.000381 |
| interval-width-Integer16-256 | after | 0.021686 | 0.000119 |
| interval-width-Integer32-64 | before | 0.016515 | 0.000196 |
| interval-width-Integer32-64 | after | 0.016276 | 0.000297 |
| interval-width-Integer32-256 | before | 0.022008 | 0.000241 |
| interval-width-Integer32-256 | after | 0.021773 | 0.000305 |
| interval-width-Integer64-64 | before | 0.016501 | 0.000234 |
| interval-width-Integer64-64 | after | 0.016380 | 0.000219 |
| interval-width-Integer64-256 | before | 0.021608 | 0.000217 |
| interval-width-Integer64-256 | after | 0.021597 | 0.000487 |
| interval-width-UnsignedInteger16-64 | before | 0.016526 | 0.000232 |
| interval-width-UnsignedInteger16-64 | after | 0.016581 | 0.000547 |
| interval-width-UnsignedInteger16-256 | before | 0.021090 | 0.000311 |
| interval-width-UnsignedInteger16-256 | after | 0.021637 | 0.000252 |
| interval-width-UnsignedInteger32-64 | before | 0.016154 | 0.000430 |
| interval-width-UnsignedInteger32-64 | after | 0.016087 | 0.000624 |
| interval-width-UnsignedInteger32-256 | before | 0.020876 | 0.000161 |
| interval-width-UnsignedInteger32-256 | after | 0.021254 | 0.000494 |
| interval-width-UnsignedInteger64-64 | before | 0.016161 | 0.000318 |
| interval-width-UnsignedInteger64-64 | after | 0.015878 | 0.000210 |
| interval-width-UnsignedInteger64-256 | before | 0.021514 | 0.000258 |
| interval-width-UnsignedInteger64-256 | after | 0.021313 | 0.000932 |
| property-seven-24-20-1000-all-ok | before | 0.045429 | 0.001136 |
| property-seven-24-20-1000-all-ok | after | 0.050847 | 0.001018 |
| property-seven-24-20-1000-always-error | before | 0.044354 | 0.000478 |
| property-seven-24-20-1000-always-error | after | 0.049095 | 0.000928 |
| property-distinct-24-20-1000-all-ok | before | 0.045026 | 0.001010 |
| property-distinct-24-20-1000-all-ok | after | 0.050634 | 0.000766 |
| property-distinct-24-20-1000-always-error | before | 0.044091 | 0.000418 |
| property-distinct-24-20-1000-always-error | after | 0.048750 | 0.000870 |
| property-zero-24-20-1000-all-ok | before | 0.044773 | 0.001240 |
| property-zero-24-20-1000-all-ok | after | 0.050665 | 0.000772 |
| property-zero-24-20-1000-always-error | before | 0.043560 | 0.000901 |
| property-zero-24-20-1000-always-error | after | 0.049035 | 0.000477 |
| property-max-24-20-1000-all-ok | before | 0.046201 | 0.001045 |
| property-max-24-20-1000-all-ok | after | 0.051443 | 0.001282 |
| property-max-24-20-1000-always-error | before | 0.044322 | 0.000557 |
| property-max-24-20-1000-always-error | after | 0.049421 | 0.000598 |
| order-string-candidates | before | 0.043340 | 0.000439 |
| order-string-candidates | after | 0.048341 | 0.000572 |
| order-string-all-ok | before | 0.044093 | 0.000689 |
| order-string-all-ok | after | 0.049366 | 0.000990 |
| order-string-always-error | before | 0.044885 | 0.001129 |
| order-string-always-error | after | 0.049862 | 0.002165 |
| order-map-candidates | before | 0.045074 | 0.000886 |
| order-map-candidates | after | 0.050312 | 0.000690 |
| order-map-all-ok | before | 0.043908 | 0.000706 |
| order-map-all-ok | after | 0.049664 | 0.000351 |
| order-map-always-error | before | 0.043536 | 0.000602 |
| order-map-always-error | after | 0.048763 | 0.000236 |
| order-record-candidates | before | 0.044166 | 0.000574 |
| order-record-candidates | after | 0.049089 | 0.000495 |
| order-record-all-ok | before | 0.043871 | 0.000581 |
| order-record-all-ok | after | 0.049500 | 0.000869 |
| order-record-always-error | before | 0.044299 | 0.000901 |
| order-record-always-error | after | 0.049378 | 0.000640 |
| build-string-builder-8-0 | before | 0.017609 | 0.000346 |
| build-string-builder-8-0 | after | 0.017865 | 0.000234 |
| build-string-builder-all-8-0 | before | 0.017808 | 0.000254 |
| build-string-builder-all-8-0 | after | 0.017919 | 0.000213 |
| build-string-concatenate-8-0 | before | 0.017632 | 0.000458 |
| build-string-concatenate-8-0 | after | 0.018040 | 0.000290 |
| build-string-join-8-0 | before | 0.017548 | 0.000211 |
| build-string-join-8-0 | after | 0.017666 | 0.000167 |
| build-list-builder-8-0 | before | 0.017817 | 0.000189 |
| build-list-builder-8-0 | after | 0.017850 | 0.000249 |
| build-list-builder-all-8-0 | before | 0.017986 | 0.000399 |
| build-list-builder-all-8-0 | after | 0.017882 | 0.000115 |
| build-list-concatenate-8-0 | before | 0.018218 | 0.000377 |
| build-list-concatenate-8-0 | after | 0.018404 | 0.000426 |
| build-list-fold-8-0 | before | 0.017995 | 0.000134 |
| build-list-fold-8-0 | after | 0.018183 | 0.000262 |
| build-bytes-builder-8-0 | before | 0.018257 | 0.000242 |
| build-bytes-builder-8-0 | after | 0.017971 | 0.000259 |
| build-bytes-builder-all-8-0 | before | 0.017935 | 0.000182 |
| build-bytes-builder-all-8-0 | after | 0.018232 | 0.000285 |
| build-bytes-concatenate-8-0 | before | 0.018297 | 0.000453 |
| build-bytes-concatenate-8-0 | after | 0.018081 | 0.000285 |
| patterns-integer-100 | before | 0.016119 | 0.000351 |
| patterns-integer-100 | after | 0.015595 | 0.000359 |
| codegen-let-100 | before | 0.019155 | 0.000284 |
| codegen-let-100 | after | 0.019365 | 0.000375 |
| bridge-shared-8 | before | 0.004741 | 0.000520 |
| external-tests-normal-1 | before | 0.019605 | 0.000323 |
| external-tests-normal-1 | after | 0.019820 | 0.000209 |
| runtime-fib-short | before | 0.020171 | 0.000461 |
| runtime-fib-short | after | 0.022720 | 0.000172 |
| runtime-loop-short | before | 0.025827 | 0.000442 |
| runtime-loop-short | after | 0.028265 | 0.000327 |
| runtime-list-short | before | 0.031659 | 0.001090 |
| runtime-list-short | after | 0.034780 | 0.000390 |
| runtime-tree-short | before | 0.020733 | 0.000615 |
| runtime-tree-short | after | 0.023183 | 0.000481 |
| runtime-eval-short | before | 0.024608 | 0.000185 |
| runtime-eval-short | after | 0.027251 | 0.000091 |
| runtime-string-short | before | 0.018905 | 0.000410 |
| runtime-string-short | after | 0.021561 | 0.000345 |
| runtime-println-short | before | 0.019327 | 0.000160 |
| runtime-println-short | after | 0.021749 | 0.000297 |
| runtime-lines-short | before | 0.020294 | 0.000309 |
| runtime-lines-short | after | 0.021160 | 0.000232 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.4292e-05 | 4.59e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.458e-06 | 1.66e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.7667e-05 | 2.51e-07 |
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
    "after": "e7b91b40647d9663de41c41bf1896aa55ccf94de"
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
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite/target/bench/builds/e7b91b40647d9663de41c41bf1896aa55ccf94de-default/build.log"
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
| functions-main-1000-0 | 判定不能 | None | 0.0023327749999992875 |
| functions-main-1000-1 | 判定不能 | None | 0.0023582583999996135 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0032253582999999253 |
| functions-args-1000-1 | 判定不能 | None | 0.0031678124999999116 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.0023850333000012824 |
| functions-modules-1000-1 | 判定不能 | None | 0.002398024999999393 |
| existing-fib | 達成 | 0.001366998999998259 | 0.002 |
| existing-loop | 達成 | 0.0011242079999789212 | 0.002 |
| existing-string | 達成 | 0.0011474580000054857 | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 退行の疑い | 0.0024732920000047898 | 0.0021783333000001902 |
| higher-0-300 | 判定不能 | None | 0.003562287500000139 |
| higher-1-300 | 判定不能 | None | 0.004033508300000222 |
| classes-300 | 判定不能 | None | 0.004961591699999702 |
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
| interval-flow-256 | 判定不能 | None | 0.0021170249999997283 |
| interval-range-0 | 達成 | 0.0020144159999944122 | 0.002275354200000379 |
| interval-range-64 | 達成 | 0.0021725410000072998 | 0.0029327584000000684 |
| interval-range-256 | 達成 | 0.0025450830000011138 | 0.005035900000000027 |
| interval-http-0 | 退行の疑い | 0.0023599579999853404 | 0.002331087500000706 |
| interval-http-64 | 達成 | 0.0025812909999984868 | 0.0029306000000005384 |
| interval-http-256 | 達成 | 0.0021867500000070095 | 0.004515970799999991 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.0021578166000011836 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.0021473791999994775 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.002200820900000622 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.0021607750000001147 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.0021089959000008206 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002087550000000249 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.0021514249999995626 |
| property-seven-24-20-1000-all-ok | 退行の疑い | 0.00541741600000023 | 0.004542949999999735 |
| property-seven-24-20-1000-always-error | 退行の疑い | 0.004740626000000248 | 0.004435433300000113 |
| property-distinct-24-20-1000-all-ok | 退行の疑い | 0.005607957999984592 | 0.004502562500000806 |
| property-distinct-24-20-1000-always-error | 退行の疑い | 0.004658457999994425 | 0.004409137499999361 |
| property-zero-24-20-1000-all-ok | 退行の疑い | 0.0058914999999899464 | 0.0044773125000006075 |
| property-zero-24-20-1000-always-error | 退行の疑い | 0.005475790999994956 | 0.004355954199999701 |
| property-max-24-20-1000-all-ok | 退行の疑い | 0.005242334000001847 | 0.00462010829999997 |
| property-max-24-20-1000-always-error | 退行の疑い | 0.005098333000006505 | 0.004432249999999272 |
| order-string-candidates | 退行の疑い | 0.005001125000006823 | 0.0043339750000001235 |
| order-string-all-ok | 退行の疑い | 0.005272624999989262 | 0.00440931250000034 |
| order-string-always-error | 退行の疑い | 0.004976958000000309 | 0.004488508299999694 |
| order-map-candidates | 退行の疑い | 0.00523845899999742 | 0.004507395800000325 |
| order-map-all-ok | 退行の疑い | 0.0057561239999870395 | 0.004390804200001242 |
| order-map-always-error | 退行の疑い | 0.00522629199998903 | 0.00435362500000025 |
| order-record-candidates | 退行の疑い | 0.004922833999998488 | 0.004416608300000746 |
| order-record-all-ok | 退行の疑い | 0.005628999999998996 | 0.00438706670000073 |
| order-record-always-error | 退行の疑い | 0.00507962499997916 | 0.004429854200000705 |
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
| runtime-fib-short | 退行の疑い | 0.002549625000000333 | 0.0020170541999988247 |
| runtime-loop-short | 達成 | 0.0024381670000082067 | 0.0025827249999991865 |
| runtime-list-short | 達成 | 0.003120749999993677 | 0.0031659125000004455 |
| runtime-tree-short | 退行の疑い | 0.0024507919999905425 | 0.0020732624999993733 |
| runtime-eval-short | 退行の疑い | 0.0026427509999678023 | 0.002460804100002179 |
| runtime-string-short | 退行の疑い | 0.0026554580000208716 | 0.002 |
| runtime-println-short | 退行の疑い | 0.002421792000035339 | 0.002 |
| runtime-lines-short | 達成 | 0.0008661260000053517 | 0.002029379100000028 |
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
    "verify": 1.0911674999999974,
    "cli": 5.895241625999958,
    "warmup": 0.6675387480000126,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 2.614809459,
    "cli": 13.954801372000077,
    "warmup": 1.6834808779999264,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.6398955840000013,
    "cli": 11.082013792999959,
    "warmup": 1.5989280400000325,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.41829724999999485,
    "cli": 3.910931583999968,
    "warmup": 0.3999927479999599,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.09556258300000309,
    "cli": 0.3044171669999969,
    "warmup": 0.03198374999999487,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.04242154199999959,
    "cli": 0.3673305419999906,
    "warmup": 0.038200625000001764,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.005959042000000636,
    "cli": 0.10776387499998918,
    "warmup": 0.005007125000020096,
    "probe_warmup": 0.004428333000021212,
    "rss": 0,
    "stages": 0.020493332999990344,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.046836167000009254,
    "cli": 0.3742836250000039,
    "warmup": 0.03879345899997588,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.1952118330000303
  },
  "runtime": {
    "verify": 0.39931562499999984,
    "cli": 3.3182624599999997,
    "warmup": 0.38461708500000213,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
