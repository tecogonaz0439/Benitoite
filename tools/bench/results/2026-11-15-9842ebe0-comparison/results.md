# 版どうしの性能比較

候補: `9842ebe017ead9627a7eb307b2545d7800d14bfd`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014674 | 0.000271 |
| functions-main-0-0 | after | 0.014894 | 0.000367 |
| functions-main-0-1 | before | 0.014665 | 0.000757 |
| functions-main-0-1 | after | 0.014886 | 0.000487 |
| functions-main-64-0 | before | 0.014975 | 0.000205 |
| functions-main-64-0 | after | 0.015524 | 0.000268 |
| functions-main-256-0 | before | 0.016565 | 0.000308 |
| functions-main-256-0 | after | 0.017216 | 0.000310 |
| functions-main-1000-0 | before | 0.022968 | 0.000250 |
| functions-main-1000-0 | after | 0.024358 | 0.000282 |
| functions-main-1000-1 | before | 0.022952 | 0.000230 |
| functions-main-1000-1 | after | 0.024273 | 0.000412 |
| functions-args-0-0 | before | 0.014435 | 0.000359 |
| functions-args-0-0 | after | 0.014653 | 0.000375 |
| functions-args-0-1 | before | 0.014167 | 0.000305 |
| functions-args-0-1 | after | 0.014487 | 0.000286 |
| functions-args-1000-0 | before | 0.031358 | 0.000447 |
| functions-args-1000-0 | after | 0.032188 | 0.000659 |
| functions-args-1000-1 | before | 0.030726 | 0.000594 |
| functions-args-1000-1 | after | 0.032611 | 0.000436 |
| functions-modules-0-0 | before | 0.014523 | 0.000276 |
| functions-modules-0-0 | after | 0.014951 | 0.000165 |
| functions-modules-0-1 | before | 0.014627 | 0.000590 |
| functions-modules-0-1 | after | 0.015019 | 0.000499 |
| functions-modules-1000-0 | before | 0.023662 | 0.000230 |
| functions-modules-1000-0 | after | 0.025219 | 0.000420 |
| functions-modules-1000-1 | before | 0.023744 | 0.000377 |
| functions-modules-1000-1 | after | 0.024973 | 0.000310 |
| existing-fib | before | 0.015153 | 0.000235 |
| existing-fib | after | 0.015801 | 0.000332 |
| existing-loop | before | 0.014918 | 0.000186 |
| existing-loop | after | 0.015858 | 0.000170 |
| existing-string | before | 0.015164 | 0.000218 |
| existing-string | after | 0.016182 | 0.000160 |
| higher-0-0 | before | 0.014716 | 0.000303 |
| higher-0-0 | after | 0.015048 | 0.000395 |
| higher-1-0 | before | 0.015750 | 0.000175 |
| higher-1-0 | after | 0.016094 | 0.000310 |
| classes-0 | before | 0.021633 | 0.000437 |
| classes-0 | after | 0.022501 | 0.000313 |
| higher-0-300 | before | 0.032603 | 0.000247 |
| higher-0-300 | after | 0.044617 | 0.000670 |
| higher-1-300 | before | 0.036971 | 0.000128 |
| higher-1-300 | after | 0.049222 | 0.000890 |
| classes-300 | before | 0.045103 | 0.001273 |
| classes-300 | after | 0.108484 | 0.000734 |
| depth-0-8 | before | 0.016389 | 0.000190 |
| depth-0-8 | after | 0.017217 | 0.000308 |
| depth-1-8 | before | 0.017027 | 0.000142 |
| depth-1-8 | after | 0.017669 | 0.000170 |
| f1-nofail-call | before | 0.016422 | 0.000575 |
| f1-nofail-call | after | 0.016557 | 0.000783 |
| f1-join-effects | before | 0.016106 | 0.000145 |
| f1-join-effects | after | 0.016478 | 0.000207 |
| control-16.3 | before | 0.014661 | 0.000056 |
| control-16.3 | after | 0.015166 | 0.000210 |
| interval-bind-64 | before | 0.015037 | 0.000322 |
| interval-bind-64 | after | 0.015545 | 0.000120 |
| interval-bind-256 | before | 0.015457 | 0.000366 |
| interval-bind-256 | after | 0.016332 | 0.000224 |
| interval-add-64 | before | 0.015074 | 0.000076 |
| interval-add-64 | after | 0.015522 | 0.000219 |
| interval-add-256 | before | 0.016845 | 0.000627 |
| interval-add-256 | after | 0.017383 | 0.000207 |
| interval-flow-64 | before | 0.016148 | 0.000425 |
| interval-flow-64 | after | 0.017129 | 0.000140 |
| interval-flow-256 | before | 0.020002 | 0.000295 |
| interval-flow-256 | after | 0.023943 | 0.000312 |
| interval-range-0 | before | 0.022704 | 0.000359 |
| interval-range-0 | after | 0.023749 | 0.000668 |
| interval-range-64 | before | 0.028080 | 0.000449 |
| interval-range-64 | after | 0.035169 | 0.001034 |
| interval-range-256 | before | 0.044299 | 0.000748 |
| interval-range-256 | after | 0.103253 | 0.000981 |
| interval-http-0 | before | 0.023292 | 0.000268 |
| interval-http-0 | after | 0.024409 | 0.000246 |
| interval-http-64 | before | 0.027245 | 0.000514 |
| interval-http-64 | after | 0.260941 | 0.005057 |
| interval-http-256 | before | 0.036769 | 0.000779 |
| interval-http-256 | after | 3.730825 | 0.047257 |
| interval-width-Integer8-64 | before | 0.015952 | 0.000595 |
| interval-width-Integer8-64 | after | 0.016340 | 0.000271 |
| interval-width-Integer8-256 | before | 0.020411 | 0.000579 |
| interval-width-Integer8-256 | after | 0.020850 | 0.000346 |
| interval-width-Integer16-64 | before | 0.015863 | 0.000301 |
| interval-width-Integer16-64 | after | 0.015941 | 0.000322 |
| interval-width-Integer16-256 | before | 0.019939 | 0.000403 |
| interval-width-Integer16-256 | after | 0.020712 | 0.000214 |
| interval-width-Integer32-64 | before | 0.015865 | 0.000242 |
| interval-width-Integer32-64 | after | 0.016373 | 0.000191 |
| interval-width-Integer32-256 | before | 0.020425 | 0.000636 |
| interval-width-Integer32-256 | after | 0.020674 | 0.000203 |
| interval-width-Integer64-64 | before | 0.015822 | 0.000403 |
| interval-width-Integer64-64 | after | 0.016308 | 0.000199 |
| interval-width-Integer64-256 | before | 0.019677 | 0.000282 |
| interval-width-Integer64-256 | after | 0.020336 | 0.000318 |
| interval-width-UnsignedInteger16-64 | before | 0.015821 | 0.000491 |
| interval-width-UnsignedInteger16-64 | after | 0.016266 | 0.000345 |
| interval-width-UnsignedInteger16-256 | before | 0.019697 | 0.000626 |
| interval-width-UnsignedInteger16-256 | after | 0.020010 | 0.000114 |
| interval-width-UnsignedInteger32-64 | before | 0.015755 | 0.000130 |
| interval-width-UnsignedInteger32-64 | after | 0.016222 | 0.000169 |
| interval-width-UnsignedInteger32-256 | before | 0.019344 | 0.000357 |
| interval-width-UnsignedInteger32-256 | after | 0.019946 | 0.000310 |
| interval-width-UnsignedInteger64-64 | before | 0.015955 | 0.000267 |
| interval-width-UnsignedInteger64-64 | after | 0.016333 | 0.000416 |
| interval-width-UnsignedInteger64-256 | before | 0.019828 | 0.000540 |
| interval-width-UnsignedInteger64-256 | after | 0.020220 | 0.000373 |
| property-seven-24-20-1000-all-ok | before | 0.045009 | 0.001480 |
| property-seven-24-20-1000-all-ok | after | 0.047029 | 0.000512 |
| property-seven-24-20-1000-always-error | before | 0.043731 | 0.000641 |
| property-seven-24-20-1000-always-error | after | 0.045905 | 0.000690 |
| property-distinct-24-20-1000-all-ok | before | 0.043307 | 0.000409 |
| property-distinct-24-20-1000-all-ok | after | 0.045735 | 0.000610 |
| property-distinct-24-20-1000-always-error | before | 0.044118 | 0.000434 |
| property-distinct-24-20-1000-always-error | after | 0.045508 | 0.000372 |
| property-zero-24-20-1000-all-ok | before | 0.044466 | 0.000833 |
| property-zero-24-20-1000-all-ok | after | 0.046785 | 0.000421 |
| property-zero-24-20-1000-always-error | before | 0.043161 | 0.000258 |
| property-zero-24-20-1000-always-error | after | 0.045675 | 0.000774 |
| property-max-24-20-1000-all-ok | before | 0.044164 | 0.000289 |
| property-max-24-20-1000-all-ok | after | 0.047312 | 0.001360 |
| property-max-24-20-1000-always-error | before | 0.042763 | 0.001168 |
| property-max-24-20-1000-always-error | after | 0.045617 | 0.000240 |
| order-string-candidates | before | 0.042562 | 0.000580 |
| order-string-candidates | after | 0.045510 | 0.000982 |
| order-string-all-ok | before | 0.044003 | 0.000613 |
| order-string-all-ok | after | 0.045787 | 0.000741 |
| order-string-always-error | before | 0.043223 | 0.000740 |
| order-string-always-error | after | 0.046033 | 0.000740 |
| order-map-candidates | before | 0.043676 | 0.000261 |
| order-map-candidates | after | 0.045698 | 0.000248 |
| order-map-all-ok | before | 0.043626 | 0.000687 |
| order-map-all-ok | after | 0.046703 | 0.000684 |
| order-map-always-error | before | 0.043388 | 0.000118 |
| order-map-always-error | after | 0.045997 | 0.000758 |
| order-record-candidates | before | 0.044341 | 0.000361 |
| order-record-candidates | after | 0.046368 | 0.000812 |
| order-record-all-ok | before | 0.044132 | 0.000559 |
| order-record-all-ok | after | 0.047069 | 0.000359 |
| order-record-always-error | before | 0.043999 | 0.001334 |
| order-record-always-error | after | 0.046960 | 0.000392 |
| build-string-builder-8-0 | before | 0.018186 | 0.000129 |
| build-string-builder-8-0 | after | 0.018255 | 0.000116 |
| build-string-builder-all-8-0 | before | 0.017934 | 0.000460 |
| build-string-builder-all-8-0 | after | 0.018657 | 0.000134 |
| build-string-concatenate-8-0 | before | 0.017846 | 0.000314 |
| build-string-concatenate-8-0 | after | 0.018343 | 0.000199 |
| build-string-join-8-0 | before | 0.017510 | 0.000332 |
| build-string-join-8-0 | after | 0.017641 | 0.000545 |
| build-list-builder-8-0 | before | 0.018394 | 0.000631 |
| build-list-builder-8-0 | after | 0.018644 | 0.000244 |
| build-list-builder-all-8-0 | before | 0.017642 | 0.000301 |
| build-list-builder-all-8-0 | after | 0.018197 | 0.000239 |
| build-list-concatenate-8-0 | before | 0.018251 | 0.000296 |
| build-list-concatenate-8-0 | after | 0.018792 | 0.000244 |
| build-list-fold-8-0 | before | 0.018644 | 0.000640 |
| build-list-fold-8-0 | after | 0.018895 | 0.000706 |
| build-bytes-builder-8-0 | before | 0.017859 | 0.000401 |
| build-bytes-builder-8-0 | after | 0.018523 | 0.000130 |
| build-bytes-builder-all-8-0 | before | 0.018209 | 0.000219 |
| build-bytes-builder-all-8-0 | after | 0.018773 | 0.000516 |
| build-bytes-concatenate-8-0 | before | 0.018547 | 0.000269 |
| build-bytes-concatenate-8-0 | after | 0.018948 | 0.000228 |
| patterns-integer-100 | before | 0.016334 | 0.000393 |
| patterns-integer-100 | after | 0.016928 | 0.000416 |
| codegen-let-100 | before | 0.019297 | 0.000390 |
| codegen-let-100 | after | 0.019581 | 0.000260 |
| bridge-shared-8 | before | 0.005175 | 0.000275 |
| bridge-shared-8 | after | 0.004940 | 0.000357 |
| external-tests-normal-1 | before | 0.019914 | 0.000423 |
| external-tests-normal-1 | after | 0.020620 | 0.000449 |
| runtime-fib-short | before | 0.020030 | 0.000365 |
| runtime-fib-short | after | 0.020557 | 0.000105 |
| runtime-loop-short | before | 0.025783 | 0.000148 |
| runtime-loop-short | after | 0.026561 | 0.000136 |
| runtime-list-short | before | 0.031118 | 0.000188 |
| runtime-list-short | after | 0.032121 | 0.000305 |
| runtime-tree-short | before | 0.020519 | 0.000456 |
| runtime-tree-short | after | 0.021016 | 0.000563 |
| runtime-eval-short | before | 0.023936 | 0.000276 |
| runtime-eval-short | after | 0.025458 | 0.000291 |
| runtime-string-short | before | 0.018778 | 0.000453 |
| runtime-string-short | after | 0.019622 | 0.000313 |
| runtime-println-short | before | 0.019197 | 0.000269 |
| runtime-println-short | after | 0.019811 | 0.000112 |
| runtime-lines-short | before | 0.020211 | 0.000353 |
| runtime-lines-short | after | 0.020905 | 0.000078 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.825e-05 | 3.25e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 4.042e-06 | 7.51e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 2.2458e-05 | 3.835e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.5375e-05 | 8.34e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.542e-06 | 2.92e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 1.8917e-05 | 9.58e-07 |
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
    "after": "9842ebe017ead9627a7eb307b2545d7800d14bfd"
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
| functions-main-64-0 | 達成 | 0.0005487089999860473 | 0.002 |
| functions-main-256-0 | 達成 | 0.0006515410000247357 | 0.002 |
| functions-main-1000-0 | 達成 | 0.0013903739999818754 | 0.0022967958999998927 |
| functions-main-1000-1 | 達成 | 0.001321458999996139 | 0.0022951624999990373 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0031358124999997018 |
| functions-args-1000-1 | 達成 | 0.0018853750000289438 | 0.0030725749999987785 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 達成 | 0.0015577080000070964 | 0.002366175000000226 |
| functions-modules-1000-1 | 達成 | 0.0012291250000089349 | 0.002374416600000018 |
| existing-fib | 達成 | 0.0006474589999641012 | 0.002 |
| existing-loop | 達成 | 0.0009403749999705724 | 0.002 |
| existing-string | 達成 | 0.0010181260000194925 | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 達成 | 0.0008678330000009282 | 0.0021632707999998503 |
| higher-0-300 | 退行の疑い | 0.012014584000013429 | 0.003260270799998466 |
| higher-1-300 | 退行の疑い | 0.012251083000023755 | 0.0036970957999983515 |
| classes-300 | 退行の疑い | 0.06338087500000711 | 0.004510337499999651 |
| depth-0-8 | 達成 | 0.0008281660000193369 | 0.002 |
| depth-1-8 | 達成 | 0.0006414160000076663 | 0.002 |
| f1-nofail-call | 判定不能 | None | 0.002 |
| f1-join-effects | 達成 | 0.00037258400001860537 | 0.002 |
| control-16.3 | 達成 | 0.0005053329999782363 | 0.002 |
| interval-bind-64 | 達成 | 0.0005071239999949739 | 0.002 |
| interval-bind-256 | 達成 | 0.000875207999996519 | 0.002 |
| interval-add-64 | 達成 | 0.0004475419999891983 | 0.002 |
| interval-add-256 | 判定不能 | None | 0.002 |
| interval-flow-64 | 達成 | 0.000981666000001269 | 0.002 |
| interval-flow-256 | 退行の疑い | 0.003940666999994846 | 0.002000216700000124 |
| interval-range-0 | 達成 | 0.00104579100002411 | 0.002270354199998792 |
| interval-range-64 | 退行の疑い | 0.007088750999997728 | 0.0028079832999992507 |
| interval-range-256 | 退行の疑い | 0.05895370900000785 | 0.004429916600000183 |
| interval-http-0 | 達成 | 0.0011172079999823836 | 0.002329170900000577 |
| interval-http-64 | 退行の疑い | 0.23369587500002353 | 0.0027245124999979 |
| interval-http-256 | 退行の疑い | 3.694055959000025 | 0.0036769124999977976 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002041104200000632 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 達成 | 0.0007722919999935129 | 0.002 |
| interval-width-Integer32-64 | 達成 | 0.0005077079999864509 | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.0020425415999994812 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 達成 | 0.0006587909999780095 | 0.002 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-64 | 達成 | 0.0004676249999988613 | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002 |
| property-seven-24-20-1000-all-ok | 達成 | 0.0020204579999756334 | 0.004500900000002162 |
| property-seven-24-20-1000-always-error | 達成 | 0.002174916000029725 | 0.00437305419999916 |
| property-distinct-24-20-1000-all-ok | 達成 | 0.002428209000015613 | 0.0043306957999988075 |
| property-distinct-24-20-1000-always-error | 達成 | 0.0013901250000003529 | 0.004411774999999807 |
| property-zero-24-20-1000-all-ok | 達成 | 0.0023184999999728007 | 0.004446604100002105 |
| property-zero-24-20-1000-always-error | 達成 | 0.002514291999972329 | 0.004316070800001626 |
| property-max-24-20-1000-all-ok | 達成 | 0.003148374999994985 | 0.004416399999999499 |
| property-max-24-20-1000-always-error | 達成 | 0.0028538750000279833 | 0.004276312499999335 |
| order-string-candidates | 達成 | 0.002947792000014715 | 0.00425620409999965 |
| order-string-all-ok | 達成 | 0.0017839169999831483 | 0.004400283300000751 |
| order-string-always-error | 達成 | 0.002810124999996333 | 0.004322300000001178 |
| order-map-candidates | 達成 | 0.0020222080000280584 | 0.004367554199998835 |
| order-map-all-ok | 達成 | 0.0030777500000169766 | 0.004362566699998638 |
| order-map-always-error | 達成 | 0.002608958000024586 | 0.004338758299999768 |
| order-record-candidates | 達成 | 0.0020271669999942787 | 0.004434087500001738 |
| order-record-all-ok | 達成 | 0.0029370839999955933 | 0.004413158299999509 |
| order-record-always-error | 達成 | 0.0029605000000003656 | 0.004399908299998856 |
| build-string-builder-8-0 | 判定不能 | None | 0.002 |
| build-string-builder-all-8-0 | 達成 | 0.0007227080000120623 | 0.002 |
| build-string-concatenate-8-0 | 判定不能 | None | 0.002 |
| build-string-join-8-0 | 判定不能 | None | 0.002 |
| build-list-builder-8-0 | 判定不能 | None | 0.002 |
| build-list-builder-all-8-0 | 達成 | 0.0005549580000092647 | 0.002 |
| build-list-concatenate-8-0 | 達成 | 0.0005410830000016631 | 0.002 |
| build-list-fold-8-0 | 判定不能 | None | 0.002 |
| build-bytes-builder-8-0 | 達成 | 0.0006635840000228654 | 0.002 |
| build-bytes-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-bytes-concatenate-8-0 | 判定不能 | None | 0.002 |
| runtime-fib-short | 達成 | 0.0005270840000264343 | 0.0020030290999983437 |
| runtime-loop-short | 達成 | 0.0007775010000159455 | 0.0025783332999992584 |
| runtime-list-short | 達成 | 0.0010027919999799906 | 0.003111795800001005 |
| runtime-tree-short | 判定不能 | None | 0.0020519124999992754 |
| runtime-eval-short | 達成 | 0.00152191799998036 | 0.0023936165999998596 |
| runtime-string-short | 達成 | 0.0008435839999947348 | 0.002 |
| runtime-println-short | 達成 | 0.0006138749999990978 | 0.002 |
| runtime-lines-short | 達成 | 0.000693541000003961 | 0.0020211458999995105 |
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
    "verify": 2.2914880000000153,
    "cli": 5.8119892509999715,
    "warmup": 0.6598748739999394,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 11.419750874999977,
    "cli": 33.91231375199982,
    "warmup": 5.625628710999848,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.5272665419999782,
    "cli": 10.732921457000032,
    "warmup": 1.5429843779999999,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.40341366699999526,
    "cli": 3.9851279990000137,
    "warmup": 0.40701841999992894,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.1095514590000164,
    "cli": 0.3178834160000008,
    "warmup": 0.03428612499999417,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.038632624999991094,
    "cli": 0.37402466699998627,
    "warmup": 0.038649791000011646,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010168833999983917,
    "cli": 0.2229911659999857,
    "warmup": 0.009915000000006557,
    "probe_warmup": 0.008650832999990143,
    "rss": 0,
    "stages": 0.04346591599997396,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04452216699999667,
    "cli": 0.38220270800002254,
    "warmup": 0.04050920899999255,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.20189875000002644
  },
  "runtime": {
    "verify": 0.36806333300000915,
    "cli": 3.2644250839999813,
    "warmup": 0.3692505829999675,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
