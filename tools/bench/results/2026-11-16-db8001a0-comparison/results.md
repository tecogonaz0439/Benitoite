# 版どうしの性能比較

候補: `db8001a09edbbb31287f74af29a8aa3ae149af9b`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.016232 | 0.000386 |
| functions-main-0-0 | after | 0.015897 | 0.000275 |
| functions-main-0-1 | before | 0.015904 | 0.000390 |
| functions-main-0-1 | after | 0.015575 | 0.000872 |
| functions-main-64-0 | before | 0.016742 | 0.000462 |
| functions-main-64-0 | after | 0.016624 | 0.000180 |
| functions-main-256-0 | before | 0.017648 | 0.000181 |
| functions-main-256-0 | after | 0.017810 | 0.000403 |
| functions-main-1000-0 | before | 0.024646 | 0.000256 |
| functions-main-1000-0 | after | 0.024562 | 0.000494 |
| functions-main-1000-1 | before | 0.025166 | 0.000364 |
| functions-main-1000-1 | after | 0.024565 | 0.000421 |
| functions-args-0-0 | before | 0.015900 | 0.000418 |
| functions-args-0-0 | after | 0.015680 | 0.000263 |
| functions-args-0-1 | before | 0.015951 | 0.000170 |
| functions-args-0-1 | after | 0.016025 | 0.000595 |
| functions-args-1000-0 | before | 0.033348 | 0.000484 |
| functions-args-1000-0 | after | 0.032972 | 0.000499 |
| functions-args-1000-1 | before | 0.033764 | 0.001038 |
| functions-args-1000-1 | after | 0.032477 | 0.000614 |
| functions-modules-0-0 | before | 0.015683 | 0.000334 |
| functions-modules-0-0 | after | 0.015530 | 0.000309 |
| functions-modules-0-1 | before | 0.015954 | 0.000371 |
| functions-modules-0-1 | after | 0.015688 | 0.000728 |
| functions-modules-1000-0 | before | 0.025377 | 0.000363 |
| functions-modules-1000-0 | after | 0.024927 | 0.000979 |
| functions-modules-1000-1 | before | 0.025511 | 0.000341 |
| functions-modules-1000-1 | after | 0.024926 | 0.000839 |
| existing-fib | before | 0.017030 | 0.000578 |
| existing-fib | after | 0.016815 | 0.000452 |
| existing-loop | before | 0.016261 | 0.000501 |
| existing-loop | after | 0.016399 | 0.000217 |
| existing-string | before | 0.016872 | 0.000508 |
| existing-string | after | 0.017158 | 0.000632 |
| higher-0-0 | before | 0.015794 | 0.000736 |
| higher-0-0 | after | 0.015757 | 0.000724 |
| higher-1-0 | before | 0.016817 | 0.000253 |
| higher-1-0 | after | 0.016388 | 0.000334 |
| classes-0 | before | 0.022437 | 0.000267 |
| classes-0 | after | 0.022881 | 0.000348 |
| higher-0-300 | before | 0.035299 | 0.000725 |
| higher-0-300 | after | 0.037567 | 0.000276 |
| higher-1-300 | before | 0.039053 | 0.004271 |
| higher-1-300 | after | 0.041846 | 0.001220 |
| classes-300 | before | 0.046605 | 0.000504 |
| classes-300 | after | 0.049429 | 0.000276 |
| depth-0-8 | before | 0.017373 | 0.000347 |
| depth-0-8 | after | 0.017569 | 0.000509 |
| depth-1-8 | before | 0.017387 | 0.000244 |
| depth-1-8 | after | 0.017203 | 0.000587 |
| f1-nofail-call | before | 0.017574 | 0.000898 |
| f1-nofail-call | after | 0.017552 | 0.000658 |
| f1-join-effects | before | 0.016912 | 0.000276 |
| f1-join-effects | after | 0.016828 | 0.000255 |
| control-16.3 | before | 0.015550 | 0.000262 |
| control-16.3 | after | 0.015523 | 0.000096 |
| interval-bind-64 | before | 0.016063 | 0.000481 |
| interval-bind-64 | after | 0.015869 | 0.000535 |
| interval-bind-256 | before | 0.016211 | 0.000395 |
| interval-bind-256 | after | 0.016168 | 0.000299 |
| interval-add-64 | before | 0.015908 | 0.000138 |
| interval-add-64 | after | 0.016130 | 0.000168 |
| interval-add-256 | before | 0.017880 | 0.000404 |
| interval-add-256 | after | 0.017663 | 0.000359 |
| interval-flow-64 | before | 0.016796 | 0.000271 |
| interval-flow-64 | after | 0.016744 | 0.000335 |
| interval-flow-256 | before | 0.020935 | 0.000470 |
| interval-flow-256 | after | 0.020982 | 0.000312 |
| interval-range-0 | before | 0.023808 | 0.000392 |
| interval-range-0 | after | 0.023837 | 0.000417 |
| interval-range-64 | before | 0.029674 | 0.000923 |
| interval-range-64 | after | 0.030975 | 0.001300 |
| interval-range-256 | before | 0.045217 | 0.000462 |
| interval-range-256 | after | 0.051700 | 0.000526 |
| interval-http-0 | before | 0.024514 | 0.000335 |
| interval-http-0 | after | 0.024192 | 0.000251 |
| interval-http-64 | before | 0.028212 | 0.000561 |
| interval-http-64 | after | 0.030295 | 0.000291 |
| interval-http-256 | before | 0.038247 | 0.001119 |
| interval-http-256 | after | 0.045833 | 0.000775 |
| interval-width-Integer8-64 | before | 0.017320 | 0.000193 |
| interval-width-Integer8-64 | after | 0.017167 | 0.000382 |
| interval-width-Integer8-256 | before | 0.021298 | 0.000279 |
| interval-width-Integer8-256 | after | 0.021922 | 0.000580 |
| interval-width-Integer16-64 | before | 0.016883 | 0.000281 |
| interval-width-Integer16-64 | after | 0.017042 | 0.000393 |
| interval-width-Integer16-256 | before | 0.021339 | 0.000256 |
| interval-width-Integer16-256 | after | 0.021684 | 0.000435 |
| interval-width-Integer32-64 | before | 0.016603 | 0.000349 |
| interval-width-Integer32-64 | after | 0.016610 | 0.000534 |
| interval-width-Integer32-256 | before | 0.021175 | 0.000253 |
| interval-width-Integer32-256 | after | 0.021700 | 0.000669 |
| interval-width-Integer64-64 | before | 0.017015 | 0.000251 |
| interval-width-Integer64-64 | after | 0.016956 | 0.000584 |
| interval-width-Integer64-256 | before | 0.021462 | 0.000172 |
| interval-width-Integer64-256 | after | 0.022085 | 0.000315 |
| interval-width-UnsignedInteger16-64 | before | 0.016816 | 0.000372 |
| interval-width-UnsignedInteger16-64 | after | 0.016618 | 0.000603 |
| interval-width-UnsignedInteger16-256 | before | 0.021196 | 0.000260 |
| interval-width-UnsignedInteger16-256 | after | 0.021670 | 0.000465 |
| interval-width-UnsignedInteger32-64 | before | 0.016747 | 0.000366 |
| interval-width-UnsignedInteger32-64 | after | 0.017028 | 0.000265 |
| interval-width-UnsignedInteger32-256 | before | 0.020741 | 0.000229 |
| interval-width-UnsignedInteger32-256 | after | 0.021299 | 0.000215 |
| interval-width-UnsignedInteger64-64 | before | 0.016600 | 0.000655 |
| interval-width-UnsignedInteger64-64 | after | 0.016671 | 0.000438 |
| interval-width-UnsignedInteger64-256 | before | 0.020403 | 0.000392 |
| interval-width-UnsignedInteger64-256 | after | 0.021187 | 0.000572 |
| property-seven-24-20-1000-all-ok | before | 0.046812 | 0.000795 |
| property-seven-24-20-1000-all-ok | after | 0.047026 | 0.000378 |
| property-seven-24-20-1000-always-error | before | 0.045296 | 0.000390 |
| property-seven-24-20-1000-always-error | after | 0.045684 | 0.000551 |
| property-distinct-24-20-1000-all-ok | before | 0.045454 | 0.001307 |
| property-distinct-24-20-1000-all-ok | after | 0.046056 | 0.000360 |
| property-distinct-24-20-1000-always-error | before | 0.044766 | 0.000917 |
| property-distinct-24-20-1000-always-error | after | 0.044892 | 0.001026 |
| property-zero-24-20-1000-all-ok | before | 0.045835 | 0.000444 |
| property-zero-24-20-1000-all-ok | after | 0.046302 | 0.000733 |
| property-zero-24-20-1000-always-error | before | 0.044376 | 0.000632 |
| property-zero-24-20-1000-always-error | after | 0.044562 | 0.000297 |
| property-max-24-20-1000-all-ok | before | 0.045607 | 0.000393 |
| property-max-24-20-1000-all-ok | after | 0.046095 | 0.000589 |
| property-max-24-20-1000-always-error | before | 0.043566 | 0.001057 |
| property-max-24-20-1000-always-error | after | 0.043918 | 0.000746 |
| order-string-candidates | before | 0.044244 | 0.000697 |
| order-string-candidates | after | 0.043908 | 0.000301 |
| order-string-all-ok | before | 0.044910 | 0.001065 |
| order-string-all-ok | after | 0.045099 | 0.000168 |
| order-string-always-error | before | 0.044034 | 0.000590 |
| order-string-always-error | after | 0.044107 | 0.000605 |
| order-map-candidates | before | 0.044268 | 0.000466 |
| order-map-candidates | after | 0.044333 | 0.000427 |
| order-map-all-ok | before | 0.044377 | 0.001382 |
| order-map-all-ok | after | 0.044857 | 0.000534 |
| order-map-always-error | before | 0.044432 | 0.000308 |
| order-map-always-error | after | 0.044969 | 0.000701 |
| order-record-candidates | before | 0.045125 | 0.000364 |
| order-record-candidates | after | 0.044953 | 0.000208 |
| order-record-all-ok | before | 0.045278 | 0.000592 |
| order-record-all-ok | after | 0.044914 | 0.000741 |
| order-record-always-error | before | 0.045609 | 0.001846 |
| order-record-always-error | after | 0.045452 | 0.000185 |
| build-string-builder-8-0 | before | 0.018479 | 0.000387 |
| build-string-builder-8-0 | after | 0.018508 | 0.000242 |
| build-string-builder-all-8-0 | before | 0.018721 | 0.000391 |
| build-string-builder-all-8-0 | after | 0.018554 | 0.000475 |
| build-string-concatenate-8-0 | before | 0.018542 | 0.000415 |
| build-string-concatenate-8-0 | after | 0.018178 | 0.000252 |
| build-string-join-8-0 | before | 0.018240 | 0.000322 |
| build-string-join-8-0 | after | 0.018404 | 0.000105 |
| build-list-builder-8-0 | before | 0.018445 | 0.000241 |
| build-list-builder-8-0 | after | 0.018500 | 0.000246 |
| build-list-builder-all-8-0 | before | 0.018722 | 0.000292 |
| build-list-builder-all-8-0 | after | 0.018541 | 0.000334 |
| build-list-concatenate-8-0 | before | 0.018945 | 0.001112 |
| build-list-concatenate-8-0 | after | 0.018809 | 0.000673 |
| build-list-fold-8-0 | before | 0.019484 | 0.000637 |
| build-list-fold-8-0 | after | 0.019013 | 0.000747 |
| build-bytes-builder-8-0 | before | 0.018569 | 0.000313 |
| build-bytes-builder-8-0 | after | 0.018501 | 0.000277 |
| build-bytes-builder-all-8-0 | before | 0.019210 | 0.000634 |
| build-bytes-builder-all-8-0 | after | 0.018939 | 0.000276 |
| build-bytes-concatenate-8-0 | before | 0.018943 | 0.000350 |
| build-bytes-concatenate-8-0 | after | 0.018844 | 0.000525 |
| patterns-integer-100 | before | 0.016531 | 0.000233 |
| patterns-integer-100 | after | 0.016363 | 0.000218 |
| codegen-let-100 | before | 0.019724 | 0.000052 |
| codegen-let-100 | after | 0.019698 | 0.000170 |
| bridge-shared-8 | before | 0.005428 | 0.000208 |
| bridge-shared-8 | after | 0.005592 | 0.000693 |
| external-tests-normal-1 | before | 0.020654 | 0.000266 |
| external-tests-normal-1 | after | 0.020612 | 0.000394 |
| runtime-fib-short | before | 0.020801 | 0.000391 |
| runtime-fib-short | after | 0.020923 | 0.000555 |
| runtime-loop-short | before | 0.026348 | 0.000708 |
| runtime-loop-short | after | 0.026322 | 0.000164 |
| runtime-list-short | before | 0.031936 | 0.000509 |
| runtime-list-short | after | 0.032232 | 0.000332 |
| runtime-tree-short | before | 0.021189 | 0.000338 |
| runtime-tree-short | after | 0.021478 | 0.000254 |
| runtime-eval-short | before | 0.024960 | 0.000382 |
| runtime-eval-short | after | 0.025848 | 0.000217 |
| runtime-string-short | before | 0.019357 | 0.000339 |
| runtime-string-short | after | 0.019930 | 0.000178 |
| runtime-println-short | before | 0.019990 | 0.000583 |
| runtime-println-short | after | 0.020138 | 0.000263 |
| runtime-lines-short | before | 0.020694 | 0.000321 |
| runtime-lines-short | after | 0.020891 | 0.000470 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 1.5666e-05 | 4.58e-07 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 3.791e-06 | 2.08e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 1.9333e-05 | 9.17e-07 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 1.6709e-05 | 1.25e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 4.042e-06 | 1.67e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 2.0709e-05 | 1.125e-06 |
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
    "after": "db8001a09edbbb31287f74af29a8aa3ae149af9b"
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
| functions-main-1000-0 | 判定不能 | None | 0.00246458329999939 |
| functions-main-1000-1 | 判定不能 | None | 0.002516604199999506 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.003334775000000434 |
| functions-args-1000-1 | 判定不能 | None | 0.0033763750000005647 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.0025377375000005032 |
| functions-modules-1000-1 | 判定不能 | None | 0.0025510667000006038 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.002243741700000612 |
| higher-0-300 | 達成 | 0.002268625000013458 | 0.0035298749999995494 |
| higher-1-300 | 判定不能 | None | 0.0039052999999995563 |
| classes-300 | 達成 | 0.0028237500000045657 | 0.004660537499999862 |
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
| interval-flow-256 | 判定不能 | None | 0.0020935250000007955 |
| interval-range-0 | 判定不能 | None | 0.0023807791999999497 |
| interval-range-64 | 判定不能 | None | 0.0029673666000007873 |
| interval-range-256 | 退行の疑い | 0.006483124999988377 | 0.004521700000000806 |
| interval-http-0 | 判定不能 | None | 0.0024513999999996373 |
| interval-http-64 | 達成 | 0.0020833330000016304 | 0.00282116249999973 |
| interval-http-256 | 退行の疑い | 0.007585875000003739 | 0.0038246749999999 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002129829199999733 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.0021339208000000554 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.0021174666999996816 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 達成 | 0.0006234579999784273 | 0.0021461874999999966 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002119570900001122 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 達成 | 0.000558041999966008 | 0.002074075000001585 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.0020403290999979617 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.00468123750000018 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.004529591700000424 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.004545366700000386 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.004476641699997686 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.004583541700000637 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.004437608300000307 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.004560704099998247 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.004356637500001171 |
| order-string-candidates | 判定不能 | None | 0.004424429200000191 |
| order-string-all-ok | 判定不能 | None | 0.00449102919999973 |
| order-string-always-error | 判定不能 | None | 0.00440341660000172 |
| order-map-candidates | 判定不能 | None | 0.0044268000000016626 |
| order-map-all-ok | 判定不能 | None | 0.004437729200000718 |
| order-map-always-error | 判定不能 | None | 0.004443233300000316 |
| order-record-candidates | 判定不能 | None | 0.004512529099997664 |
| order-record-all-ok | 判定不能 | None | 0.004527820900000279 |
| order-record-always-error | 判定不能 | None | 0.004560858399997869 |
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
| runtime-fib-short | 判定不能 | None | 0.0020800707999995894 |
| runtime-loop-short | 判定不能 | None | 0.0026347749999985127 |
| runtime-list-short | 判定不能 | None | 0.003193566699999906 |
| runtime-tree-short | 判定不能 | None | 0.002118912499997805 |
| runtime-eval-short | 達成 | 0.0008881239999993795 | 0.002496008400001415 |
| runtime-string-short | 達成 | 0.0005722500000331365 | 0.002 |
| runtime-println-short | 判定不能 | None | 0.002 |
| runtime-lines-short | 判定不能 | None | 0.0020693582999996353 |
| patterns-integer-100 | 判定不能 | None | 0.002 |
| codegen-let-100 | 判定不能 | None | 0.002 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 判定不能 | None | 0.002065437499999234 |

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
    "verify": 1.9544965840000117,
    "cli": 6.172581499000032,
    "warmup": 0.6940085390000235,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 3.5729867499999983,
    "cli": 14.187335247999954,
    "warmup": 1.6750040430000581,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 1.5834256659999966,
    "cli": 10.802084376000039,
    "warmup": 1.5304494570001737,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.43343037500000037,
    "cli": 4.066500249000029,
    "warmup": 0.4122758769999848,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.11541966600000819,
    "cli": 0.3151617080000051,
    "warmup": 0.033591707999988785,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.04209412499999132,
    "cli": 0.37799908299999174,
    "warmup": 0.03833820899998841,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.011828333000011071,
    "cli": 0.23029295800000682,
    "warmup": 0.010335832999999184,
    "probe_warmup": 0.009401584000016783,
    "rss": 0,
    "stages": 0.044852792999961366,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.049222333000003005,
    "cli": 0.38881549999999265,
    "warmup": 0.04104012399997714,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.20755245799995237
  },
  "runtime": {
    "verify": 0.3942032500000039,
    "cli": 3.317881916999994,
    "warmup": 0.3711849570000254,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
