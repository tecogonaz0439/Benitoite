# 版どうしの性能比較

候補: `000a4435fd9c08ae2c2d9e85577f87f75c81f318`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.015630 | 0.000272 |
| functions-main-0-0 | after | 0.009843 | 0.000169 |
| functions-main-0-1 | before | 0.015829 | 0.000245 |
| functions-main-0-1 | after | 0.010044 | 0.000270 |
| functions-main-64-0 | before | 0.016166 | 0.000405 |
| functions-main-64-0 | after | 0.010633 | 0.000385 |
| functions-main-256-0 | before | 0.018100 | 0.000350 |
| functions-main-256-0 | after | 0.012093 | 0.000322 |
| functions-main-1000-0 | before | 0.024427 | 0.000231 |
| functions-main-1000-0 | after | 0.018404 | 0.000402 |
| functions-main-1000-1 | before | 0.025064 | 0.000604 |
| functions-main-1000-1 | after | 0.018871 | 0.000389 |
| functions-args-0-0 | before | 0.016774 | 0.001023 |
| functions-args-0-0 | after | 0.010998 | 0.000952 |
| functions-args-0-1 | before | 0.015910 | 0.001123 |
| functions-args-0-1 | after | 0.010013 | 0.000817 |
| functions-args-1000-0 | before | 0.033681 | 0.000614 |
| functions-args-1000-0 | after | 0.027138 | 0.000600 |
| functions-args-1000-1 | before | 0.035047 | 0.001383 |
| functions-args-1000-1 | after | 0.028460 | 0.000586 |
| functions-modules-0-0 | before | 0.015803 | 0.000425 |
| functions-modules-0-0 | after | 0.010100 | 0.000391 |
| functions-modules-0-1 | before | 0.016088 | 0.000581 |
| functions-modules-0-1 | after | 0.010395 | 0.000259 |
| functions-modules-1000-0 | before | 0.024717 | 0.000386 |
| functions-modules-1000-0 | after | 0.019095 | 0.000330 |
| functions-modules-1000-1 | before | 0.025013 | 0.000336 |
| functions-modules-1000-1 | after | 0.019178 | 0.000353 |
| existing-fib | before | 0.017183 | 0.000531 |
| existing-fib | after | 0.012094 | 0.000271 |
| existing-loop | before | 0.017176 | 0.000404 |
| existing-loop | after | 0.012102 | 0.000601 |
| existing-string | before | 0.017473 | 0.000293 |
| existing-string | after | 0.012269 | 0.000213 |
| higher-0-0 | before | 0.016441 | 0.000479 |
| higher-0-0 | after | 0.010961 | 0.000123 |
| higher-1-0 | before | 0.017613 | 0.000723 |
| higher-1-0 | after | 0.010912 | 0.000329 |
| classes-0 | before | 0.024738 | 0.000396 |
| classes-0 | after | 0.014198 | 0.000283 |
| higher-0-300 | before | 0.040299 | 0.001500 |
| higher-0-300 | after | 0.034857 | 0.001071 |
| higher-1-300 | before | 0.042620 | 0.001466 |
| higher-1-300 | after | 0.036590 | 0.000689 |
| classes-300 | before | 0.052563 | 0.000681 |
| classes-300 | after | 0.042783 | 0.000946 |
| depth-0-8 | before | 0.017801 | 0.000694 |
| depth-0-8 | after | 0.011529 | 0.000245 |
| depth-1-8 | before | 0.019044 | 0.000396 |
| depth-1-8 | after | 0.012522 | 0.000171 |
| f1-nofail-call | before | 0.018224 | 0.000366 |
| f1-nofail-call | after | 0.011254 | 0.000389 |
| f1-join-effects | before | 0.017818 | 0.000298 |
| f1-join-effects | after | 0.010903 | 0.000174 |
| control-16.3 | before | 0.016368 | 0.000365 |
| control-16.3 | after | 0.010553 | 0.000362 |
| interval-bind-64 | before | 0.016235 | 0.000277 |
| interval-bind-64 | after | 0.010538 | 0.000204 |
| interval-bind-256 | before | 0.017761 | 0.000688 |
| interval-bind-256 | after | 0.011887 | 0.000339 |
| interval-add-64 | before | 0.016627 | 0.000864 |
| interval-add-64 | after | 0.010794 | 0.000321 |
| interval-add-256 | before | 0.019760 | 0.000821 |
| interval-add-256 | after | 0.013845 | 0.000640 |
| interval-flow-64 | before | 0.018935 | 0.000719 |
| interval-flow-64 | after | 0.013095 | 0.000558 |
| interval-flow-256 | before | 0.023910 | 0.001160 |
| interval-flow-256 | after | 0.017772 | 0.001323 |
| interval-range-0 | before | 0.025166 | 0.000949 |
| interval-range-0 | after | 0.014396 | 0.000403 |
| interval-range-64 | before | 0.032039 | 0.000830 |
| interval-range-64 | after | 0.021572 | 0.000262 |
| interval-range-256 | before | 0.055309 | 0.007421 |
| interval-range-256 | after | 0.045307 | 0.005091 |
| interval-http-0 | before | 0.025875 | 0.000389 |
| interval-http-0 | after | 0.014111 | 0.000728 |
| interval-http-64 | before | 0.034165 | 0.003148 |
| interval-http-64 | after | 0.021283 | 0.002753 |
| interval-http-256 | before | 0.050139 | 0.004885 |
| interval-http-256 | after | 0.038090 | 0.004911 |
| interval-width-Integer8-64 | before | 0.018442 | 0.000312 |
| interval-width-Integer8-64 | after | 0.012498 | 0.000160 |
| interval-width-Integer8-256 | before | 0.023697 | 0.000499 |
| interval-width-Integer8-256 | after | 0.018003 | 0.002483 |
| interval-width-Integer16-64 | before | 0.018412 | 0.000777 |
| interval-width-Integer16-64 | after | 0.012531 | 0.000716 |
| interval-width-Integer16-256 | before | 0.024131 | 0.000523 |
| interval-width-Integer16-256 | after | 0.018048 | 0.000844 |
| interval-width-Integer32-64 | before | 0.018313 | 0.000444 |
| interval-width-Integer32-64 | after | 0.012136 | 0.000242 |
| interval-width-Integer32-256 | before | 0.023596 | 0.000262 |
| interval-width-Integer32-256 | after | 0.017913 | 0.000242 |
| interval-width-Integer64-64 | before | 0.018669 | 0.000288 |
| interval-width-Integer64-64 | after | 0.013315 | 0.000896 |
| interval-width-Integer64-256 | before | 0.024524 | 0.000661 |
| interval-width-Integer64-256 | after | 0.018489 | 0.000766 |
| interval-width-UnsignedInteger16-64 | before | 0.018256 | 0.000296 |
| interval-width-UnsignedInteger16-64 | after | 0.012054 | 0.000232 |
| interval-width-UnsignedInteger16-256 | before | 0.023606 | 0.000747 |
| interval-width-UnsignedInteger16-256 | after | 0.017858 | 0.000504 |
| interval-width-UnsignedInteger32-64 | before | 0.018239 | 0.000458 |
| interval-width-UnsignedInteger32-64 | after | 0.012434 | 0.000216 |
| interval-width-UnsignedInteger32-256 | before | 0.023835 | 0.000686 |
| interval-width-UnsignedInteger32-256 | after | 0.017467 | 0.000255 |
| interval-width-UnsignedInteger64-64 | before | 0.019648 | 0.001175 |
| interval-width-UnsignedInteger64-64 | after | 0.013383 | 0.000715 |
| interval-width-UnsignedInteger64-256 | before | 0.023422 | 0.001009 |
| interval-width-UnsignedInteger64-256 | after | 0.017233 | 0.000805 |
| property-seven-24-20-1000-all-ok | before | 0.055017 | 0.001791 |
| property-seven-24-20-1000-all-ok | after | 0.031137 | 0.001269 |
| property-seven-24-20-1000-always-error | before | 0.054960 | 0.002392 |
| property-seven-24-20-1000-always-error | after | 0.029599 | 0.002529 |
| property-distinct-24-20-1000-all-ok | before | 0.048723 | 0.003231 |
| property-distinct-24-20-1000-all-ok | after | 0.028389 | 0.000971 |
| property-distinct-24-20-1000-always-error | before | 0.047567 | 0.001653 |
| property-distinct-24-20-1000-always-error | after | 0.027116 | 0.000379 |
| property-zero-24-20-1000-all-ok | before | 0.049244 | 0.000625 |
| property-zero-24-20-1000-all-ok | after | 0.028519 | 0.000995 |
| property-zero-24-20-1000-always-error | before | 0.048430 | 0.008275 |
| property-zero-24-20-1000-always-error | after | 0.028813 | 0.005099 |
| property-max-24-20-1000-all-ok | before | 0.050284 | 0.001098 |
| property-max-24-20-1000-all-ok | after | 0.028993 | 0.000230 |
| property-max-24-20-1000-always-error | before | 0.047914 | 0.001562 |
| property-max-24-20-1000-always-error | after | 0.026660 | 0.001335 |
| order-string-candidates | before | 0.046366 | 0.000318 |
| order-string-candidates | after | 0.023842 | 0.000344 |
| order-string-all-ok | before | 0.047377 | 0.000482 |
| order-string-all-ok | after | 0.026289 | 0.000392 |
| order-string-always-error | before | 0.047168 | 0.000589 |
| order-string-always-error | after | 0.025953 | 0.000375 |
| order-map-candidates | before | 0.047243 | 0.000547 |
| order-map-candidates | after | 0.023910 | 0.000189 |
| order-map-all-ok | before | 0.053747 | 0.004384 |
| order-map-all-ok | after | 0.029728 | 0.005933 |
| order-map-always-error | before | 0.053288 | 0.002187 |
| order-map-always-error | after | 0.030927 | 0.004768 |
| order-record-candidates | before | 0.049257 | 0.002038 |
| order-record-candidates | after | 0.022371 | 0.000499 |
| order-record-all-ok | before | 0.048677 | 0.000530 |
| order-record-all-ok | after | 0.024166 | 0.000212 |
| order-record-always-error | before | 0.048050 | 0.000386 |
| order-record-always-error | after | 0.024037 | 0.000819 |
| build-string-builder-8-0 | before | 0.019857 | 0.000626 |
| build-string-builder-8-0 | after | 0.011910 | 0.000184 |
| build-string-builder-all-8-0 | before | 0.019645 | 0.000505 |
| build-string-builder-all-8-0 | after | 0.011992 | 0.000405 |
| build-string-concatenate-8-0 | before | 0.019564 | 0.000335 |
| build-string-concatenate-8-0 | after | 0.011817 | 0.000519 |
| build-string-join-8-0 | before | 0.019900 | 0.000250 |
| build-string-join-8-0 | after | 0.011662 | 0.000243 |
| build-list-builder-8-0 | before | 0.019867 | 0.000219 |
| build-list-builder-8-0 | after | 0.011985 | 0.000254 |
| build-list-builder-all-8-0 | before | 0.020134 | 0.000350 |
| build-list-builder-all-8-0 | after | 0.011805 | 0.000241 |
| build-list-concatenate-8-0 | before | 0.020560 | 0.000923 |
| build-list-concatenate-8-0 | after | 0.012482 | 0.000370 |
| build-list-fold-8-0 | before | 0.020059 | 0.000389 |
| build-list-fold-8-0 | after | 0.012404 | 0.000084 |
| build-bytes-builder-8-0 | before | 0.019881 | 0.000491 |
| build-bytes-builder-8-0 | after | 0.011873 | 0.000682 |
| build-bytes-builder-all-8-0 | before | 0.019836 | 0.000584 |
| build-bytes-builder-all-8-0 | after | 0.012206 | 0.000269 |
| build-bytes-concatenate-8-0 | before | 0.020043 | 0.000367 |
| build-bytes-concatenate-8-0 | after | 0.012372 | 0.000299 |
| patterns-integer-100 | before | 0.017738 | 0.000361 |
| patterns-integer-100 | after | 0.012058 | 0.000260 |
| codegen-let-100 | before | 0.021584 | 0.000321 |
| codegen-let-100 | after | 0.013834 | 0.000515 |
| bridge-shared-8 | before | 0.005546 | 0.000595 |
| external-tests-normal-1 | before | 0.020700 | 0.000339 |
| external-tests-normal-1 | after | 0.012865 | 0.000170 |
| runtime-fib-short | before | 0.022253 | 0.000161 |
| runtime-fib-short | after | 0.015273 | 0.000185 |
| runtime-loop-short | before | 0.028043 | 0.000159 |
| runtime-loop-short | after | 0.021175 | 0.000515 |
| runtime-list-short | before | 0.034360 | 0.000367 |
| runtime-list-short | after | 0.029240 | 0.000240 |
| runtime-tree-short | before | 0.022671 | 0.000586 |
| runtime-tree-short | after | 0.016015 | 0.000136 |
| runtime-eval-short | before | 0.027200 | 0.000315 |
| runtime-eval-short | after | 0.020591 | 0.000272 |
| runtime-string-short | before | 0.021093 | 0.000454 |
| runtime-string-short | after | 0.014218 | 0.000307 |
| runtime-println-short | before | 0.021648 | 0.000606 |
| runtime-println-short | after | 0.014528 | 0.000200 |
| runtime-lines-short | before | 0.023007 | 0.001074 |
| runtime-lines-short | after | 0.014443 | 0.000687 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.45e-05 | 7.08e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.625e-06 | 6.67e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.8751e-05 | 2.51e-07 |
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
    "after": "000a4435fd9c08ae2c2d9e85577f87f75c81f318"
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
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite/target/bench/builds/000a4435fd9c08ae2c2d9e85577f87f75c81f318-default/build.log"
  }
}
```

## 目標

| 目標 | 判定 | 値 | 上限 |
|---|---|---:|---:|
| functions-main-0-0 | 達成 | -0.00578675000001283 | 0.002 |
| functions-main-0-1 | 達成 | -0.0057849159999960875 | 0.002 |
| functions-main-64-0 | 達成 | -0.005532833000003734 | 0.002 |
| functions-main-256-0 | 達成 | -0.0060067080000010264 | 0.002 |
| functions-main-1000-0 | 達成 | -0.0060232080000020005 | 0.0024427458000005234 |
| functions-main-1000-1 | 達成 | -0.0061922919999943815 | 0.0025063541999998055 |
| functions-args-0-0 | 達成 | -0.005776291000003653 | 0.002 |
| functions-args-0-1 | 達成 | -0.005896833000008428 | 0.002 |
| functions-args-1000-0 | 達成 | -0.0065420420000066315 | 0.003368054199999904 |
| functions-args-1000-1 | 達成 | -0.006587083000013649 | 0.0035046708000010087 |
| functions-modules-0-0 | 達成 | -0.005703290999989008 | 0.002 |
| functions-modules-0-1 | 達成 | -0.005692874000004622 | 0.002 |
| functions-modules-1000-0 | 達成 | -0.005621666999999775 | 0.0024716875000009965 |
| functions-modules-1000-1 | 達成 | -0.005834957999994117 | 0.002501291699999797 |
| existing-fib | 達成 | -0.005088292000010597 | 0.002 |
| existing-loop | 達成 | -0.005074040999986096 | 0.002 |
| existing-string | 達成 | -0.005204749000000675 | 0.002 |
| higher-0-0 | 達成 | -0.005480540999997174 | 0.002 |
| higher-1-0 | 達成 | -0.006700332999997727 | 0.002 |
| classes-0 | 達成 | -0.010540250000005358 | 0.002473820800000226 |
| higher-0-300 | 達成 | -0.005442125000001852 | 0.004029937500000358 |
| higher-1-300 | 達成 | -0.006030166999991593 | 0.004262008299998854 |
| classes-300 | 達成 | -0.00978000000002055 | 0.005256258300001093 |
| depth-0-8 | 達成 | -0.00627187499999593 | 0.002 |
| depth-1-8 | 達成 | -0.006521790999997279 | 0.002 |
| f1-nofail-call | 達成 | -0.006970374999980322 | 0.002 |
| f1-join-effects | 達成 | -0.006915458999998236 | 0.002 |
| control-16.3 | 達成 | -0.005815208999990773 | 0.002 |
| interval-bind-64 | 達成 | -0.005697374999996896 | 0.002 |
| interval-bind-256 | 達成 | -0.005873375000007286 | 0.002 |
| interval-add-64 | 達成 | -0.005833209000002171 | 0.002 |
| interval-add-256 | 達成 | -0.005914500999992356 | 0.002 |
| interval-flow-64 | 達成 | -0.005840457999994442 | 0.002 |
| interval-flow-256 | 達成 | -0.006137749999993503 | 0.002390979199999777 |
| interval-range-0 | 達成 | -0.010770251000025155 | 0.0025166167000008955 |
| interval-range-64 | 達成 | -0.010466291999989608 | 0.003203858399999149 |
| interval-range-256 | 判定不能 | None | 0.005530862500000922 |
| interval-http-0 | 達成 | -0.01176358300003244 | 0.0025874583000017994 |
| interval-http-64 | 達成 | -0.012882167000014988 | 0.0034165207999990346 |
| interval-http-256 | 達成 | -0.012048332999995637 | 0.005013879099999486 |
| interval-width-Integer8-64 | 達成 | -0.00594425100001672 | 0.002 |
| interval-width-Integer8-256 | 達成 | -0.00569425099999421 | 0.0023697083999991266 |
| interval-width-Integer16-64 | 達成 | -0.005881375000001299 | 0.002 |
| interval-width-Integer16-256 | 達成 | -0.0060823330000232545 | 0.0024130791000004596 |
| interval-width-Integer32-64 | 達成 | -0.0061767489999908776 | 0.002 |
| interval-width-Integer32-256 | 達成 | -0.0056834170000001905 | 0.002359599999999773 |
| interval-width-Integer64-64 | 達成 | -0.005353624999997919 | 0.002 |
| interval-width-Integer64-256 | 達成 | -0.006035125000011021 | 0.0024524250000013126 |
| interval-width-UnsignedInteger16-64 | 達成 | -0.006202375000015081 | 0.002 |
| interval-width-UnsignedInteger16-256 | 達成 | -0.0057480410000323445 | 0.00236061250000148 |
| interval-width-UnsignedInteger32-64 | 達成 | -0.005804916000016647 | 0.002 |
| interval-width-UnsignedInteger32-256 | 達成 | -0.006367457999999715 | 0.002383479100001296 |
| interval-width-UnsignedInteger64-64 | 達成 | -0.006265833000014709 | 0.002 |
| interval-width-UnsignedInteger64-256 | 達成 | -0.006188957000006212 | 0.002342154100000471 |
| property-seven-24-20-1000-all-ok | 達成 | -0.023880166999987296 | 0.00550170420000029 |
| property-seven-24-20-1000-always-error | 達成 | -0.025361709000009114 | 0.0054960459000000135 |
| property-distinct-24-20-1000-all-ok | 達成 | -0.020334250000018983 | 0.004872312500000931 |
| property-distinct-24-20-1000-always-error | 達成 | -0.020451626000038914 | 0.004756745900002102 |
| property-zero-24-20-1000-all-ok | 達成 | -0.020724500000028456 | 0.004924400000001584 |
| property-zero-24-20-1000-always-error | 達成 | -0.019617250000010245 | 0.00484304160000022 |
| property-max-24-20-1000-all-ok | 達成 | -0.021290333000024475 | 0.005028362500002004 |
| property-max-24-20-1000-always-error | 達成 | -0.021254083000030732 | 0.004791362500000673 |
| order-string-candidates | 達成 | -0.02252316600001336 | 0.004636550000000739 |
| order-string-all-ok | 達成 | -0.02108825000001957 | 0.004737741700000697 |
| order-string-always-error | 達成 | -0.021214459000020724 | 0.004716774999999985 |
| order-map-candidates | 達成 | -0.023332376000013255 | 0.00472427919999916 |
| order-map-all-ok | 達成 | -0.024019791000029045 | 0.005374733300001822 |
| order-map-always-error | 達成 | -0.022361041000010573 | 0.005328758299998526 |
| order-record-candidates | 達成 | -0.026885000000021364 | 0.00492565000000127 |
| order-record-all-ok | 達成 | -0.024510707999979786 | 0.004867687499998397 |
| order-record-always-error | 達成 | -0.024012959000003775 | 0.004804954200000111 |
| build-string-builder-8-0 | 達成 | -0.00794708399999422 | 0.002 |
| build-string-builder-all-8-0 | 達成 | -0.007652375999981587 | 0.002 |
| build-string-concatenate-8-0 | 達成 | -0.007746875999998792 | 0.002 |
| build-string-join-8-0 | 達成 | -0.008237041000001 | 0.002 |
| build-list-builder-8-0 | 達成 | -0.007882125000008955 | 0.002 |
| build-list-builder-all-8-0 | 達成 | -0.008328708999982837 | 0.002013395899999182 |
| build-list-concatenate-8-0 | 達成 | -0.008078208000000586 | 0.002056004199999961 |
| build-list-fold-8-0 | 達成 | -0.007655792000008432 | 0.0020059375000016644 |
| build-bytes-builder-8-0 | 達成 | -0.008007416999987527 | 0.002 |
| build-bytes-builder-all-8-0 | 達成 | -0.007630417000001444 | 0.002 |
| build-bytes-concatenate-8-0 | 達成 | -0.007671708999993143 | 0.0020043458999992937 |
| runtime-fib-short | 達成 | -0.006980374999983496 | 0.00222528749999924 |
| runtime-loop-short | 達成 | -0.006867874999983314 | 0.0028043374999981554 |
| runtime-list-short | 達成 | -0.005120417000000543 | 0.0034360375000005664 |
| runtime-tree-short | 達成 | -0.0066557920000036574 | 0.002267125000000192 |
| runtime-eval-short | 達成 | -0.0066094990000067355 | 0.002720008299999677 |
| runtime-string-short | 達成 | -0.0068743749999669035 | 0.002109266599998705 |
| runtime-println-short | 達成 | -0.007120583999977725 | 0.0021648374999983845 |
| runtime-lines-short | 達成 | -0.008563207999998212 | 0.0023006541999990304 |
| patterns-integer-100 | 達成 | -0.005680125000026237 | 0.002 |
| codegen-let-100 | 達成 | -0.007750292000025638 | 0.0021584458000006635 |
| bridge-shared-8 | 判定不能 | None | None |
| external-tests-normal-1 | 達成 | -0.007835542000009355 | 0.002070020800002226 |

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
    "verify": 1.0036171250000052,
    "cli": 5.27711066699996,
    "warmup": 0.6026711669999827,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 2.494463332999999,
    "cli": 13.055158208000023,
    "warmup": 1.5741162029999884,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.2332927920000003,
    "cli": 9.35169958299997,
    "warmup": 1.3182547479999869,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.33935087500000805,
    "cli": 3.4613629179999634,
    "warmup": 0.3517227890000072,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.08315041599999518,
    "cli": 0.28648108400000183,
    "warmup": 0.03104141599999366,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03358912500000599,
    "cli": 0.33391604100000905,
    "warmup": 0.034710084000010966,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.006193707999997855,
    "cli": 0.11861583299997847,
    "warmup": 0.0058555410000167285,
    "probe_warmup": 0.005234041999983674,
    "rss": 0,
    "stages": 0.02368041700003687,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04033162500000742,
    "cli": 0.31364591700000233,
    "warmup": 0.033334667000019635,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.17669908400000622
  },
  "runtime": {
    "verify": 0.3418534159999922,
    "cli": 2.9749355829999615,
    "warmup": 0.34703424799999993,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
