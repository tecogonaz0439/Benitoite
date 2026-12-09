# 版どうしの性能比較

候補: `633592aaf5cffa83baf68602ee667a75c2f6bcfe`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.014565 | 0.000122 |
| functions-main-0-0 | after | 0.014479 | 0.000377 |
| functions-main-0-1 | before | 0.014511 | 0.000541 |
| functions-main-0-1 | after | 0.014261 | 0.000285 |
| functions-main-64-0 | before | 0.015186 | 0.000490 |
| functions-main-64-0 | after | 0.015483 | 0.000629 |
| functions-main-256-0 | before | 0.017343 | 0.000246 |
| functions-main-256-0 | after | 0.017294 | 0.000129 |
| functions-main-1000-0 | before | 0.023508 | 0.000131 |
| functions-main-1000-0 | after | 0.023898 | 0.000191 |
| functions-main-1000-1 | before | 0.023435 | 0.000323 |
| functions-main-1000-1 | after | 0.023736 | 0.000614 |
| functions-args-0-0 | before | 0.015159 | 0.000127 |
| functions-args-0-0 | after | 0.015061 | 0.000175 |
| functions-args-0-1 | before | 0.015139 | 0.000242 |
| functions-args-0-1 | after | 0.014950 | 0.000299 |
| functions-args-1000-0 | before | 0.031585 | 0.000588 |
| functions-args-1000-0 | after | 0.032121 | 0.000568 |
| functions-args-1000-1 | before | 0.031983 | 0.001195 |
| functions-args-1000-1 | after | 0.031528 | 0.001753 |
| functions-modules-0-0 | before | 0.015310 | 0.000926 |
| functions-modules-0-0 | after | 0.015295 | 0.000216 |
| functions-modules-0-1 | before | 0.015485 | 0.000238 |
| functions-modules-0-1 | after | 0.015317 | 0.000094 |
| functions-modules-1000-0 | before | 0.024279 | 0.000323 |
| functions-modules-1000-0 | after | 0.024297 | 0.000411 |
| functions-modules-1000-1 | before | 0.024286 | 0.000291 |
| functions-modules-1000-1 | after | 0.024341 | 0.000151 |
| existing-fib | before | 0.016024 | 0.000204 |
| existing-fib | after | 0.016138 | 0.000318 |
| existing-loop | before | 0.015590 | 0.000304 |
| existing-loop | after | 0.015926 | 0.000390 |
| existing-string | before | 0.015738 | 0.000348 |
| existing-string | after | 0.015730 | 0.000096 |
| higher-0-0 | before | 0.014800 | 0.000255 |
| higher-0-0 | after | 0.014421 | 0.000598 |
| higher-1-0 | before | 0.016456 | 0.000565 |
| higher-1-0 | after | 0.016079 | 0.000276 |
| classes-0 | before | 0.021648 | 0.000322 |
| classes-0 | after | 0.021979 | 0.000155 |
| higher-0-300 | before | 0.036109 | 0.000212 |
| higher-0-300 | after | 0.036254 | 0.000283 |
| higher-1-300 | before | 0.039102 | 0.002826 |
| higher-1-300 | after | 0.039444 | 0.000480 |
| classes-300 | before | 0.047718 | 0.000420 |
| classes-300 | after | 0.048189 | 0.000597 |
| depth-0-8 | before | 0.016540 | 0.000506 |
| depth-0-8 | after | 0.016360 | 0.000402 |
| depth-1-8 | before | 0.017338 | 0.000150 |
| depth-1-8 | after | 0.017622 | 0.000463 |
| f1-nofail-call | before | 0.016163 | 0.000296 |
| f1-nofail-call | after | 0.016020 | 0.000211 |
| f1-join-effects | before | 0.016210 | 0.000147 |
| f1-join-effects | after | 0.016214 | 0.000120 |
| control-16.3 | before | 0.015196 | 0.000302 |
| control-16.3 | after | 0.015127 | 0.000336 |
| interval-bind-64 | before | 0.015570 | 0.000605 |
| interval-bind-64 | after | 0.015064 | 0.000492 |
| interval-bind-256 | before | 0.015776 | 0.000429 |
| interval-bind-256 | after | 0.015694 | 0.000380 |
| interval-add-64 | before | 0.014621 | 0.000255 |
| interval-add-64 | after | 0.014661 | 0.000417 |
| interval-add-256 | before | 0.017196 | 0.000553 |
| interval-add-256 | after | 0.016913 | 0.000338 |
| interval-flow-64 | before | 0.016488 | 0.000321 |
| interval-flow-64 | after | 0.016330 | 0.000434 |
| interval-flow-256 | before | 0.021372 | 0.000298 |
| interval-flow-256 | after | 0.021342 | 0.000263 |
| interval-range-0 | before | 0.022878 | 0.000108 |
| interval-range-0 | after | 0.022954 | 0.000069 |
| interval-range-64 | before | 0.029711 | 0.000785 |
| interval-range-64 | after | 0.029808 | 0.000255 |
| interval-range-256 | before | 0.050341 | 0.003765 |
| interval-range-256 | after | 0.050620 | 0.001145 |
| interval-http-0 | before | 0.022929 | 0.000834 |
| interval-http-0 | after | 0.022900 | 0.000162 |
| interval-http-64 | before | 0.029775 | 0.000219 |
| interval-http-64 | after | 0.029266 | 0.000615 |
| interval-http-256 | before | 0.044991 | 0.000483 |
| interval-http-256 | after | 0.045555 | 0.000734 |
| interval-width-Integer8-64 | before | 0.016464 | 0.000335 |
| interval-width-Integer8-64 | after | 0.016650 | 0.000369 |
| interval-width-Integer8-256 | before | 0.021749 | 0.000301 |
| interval-width-Integer8-256 | after | 0.021868 | 0.000283 |
| interval-width-Integer16-64 | before | 0.016494 | 0.000347 |
| interval-width-Integer16-64 | after | 0.016538 | 0.000348 |
| interval-width-Integer16-256 | before | 0.021435 | 0.000310 |
| interval-width-Integer16-256 | after | 0.021459 | 0.000331 |
| interval-width-Integer32-64 | before | 0.016188 | 0.000414 |
| interval-width-Integer32-64 | after | 0.016102 | 0.000417 |
| interval-width-Integer32-256 | before | 0.021788 | 0.000334 |
| interval-width-Integer32-256 | after | 0.021710 | 0.000187 |
| interval-width-Integer64-64 | before | 0.016595 | 0.000167 |
| interval-width-Integer64-64 | after | 0.016574 | 0.000416 |
| interval-width-Integer64-256 | before | 0.021726 | 0.000093 |
| interval-width-Integer64-256 | after | 0.021624 | 0.000630 |
| interval-width-UnsignedInteger16-64 | before | 0.016547 | 0.000283 |
| interval-width-UnsignedInteger16-64 | after | 0.016577 | 0.000435 |
| interval-width-UnsignedInteger16-256 | before | 0.021322 | 0.000448 |
| interval-width-UnsignedInteger16-256 | after | 0.021310 | 0.000105 |
| interval-width-UnsignedInteger32-64 | before | 0.016506 | 0.000218 |
| interval-width-UnsignedInteger32-64 | after | 0.016289 | 0.000511 |
| interval-width-UnsignedInteger32-256 | before | 0.020841 | 0.000208 |
| interval-width-UnsignedInteger32-256 | after | 0.020925 | 0.000406 |
| interval-width-UnsignedInteger64-64 | before | 0.016174 | 0.000150 |
| interval-width-UnsignedInteger64-64 | after | 0.016054 | 0.000292 |
| interval-width-UnsignedInteger64-256 | before | 0.021626 | 0.000256 |
| interval-width-UnsignedInteger64-256 | after | 0.021716 | 0.000292 |
| property-seven-24-20-1000-all-ok | before | 0.046301 | 0.000473 |
| property-seven-24-20-1000-all-ok | after | 0.046391 | 0.000159 |
| property-seven-24-20-1000-always-error | before | 0.044448 | 0.000568 |
| property-seven-24-20-1000-always-error | after | 0.044821 | 0.000208 |
| property-distinct-24-20-1000-all-ok | before | 0.045185 | 0.000416 |
| property-distinct-24-20-1000-all-ok | after | 0.045747 | 0.001444 |
| property-distinct-24-20-1000-always-error | before | 0.043941 | 0.001037 |
| property-distinct-24-20-1000-always-error | after | 0.044234 | 0.000585 |
| property-zero-24-20-1000-all-ok | before | 0.045700 | 0.000307 |
| property-zero-24-20-1000-all-ok | after | 0.045630 | 0.000310 |
| property-zero-24-20-1000-always-error | before | 0.044902 | 0.000466 |
| property-zero-24-20-1000-always-error | after | 0.045560 | 0.000976 |
| property-max-24-20-1000-all-ok | before | 0.045671 | 0.000734 |
| property-max-24-20-1000-all-ok | after | 0.045938 | 0.000607 |
| property-max-24-20-1000-always-error | before | 0.044489 | 0.001048 |
| property-max-24-20-1000-always-error | after | 0.044357 | 0.000376 |
| order-string-candidates | before | 0.044135 | 0.000362 |
| order-string-candidates | after | 0.043986 | 0.000616 |
| order-string-all-ok | before | 0.044461 | 0.000371 |
| order-string-all-ok | after | 0.044500 | 0.000573 |
| order-string-always-error | before | 0.043769 | 0.000544 |
| order-string-always-error | after | 0.043680 | 0.000538 |
| order-map-candidates | before | 0.044333 | 0.000652 |
| order-map-candidates | after | 0.044036 | 0.001040 |
| order-map-all-ok | before | 0.045052 | 0.001107 |
| order-map-all-ok | after | 0.044781 | 0.000807 |
| order-map-always-error | before | 0.045220 | 0.000490 |
| order-map-always-error | after | 0.045392 | 0.001231 |
| order-record-candidates | before | 0.044864 | 0.001059 |
| order-record-candidates | after | 0.044982 | 0.000466 |
| order-record-all-ok | before | 0.044990 | 0.000851 |
| order-record-all-ok | after | 0.044997 | 0.000942 |
| order-record-always-error | before | 0.045046 | 0.000594 |
| order-record-always-error | after | 0.045338 | 0.001083 |
| build-string-builder-8-0 | before | 0.018342 | 0.000162 |
| build-string-builder-8-0 | after | 0.018339 | 0.000150 |
| build-string-builder-all-8-0 | before | 0.018309 | 0.000182 |
| build-string-builder-all-8-0 | after | 0.018417 | 0.000104 |
| build-string-concatenate-8-0 | before | 0.018252 | 0.000318 |
| build-string-concatenate-8-0 | after | 0.018187 | 0.000560 |
| build-string-join-8-0 | before | 0.018206 | 0.000497 |
| build-string-join-8-0 | after | 0.017917 | 0.000248 |
| build-list-builder-8-0 | before | 0.018343 | 0.000458 |
| build-list-builder-8-0 | after | 0.017671 | 0.000386 |
| build-list-builder-all-8-0 | before | 0.017865 | 0.000216 |
| build-list-builder-all-8-0 | after | 0.017749 | 0.000327 |
| build-list-concatenate-8-0 | before | 0.018528 | 0.000221 |
| build-list-concatenate-8-0 | after | 0.018510 | 0.000168 |
| build-list-fold-8-0 | before | 0.018340 | 0.000266 |
| build-list-fold-8-0 | after | 0.018358 | 0.000117 |
| build-bytes-builder-8-0 | before | 0.018394 | 0.000330 |
| build-bytes-builder-8-0 | after | 0.018077 | 0.000281 |
| build-bytes-builder-all-8-0 | before | 0.018582 | 0.000529 |
| build-bytes-builder-all-8-0 | after | 0.018180 | 0.000111 |
| build-bytes-concatenate-8-0 | before | 0.018688 | 0.000270 |
| build-bytes-concatenate-8-0 | after | 0.018747 | 0.000191 |
| patterns-integer-100 | before | 0.016439 | 0.000401 |
| patterns-integer-100 | after | 0.016492 | 0.000230 |
| codegen-let-100 | before | 0.019639 | 0.000235 |
| codegen-let-100 | after | 0.019487 | 0.000325 |
| bridge-shared-8 | before | 0.005360 | 0.000187 |
| bridge-shared-8 | after | 0.005226 | 0.000324 |
| external-tests-normal-1 | before | 0.020526 | 0.000844 |
| external-tests-normal-1 | after | 0.020539 | 0.000275 |
| runtime-fib-short | before | 0.020595 | 0.000278 |
| runtime-fib-short | after | 0.020086 | 0.000265 |
| runtime-loop-short | before | 0.025522 | 0.000347 |
| runtime-loop-short | after | 0.026012 | 0.000724 |
| runtime-list-short | before | 0.032152 | 0.000381 |
| runtime-list-short | after | 0.032203 | 0.000367 |
| runtime-tree-short | before | 0.021346 | 0.000512 |
| runtime-tree-short | after | 0.021567 | 0.000386 |
| runtime-eval-short | before | 0.025899 | 0.000283 |
| runtime-eval-short | after | 0.025637 | 0.000387 |
| runtime-string-short | before | 0.020069 | 0.000162 |
| runtime-string-short | after | 0.020050 | 0.000314 |
| runtime-println-short | before | 0.020171 | 0.000495 |
| runtime-println-short | after | 0.019924 | 0.000281 |
| runtime-lines-short | before | 0.020524 | 0.000235 |
| runtime-lines-short | after | 0.020503 | 0.000181 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.75e-05 | 1.209e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.667e-06 | 2.5e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 2.1167e-05 | 1.667e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.8083e-05 | 1.375e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 3.917e-06 | 9.17e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 2.225e-05 | 2.125e-06 |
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
    "before": "7328876728f88c50dab990009db48b345c17dd1c",
    "after": "633592aaf5cffa83baf68602ee667a75c2f6bcfe"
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
| functions-main-1000-0 | 達成 | 0.0003900840000028438 | 0.0023507832999996483 |
| functions-main-1000-1 | 判定不能 | None | 0.002343499999997789 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0031584917000003544 |
| functions-args-1000-1 | 判定不能 | None | 0.003198287499998287 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.0024278791999989835 |
| functions-modules-1000-1 | 判定不能 | None | 0.0024286458000005954 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.0021647790999992367 |
| higher-0-300 | 判定不能 | None | 0.003610891699997865 |
| higher-1-300 | 判定不能 | None | 0.003910174999998617 |
| classes-300 | 判定不能 | None | 0.004771787500001779 |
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
| interval-flow-256 | 判定不能 | None | 0.002137216700000977 |
| interval-range-0 | 判定不能 | None | 0.0022877958999998785 |
| interval-range-64 | 判定不能 | None | 0.0029711041000012985 |
| interval-range-256 | 判定不能 | None | 0.005034137500001635 |
| interval-http-0 | 判定不能 | None | 0.0022928750000005492 |
| interval-http-64 | 判定不能 | None | 0.0029775041999982933 |
| interval-http-256 | 判定不能 | None | 0.004499133299998448 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002174850000000106 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.0021434999999996765 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.002178775000001565 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.002172591699999771 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002132233300000053 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.0020840582999994695 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002162612499998318 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.00463011250000136 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004444779099998186 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.004518516699999964 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004394133399998168 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004569962499999747 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004490216599998576 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.0045671209000005325 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.0044488624999985404 |
| order-string-candidates | 判定不能 | None | 0.00441353749999962 |
| order-string-all-ok | 判定不能 | None | 0.0044460792000023735 |
| order-string-always-error | 判定不能 | None | 0.004376937499998235 |
| order-map-candidates | 判定不能 | None | 0.0044332999999994625 |
| order-map-all-ok | 判定不能 | None | 0.004505204099999105 |
| order-map-always-error | 判定不能 | None | 0.0045219625000015645 |
| order-record-candidates | 判定不能 | None | 0.004486362500000496 |
| order-record-all-ok | 判定不能 | None | 0.004498979099997769 |
| order-record-always-error | 判定不能 | None | 0.004504600000001346 |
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
| runtime-fib-short | 判定不能 | None | 0.0020594916000021613 |
| runtime-loop-short | 判定不能 | None | 0.0025522082999998477 |
| runtime-list-short | 判定不能 | None | 0.0032152084000017568 |
| runtime-tree-short | 判定不能 | None | 0.0021345958000011933 |
| runtime-eval-short | 判定不能 | None | 0.0025898624999996403 |
| runtime-string-short | 判定不能 | None | 0.002006929100002708 |
| runtime-println-short | 判定不能 | None | 0.0020171457999992983 |
| runtime-lines-short | 判定不能 | None | 0.0020523708999974134 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.002 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 判定不能 | None | 0.0020526499999988347 |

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
    "verify": 2.4194657500000005,
    "cli": 5.874821458999946,
    "warmup": 0.6651392499999815,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.5011209170000086,
    "cli": 13.836107754000011,
    "warmup": 1.6884712879997892,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.531475625000013,
    "cli": 10.741949749000042,
    "warmup": 1.528499124000092,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.41232083299999545,
    "cli": 3.9729707900000335,
    "warmup": 0.4025640410000051,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.11170774999999367,
    "cli": 0.3101626250000038,
    "warmup": 0.03254787500000589,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.03961404199998242,
    "cli": 0.3762523329999965,
    "warmup": 0.03997716699998932,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.010556208000025435,
    "cli": 0.22593116699999882,
    "warmup": 0.010243499999972983,
    "probe_warmup": 0.009431917000000567,
    "rss": 0,
    "stages": 0.04865158399999814,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.04492862499998296,
    "cli": 0.39056058299999563,
    "warmup": 0.04092695799997159,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.20867520600003786
  },
  "runtime": {
    "verify": 0.3808602080000014,
    "cli": 3.297507251000013,
    "warmup": 0.37305304299999875,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
