# 版どうしの性能比較

候補: `a5782b3c592581badd9164c29c4feb0de37a7745`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.015910 | 0.000308 |
| functions-main-0-0 | after | 0.015821 | 0.000265 |
| functions-main-0-1 | before | 0.015982 | 0.000542 |
| functions-main-0-1 | after | 0.015805 | 0.000497 |
| functions-main-64-0 | before | 0.016587 | 0.000586 |
| functions-main-64-0 | after | 0.016821 | 0.000303 |
| functions-main-256-0 | before | 0.017609 | 0.000459 |
| functions-main-256-0 | after | 0.017774 | 0.000405 |
| functions-main-1000-0 | before | 0.023951 | 0.000310 |
| functions-main-1000-0 | after | 0.024122 | 0.000381 |
| functions-main-1000-1 | before | 0.024083 | 0.000239 |
| functions-main-1000-1 | after | 0.023923 | 0.000258 |
| functions-args-0-0 | before | 0.015669 | 0.000559 |
| functions-args-0-0 | after | 0.015446 | 0.000335 |
| functions-args-0-1 | before | 0.015472 | 0.000616 |
| functions-args-0-1 | after | 0.015152 | 0.001619 |
| functions-args-1000-0 | before | 0.037389 | 0.001892 |
| functions-args-1000-0 | after | 0.037478 | 0.002455 |
| functions-args-1000-1 | before | 0.036041 | 0.003504 |
| functions-args-1000-1 | after | 0.036849 | 0.003273 |
| functions-modules-0-0 | before | 0.015890 | 0.000431 |
| functions-modules-0-0 | after | 0.015450 | 0.001069 |
| functions-modules-0-1 | before | 0.016880 | 0.000631 |
| functions-modules-0-1 | after | 0.016288 | 0.000748 |
| functions-modules-1000-0 | before | 0.026319 | 0.001890 |
| functions-modules-1000-0 | after | 0.025264 | 0.001414 |
| functions-modules-1000-1 | before | 0.025530 | 0.000525 |
| functions-modules-1000-1 | after | 0.026471 | 0.000935 |
| existing-fib | before | 0.017388 | 0.000911 |
| existing-fib | after | 0.019053 | 0.000959 |
| existing-loop | before | 0.019141 | 0.000622 |
| existing-loop | after | 0.019692 | 0.000583 |
| existing-string | before | 0.018538 | 0.000734 |
| existing-string | after | 0.020358 | 0.000662 |
| higher-0-0 | before | 0.016659 | 0.000762 |
| higher-0-0 | after | 0.017024 | 0.000584 |
| higher-1-0 | before | 0.018369 | 0.000851 |
| higher-1-0 | after | 0.018500 | 0.000647 |
| classes-0 | before | 0.031796 | 0.006955 |
| classes-0 | after | 0.029385 | 0.019827 |
| higher-0-300 | before | 0.039170 | 0.001636 |
| higher-0-300 | after | 0.039306 | 0.001035 |
| higher-1-300 | before | 0.042497 | 0.002425 |
| higher-1-300 | after | 0.041652 | 0.002675 |
| classes-300 | before | 0.051203 | 0.004599 |
| classes-300 | after | 0.054902 | 0.007509 |
| depth-0-8 | before | 0.020007 | 0.000839 |
| depth-0-8 | after | 0.020315 | 0.000662 |
| depth-1-8 | before | 0.019129 | 0.002642 |
| depth-1-8 | after | 0.019155 | 0.001308 |
| f1-nofail-call | before | 0.016519 | 0.000873 |
| f1-nofail-call | after | 0.016451 | 0.000451 |
| f1-join-effects | before | 0.016326 | 0.000303 |
| f1-join-effects | after | 0.016400 | 0.000280 |
| control-16.3 | before | 0.016459 | 0.001694 |
| control-16.3 | after | 0.015854 | 0.000318 |
| interval-bind-64 | before | 0.015719 | 0.002717 |
| interval-bind-64 | after | 0.016019 | 0.001531 |
| interval-bind-256 | before | 0.018196 | 0.001442 |
| interval-bind-256 | after | 0.017880 | 0.003324 |
| interval-add-64 | before | 0.016985 | 0.000607 |
| interval-add-64 | after | 0.016983 | 0.001038 |
| interval-add-256 | before | 0.019414 | 0.002955 |
| interval-add-256 | after | 0.020728 | 0.004259 |
| interval-flow-64 | before | 0.017266 | 0.000562 |
| interval-flow-64 | after | 0.018082 | 0.000839 |
| interval-flow-256 | before | 0.022095 | 0.000958 |
| interval-flow-256 | after | 0.022138 | 0.002430 |
| interval-range-0 | before | 0.023505 | 0.001124 |
| interval-range-0 | after | 0.025460 | 0.000841 |
| interval-range-64 | before | 0.031325 | 0.001874 |
| interval-range-64 | after | 0.033102 | 0.002430 |
| interval-range-256 | before | 0.051180 | 0.001746 |
| interval-range-256 | after | 0.053962 | 0.000537 |
| interval-http-0 | before | 0.025308 | 0.002295 |
| interval-http-0 | after | 0.027446 | 0.000556 |
| interval-http-64 | before | 0.030058 | 0.000378 |
| interval-http-64 | after | 0.032411 | 0.000694 |
| interval-http-256 | before | 0.044730 | 0.001138 |
| interval-http-256 | after | 0.048033 | 0.002265 |
| interval-width-Integer8-64 | before | 0.016962 | 0.000171 |
| interval-width-Integer8-64 | after | 0.016858 | 0.000276 |
| interval-width-Integer8-256 | before | 0.022145 | 0.000520 |
| interval-width-Integer8-256 | after | 0.022187 | 0.000222 |
| interval-width-Integer16-64 | before | 0.016954 | 0.000188 |
| interval-width-Integer16-64 | after | 0.016831 | 0.000865 |
| interval-width-Integer16-256 | before | 0.023100 | 0.001153 |
| interval-width-Integer16-256 | after | 0.023198 | 0.000280 |
| interval-width-Integer32-64 | before | 0.016832 | 0.000286 |
| interval-width-Integer32-64 | after | 0.017060 | 0.000237 |
| interval-width-Integer32-256 | before | 0.022369 | 0.002750 |
| interval-width-Integer32-256 | after | 0.022359 | 0.000525 |
| interval-width-Integer64-64 | before | 0.017246 | 0.000725 |
| interval-width-Integer64-64 | after | 0.016888 | 0.002221 |
| interval-width-Integer64-256 | before | 0.022005 | 0.001266 |
| interval-width-Integer64-256 | after | 0.022217 | 0.001203 |
| interval-width-UnsignedInteger16-64 | before | 0.017620 | 0.001539 |
| interval-width-UnsignedInteger16-64 | after | 0.017728 | 0.000551 |
| interval-width-UnsignedInteger16-256 | before | 0.022314 | 0.000839 |
| interval-width-UnsignedInteger16-256 | after | 0.022434 | 0.002878 |
| interval-width-UnsignedInteger32-64 | before | 0.017318 | 0.001797 |
| interval-width-UnsignedInteger32-64 | after | 0.017762 | 0.001572 |
| interval-width-UnsignedInteger32-256 | before | 0.021745 | 0.000160 |
| interval-width-UnsignedInteger32-256 | after | 0.021542 | 0.000287 |
| interval-width-UnsignedInteger64-64 | before | 0.017040 | 0.000547 |
| interval-width-UnsignedInteger64-64 | after | 0.016802 | 0.001401 |
| interval-width-UnsignedInteger64-256 | before | 0.023052 | 0.002881 |
| interval-width-UnsignedInteger64-256 | after | 0.023159 | 0.003611 |
| property-seven-24-20-1000-all-ok | before | 0.048647 | 0.012071 |
| property-seven-24-20-1000-all-ok | after | 0.054258 | 0.004064 |
| property-seven-24-20-1000-always-error | before | 0.045033 | 0.000518 |
| property-seven-24-20-1000-always-error | after | 0.049175 | 0.000915 |
| property-distinct-24-20-1000-all-ok | before | 0.046235 | 0.002662 |
| property-distinct-24-20-1000-all-ok | after | 0.050684 | 0.001417 |
| property-distinct-24-20-1000-always-error | before | 0.044550 | 0.002057 |
| property-distinct-24-20-1000-always-error | after | 0.050594 | 0.002626 |
| property-zero-24-20-1000-all-ok | before | 0.047681 | 0.002293 |
| property-zero-24-20-1000-all-ok | after | 0.051101 | 0.001129 |
| property-zero-24-20-1000-always-error | before | 0.046447 | 0.009128 |
| property-zero-24-20-1000-always-error | after | 0.049719 | 0.014503 |
| property-max-24-20-1000-all-ok | before | 0.047938 | 0.006443 |
| property-max-24-20-1000-all-ok | after | 0.055179 | 0.002566 |
| property-max-24-20-1000-always-error | before | 0.049991 | 0.002725 |
| property-max-24-20-1000-always-error | after | 0.055334 | 0.002581 |
| order-string-candidates | before | 0.049661 | 0.002717 |
| order-string-candidates | after | 0.051770 | 0.002850 |
| order-string-all-ok | before | 0.050671 | 0.014704 |
| order-string-all-ok | after | 0.052724 | 0.005954 |
| order-string-always-error | before | 0.047418 | 0.001498 |
| order-string-always-error | after | 0.051941 | 0.003066 |
| order-map-candidates | before | 0.048257 | 0.002113 |
| order-map-candidates | after | 0.052636 | 0.002524 |
| order-map-all-ok | before | 0.047216 | 0.000717 |
| order-map-all-ok | after | 0.050094 | 0.002733 |
| order-map-always-error | before | 0.046261 | 0.002232 |
| order-map-always-error | after | 0.051186 | 0.001626 |
| order-record-candidates | before | 0.045551 | 0.001767 |
| order-record-candidates | after | 0.048767 | 0.002162 |
| order-record-all-ok | before | 0.048768 | 0.001815 |
| order-record-all-ok | after | 0.053966 | 0.001362 |
| order-record-always-error | before | 0.049716 | 0.003789 |
| order-record-always-error | after | 0.052328 | 0.001296 |
| build-string-builder-8-0 | before | 0.019809 | 0.000660 |
| build-string-builder-8-0 | after | 0.019794 | 0.000655 |
| build-string-builder-all-8-0 | before | 0.019808 | 0.001213 |
| build-string-builder-all-8-0 | after | 0.019764 | 0.000816 |
| build-string-concatenate-8-0 | before | 0.018733 | 0.000527 |
| build-string-concatenate-8-0 | after | 0.018627 | 0.000402 |
| build-string-join-8-0 | before | 0.019434 | 0.002024 |
| build-string-join-8-0 | after | 0.021727 | 0.002184 |
| build-list-builder-8-0 | before | 0.023175 | 0.002751 |
| build-list-builder-8-0 | after | 0.023679 | 0.001378 |
| build-list-builder-all-8-0 | before | 0.019527 | 0.000998 |
| build-list-builder-all-8-0 | after | 0.019326 | 0.001167 |
| build-list-concatenate-8-0 | before | 0.019863 | 0.000655 |
| build-list-concatenate-8-0 | after | 0.019653 | 0.000341 |
| build-list-fold-8-0 | before | 0.020310 | 0.001213 |
| build-list-fold-8-0 | after | 0.020283 | 0.001319 |
| build-bytes-builder-8-0 | before | 0.019924 | 0.000451 |
| build-bytes-builder-8-0 | after | 0.019847 | 0.000262 |
| build-bytes-builder-all-8-0 | before | 0.020036 | 0.000855 |
| build-bytes-builder-all-8-0 | after | 0.019946 | 0.000741 |
| build-bytes-concatenate-8-0 | before | 0.019693 | 0.000245 |
| build-bytes-concatenate-8-0 | after | 0.019607 | 0.000300 |
| patterns-integer-100 | before | 0.017503 | 0.000369 |
| patterns-integer-100 | after | 0.018244 | 0.000514 |
| codegen-let-100 | before | 0.021578 | 0.002164 |
| codegen-let-100 | after | 0.021668 | 0.001696 |
| bridge-shared-8 | before | 0.005523 | 0.000483 |
| external-tests-normal-1 | before | 0.021980 | 0.000600 |
| external-tests-normal-1 | after | 0.021434 | 0.000483 |
| runtime-fib-short | before | 0.021867 | 0.000947 |
| runtime-fib-short | after | 0.024877 | 0.000917 |
| runtime-loop-short | before | 0.027254 | 0.000912 |
| runtime-loop-short | after | 0.028655 | 0.000553 |
| runtime-list-short | before | 0.033156 | 0.000327 |
| runtime-list-short | after | 0.035692 | 0.000429 |
| runtime-tree-short | before | 0.021792 | 0.000376 |
| runtime-tree-short | after | 0.024065 | 0.000506 |
| runtime-eval-short | before | 0.025785 | 0.000416 |
| runtime-eval-short | after | 0.027992 | 0.000664 |
| runtime-string-short | before | 0.020652 | 0.001281 |
| runtime-string-short | after | 0.022848 | 0.000499 |
| runtime-println-short | before | 0.021226 | 0.000422 |
| runtime-println-short | after | 0.022955 | 0.000933 |
| runtime-lines-short | before | 0.021724 | 0.000429 |
| runtime-lines-short | after | 0.022341 | 0.000834 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.5583e-05 | 5e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.708e-06 | 3.75e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.8916e-05 | 4.17e-07 |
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
    "after": "a5782b3c592581badd9164c29c4feb0de37a7745"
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
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite/target/bench/builds/a5782b3c592581badd9164c29c4feb0de37a7745-default/build.log"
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
| functions-main-1000-0 | 判定不能 | None | 0.0023950999999982517 |
| functions-main-1000-1 | 判定不能 | None | 0.0024082582999994887 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0037388875000004874 |
| functions-args-1000-1 | 判定不能 | None | 0.0036040708999991013 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.0026319124999986346 |
| functions-modules-1000-1 | 判定不能 | None | 0.002552987499998949 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 達成 | 0.0018198330000132046 | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.003179608299998904 |
| higher-0-300 | 判定不能 | None | 0.003917020899999102 |
| higher-1-300 | 判定不能 | None | 0.0042497041999979505 |
| classes-300 | 判定不能 | None | 0.005120329199999674 |
| depth-0-8 | 判定不能 | None | 0.0020007499999991295 |
| depth-1-8 | 判定不能 | None | 0.002 |
| f1-nofail-call | 判定不能 | None | 0.002 |
| f1-join-effects | 判定不能 | None | 0.002 |
| control-16.3 | 判定不能 | None | 0.002 |
| interval-bind-64 | 判定不能 | None | 0.002 |
| interval-bind-256 | 判定不能 | None | 0.002 |
| interval-add-64 | 判定不能 | None | 0.002 |
| interval-add-256 | 判定不能 | None | 0.002 |
| interval-flow-64 | 判定不能 | None | 0.002 |
| interval-flow-256 | 判定不能 | None | 0.0022095084000000043 |
| interval-range-0 | 判定不能 | None | 0.0023504833000004056 |
| interval-range-64 | 判定不能 | None | 0.003132483400000297 |
| interval-range-256 | 達成 | 0.0027822079999850757 | 0.0051180082999991335 |
| interval-http-0 | 判定不能 | None | 0.0025307625000010603 |
| interval-http-64 | 達成 | 0.0023529589999782274 | 0.003005845800001339 |
| interval-http-256 | 判定不能 | None | 0.004472987500000159 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.00221454170000186 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.002310033300000214 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.0022368833000001587 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.002200541700000258 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.0022314292000004342 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.0021745332999984156 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002305183299998248 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.0048646832999992284 |
| property-seven-24-20-1000-always-error | 達成 | 0.004142041999983803 | 0.004503341700001329 |
| property-distinct-24-20-1000-all-ok | 達成 | 0.004449083999986669 | 0.004623474999999644 |
| property-distinct-24-20-1000-always-error | 退行の疑い | 0.006043957999963823 | 0.004455029200002514 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004768075000001204 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.00464472919999821 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004793812500000172 |
| property-max-24-20-1000-always-error | 退行の疑い | 0.0053429590000177996 | 0.004999145799999383 |
| order-string-candidates | 判定不能 | None | 0.004966137499999946 |
| order-string-all-ok | 判定不能 | None | 0.005067087500000867 |
| order-string-always-error | 判定不能 | None | 0.004741774999999393 |
| order-map-candidates | 判定不能 | None | 0.004825666700000397 |
| order-map-all-ok | 判定不能 | None | 0.004721641599999771 |
| order-map-always-error | 退行の疑い | 0.004924458000004961 | 0.004626108400000817 |
| order-record-candidates | 判定不能 | None | 0.004555124999998839 |
| order-record-all-ok | 退行の疑い | 0.005197917000003827 | 0.004876795800001332 |
| order-record-always-error | 判定不能 | None | 0.004971604200000002 |
| build-string-builder-8-0 | 判定不能 | None | 0.002 |
| build-string-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-string-concatenate-8-0 | 判定不能 | None | 0.002 |
| build-string-join-8-0 | 判定不能 | None | 0.002 |
| build-list-builder-8-0 | 判定不能 | None | 0.0023174874999995153 |
| build-list-builder-all-8-0 | 判定不能 | None | 0.002 |
| build-list-concatenate-8-0 | 判定不能 | None | 0.002 |
| build-list-fold-8-0 | 判定不能 | None | 0.002030995900000221 |
| build-bytes-builder-8-0 | 判定不能 | None | 0.002 |
| build-bytes-builder-all-8-0 | 判定不能 | None | 0.002003604099999734 |
| build-bytes-concatenate-8-0 | 判定不能 | None | 0.002 |
| runtime-fib-short | 退行の疑い | 0.0030102089999957116 | 0.002186683300001846 |
| runtime-loop-short | 判定不能 | None | 0.0027254458999976805 |
| runtime-list-short | 達成 | 0.0025361250000059954 | 0.003315570799998113 |
| runtime-tree-short | 退行の疑い | 0.002273208000019622 | 0.0021791874999991024 |
| runtime-eval-short | 達成 | 0.0022067079999885664 | 0.002578500000001327 |
| runtime-string-short | 退行の疑い | 0.0021958329999733905 | 0.0020652250000011917 |
| runtime-println-short | 達成 | 0.0017297500000097443 | 0.00212257080000029 |
| runtime-lines-short | 判定不能 | None | 0.0021723791999988863 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.0021577833000037574 |
| bridge-shared-8 | 判定不能 | None | None |
| external-tests-normal-1 | 判定不能 | None | 0.002198020800000222 |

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
    "verify": 1.5506409580000025,
    "cli": 6.418086829999993,
    "warmup": 0.7330177909999804,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 2.6933507919999897,
    "cli": 15.205766497000013,
    "warmup": 1.7909167099999195,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.669375333000005,
    "cli": 11.998613666999944,
    "warmup": 1.7056046270000138,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.42156587499999887,
    "cli": 4.400439584999987,
    "warmup": 0.4539642490000517,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.09344400000000519,
    "cli": 0.34132675000000745,
    "warmup": 0.03500304200002802,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.04055537499999673,
    "cli": 0.41967604100000244,
    "warmup": 0.04459620800002995,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.005518208000012237,
    "cli": 0.11633579199997257,
    "warmup": 0.005452750000017659,
    "probe_warmup": 0.004660499999999956,
    "rss": 0,
    "stages": 0.023839832000021488,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.0484832909999966,
    "cli": 0.406059292000009,
    "warmup": 0.04050108399991359,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.20603287599988107
  },
  "runtime": {
    "verify": 0.39929504199997723,
    "cli": 3.538234081999917,
    "warmup": 0.40758237500000405,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
