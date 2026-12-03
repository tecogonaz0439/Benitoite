# 版どうしの性能比較

候補: `bc50e9f180eb0af4641fd82627f7d637700e5025`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.016372 | 0.000197 |
| functions-main-0-0 | after | 0.016173 | 0.000157 |
| functions-main-0-1 | before | 0.016279 | 0.000249 |
| functions-main-0-1 | after | 0.015964 | 0.000641 |
| functions-main-64-0 | before | 0.016768 | 0.000100 |
| functions-main-64-0 | after | 0.016907 | 0.000427 |
| functions-main-256-0 | before | 0.018537 | 0.000285 |
| functions-main-256-0 | after | 0.018533 | 0.000255 |
| functions-main-1000-0 | before | 0.025266 | 0.000228 |
| functions-main-1000-0 | after | 0.025353 | 0.000420 |
| functions-main-1000-1 | before | 0.025228 | 0.000245 |
| functions-main-1000-1 | after | 0.025554 | 0.000590 |
| functions-args-0-0 | before | 0.016318 | 0.000607 |
| functions-args-0-0 | after | 0.016353 | 0.000377 |
| functions-args-0-1 | before | 0.016454 | 0.000617 |
| functions-args-0-1 | after | 0.016410 | 0.000217 |
| functions-args-1000-0 | before | 0.033741 | 0.000665 |
| functions-args-1000-0 | after | 0.034000 | 0.000257 |
| functions-args-1000-1 | before | 0.034104 | 0.000783 |
| functions-args-1000-1 | after | 0.034001 | 0.000175 |
| functions-modules-0-0 | before | 0.016130 | 0.000206 |
| functions-modules-0-0 | after | 0.016241 | 0.000220 |
| functions-modules-0-1 | before | 0.016477 | 0.000462 |
| functions-modules-0-1 | after | 0.016193 | 0.001059 |
| functions-modules-1000-0 | before | 0.025514 | 0.000810 |
| functions-modules-1000-0 | after | 0.025772 | 0.000588 |
| functions-modules-1000-1 | before | 0.026311 | 0.000849 |
| functions-modules-1000-1 | after | 0.025867 | 0.000233 |
| existing-fib | before | 0.017150 | 0.000457 |
| existing-fib | after | 0.017273 | 0.000363 |
| existing-loop | before | 0.017019 | 0.000469 |
| existing-loop | after | 0.016928 | 0.000327 |
| existing-string | before | 0.016875 | 0.000194 |
| existing-string | after | 0.017036 | 0.000117 |
| higher-0-0 | before | 0.016352 | 0.000168 |
| higher-0-0 | after | 0.016229 | 0.000296 |
| higher-1-0 | before | 0.017199 | 0.000235 |
| higher-1-0 | after | 0.017356 | 0.000507 |
| classes-0 | before | 0.023336 | 0.000369 |
| classes-0 | after | 0.023392 | 0.000555 |
| higher-0-300 | before | 0.035466 | 0.000816 |
| higher-0-300 | after | 0.035452 | 0.000521 |
| higher-1-300 | before | 0.040170 | 0.000529 |
| higher-1-300 | after | 0.039919 | 0.000207 |
| classes-300 | before | 0.048953 | 0.000501 |
| classes-300 | after | 0.048548 | 0.000699 |
| depth-0-8 | before | 0.018233 | 0.000179 |
| depth-0-8 | after | 0.018336 | 0.000284 |
| depth-1-8 | before | 0.018964 | 0.000353 |
| depth-1-8 | after | 0.018511 | 0.000430 |
| f1-nofail-call | before | 0.018525 | 0.001136 |
| f1-nofail-call | after | 0.018593 | 0.000642 |
| f1-join-effects | before | 0.017624 | 0.000489 |
| f1-join-effects | after | 0.017556 | 0.000464 |
| control-16.3 | before | 0.016587 | 0.000339 |
| control-16.3 | after | 0.016456 | 0.000920 |
| interval-bind-64 | before | 0.016713 | 0.000177 |
| interval-bind-64 | after | 0.016634 | 0.000406 |
| interval-bind-256 | before | 0.017539 | 0.000387 |
| interval-bind-256 | after | 0.017248 | 0.000242 |
| interval-add-64 | before | 0.016799 | 0.000434 |
| interval-add-64 | after | 0.016626 | 0.000391 |
| interval-add-256 | before | 0.018580 | 0.000213 |
| interval-add-256 | after | 0.018914 | 0.000515 |
| interval-flow-64 | before | 0.017263 | 0.000367 |
| interval-flow-64 | after | 0.017136 | 0.000214 |
| interval-flow-256 | before | 0.021420 | 0.000502 |
| interval-flow-256 | after | 0.021326 | 0.000105 |
| interval-range-0 | before | 0.025442 | 0.000636 |
| interval-range-0 | after | 0.025532 | 0.000695 |
| interval-range-64 | before | 0.030600 | 0.000867 |
| interval-range-64 | after | 0.030606 | 0.000636 |
| interval-range-256 | before | 0.046790 | 0.000603 |
| interval-range-256 | after | 0.046564 | 0.001521 |
| interval-http-0 | before | 0.025330 | 0.000309 |
| interval-http-0 | after | 0.025840 | 0.000252 |
| interval-http-64 | before | 0.029364 | 0.000314 |
| interval-http-64 | after | 0.029280 | 0.000280 |
| interval-http-256 | before | 0.040681 | 0.000720 |
| interval-http-256 | after | 0.040460 | 0.000638 |
| interval-width-Integer8-64 | before | 0.018165 | 0.000775 |
| interval-width-Integer8-64 | after | 0.019143 | 0.000699 |
| interval-width-Integer8-256 | before | 0.024215 | 0.000612 |
| interval-width-Integer8-256 | after | 0.024449 | 0.001486 |
| interval-width-Integer16-64 | before | 0.019854 | 0.001062 |
| interval-width-Integer16-64 | after | 0.019004 | 0.000779 |
| interval-width-Integer16-256 | before | 0.024899 | 0.001873 |
| interval-width-Integer16-256 | after | 0.023894 | 0.001371 |
| interval-width-Integer32-64 | before | 0.019003 | 0.000384 |
| interval-width-Integer32-64 | after | 0.018925 | 0.000471 |
| interval-width-Integer32-256 | before | 0.023322 | 0.000734 |
| interval-width-Integer32-256 | after | 0.022835 | 0.000321 |
| interval-width-Integer64-64 | before | 0.018209 | 0.000440 |
| interval-width-Integer64-64 | after | 0.017866 | 0.000609 |
| interval-width-Integer64-256 | before | 0.022464 | 0.000311 |
| interval-width-Integer64-256 | after | 0.022405 | 0.000192 |
| interval-width-UnsignedInteger16-64 | before | 0.017555 | 0.000183 |
| interval-width-UnsignedInteger16-64 | after | 0.017405 | 0.000343 |
| interval-width-UnsignedInteger16-256 | before | 0.022161 | 0.000332 |
| interval-width-UnsignedInteger16-256 | after | 0.021791 | 0.000566 |
| interval-width-UnsignedInteger32-64 | before | 0.018103 | 0.000246 |
| interval-width-UnsignedInteger32-64 | after | 0.017827 | 0.000479 |
| interval-width-UnsignedInteger32-256 | before | 0.021745 | 0.000373 |
| interval-width-UnsignedInteger32-256 | after | 0.021408 | 0.000427 |
| interval-width-UnsignedInteger64-64 | before | 0.018417 | 0.000865 |
| interval-width-UnsignedInteger64-64 | after | 0.017882 | 0.000823 |
| interval-width-UnsignedInteger64-256 | before | 0.021919 | 0.000812 |
| interval-width-UnsignedInteger64-256 | after | 0.021608 | 0.000743 |
| property-seven-24-20-1000-all-ok | before | 0.047701 | 0.000576 |
| property-seven-24-20-1000-all-ok | after | 0.047491 | 0.000983 |
| property-seven-24-20-1000-always-error | before | 0.045929 | 0.000895 |
| property-seven-24-20-1000-always-error | after | 0.046385 | 0.000608 |
| property-distinct-24-20-1000-all-ok | before | 0.046592 | 0.000980 |
| property-distinct-24-20-1000-all-ok | after | 0.046469 | 0.000961 |
| property-distinct-24-20-1000-always-error | before | 0.045529 | 0.000691 |
| property-distinct-24-20-1000-always-error | after | 0.045412 | 0.000607 |
| property-zero-24-20-1000-all-ok | before | 0.047052 | 0.000247 |
| property-zero-24-20-1000-all-ok | after | 0.046731 | 0.001100 |
| property-zero-24-20-1000-always-error | before | 0.046027 | 0.000282 |
| property-zero-24-20-1000-always-error | after | 0.046292 | 0.000813 |
| property-max-24-20-1000-all-ok | before | 0.047535 | 0.000280 |
| property-max-24-20-1000-all-ok | after | 0.047573 | 0.000612 |
| property-max-24-20-1000-always-error | before | 0.045143 | 0.002541 |
| property-max-24-20-1000-always-error | after | 0.046634 | 0.001629 |
| order-string-candidates | before | 0.047321 | 0.000808 |
| order-string-candidates | after | 0.046905 | 0.001080 |
| order-string-all-ok | before | 0.047393 | 0.001643 |
| order-string-all-ok | after | 0.048248 | 0.001061 |
| order-string-always-error | before | 0.046657 | 0.000876 |
| order-string-always-error | after | 0.046303 | 0.001627 |
| order-map-candidates | before | 0.048062 | 0.007279 |
| order-map-candidates | after | 0.048676 | 0.002909 |
| order-map-all-ok | before | 0.051145 | 0.002378 |
| order-map-all-ok | after | 0.050856 | 0.001125 |
| order-map-always-error | before | 0.050704 | 0.000618 |
| order-map-always-error | after | 0.049913 | 0.000831 |
| order-record-candidates | before | 0.049370 | 0.001312 |
| order-record-candidates | after | 0.049367 | 0.000849 |
| order-record-all-ok | before | 0.051239 | 0.000316 |
| order-record-all-ok | after | 0.051359 | 0.001935 |
| order-record-always-error | before | 0.050564 | 0.002129 |
| order-record-always-error | after | 0.050995 | 0.002577 |
| build-string-builder-8-0 | before | 0.022662 | 0.001199 |
| build-string-builder-8-0 | after | 0.022641 | 0.000752 |
| build-string-builder-all-8-0 | before | 0.021033 | 0.000352 |
| build-string-builder-all-8-0 | after | 0.021175 | 0.000447 |
| build-string-concatenate-8-0 | before | 0.020876 | 0.000628 |
| build-string-concatenate-8-0 | after | 0.020709 | 0.000280 |
| build-string-join-8-0 | before | 0.021305 | 0.000431 |
| build-string-join-8-0 | after | 0.021130 | 0.000551 |
| build-list-builder-8-0 | before | 0.021402 | 0.000443 |
| build-list-builder-8-0 | after | 0.021243 | 0.000605 |
| build-list-builder-all-8-0 | before | 0.022080 | 0.000606 |
| build-list-builder-all-8-0 | after | 0.021150 | 0.001393 |
| build-list-concatenate-8-0 | before | 0.021665 | 0.000757 |
| build-list-concatenate-8-0 | after | 0.020843 | 0.006445 |
| build-list-fold-8-0 | before | 0.022205 | 0.000803 |
| build-list-fold-8-0 | after | 0.022223 | 0.000659 |
| build-bytes-builder-8-0 | before | 0.021789 | 0.000540 |
| build-bytes-builder-8-0 | after | 0.022037 | 0.000271 |
| build-bytes-builder-all-8-0 | before | 0.021688 | 0.000640 |
| build-bytes-builder-all-8-0 | after | 0.021052 | 0.000543 |
| build-bytes-concatenate-8-0 | before | 0.020110 | 0.000555 |
| build-bytes-concatenate-8-0 | after | 0.020131 | 0.000433 |
| patterns-integer-100 | before | 0.019225 | 0.002875 |
| patterns-integer-100 | after | 0.021091 | 0.004423 |
| codegen-let-100 | before | 0.033339 | 0.005477 |
| codegen-let-100 | after | 0.033034 | 0.006759 |
| bridge-shared-8 | before | 0.008806 | 0.002368 |
| bridge-shared-8 | after | 0.007578 | 0.001043 |
| external-tests-normal-1 | before | 0.022920 | 0.007578 |
| external-tests-normal-1 | after | 0.023090 | 0.008634 |
| runtime-fib-short | before | 0.022690 | 0.000238 |
| runtime-fib-short | after | 0.022490 | 0.000284 |
| runtime-loop-short | before | 0.028301 | 0.000435 |
| runtime-loop-short | after | 0.027579 | 0.000499 |
| runtime-list-short | before | 0.034802 | 0.005977 |
| runtime-list-short | after | 0.034926 | 0.001814 |
| runtime-tree-short | before | 0.022783 | 0.003941 |
| runtime-tree-short | after | 0.022605 | 0.000541 |
| runtime-eval-short | before | 0.027151 | 0.001325 |
| runtime-eval-short | after | 0.027245 | 0.000361 |
| runtime-string-short | before | 0.022051 | 0.000883 |
| runtime-string-short | after | 0.022146 | 0.000653 |
| runtime-println-short | before | 0.021373 | 0.000216 |
| runtime-println-short | after | 0.021652 | 0.000476 |
| runtime-lines-short | before | 0.024471 | 0.001662 |
| runtime-lines-short | after | 0.023611 | 0.000665 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 2.0042e-05 | 3.084e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 4.292e-06 | 2.08e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 2.4417e-05 | 3.584e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.8708e-05 | 1.5e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 4.25e-06 | 5.84e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 2.2208e-05 | 2.084e-06 |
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
    "after": "bc50e9f180eb0af4641fd82627f7d637700e5025"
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
| functions-main-1000-0 | 判定不能 | None | 0.002526558399995338 |
| functions-main-1000-1 | 判定不能 | None | 0.0025228458999947637 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.00337412499999914 |
| functions-args-1000-1 | 判定不能 | None | 0.003410366600002135 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.0025513958000033202 |
| functions-modules-1000-1 | 判定不能 | None | 0.002631074999999328 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.0023336167000024945 |
| higher-0-300 | 判定不能 | None | 0.0035465999999985346 |
| higher-1-300 | 判定不能 | None | 0.004016950000004726 |
| classes-300 | 判定不能 | None | 0.0048952541999994995 |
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
| interval-flow-256 | 判定不能 | None | 0.0021419750000006843 |
| interval-range-0 | 判定不能 | None | 0.0025442374999954612 |
| interval-range-64 | 判定不能 | None | 0.0030599666000000526 |
| interval-range-256 | 判定不能 | None | 0.004679008299996213 |
| interval-http-0 | 判定不能 | None | 0.0025330250000024537 |
| interval-http-64 | 判定不能 | None | 0.0029364499999985586 |
| interval-http-256 | 判定不能 | None | 0.004068133300000909 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.0024215417000050367 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.002489916600001152 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.0023321500000008655 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.0022463583999979167 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.0022160500000040885 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.0021745040999974208 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.0021919416999992337 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.004770087500003229 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.0045929125000043316 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.004659187499999007 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004552870800000619 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004705191699997613 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004602704199999153 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004753516700003502 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004514320900000257 |
| order-string-candidates | 判定不能 | None | 0.004732062499999756 |
| order-string-all-ok | 判定不能 | None | 0.004739250000000084 |
| order-string-always-error | 判定不能 | None | 0.004665658300001496 |
| order-map-candidates | 判定不能 | None | 0.004806245800000397 |
| order-map-all-ok | 判定不能 | None | 0.00511449169999878 |
| order-map-always-error | 判定不能 | None | 0.005070445799998425 |
| order-record-candidates | 判定不能 | None | 0.004937045799999851 |
| order-record-all-ok | 判定不能 | None | 0.005123850000001085 |
| order-record-always-error | 判定不能 | None | 0.005056412499999397 |
| build-string-builder-8-0 | 判定不能 | None | 0.0022662374999981695 |
| build-string-builder-all-8-0 | 判定不能 | None | 0.0021033250000016324 |
| build-string-concatenate-8-0 | 判定不能 | None | 0.0020875749999959225 |
| build-string-join-8-0 | 判定不能 | None | 0.0021305250000011712 |
| build-list-builder-8-0 | 判定不能 | None | 0.0021402416000000815 |
| build-list-builder-all-8-0 | 判定不能 | None | 0.002207962500000349 |
| build-list-concatenate-8-0 | 判定不能 | None | 0.002166549999998324 |
| build-list-fold-8-0 | 判定不能 | None | 0.002220537499999864 |
| build-bytes-builder-8-0 | 判定不能 | None | 0.0021789458999990075 |
| build-bytes-builder-all-8-0 | 判定不能 | None | 0.002168783400003349 |
| build-bytes-concatenate-8-0 | 判定不能 | None | 0.0020109999999988306 |
| runtime-fib-short | 判定不能 | None | 0.002269016600001805 |
| runtime-loop-short | 判定不能 | None | 0.0028300708000017494 |
| runtime-list-short | 判定不能 | None | 0.003480216700000938 |
| runtime-tree-short | 判定不能 | None | 0.002278250000000526 |
| runtime-eval-short | 判定不能 | None | 0.002715104200001406 |
| runtime-string-short | 判定不能 | None | 0.0022051292000014656 |
| runtime-println-short | 判定不能 | None | 0.0021372583000015765 |
| runtime-lines-short | 判定不能 | None | 0.0024471124999990938 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.0033338874999969906 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 判定不能 | None | 0.0022919708000017636 |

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
    "verify": 2.3868863330000067,
    "cli": 6.337541041999941,
    "warmup": 0.7126140799996961,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.6530796659999965,
    "cli": 14.91204904400007,
    "warmup": 1.7309200420000934,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.5993000830000028,
    "cli": 11.603625500000135,
    "warmup": 1.6315555870000935,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.4333145420000051,
    "cli": 4.698621081999988,
    "warmup": 0.47305233299999827,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.11793879200001811,
    "cli": 0.4022474999999872,
    "warmup": 0.03765862500000594,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.041899499999999534,
    "cli": 0.6158997499999828,
    "warmup": 0.06102233400002888,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.012117916000022433,
    "cli": 0.384176957999955,
    "warmup": 0.01794741700001623,
    "probe_warmup": 0.012045081999985996,
    "rss": 0,
    "stages": 0.06460029000004397,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04883337500001517,
    "cli": 0.4629230419999999,
    "warmup": 0.04705283199996302,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.24539416499999334
  },
  "runtime": {
    "verify": 0.39173249999998916,
    "cli": 3.6694375420000256,
    "warmup": 0.42253066800009265,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
