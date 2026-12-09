# 版どうしの性能比較

候補: `851987f535b13d3fedcdf04869684193b5ff4489`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.015053 | 0.000548 |
| functions-main-0-0 | after | 0.015003 | 0.000498 |
| functions-main-0-1 | before | 0.015027 | 0.000179 |
| functions-main-0-1 | after | 0.014926 | 0.000401 |
| functions-main-64-0 | before | 0.015684 | 0.000512 |
| functions-main-64-0 | after | 0.015336 | 0.000215 |
| functions-main-256-0 | before | 0.017034 | 0.000299 |
| functions-main-256-0 | after | 0.017155 | 0.000212 |
| functions-main-1000-0 | before | 0.023687 | 0.000385 |
| functions-main-1000-0 | after | 0.023689 | 0.000623 |
| functions-main-1000-1 | before | 0.023272 | 0.000580 |
| functions-main-1000-1 | after | 0.023424 | 0.000180 |
| functions-args-0-0 | before | 0.015109 | 0.000294 |
| functions-args-0-0 | after | 0.015250 | 0.000322 |
| functions-args-0-1 | before | 0.014744 | 0.000360 |
| functions-args-0-1 | after | 0.015065 | 0.000429 |
| functions-args-1000-0 | before | 0.032682 | 0.001202 |
| functions-args-1000-0 | after | 0.032135 | 0.000470 |
| functions-args-1000-1 | before | 0.033320 | 0.007300 |
| functions-args-1000-1 | after | 0.032797 | 0.000950 |
| functions-modules-0-0 | before | 0.015487 | 0.000365 |
| functions-modules-0-0 | after | 0.015321 | 0.008300 |
| functions-modules-0-1 | before | 0.014793 | 0.000292 |
| functions-modules-0-1 | after | 0.015058 | 0.000392 |
| functions-modules-1000-0 | before | 0.023648 | 0.000409 |
| functions-modules-1000-0 | after | 0.023921 | 0.000411 |
| functions-modules-1000-1 | before | 0.023810 | 0.000445 |
| functions-modules-1000-1 | after | 0.024134 | 0.000678 |
| existing-fib | before | 0.016152 | 0.000415 |
| existing-fib | after | 0.017403 | 0.000403 |
| existing-loop | before | 0.015815 | 0.000232 |
| existing-loop | after | 0.017244 | 0.000742 |
| existing-string | before | 0.016043 | 0.000402 |
| existing-string | after | 0.017493 | 0.000238 |
| higher-0-0 | before | 0.015652 | 0.000758 |
| higher-0-0 | after | 0.015938 | 0.005617 |
| higher-1-0 | before | 0.016412 | 0.000865 |
| higher-1-0 | after | 0.016678 | 0.000481 |
| classes-0 | before | 0.021905 | 0.000477 |
| classes-0 | after | 0.024008 | 0.000741 |
| higher-0-300 | before | 0.036455 | 0.000858 |
| higher-0-300 | after | 0.036453 | 0.000962 |
| higher-1-300 | before | 0.040406 | 0.001864 |
| higher-1-300 | after | 0.039640 | 0.000759 |
| classes-300 | before | 0.048682 | 0.001309 |
| classes-300 | after | 0.051421 | 0.001467 |
| depth-0-8 | before | 0.016876 | 0.000318 |
| depth-0-8 | after | 0.016890 | 0.000160 |
| depth-1-8 | before | 0.017322 | 0.000348 |
| depth-1-8 | after | 0.017271 | 0.000176 |
| f1-nofail-call | before | 0.016137 | 0.000348 |
| f1-nofail-call | after | 0.016139 | 0.039183 |
| f1-join-effects | before | 0.018373 | 0.000969 |
| f1-join-effects | after | 0.018484 | 0.006557 |
| control-16.3 | before | 0.016280 | 0.000505 |
| control-16.3 | after | 0.016750 | 0.000656 |
| interval-bind-64 | before | 0.016293 | 0.000657 |
| interval-bind-64 | after | 0.016163 | 0.000704 |
| interval-bind-256 | before | 0.016822 | 0.000782 |
| interval-bind-256 | after | 0.017646 | 0.000514 |
| interval-add-64 | before | 0.016093 | 0.000451 |
| interval-add-64 | after | 0.016029 | 0.000469 |
| interval-add-256 | before | 0.018577 | 0.000401 |
| interval-add-256 | after | 0.018525 | 0.000396 |
| interval-flow-64 | before | 0.017133 | 0.000489 |
| interval-flow-64 | after | 0.017375 | 0.000516 |
| interval-flow-256 | before | 0.022271 | 0.000263 |
| interval-flow-256 | after | 0.022146 | 0.000206 |
| interval-range-0 | before | 0.023702 | 0.000392 |
| interval-range-0 | after | 0.026050 | 0.000268 |
| interval-range-64 | before | 0.030643 | 0.000638 |
| interval-range-64 | after | 0.033187 | 0.000493 |
| interval-range-256 | before | 0.052611 | 0.000999 |
| interval-range-256 | after | 0.055204 | 0.000910 |
| interval-http-0 | before | 0.024434 | 0.000305 |
| interval-http-0 | after | 0.026906 | 0.000276 |
| interval-http-64 | before | 0.031016 | 0.000881 |
| interval-http-64 | after | 0.033154 | 0.000356 |
| interval-http-256 | before | 0.046565 | 0.000154 |
| interval-http-256 | after | 0.048962 | 0.000739 |
| interval-width-Integer8-64 | before | 0.017419 | 0.000279 |
| interval-width-Integer8-64 | after | 0.017507 | 0.000245 |
| interval-width-Integer8-256 | before | 0.022454 | 0.000173 |
| interval-width-Integer8-256 | after | 0.022767 | 0.000181 |
| interval-width-Integer16-64 | before | 0.017319 | 0.000284 |
| interval-width-Integer16-64 | after | 0.017507 | 0.000488 |
| interval-width-Integer16-256 | before | 0.023414 | 0.004233 |
| interval-width-Integer16-256 | after | 0.024833 | 0.006830 |
| interval-width-Integer32-64 | before | 0.017629 | 0.000704 |
| interval-width-Integer32-64 | after | 0.018101 | 0.000302 |
| interval-width-Integer32-256 | before | 0.022554 | 0.000296 |
| interval-width-Integer32-256 | after | 0.022545 | 0.000197 |
| interval-width-Integer64-64 | before | 0.017261 | 0.000407 |
| interval-width-Integer64-64 | after | 0.017240 | 0.000322 |
| interval-width-Integer64-256 | before | 0.022430 | 0.000477 |
| interval-width-Integer64-256 | after | 0.022524 | 0.000840 |
| interval-width-UnsignedInteger16-64 | before | 0.017256 | 0.000740 |
| interval-width-UnsignedInteger16-64 | after | 0.016959 | 0.001062 |
| interval-width-UnsignedInteger16-256 | before | 0.023027 | 0.000948 |
| interval-width-UnsignedInteger16-256 | after | 0.023125 | 0.000542 |
| interval-width-UnsignedInteger32-64 | before | 0.017821 | 0.000788 |
| interval-width-UnsignedInteger32-64 | after | 0.017946 | 0.001176 |
| interval-width-UnsignedInteger32-256 | before | 0.022678 | 0.001151 |
| interval-width-UnsignedInteger32-256 | after | 0.022953 | 0.000169 |
| interval-width-UnsignedInteger64-64 | before | 0.017506 | 0.000227 |
| interval-width-UnsignedInteger64-64 | after | 0.017278 | 0.000560 |
| interval-width-UnsignedInteger64-256 | before | 0.022058 | 0.001188 |
| interval-width-UnsignedInteger64-256 | after | 0.022408 | 0.000457 |
| property-seven-24-20-1000-all-ok | before | 0.048213 | 0.001445 |
| property-seven-24-20-1000-all-ok | after | 0.053160 | 0.001030 |
| property-seven-24-20-1000-always-error | before | 0.045310 | 0.000382 |
| property-seven-24-20-1000-always-error | after | 0.050881 | 0.000450 |
| property-distinct-24-20-1000-all-ok | before | 0.046491 | 0.000566 |
| property-distinct-24-20-1000-all-ok | after | 0.051774 | 0.000292 |
| property-distinct-24-20-1000-always-error | before | 0.045929 | 0.000161 |
| property-distinct-24-20-1000-always-error | after | 0.051224 | 0.000588 |
| property-zero-24-20-1000-all-ok | before | 0.046654 | 0.000514 |
| property-zero-24-20-1000-all-ok | after | 0.052153 | 0.000828 |
| property-zero-24-20-1000-always-error | before | 0.045917 | 0.000604 |
| property-zero-24-20-1000-always-error | after | 0.050702 | 0.000812 |
| property-max-24-20-1000-all-ok | before | 0.046564 | 0.000469 |
| property-max-24-20-1000-all-ok | after | 0.052183 | 0.000409 |
| property-max-24-20-1000-always-error | before | 0.045092 | 0.001216 |
| property-max-24-20-1000-always-error | after | 0.050475 | 0.009676 |
| order-string-candidates | before | 0.044356 | 0.000576 |
| order-string-candidates | after | 0.049745 | 0.000287 |
| order-string-all-ok | before | 0.045458 | 0.001403 |
| order-string-all-ok | after | 0.050951 | 0.000531 |
| order-string-always-error | before | 0.044561 | 0.000297 |
| order-string-always-error | after | 0.050446 | 0.000279 |
| order-map-candidates | before | 0.044851 | 0.000234 |
| order-map-candidates | after | 0.050291 | 0.000218 |
| order-map-all-ok | before | 0.045526 | 0.000597 |
| order-map-all-ok | after | 0.051060 | 0.000095 |
| order-map-always-error | before | 0.045374 | 0.000460 |
| order-map-always-error | after | 0.051043 | 0.000119 |
| order-record-candidates | before | 0.045717 | 0.000324 |
| order-record-candidates | after | 0.050932 | 0.000514 |
| order-record-all-ok | before | 0.045944 | 0.000270 |
| order-record-all-ok | after | 0.051868 | 0.000452 |
| order-record-always-error | before | 0.049064 | 0.002421 |
| order-record-always-error | after | 0.054586 | 0.002980 |
| build-string-builder-8-0 | before | 0.019627 | 0.000621 |
| build-string-builder-8-0 | after | 0.019454 | 0.000538 |
| build-string-builder-all-8-0 | before | 0.018677 | 0.000283 |
| build-string-builder-all-8-0 | after | 0.018763 | 0.000093 |
| build-string-concatenate-8-0 | before | 0.018582 | 0.000233 |
| build-string-concatenate-8-0 | after | 0.019031 | 0.000323 |
| build-string-join-8-0 | before | 0.018435 | 0.000262 |
| build-string-join-8-0 | after | 0.018595 | 0.000215 |
| build-list-builder-8-0 | before | 0.018711 | 0.000149 |
| build-list-builder-8-0 | after | 0.018910 | 0.000331 |
| build-list-builder-all-8-0 | before | 0.018897 | 0.000223 |
| build-list-builder-all-8-0 | after | 0.018798 | 0.000218 |
| build-list-concatenate-8-0 | before | 0.019004 | 0.000887 |
| build-list-concatenate-8-0 | after | 0.019297 | 0.000679 |
| build-list-fold-8-0 | before | 0.018697 | 0.000616 |
| build-list-fold-8-0 | after | 0.019171 | 0.000441 |
| build-bytes-builder-8-0 | before | 0.018850 | 0.000302 |
| build-bytes-builder-8-0 | after | 0.019246 | 0.000635 |
| build-bytes-builder-all-8-0 | before | 0.018856 | 0.000179 |
| build-bytes-builder-all-8-0 | after | 0.019018 | 0.000126 |
| build-bytes-concatenate-8-0 | before | 0.018911 | 0.000339 |
| build-bytes-concatenate-8-0 | after | 0.019461 | 0.000154 |
| patterns-integer-100 | before | 0.016907 | 0.000325 |
| patterns-integer-100 | after | 0.016912 | 0.000212 |
| codegen-let-100 | before | 0.019818 | 0.000178 |
| codegen-let-100 | after | 0.020262 | 0.000222 |
| bridge-shared-8 | before | 0.005400 | 0.000507 |
| external-tests-normal-1 | before | 0.020684 | 0.000274 |
| external-tests-normal-1 | after | 0.020884 | 0.000414 |
| runtime-fib-short | before | 0.021144 | 0.000177 |
| runtime-fib-short | after | 0.023936 | 0.000374 |
| runtime-loop-short | before | 0.026802 | 0.000824 |
| runtime-loop-short | after | 0.029399 | 0.000417 |
| runtime-list-short | before | 0.032974 | 0.000554 |
| runtime-list-short | after | 0.036109 | 0.000340 |
| runtime-tree-short | before | 0.021705 | 0.000199 |
| runtime-tree-short | after | 0.024258 | 0.000560 |
| runtime-eval-short | before | 0.025983 | 0.000322 |
| runtime-eval-short | after | 0.028631 | 0.000336 |
| runtime-string-short | before | 0.019827 | 0.000323 |
| runtime-string-short | after | 0.022643 | 0.000274 |
| runtime-println-short | before | 0.020346 | 0.000155 |
| runtime-println-short | after | 0.023165 | 0.000261 |
| runtime-lines-short | before | 0.021387 | 0.000625 |
| runtime-lines-short | after | 0.022594 | 0.000297 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.4667e-05 | 7.09e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.458e-06 | 2.92e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.8042e-05 | 1.168e-06 |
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
    "after": "851987f535b13d3fedcdf04869684193b5ff4489"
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
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite/target/bench/builds/851987f535b13d3fedcdf04869684193b5ff4489-default/build.log"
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
| functions-main-1000-0 | 判定不能 | None | 0.002368745799999772 |
| functions-main-1000-1 | 判定不能 | None | 0.002327204199998789 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0032681667000005635 |
| functions-args-1000-1 | 判定不能 | None | 0.0033320124999988822 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002364779200000555 |
| functions-modules-1000-1 | 判定不能 | None | 0.002380954200000929 |
| existing-fib | 達成 | 0.0012507919999933392 | 0.002 |
| existing-loop | 達成 | 0.0014288339999950495 | 0.002 |
| existing-string | 達成 | 0.0014500409999982367 | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 達成 | 0.002103082999994399 | 0.0021904708999997526 |
| higher-0-300 | 判定不能 | None | 0.0036454583000008257 |
| higher-1-300 | 判定不能 | None | 0.004040591700000107 |
| classes-300 | 判定不能 | None | 0.004868199999999945 |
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
| interval-flow-256 | 判定不能 | None | 0.0022270792000000485 |
| interval-range-0 | 達成 | 0.0023476669999951127 | 0.0023702458000002483 |
| interval-range-64 | 達成 | 0.002544040999993058 | 0.0030643084000004706 |
| interval-range-256 | 達成 | 0.0025931250000041928 | 0.005261091699999554 |
| interval-http-0 | 退行の疑い | 0.0024724989999924674 | 0.0024433916999996087 |
| interval-http-64 | 達成 | 0.002138084000009144 | 0.003101599999999394 |
| interval-http-256 | 達成 | 0.0023965000000032433 | 0.004656520799998987 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.0022454166999992253 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.002341416600000912 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.0022554166999995576 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.0022430124999999637 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.0023026624999999967 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.0022677666999996403 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.0022058375000000296 |
| property-seven-24-20-1000-all-ok | 退行の疑い | 0.004947208000018577 | 0.004821299999998985 |
| property-seven-24-20-1000-always-error | 退行の疑い | 0.005570667000014851 | 0.004531008299998973 |
| property-distinct-24-20-1000-all-ok | 退行の疑い | 0.00528291599999875 | 0.004649137500000222 |
| property-distinct-24-20-1000-always-error | 退行の疑い | 0.005295251000006829 | 0.004592883300000495 |
| property-zero-24-20-1000-all-ok | 退行の疑い | 0.005498958000018206 | 0.004665399999998954 |
| property-zero-24-20-1000-always-error | 退行の疑い | 0.004785041000005208 | 0.004591716699999893 |
| property-max-24-20-1000-all-ok | 退行の疑い | 0.005618375999986824 | 0.004656416600001024 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004509154199999444 |
| order-string-candidates | 退行の疑い | 0.005388958000025923 | 0.004435574999999403 |
| order-string-all-ok | 退行の疑い | 0.005492457999991984 | 0.00454581669999925 |
| order-string-always-error | 退行の疑い | 0.005885083000009672 | 0.004456129199999737 |
| order-map-candidates | 退行の疑い | 0.005440292000002955 | 0.004485087500000873 |
| order-map-all-ok | 退行の疑い | 0.005534415999989051 | 0.004552579200000651 |
| order-map-always-error | 退行の疑い | 0.005668874999997797 | 0.004537416700000563 |
| order-record-candidates | 退行の疑い | 0.005215250000020433 | 0.004571658300000081 |
| order-record-all-ok | 退行の疑い | 0.005923915999971996 | 0.004594366700001728 |
| order-record-always-error | 退行の疑い | 0.005522875000025351 | 0.004906358399998112 |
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
| build-bytes-concatenate-8-0 | 達成 | 0.000549874999990152 | 0.002 |
| runtime-fib-short | 退行の疑い | 0.0027924580000160404 | 0.0021143999999992504 |
| runtime-loop-short | 達成 | 0.0025970829999835132 | 0.002680154200001539 |
| runtime-list-short | 達成 | 0.003134708000033015 | 0.003297408399998858 |
| runtime-tree-short | 退行の疑い | 0.0025525000000357068 | 0.0021705124999982675 |
| runtime-eval-short | 退行の疑い | 0.0026479580000113856 | 0.0025982624999983275 |
| runtime-string-short | 退行の疑い | 0.0028165840000156095 | 0.002 |
| runtime-println-short | 退行の疑い | 0.002818915999995397 | 0.0020346208999995953 |
| runtime-lines-short | 達成 | 0.0012062909999883686 | 0.0021387334000024794 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 達成 | 0.00044408399998019377 | 0.002 |
| bridge-shared-8 | 判定不能 | None | None |
| external-tests-normal-1 | 判定不能 | None | 0.0020683500000018284 |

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
    "verify": 1.0541165419999885,
    "cli": 5.98755462500003,
    "warmup": 0.6955593329999488,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 2.6112574999999936,
    "cli": 14.788778499999978,
    "warmup": 1.7988269570000455,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.6375278750000035,
    "cli": 11.509836166000014,
    "warmup": 1.6675980420000798,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.41562700000000063,
    "cli": 4.140785332999968,
    "warmup": 0.42009841800003755,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.09296816599999147,
    "cli": 0.32558066599997915,
    "warmup": 0.033805084000022134,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.04029420800000594,
    "cli": 0.384171791,
    "warmup": 0.04084279199997809,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.005544708000002174,
    "cli": 0.11685104099998966,
    "warmup": 0.005690458000003673,
    "probe_warmup": 0.004807666999994353,
    "rss": 0,
    "stages": 0.023126292000000603,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.046437333999989505,
    "cli": 0.3923079580000035,
    "warmup": 0.04106125100003055,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.20992291500002125
  },
  "runtime": {
    "verify": 0.3987126670000123,
    "cli": 3.4916667910000285,
    "warmup": 0.4009817900000314,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
