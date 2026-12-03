# 版どうしの性能比較

候補: `402196448c447c2a952fa4c4cf8ba919f45cec18`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.025905 | 0.000623 |
| functions-main-0-0 | after | 0.014265 | 0.000234 |
| functions-main-0-1 | before | 0.025660 | 0.000180 |
| functions-main-0-1 | after | 0.014535 | 0.000092 |
| functions-main-64-0 | before | 0.027634 | 0.000138 |
| functions-main-64-0 | after | 0.015836 | 0.000066 |
| functions-main-256-0 | before | 0.031902 | 0.000297 |
| functions-main-256-0 | after | 0.021148 | 0.000081 |
| functions-main-1000-0 | before | 0.051805 | 0.001119 |
| functions-main-1000-0 | after | 0.042784 | 0.000419 |
| functions-main-1000-1 | before | 0.052103 | 0.000561 |
| functions-main-1000-1 | after | 0.042711 | 0.000543 |
| functions-args-0-0 | before | 0.026016 | 0.001153 |
| functions-args-0-0 | after | 0.015235 | 0.002264 |
| functions-args-0-1 | before | 0.025616 | 0.000142 |
| functions-args-0-1 | after | 0.014468 | 0.000093 |
| functions-args-1000-0 | before | 0.075912 | 0.000396 |
| functions-args-1000-0 | after | 0.071643 | 0.000886 |
| functions-args-1000-1 | before | 0.075494 | 0.000977 |
| functions-args-1000-1 | after | 0.071654 | 0.000774 |
| functions-modules-0-0 | before | 0.025890 | 0.000086 |
| functions-modules-0-0 | after | 0.014269 | 0.000052 |
| functions-modules-0-1 | before | 0.025720 | 0.000237 |
| functions-modules-0-1 | after | 0.014489 | 0.000046 |
| functions-modules-1000-0 | before | 0.050190 | 0.000884 |
| functions-modules-1000-0 | after | 0.043771 | 0.000452 |
| functions-modules-1000-1 | before | 0.050219 | 0.000373 |
| functions-modules-1000-1 | after | 0.043963 | 0.000624 |
| existing-fib | before | 0.027058 | 0.000393 |
| existing-fib | after | 0.018523 | 0.000065 |
| existing-loop | before | 0.027116 | 0.000134 |
| existing-loop | after | 0.018710 | 0.000202 |
| existing-string | before | 0.027140 | 0.000122 |
| existing-string | after | 0.018558 | 0.000058 |
| higher-0-0 | before | 0.026064 | 0.000742 |
| higher-0-0 | after | 0.014577 | 0.000047 |
| higher-1-0 | before | 0.030382 | 0.001347 |
| higher-1-0 | after | 0.015816 | 0.000442 |
| classes-0 | before | 0.043496 | 0.000305 |
| classes-0 | after | 0.022318 | 0.000158 |
| higher-0-300 | before | 0.069188 | 0.000446 |
| higher-0-300 | after | 0.068181 | 0.000197 |
| higher-1-300 | before | 0.076788 | 0.000325 |
| higher-1-300 | after | 0.073909 | 0.000427 |
| classes-300 | before | 0.097365 | 0.000493 |
| classes-300 | after | 0.091768 | 0.000235 |
| depth-0-8 | before | 0.029640 | 0.001003 |
| depth-0-8 | after | 0.017363 | 0.000045 |
| depth-1-8 | before | 0.030424 | 0.000226 |
| depth-1-8 | after | 0.018371 | 0.000107 |
| f1-nofail-call | before | 0.028054 | 0.000141 |
| f1-nofail-call | after | 0.015290 | 0.000073 |
| f1-join-effects | before | 0.027861 | 0.000089 |
| f1-join-effects | after | 0.014556 | 0.000072 |
| control-16.3 | before | 0.025886 | 0.000168 |
| control-16.3 | after | 0.014179 | 0.000062 |
| interval-bind-64 | before | 0.026308 | 0.000225 |
| interval-bind-64 | after | 0.015152 | 0.000068 |
| interval-bind-256 | before | 0.027859 | 0.000140 |
| interval-bind-256 | after | 0.016722 | 0.000067 |
| interval-add-64 | before | 0.026282 | 0.000090 |
| interval-add-64 | after | 0.015212 | 0.000062 |
| interval-add-256 | before | 0.029600 | 0.000101 |
| interval-add-256 | after | 0.019651 | 0.000094 |
| interval-flow-64 | before | 0.028471 | 0.000147 |
| interval-flow-64 | after | 0.018616 | 0.000072 |
| interval-flow-256 | before | 0.036268 | 0.000125 |
| interval-flow-256 | after | 0.032111 | 0.000170 |
| interval-range-0 | before | 0.046155 | 0.000217 |
| interval-range-0 | after | 0.023790 | 0.000080 |
| interval-range-64 | before | 0.058297 | 0.000317 |
| interval-range-64 | after | 0.054860 | 0.000290 |
| interval-range-256 | before | 0.095169 | 0.000385 |
| interval-range-256 | after | 0.149230 | 0.000826 |
| interval-http-0 | before | 0.047721 | 0.000190 |
| interval-http-0 | after | 0.024333 | 0.000076 |
| interval-http-64 | before | 0.056527 | 0.000291 |
| interval-http-64 | after | 0.035778 | 0.000065 |
| interval-http-256 | before | 0.079050 | 0.000266 |
| interval-http-256 | after | 0.066894 | 0.000216 |
| interval-width-Integer8-64 | before | 0.027984 | 0.001767 |
| interval-width-Integer8-64 | after | 0.018720 | 0.000162 |
| interval-width-Integer8-256 | before | 0.036276 | 0.000932 |
| interval-width-Integer8-256 | after | 0.032482 | 0.000143 |
| interval-width-Integer16-64 | before | 0.028042 | 0.000074 |
| interval-width-Integer16-64 | after | 0.018678 | 0.000065 |
| interval-width-Integer16-256 | before | 0.036141 | 0.000133 |
| interval-width-Integer16-256 | after | 0.032540 | 0.000228 |
| interval-width-Integer32-64 | before | 0.028083 | 0.001886 |
| interval-width-Integer32-64 | after | 0.018693 | 0.000496 |
| interval-width-Integer32-256 | before | 0.036084 | 0.000131 |
| interval-width-Integer32-256 | after | 0.032504 | 0.000113 |
| interval-width-Integer64-64 | before | 0.028154 | 0.000150 |
| interval-width-Integer64-64 | after | 0.018729 | 0.000117 |
| interval-width-Integer64-256 | before | 0.035974 | 0.000114 |
| interval-width-Integer64-256 | after | 0.032372 | 0.000293 |
| interval-width-UnsignedInteger16-64 | before | 0.028152 | 0.000160 |
| interval-width-UnsignedInteger16-64 | after | 0.018405 | 0.000077 |
| interval-width-UnsignedInteger16-256 | before | 0.035188 | 0.000159 |
| interval-width-UnsignedInteger16-256 | after | 0.032130 | 0.000216 |
| interval-width-UnsignedInteger32-64 | before | 0.027990 | 0.000047 |
| interval-width-UnsignedInteger32-64 | after | 0.018400 | 0.000145 |
| interval-width-UnsignedInteger32-256 | before | 0.035179 | 0.000228 |
| interval-width-UnsignedInteger32-256 | after | 0.032082 | 0.000291 |
| interval-width-UnsignedInteger64-64 | before | 0.028092 | 0.000141 |
| interval-width-UnsignedInteger64-64 | after | 0.018456 | 0.000065 |
| interval-width-UnsignedInteger64-256 | before | 0.035173 | 0.000170 |
| interval-width-UnsignedInteger64-256 | after | 0.031956 | 0.000101 |
| property-seven-24-20-1000-all-ok | before | 0.102459 | 0.000628 |
| property-seven-24-20-1000-all-ok | after | 0.059604 | 0.000199 |
| property-seven-24-20-1000-always-error | before | 0.098171 | 0.000992 |
| property-seven-24-20-1000-always-error | after | 0.055533 | 0.000183 |
| property-distinct-24-20-1000-all-ok | before | 0.099498 | 0.000169 |
| property-distinct-24-20-1000-all-ok | after | 0.056839 | 0.000125 |
| property-distinct-24-20-1000-always-error | before | 0.098061 | 0.000461 |
| property-distinct-24-20-1000-always-error | after | 0.055380 | 0.000325 |
| property-zero-24-20-1000-all-ok | before | 0.100939 | 0.001436 |
| property-zero-24-20-1000-all-ok | after | 0.058863 | 0.002454 |
| property-zero-24-20-1000-always-error | before | 0.098582 | 0.001134 |
| property-zero-24-20-1000-always-error | after | 0.055628 | 0.000303 |
| property-max-24-20-1000-all-ok | before | 0.102240 | 0.000588 |
| property-max-24-20-1000-all-ok | after | 0.059300 | 0.000396 |
| property-max-24-20-1000-always-error | before | 0.098221 | 0.000685 |
| property-max-24-20-1000-always-error | after | 0.055341 | 0.000203 |
| order-string-candidates | before | 0.097409 | 0.000808 |
| order-string-candidates | after | 0.049598 | 0.000378 |
| order-string-all-ok | before | 0.099536 | 0.000440 |
| order-string-all-ok | after | 0.056139 | 0.000309 |
| order-string-always-error | before | 0.097073 | 0.000311 |
| order-string-always-error | after | 0.054449 | 0.000241 |
| order-map-candidates | before | 0.098451 | 0.000167 |
| order-map-candidates | after | 0.051158 | 0.000185 |
| order-map-all-ok | before | 0.099344 | 0.000682 |
| order-map-all-ok | after | 0.057525 | 0.000133 |
| order-map-always-error | before | 0.098702 | 0.000211 |
| order-map-always-error | after | 0.057081 | 0.000298 |
| order-record-candidates | before | 0.100216 | 0.000545 |
| order-record-candidates | after | 0.044865 | 0.000143 |
| order-record-all-ok | before | 0.100341 | 0.000645 |
| order-record-all-ok | after | 0.049521 | 0.000334 |
| order-record-always-error | before | 0.099603 | 0.000671 |
| order-record-always-error | after | 0.049240 | 0.000255 |
| build-string-builder-8-0 | before | 0.033971 | 0.001652 |
| build-string-builder-8-0 | after | 0.017829 | 0.000747 |
| build-string-builder-all-8-0 | before | 0.033812 | 0.000247 |
| build-string-builder-all-8-0 | after | 0.017806 | 0.000178 |
| build-string-concatenate-8-0 | before | 0.033547 | 0.000142 |
| build-string-concatenate-8-0 | after | 0.017440 | 0.000122 |
| build-string-join-8-0 | before | 0.033324 | 0.000098 |
| build-string-join-8-0 | after | 0.017301 | 0.000350 |
| build-list-builder-8-0 | before | 0.034278 | 0.001404 |
| build-list-builder-8-0 | after | 0.018152 | 0.000169 |
| build-list-builder-all-8-0 | before | 0.034286 | 0.000208 |
| build-list-builder-all-8-0 | after | 0.017982 | 0.000041 |
| build-list-concatenate-8-0 | before | 0.034287 | 0.000163 |
| build-list-concatenate-8-0 | after | 0.019323 | 0.000183 |
| build-list-fold-8-0 | before | 0.034129 | 0.001079 |
| build-list-fold-8-0 | after | 0.019157 | 0.000217 |
| build-bytes-builder-8-0 | before | 0.034064 | 0.000200 |
| build-bytes-builder-8-0 | after | 0.018178 | 0.000090 |
| build-bytes-builder-all-8-0 | before | 0.034543 | 0.000129 |
| build-bytes-builder-all-8-0 | after | 0.018712 | 0.000056 |
| build-bytes-concatenate-8-0 | before | 0.034703 | 0.000370 |
| build-bytes-concatenate-8-0 | after | 0.019181 | 0.000101 |
| patterns-integer-100 | before | 0.028894 | 0.000131 |
| patterns-integer-100 | after | 0.017535 | 0.000068 |
| codegen-let-100 | before | 0.036795 | 0.000145 |
| codegen-let-100 | after | 0.021174 | 0.000109 |
| bridge-shared-8 | before | 0.001909 | 0.000041 |
| bridge-shared-8 | after | 0.001945 | 0.000085 |
| external-tests-normal-1 | before | 0.039184 | 0.000197 |
| external-tests-normal-1 | after | 0.022925 | 0.000081 |
| runtime-fib-short | before | 0.039192 | 0.000176 |
| runtime-fib-short | after | 0.026216 | 0.000167 |
| runtime-loop-short | before | 0.055424 | 0.000140 |
| runtime-loop-short | after | 0.041339 | 0.000283 |
| runtime-list-short | before | 0.070531 | 0.000539 |
| runtime-list-short | after | 0.059660 | 0.000349 |
| runtime-tree-short | before | 0.040194 | 0.000156 |
| runtime-tree-short | after | 0.027433 | 0.000141 |
| runtime-eval-short | before | 0.049689 | 0.000411 |
| runtime-eval-short | after | 0.036420 | 0.000175 |
| runtime-string-short | before | 0.036889 | 0.000268 |
| runtime-string-short | after | 0.024207 | 0.000738 |
| runtime-println-short | before | 0.036842 | 0.000168 |
| runtime-println-short | after | 0.024020 | 0.000106 |
| runtime-lines-short | before | 0.040280 | 0.000101 |
| runtime-lines-short | after | 0.022538 | 0.000116 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 4.2043e-05 | 7.352e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 6.17e-06 | 2.09e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 4.8405e-05 | 6.883e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 4.7411e-05 | 2.685e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 6.241e-06 | 3.28e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 5.3693e-05 | 1.959e-06 |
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
    "before": "80e8127a4f7edff946529153b2002666cc35edc1",
    "after": "402196448c447c2a952fa4c4cf8ba919f45cec18"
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
| functions-main-0-0 | 達成 | -0.011639869073405862 | 0.00259050359018147 |
| functions-main-0-1 | 達成 | -0.011124408105388284 | 0.0025659572100266816 |
| functions-main-64-0 | 達成 | -0.011797298211604357 | 0.002763367001898587 |
| functions-main-256-0 | 達成 | -0.010753956157714128 | 0.003190197702497244 |
| functions-main-1000-0 | 達成 | -0.009020853089168668 | 0.00518046219367534 |
| functions-main-1000-1 | 達成 | -0.009391644969582558 | 0.005210309103131295 |
| functions-args-0-0 | 達成 | -0.010781136807054281 | 0.0026016389951109887 |
| functions-args-0-1 | 達成 | -0.011148618999868631 | 0.0025616249069571498 |
| functions-args-1000-0 | 達成 | -0.004269351018592715 | 0.007591243507340551 |
| functions-args-1000-1 | 達成 | -0.0038397121243178844 | 0.007549373200163245 |
| functions-modules-0-0 | 達成 | -0.011620784178376198 | 0.0025890177115797997 |
| functions-modules-0-1 | 達成 | -0.0112307732924819 | 0.00257199842017144 |
| functions-modules-1000-0 | 達成 | -0.00641915388405323 | 0.005018970603123308 |
| functions-modules-1000-1 | 達成 | -0.006256458116695285 | 0.005021944898180664 |
| existing-fib | 達成 | -0.008534397929906845 | 0.002705778600648046 |
| existing-loop | 達成 | -0.008406133856624365 | 0.002711609401740134 |
| existing-string | 達成 | -0.008581265108659863 | 0.00271396990865469 |
| higher-0-0 | 達成 | -0.011487089097499847 | 0.0026064486941322685 |
| higher-1-0 | 達成 | -0.01456541195511818 | 0.003038180386647582 |
| classes-0 | 達成 | -0.02117811399511993 | 0.004349630512297154 |
| higher-0-300 | 達成 | -0.0010066700633615255 | 0.006918770703487099 |
| higher-1-300 | 達成 | -0.0028786812908947468 | 0.007678786618635059 |
| classes-300 | 達成 | -0.005596939940005541 | 0.009736452787183226 |
| depth-0-8 | 達成 | -0.012277032947167754 | 0.00296395649202168 |
| depth-1-8 | 達成 | -0.012053267797455192 | 0.0030423850985243917 |
| f1-nofail-call | 達成 | -0.012763693928718567 | 0.002805361384525895 |
| f1-join-effects | 達成 | -0.013304245192557573 | 0.0027860676171258094 |
| control-16.3 | 達成 | -0.011707718018442392 | 0.002588628698140383 |
| interval-bind-64 | 達成 | -0.011155904969200492 | 0.0026308363070711494 |
| interval-bind-256 | 達成 | -0.011137006105855107 | 0.0027859146008268 |
| interval-add-64 | 達成 | -0.011069207917898893 | 0.002628168696537614 |
| interval-add-256 | 達成 | -0.00994861894287169 | 0.002959994599223137 |
| interval-flow-64 | 達成 | -0.009854928823187947 | 0.0028470780001953245 |
| interval-flow-256 | 達成 | -0.004156656097620726 | 0.0036268017953261737 |
| interval-range-0 | 達成 | -0.022365261800587177 | 0.0046155026881024245 |
| interval-range-64 | 達成 | -0.003437359118834138 | 0.005829716310836375 |
| interval-range-256 | 退行の疑い | 0.05406044493429363 | 0.009516913304105402 |
| interval-http-0 | 達成 | -0.023388528963550925 | 0.0047721497016027575 |
| interval-http-64 | 達成 | -0.02074924111366272 | 0.0056526869069784885 |
| interval-http-256 | 達成 | -0.01215535611845553 | 0.007904964708723127 |
| interval-width-Integer8-64 | 達成 | -0.009264140855520964 | 0.0027984383050352335 |
| interval-width-Integer8-256 | 達成 | -0.0037933639250695705 | 0.0036275831982493403 |
| interval-width-Integer16-64 | 達成 | -0.009364709025248885 | 0.0028042281046509743 |
| interval-width-Integer16-256 | 達成 | -0.003600318217650056 | 0.0036140754120424392 |
| interval-width-Integer32-64 | 達成 | -0.009389685932546854 | 0.0028082974953576923 |
| interval-width-Integer32-256 | 達成 | -0.003580485936254263 | 0.0036084030056372286 |
| interval-width-Integer64-64 | 達成 | -0.009425268741324544 | 0.0028153813909739256 |
| interval-width-Integer64-256 | 達成 | -0.0036027110181748867 | 0.00359744590241462 |
| interval-width-UnsignedInteger16-64 | 達成 | -0.009747056057676673 | 0.0028151840902864936 |
| interval-width-UnsignedInteger16-256 | 達成 | -0.0030576069839298725 | 0.003518771287053824 |
| interval-width-UnsignedInteger32-64 | 達成 | -0.009589581051841378 | 0.0027989884139969948 |
| interval-width-UnsignedInteger32-256 | 達成 | -0.0030966310296207666 | 0.003517894097603858 |
| interval-width-UnsignedInteger64-64 | 達成 | -0.009635797934606671 | 0.002809212193824351 |
| interval-width-UnsignedInteger64-256 | 達成 | -0.003217127174139023 | 0.0035173044074326754 |
| property-seven-24-20-1000-all-ok | 達成 | -0.04285426321439445 | 0.010245857015252114 |
| property-seven-24-20-1000-always-error | 達成 | -0.042637960985302925 | 0.009817127091810108 |
| property-distinct-24-20-1000-all-ok | 達成 | -0.04265829105861485 | 0.009949765307828784 |
| property-distinct-24-20-1000-always-error | 達成 | -0.042680623941123486 | 0.009806077601388097 |
| property-zero-24-20-1000-all-ok | 達成 | -0.04207618487998843 | 0.010093906591646374 |
| property-zero-24-20-1000-always-error | 達成 | -0.04295318084768951 | 0.00985816780012101 |
| property-max-24-20-1000-all-ok | 達成 | -0.04293941496871412 | 0.010223956499248744 |
| property-max-24-20-1000-always-error | 達成 | -0.04287965106777847 | 0.009822076908312738 |
| order-string-candidates | 達成 | -0.047810448333621025 | 0.009740856615826488 |
| order-string-all-ok | 達成 | -0.04339756118133664 | 0.009953643009066582 |
| order-string-always-error | 達成 | -0.042624539928510785 | 0.00970733289141208 |
| order-map-candidates | 達成 | -0.04729325999505818 | 0.009845134289935232 |
| order-map-all-ok | 達成 | -0.041818850906565785 | 0.009934416902251542 |
| order-map-always-error | 達成 | -0.04162199189886451 | 0.009870249289087953 |
| order-record-candidates | 達成 | -0.055350549053400755 | 0.010021591209806502 |
| order-record-all-ok | 達成 | -0.05082043330185115 | 0.010034118313342333 |
| order-record-always-error | 達成 | -0.050363255897536874 | 0.009960283688269556 |
| build-string-builder-8-0 | 達成 | -0.01614153292030096 | 0.0033970664022490386 |
| build-string-builder-all-8-0 | 達成 | -0.01600568206049502 | 0.003381152404472232 |
| build-string-concatenate-8-0 | 達成 | -0.01610736595466733 | 0.003354702983051539 |
| build-string-join-8-0 | 達成 | -0.016022302908822894 | 0.0033323779003694657 |
| build-list-builder-8-0 | 達成 | -0.01612543291412294 | 0.003427765495143831 |
| build-list-builder-all-8-0 | 達成 | -0.016303532058373094 | 0.0034285580972209574 |
| build-list-concatenate-8-0 | 達成 | -0.014964327914640307 | 0.003428697283379734 |
| build-list-fold-8-0 | 達成 | -0.014972425065934658 | 0.003412901004776359 |
| build-bytes-builder-8-0 | 達成 | -0.015885270899161696 | 0.0034063600935041907 |
| build-bytes-builder-all-8-0 | 達成 | -0.015831224154680967 | 0.0034543431131169203 |
| build-bytes-concatenate-8-0 | 達成 | -0.015522560104727745 | 0.0034703291952610017 |
| runtime-fib-short | 達成 | -0.012976047117263079 | 0.00391920970287174 |
| runtime-loop-short | 達成 | -0.01408463274128735 | 0.005542395985685289 |
| runtime-list-short | 達成 | -0.010871652979403734 | 0.007053135102614761 |
| runtime-tree-short | 達成 | -0.012761557009071112 | 0.004019425995647907 |
| runtime-eval-short | 達成 | -0.013268971117213368 | 0.004968885099515319 |
| runtime-string-short | 達成 | -0.012681239750236273 | 0.00368885169737041 |
| runtime-println-short | 達成 | -0.012821049895137548 | 0.003684154595248401 |
| runtime-lines-short | 達成 | -0.017742555821314454 | 0.0040280289947986605 |
| patterns-integer-100 | 達成 | -0.011358855990692973 | 0.0028893833048641683 |
| codegen-let-100 | 達成 | -0.015621101018041372 | 0.0036794875049963593 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 達成 | -0.01625949307344854 | 0.00391843318939209 |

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
    "verify": 2.749891082989052,
    "cli": 9.16313013387844,
    "warmup": 1.1467345459386706,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 6.501274629961699,
    "cli": 20.867723094765097,
    "warmup": 2.683464425150305,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 2.6160297689493746,
    "cli": 17.32615810050629,
    "warmup": 2.6190333163831383,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.5763077768497169,
    "cli": 5.647646039258689,
    "warmup": 0.5810596293304116,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.17604607599787414,
    "cli": 0.432218044064939,
    "warmup": 0.0464025039691478,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.057653288124129176,
    "cli": 0.5383613009471446,
    "warmup": 0.05794149707071483,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.0038766961079090834,
    "cli": 0.26850538910366595,
    "warmup": 0.0038409868720918894,
    "probe_warmup": 0.0036425741855055094,
    "rss": 0,
    "stages": 0.018397803185507655,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.0619952529668808,
    "cli": 0.5608200640417635,
    "warmup": 0.061724935192614794,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.3107400229200721
  },
  "runtime": {
    "verify": 0.6374923239927739,
    "cli": 5.152147207176313,
    "warmup": 0.6349471006542444,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
