# 版どうしの性能比較

候補: `5beeec48237a76ea28af6f566c295c8745fdfbb5`。quick=True。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.025926 | 0.000025 |
| functions-main-0-0 | after | 0.014214 | 0.000038 |
| functions-main-0-1 | before | 0.025660 | 0.000045 |
| functions-main-0-1 | after | 0.014638 | 0.000006 |
| functions-main-1-0 | before | 0.025645 | 0.000105 |
| functions-main-1-0 | after | 0.014577 | 0.000099 |
| functions-main-8-0 | before | 0.026014 | 0.000064 |
| functions-main-8-0 | after | 0.014799 | 0.000056 |
| functions-main-10-0 | before | 0.025936 | 0.000001 |
| functions-main-10-0 | after | 0.014789 | 0.000040 |
| functions-main-10-1 | before | 0.025963 | 0.000000 |
| functions-main-10-1 | after | 0.014886 | 0.000019 |
| functions-main-32-0 | before | 0.026581 | 0.000128 |
| functions-main-32-0 | after | 0.015175 | 0.000093 |
| functions-main-100-0 | before | 0.028458 | 0.000043 |
| functions-main-100-0 | after | 0.016860 | 0.000003 |
| functions-main-100-1 | before | 0.028317 | 0.000030 |
| functions-main-100-1 | after | 0.016803 | 0.000013 |
| functions-args-0-0 | before | 0.025936 | 0.000095 |
| functions-args-0-0 | after | 0.014231 | 0.000032 |
| functions-args-0-1 | before | 0.025756 | 0.000075 |
| functions-args-0-1 | after | 0.014568 | 0.000044 |
| functions-args-10-0 | before | 0.026150 | 0.000035 |
| functions-args-10-0 | after | 0.015202 | 0.000012 |
| functions-args-10-1 | before | 0.025976 | 0.000060 |
| functions-args-10-1 | after | 0.015138 | 0.000087 |
| functions-args-100-0 | before | 0.030486 | 0.000097 |
| functions-args-100-0 | after | 0.019550 | 0.000046 |
| functions-args-100-1 | before | 0.030275 | 0.000154 |
| functions-args-100-1 | after | 0.019592 | 0.000096 |
| functions-modules-0-0 | before | 0.025884 | 0.000114 |
| functions-modules-0-0 | after | 0.014137 | 0.000005 |
| functions-modules-0-1 | before | 0.025658 | 0.000088 |
| functions-modules-0-1 | after | 0.014566 | 0.000129 |
| functions-modules-10-0 | before | 0.026055 | 0.000091 |
| functions-modules-10-0 | after | 0.015054 | 0.000038 |
| functions-modules-10-1 | before | 0.025993 | 0.000019 |
| functions-modules-10-1 | after | 0.015096 | 0.000086 |
| functions-modules-100-0 | before | 0.027699 | 0.000020 |
| functions-modules-100-0 | after | 0.017252 | 0.000012 |
| functions-modules-100-1 | before | 0.027580 | 0.000027 |
| functions-modules-100-1 | after | 0.017421 | 0.000040 |
| existing-fib | before | 0.027250 | 0.000175 |
| existing-fib | after | 0.018505 | 0.000036 |
| existing-loop | before | 0.027141 | 0.000125 |
| existing-loop | after | 0.018531 | 0.000005 |
| existing-string | before | 0.027374 | 0.000113 |
| existing-string | after | 0.018801 | 0.000008 |
| higher-0-0 | before | 0.026483 | 0.000124 |
| higher-0-0 | after | 0.014589 | 0.000054 |
| higher-1-0 | before | 0.029454 | 0.001109 |
| higher-1-0 | after | 0.014693 | 0.000035 |
| classes-0 | before | 0.043749 | 0.000304 |
| classes-0 | after | 0.022433 | 0.000120 |
| higher-0-32 | before | 0.030314 | 0.000011 |
| higher-0-32 | after | 0.020201 | 0.000033 |
| higher-1-32 | before | 0.032989 | 0.000013 |
| higher-1-32 | after | 0.020825 | 0.000045 |
| classes-32 | before | 0.049310 | 0.000315 |
| classes-32 | after | 0.031013 | 0.000028 |
| depth-0-2 | before | 0.030826 | 0.000036 |
| depth-0-2 | after | 0.017762 | 0.000004 |
| depth-1-2 | before | 0.028791 | 0.000002 |
| depth-1-2 | after | 0.016912 | 0.000102 |
| f1-nofail-call | before | 0.028077 | 0.000194 |
| f1-nofail-call | after | 0.015319 | 0.000016 |
| f1-join-effects | before | 0.027784 | 0.000042 |
| f1-join-effects | after | 0.014600 | 0.000033 |
| control-16.3 | before | 0.026946 | 0.000977 |
| control-16.3 | after | 0.015039 | 0.000394 |
| interval-bind-1 | before | 0.025944 | 0.000129 |
| interval-bind-1 | after | 0.014307 | 0.000046 |
| interval-bind-8 | before | 0.025680 | 0.000063 |
| interval-bind-8 | after | 0.014420 | 0.000058 |
| interval-bind-32 | before | 0.027119 | 0.000956 |
| interval-bind-32 | after | 0.014952 | 0.000029 |
| interval-add-1 | before | 0.025569 | 0.000078 |
| interval-add-1 | after | 0.014330 | 0.000026 |
| interval-add-8 | before | 0.025837 | 0.000065 |
| interval-add-8 | after | 0.014765 | 0.000056 |
| interval-add-32 | before | 0.026102 | 0.000007 |
| interval-add-32 | after | 0.014779 | 0.000080 |
| interval-flow-1 | before | 0.025620 | 0.000009 |
| interval-flow-1 | after | 0.014678 | 0.000033 |
| interval-flow-8 | before | 0.026050 | 0.000085 |
| interval-flow-8 | after | 0.014852 | 0.000023 |
| interval-flow-32 | before | 0.026937 | 0.000082 |
| interval-flow-32 | after | 0.016622 | 0.000124 |
| interval-range-0 | before | 0.046201 | 0.000090 |
| interval-range-0 | after | 0.023894 | 0.000051 |
| interval-range-1 | before | 0.046424 | 0.000031 |
| interval-range-1 | after | 0.026080 | 0.000013 |
| interval-range-8 | before | 0.047449 | 0.000194 |
| interval-range-8 | after | 0.029295 | 0.000021 |
| interval-range-32 | before | 0.051854 | 0.000059 |
| interval-range-32 | after | 0.039761 | 0.000028 |
| interval-http-0 | before | 0.047721 | 0.000068 |
| interval-http-0 | after | 0.024286 | 0.000054 |
| interval-http-1 | before | 0.047750 | 0.000154 |
| interval-http-1 | after | 0.024767 | 0.000034 |
| interval-http-8 | before | 0.049726 | 0.000518 |
| interval-http-8 | after | 0.025723 | 0.000067 |
| interval-http-32 | before | 0.052320 | 0.000074 |
| interval-http-32 | after | 0.029389 | 0.000016 |
| interval-width-Integer8-1 | before | 0.025684 | 0.000145 |
| interval-width-Integer8-1 | after | 0.014386 | 0.000004 |
| interval-width-Integer8-8 | before | 0.025959 | 0.000046 |
| interval-width-Integer8-8 | after | 0.015146 | 0.000131 |
| interval-width-Integer8-32 | before | 0.027158 | 0.000031 |
| interval-width-Integer8-32 | after | 0.016586 | 0.000077 |
| interval-width-Integer16-1 | before | 0.025751 | 0.000114 |
| interval-width-Integer16-1 | after | 0.014410 | 0.000019 |
| interval-width-Integer16-8 | before | 0.025957 | 0.000018 |
| interval-width-Integer16-8 | after | 0.015073 | 0.000046 |
| interval-width-Integer16-32 | before | 0.027179 | 0.000021 |
| interval-width-Integer16-32 | after | 0.016490 | 0.000017 |
| interval-width-Integer32-1 | before | 0.026371 | 0.000005 |
| interval-width-Integer32-1 | after | 0.014356 | 0.000020 |
| interval-width-Integer32-8 | before | 0.026910 | 0.000198 |
| interval-width-Integer32-8 | after | 0.015624 | 0.000166 |
| interval-width-Integer32-32 | before | 0.027368 | 0.000166 |
| interval-width-Integer32-32 | after | 0.016944 | 0.000063 |
| interval-width-Integer64-1 | before | 0.025812 | 0.000107 |
| interval-width-Integer64-1 | after | 0.014383 | 0.000007 |
| interval-width-Integer64-8 | before | 0.026122 | 0.000061 |
| interval-width-Integer64-8 | after | 0.015012 | 0.000042 |
| interval-width-Integer64-32 | before | 0.027113 | 0.000001 |
| interval-width-Integer64-32 | after | 0.016474 | 0.000086 |
| interval-width-UnsignedInteger16-1 | before | 0.025659 | 0.000032 |
| interval-width-UnsignedInteger16-1 | after | 0.014330 | 0.000023 |
| interval-width-UnsignedInteger16-8 | before | 0.026041 | 0.000082 |
| interval-width-UnsignedInteger16-8 | after | 0.015040 | 0.000036 |
| interval-width-UnsignedInteger16-32 | before | 0.027003 | 0.000187 |
| interval-width-UnsignedInteger16-32 | after | 0.016477 | 0.000043 |
| interval-width-UnsignedInteger32-1 | before | 0.025744 | 0.000067 |
| interval-width-UnsignedInteger32-1 | after | 0.014342 | 0.000033 |
| interval-width-UnsignedInteger32-8 | before | 0.025987 | 0.000062 |
| interval-width-UnsignedInteger32-8 | after | 0.014966 | 0.000022 |
| interval-width-UnsignedInteger32-32 | before | 0.026904 | 0.000019 |
| interval-width-UnsignedInteger32-32 | after | 0.016313 | 0.000005 |
| interval-width-UnsignedInteger64-1 | before | 0.025666 | 0.000020 |
| interval-width-UnsignedInteger64-1 | after | 0.014341 | 0.000010 |
| interval-width-UnsignedInteger64-8 | before | 0.026009 | 0.000040 |
| interval-width-UnsignedInteger64-8 | after | 0.014991 | 0.000014 |
| interval-width-UnsignedInteger64-32 | before | 0.026912 | 0.000103 |
| interval-width-UnsignedInteger64-32 | after | 0.016431 | 0.000037 |
| property-seven-24-0-0-all-ok | before | 0.098319 | 0.000639 |
| property-seven-24-0-0-all-ok | after | 0.056868 | 0.001066 |
| property-seven-24-0-0-always-error | before | 0.098419 | 0.000036 |
| property-seven-24-0-0-always-error | after | 0.056871 | 0.001148 |
| property-seven-24-1-1-all-ok | before | 0.098234 | 0.000102 |
| property-seven-24-1-1-all-ok | after | 0.056251 | 0.000137 |
| property-seven-24-1-1-always-error | before | 0.098493 | 0.000086 |
| property-seven-24-1-1-always-error | after | 0.055675 | 0.000155 |
| property-seven-24-20-1000-all-ok | before | 0.103631 | 0.001021 |
| property-seven-24-20-1000-all-ok | after | 0.059875 | 0.000382 |
| property-seven-24-20-1000-always-error | before | 0.098364 | 0.000430 |
| property-seven-24-20-1000-always-error | after | 0.055577 | 0.000137 |
| candidates-seven-24 | before | 0.100631 | 0.000710 |
| candidates-seven-24 | after | 0.051034 | 0.000251 |
| property-distinct-24-0-0-all-ok | before | 0.098705 | 0.000363 |
| property-distinct-24-0-0-all-ok | after | 0.056838 | 0.001249 |
| property-distinct-24-0-0-always-error | before | 0.098030 | 0.000404 |
| property-distinct-24-0-0-always-error | after | 0.055861 | 0.000324 |
| property-distinct-24-1-1-all-ok | before | 0.097951 | 0.000364 |
| property-distinct-24-1-1-all-ok | after | 0.056357 | 0.000179 |
| property-distinct-24-1-1-always-error | before | 0.098112 | 0.000042 |
| property-distinct-24-1-1-always-error | after | 0.056157 | 0.000332 |
| property-distinct-24-20-1000-all-ok | before | 0.100034 | 0.000489 |
| property-distinct-24-20-1000-all-ok | after | 0.057220 | 0.000062 |
| property-distinct-24-20-1000-always-error | before | 0.097826 | 0.000164 |
| property-distinct-24-20-1000-always-error | after | 0.055578 | 0.000199 |
| candidates-distinct-24 | before | 0.097645 | 0.000107 |
| candidates-distinct-24 | after | 0.049819 | 0.000185 |
| property-zero-24-0-0-all-ok | before | 0.098076 | 0.000379 |
| property-zero-24-0-0-all-ok | after | 0.055808 | 0.000138 |
| property-zero-24-0-0-always-error | before | 0.097970 | 0.000126 |
| property-zero-24-0-0-always-error | after | 0.055877 | 0.000253 |
| property-zero-24-1-1-all-ok | before | 0.098275 | 0.000091 |
| property-zero-24-1-1-all-ok | after | 0.056364 | 0.000168 |
| property-zero-24-1-1-always-error | before | 0.098361 | 0.000102 |
| property-zero-24-1-1-always-error | after | 0.055637 | 0.000018 |
| property-zero-24-20-1000-all-ok | before | 0.100913 | 0.000011 |
| property-zero-24-20-1000-all-ok | after | 0.058680 | 0.000073 |
| property-zero-24-20-1000-always-error | before | 0.097647 | 0.000171 |
| property-zero-24-20-1000-always-error | after | 0.055544 | 0.000008 |
| candidates-zero-24 | before | 0.098738 | 0.000036 |
| candidates-zero-24 | after | 0.050904 | 0.000093 |
| property-max-24-0-0-all-ok | before | 0.098627 | 0.000086 |
| property-max-24-0-0-all-ok | after | 0.056146 | 0.000208 |
| property-max-24-0-0-always-error | before | 0.098267 | 0.000053 |
| property-max-24-0-0-always-error | after | 0.055860 | 0.000362 |
| property-max-24-1-1-all-ok | before | 0.098049 | 0.000041 |
| property-max-24-1-1-all-ok | after | 0.055722 | 0.000199 |
| property-max-24-1-1-always-error | before | 0.098240 | 0.000272 |
| property-max-24-1-1-always-error | after | 0.055772 | 0.000164 |
| property-max-24-20-1000-all-ok | before | 0.102214 | 0.000353 |
| property-max-24-20-1000-all-ok | after | 0.059368 | 0.000040 |
| property-max-24-20-1000-always-error | before | 0.097972 | 0.000451 |
| property-max-24-20-1000-always-error | after | 0.055597 | 0.000104 |
| candidates-max-24 | before | 0.099606 | 0.000264 |
| candidates-max-24 | after | 0.051127 | 0.000145 |
| order-string-candidates | before | 0.096979 | 0.000096 |
| order-string-candidates | after | 0.049644 | 0.000117 |
| order-string-all-ok | before | 0.100007 | 0.000163 |
| order-string-all-ok | after | 0.056514 | 0.000198 |
| order-string-always-error | before | 0.097417 | 0.000415 |
| order-string-always-error | after | 0.054468 | 0.000038 |
| order-map-candidates | before | 0.097849 | 0.000159 |
| order-map-candidates | after | 0.051503 | 0.000384 |
| order-map-all-ok | before | 0.099013 | 0.000145 |
| order-map-all-ok | after | 0.058127 | 0.000043 |
| order-map-always-error | before | 0.098558 | 0.000404 |
| order-map-always-error | after | 0.057197 | 0.000112 |
| order-record-candidates | before | 0.100594 | 0.000600 |
| order-record-candidates | after | 0.044749 | 0.000055 |
| order-record-all-ok | before | 0.099789 | 0.000047 |
| order-record-all-ok | after | 0.050053 | 0.000316 |
| order-record-always-error | before | 0.099534 | 0.000150 |
| order-record-always-error | after | 0.049868 | 0.000161 |
| control-16.4 | before | 0.033156 | 0.000057 |
| control-16.4 | after | 0.016579 | 0.000107 |
| build-string-builder-0-0 | before | 0.033317 | 0.000011 |
| build-string-builder-0-0 | after | 0.017307 | 0.000080 |
| build-string-builder-all-0-0 | before | 0.033320 | 0.000000 |
| build-string-builder-all-0-0 | after | 0.017246 | 0.000065 |
| build-string-concatenate-0-0 | before | 0.034484 | 0.000923 |
| build-string-concatenate-0-0 | after | 0.018192 | 0.000443 |
| build-string-join-0-0 | before | 0.033428 | 0.000121 |
| build-string-join-0-0 | after | 0.017344 | 0.000002 |
| build-string-builder-4-0 | before | 0.035101 | 0.001467 |
| build-string-builder-4-0 | after | 0.017686 | 0.000253 |
| build-string-builder-all-4-0 | before | 0.033889 | 0.000098 |
| build-string-builder-all-4-0 | after | 0.017575 | 0.000102 |
| build-string-concatenate-4-0 | before | 0.033416 | 0.000011 |
| build-string-concatenate-4-0 | after | 0.017434 | 0.000013 |
| build-string-join-4-0 | before | 0.033342 | 0.000049 |
| build-string-join-4-0 | after | 0.017260 | 0.000040 |
| build-list-builder-0-0 | before | 0.033583 | 0.000143 |
| build-list-builder-0-0 | after | 0.017326 | 0.000048 |
| build-list-builder-all-0-0 | before | 0.033586 | 0.000023 |
| build-list-builder-all-0-0 | after | 0.017375 | 0.000142 |
| build-list-concatenate-0-0 | before | 0.033285 | 0.000071 |
| build-list-concatenate-0-0 | after | 0.017196 | 0.000072 |
| build-list-fold-0-0 | before | 0.035126 | 0.001569 |
| build-list-fold-0-0 | after | 0.018879 | 0.000081 |
| build-list-builder-4-0 | before | 0.033686 | 0.000024 |
| build-list-builder-4-0 | after | 0.017940 | 0.000189 |
| build-list-builder-all-4-0 | before | 0.033643 | 0.000013 |
| build-list-builder-all-4-0 | after | 0.017722 | 0.000084 |
| build-list-concatenate-4-0 | before | 0.033660 | 0.000120 |
| build-list-concatenate-4-0 | after | 0.018264 | 0.000031 |
| build-list-fold-4-0 | before | 0.033901 | 0.000079 |
| build-list-fold-4-0 | after | 0.019164 | 0.000091 |
| build-bytes-builder-0-0 | before | 0.033332 | 0.000020 |
| build-bytes-builder-0-0 | after | 0.017256 | 0.000069 |
| build-bytes-builder-all-0-0 | before | 0.033369 | 0.000034 |
| build-bytes-builder-all-0-0 | after | 0.017083 | 0.000001 |
| build-bytes-concatenate-0-0 | before | 0.033539 | 0.000082 |
| build-bytes-concatenate-0-0 | after | 0.017287 | 0.000054 |
| build-bytes-builder-4-0 | before | 0.033821 | 0.000037 |
| build-bytes-builder-4-0 | after | 0.017629 | 0.000062 |
| build-bytes-builder-all-4-0 | before | 0.033701 | 0.000002 |
| build-bytes-builder-all-4-0 | after | 0.018041 | 0.000002 |
| build-bytes-concatenate-4-0 | before | 0.034235 | 0.000285 |
| build-bytes-concatenate-4-0 | after | 0.018139 | 0.000013 |
| control-16.5 | before | 0.033356 | 0.000137 |
| control-16.5 | after | 0.016635 | 0.000058 |
| build-string-repeat-0-0-r64-builder | before | 0.035336 | 0.000108 |
| build-string-repeat-0-0-r64-builder | after | 0.023758 | 0.000208 |
| build-string-repeat-0-0-r128-builder | before | 0.035393 | 0.000081 |
| build-string-repeat-0-0-r128-builder | after | 0.022455 | 0.000069 |
| build-string-repeat-0-0-r64-builder-all | before | 0.035279 | 0.000079 |
| build-string-repeat-0-0-r64-builder-all | after | 0.022461 | 0.000017 |
| build-string-repeat-0-0-r128-builder-all | before | 0.035413 | 0.000154 |
| build-string-repeat-0-0-r128-builder-all | after | 0.022498 | 0.000059 |
| build-string-repeat-0-0-r64-concatenate | before | 0.035317 | 0.000065 |
| build-string-repeat-0-0-r64-concatenate | after | 0.022546 | 0.000079 |
| build-string-repeat-0-0-r128-concatenate | before | 0.036606 | 0.000922 |
| build-string-repeat-0-0-r128-concatenate | after | 0.022397 | 0.000164 |
| build-string-repeat-0-0-r64-join | before | 0.035232 | 0.000043 |
| build-string-repeat-0-0-r64-join | after | 0.022511 | 0.000195 |
| build-string-repeat-0-0-r128-join | before | 0.035555 | 0.000143 |
| build-string-repeat-0-0-r128-join | after | 0.022654 | 0.000021 |
| build-string-repeat-0-1-r64-builder | before | 0.035324 | 0.000103 |
| build-string-repeat-0-1-r64-builder | after | 0.022780 | 0.000117 |
| build-string-repeat-0-1-r128-builder | before | 0.035366 | 0.000152 |
| build-string-repeat-0-1-r128-builder | after | 0.022598 | 0.000016 |
| build-string-repeat-0-4-r64-builder | before | 0.035724 | 0.000082 |
| build-string-repeat-0-4-r64-builder | after | 0.022465 | 0.000038 |
| build-string-repeat-0-4-r128-builder | before | 0.036125 | 0.000006 |
| build-string-repeat-0-4-r128-builder | after | 0.022671 | 0.000031 |
| build-string-repeat-4-0-r64-builder | before | 0.035513 | 0.000204 |
| build-string-repeat-4-0-r64-builder | after | 0.022772 | 0.000095 |
| build-string-repeat-4-0-r128-builder | before | 0.036872 | 0.001288 |
| build-string-repeat-4-0-r128-builder | after | 0.022625 | 0.000067 |
| build-string-repeat-4-0-r64-builder-all | before | 0.035823 | 0.000074 |
| build-string-repeat-4-0-r64-builder-all | after | 0.022791 | 0.000117 |
| build-string-repeat-4-0-r128-builder-all | before | 0.035870 | 0.000113 |
| build-string-repeat-4-0-r128-builder-all | after | 0.023131 | 0.000101 |
| build-string-repeat-4-0-r64-concatenate | before | 0.035395 | 0.000105 |
| build-string-repeat-4-0-r64-concatenate | after | 0.022523 | 0.000050 |
| build-string-repeat-4-0-r128-concatenate | before | 0.035334 | 0.000084 |
| build-string-repeat-4-0-r128-concatenate | after | 0.022800 | 0.000067 |
| build-string-repeat-4-0-r64-join | before | 0.035353 | 0.000108 |
| build-string-repeat-4-0-r64-join | after | 0.022548 | 0.000023 |
| build-string-repeat-4-0-r128-join | before | 0.035467 | 0.000016 |
| build-string-repeat-4-0-r128-join | after | 0.022590 | 0.000093 |
| build-string-repeat-4-1-r64-builder | before | 0.035436 | 0.000052 |
| build-string-repeat-4-1-r64-builder | after | 0.022729 | 0.000043 |
| build-string-repeat-4-1-r128-builder | before | 0.035748 | 0.000157 |
| build-string-repeat-4-1-r128-builder | after | 0.022863 | 0.000048 |
| build-string-repeat-4-4-r64-builder | before | 0.035698 | 0.000060 |
| build-string-repeat-4-4-r64-builder | after | 0.022949 | 0.000098 |
| build-string-repeat-4-4-r128-builder | before | 0.035802 | 0.000031 |
| build-string-repeat-4-4-r128-builder | after | 0.023148 | 0.000060 |
| build-string-single-all-0-0-r64-builder | before | 0.035419 | 0.000163 |
| build-string-single-all-0-0-r64-builder | after | 0.022527 | 0.000096 |
| build-string-single-all-0-0-r128-builder | before | 0.035529 | 0.000012 |
| build-string-single-all-0-0-r128-builder | after | 0.022680 | 0.000065 |
| build-string-single-all-4-0-r64-builder | before | 0.035358 | 0.000011 |
| build-string-single-all-4-0-r64-builder | after | 0.022625 | 0.000019 |
| build-string-single-all-4-0-r128-builder | before | 0.035315 | 0.000118 |
| build-string-single-all-4-0-r128-builder | after | 0.022771 | 0.000025 |
| build-string-prepared-0-0-r64-join | before | 0.035388 | 0.000031 |
| build-string-prepared-0-0-r64-join | after | 0.022392 | 0.000011 |
| build-string-prepared-0-0-r128-join | before | 0.035260 | 0.000102 |
| build-string-prepared-0-0-r128-join | after | 0.022474 | 0.000021 |
| build-string-prepared-4-0-r64-join | before | 0.035224 | 0.000079 |
| build-string-prepared-4-0-r64-join | after | 0.022642 | 0.000001 |
| build-string-prepared-4-0-r128-join | before | 0.035292 | 0.000057 |
| build-string-prepared-4-0-r128-join | after | 0.022600 | 0.000036 |
| build-string-copy-only-0-1-r64-builder | before | 0.035397 | 0.000091 |
| build-string-copy-only-0-1-r64-builder | after | 0.022443 | 0.000000 |
| build-string-copy-only-0-1-r128-builder | before | 0.036852 | 0.001243 |
| build-string-copy-only-0-1-r128-builder | after | 0.022690 | 0.000009 |
| build-string-copy-only-0-4-r64-builder | before | 0.035870 | 0.000149 |
| build-string-copy-only-0-4-r64-builder | after | 0.022740 | 0.000127 |
| build-string-copy-only-0-4-r128-builder | before | 0.036073 | 0.000034 |
| build-string-copy-only-0-4-r128-builder | after | 0.022723 | 0.000026 |
| build-string-copy-only-4-1-r64-builder | before | 0.035371 | 0.000225 |
| build-string-copy-only-4-1-r64-builder | after | 0.022594 | 0.000125 |
| build-string-copy-only-4-1-r128-builder | before | 0.035584 | 0.000065 |
| build-string-copy-only-4-1-r128-builder | after | 0.022904 | 0.000087 |
| build-string-copy-only-4-4-r64-builder | before | 0.035886 | 0.000016 |
| build-string-copy-only-4-4-r64-builder | after | 0.022741 | 0.000139 |
| build-string-copy-only-4-4-r128-builder | before | 0.036221 | 0.000109 |
| build-string-copy-only-4-4-r128-builder | after | 0.022974 | 0.000013 |
| build-list-repeat-0-0-r64-builder | before | 0.061092 | 0.000032 |
| build-list-repeat-0-0-r64-builder | after | 0.032473 | 0.000016 |
| build-list-repeat-0-0-r128-builder | before | 0.061298 | 0.000122 |
| build-list-repeat-0-0-r128-builder | after | 0.032471 | 0.000096 |
| build-list-repeat-0-0-r64-builder-all | before | 0.061077 | 0.000079 |
| build-list-repeat-0-0-r64-builder-all | after | 0.032429 | 0.000191 |
| build-list-repeat-0-0-r128-builder-all | before | 0.061174 | 0.000101 |
| build-list-repeat-0-0-r128-builder-all | after | 0.032781 | 0.000044 |
| build-list-repeat-0-0-r64-concatenate | before | 0.061024 | 0.000087 |
| build-list-repeat-0-0-r64-concatenate | after | 0.032321 | 0.000050 |
| build-list-repeat-0-0-r128-concatenate | before | 0.061155 | 0.000043 |
| build-list-repeat-0-0-r128-concatenate | after | 0.032384 | 0.000021 |
| build-list-repeat-0-0-r64-fold | before | 0.061515 | 0.000425 |
| build-list-repeat-0-0-r64-fold | after | 0.033714 | 0.000037 |
| build-list-repeat-0-0-r128-fold | before | 0.061519 | 0.000111 |
| build-list-repeat-0-0-r128-fold | after | 0.033889 | 0.000126 |
| build-list-repeat-0-1-r64-builder | before | 0.060868 | 0.000049 |
| build-list-repeat-0-1-r64-builder | after | 0.032762 | 0.000092 |
| build-list-repeat-0-1-r128-builder | before | 0.061213 | 0.000217 |
| build-list-repeat-0-1-r128-builder | after | 0.032794 | 0.000022 |
| build-list-repeat-0-4-r64-builder | before | 0.061385 | 0.000107 |
| build-list-repeat-0-4-r64-builder | after | 0.032614 | 0.000052 |
| build-list-repeat-0-4-r128-builder | before | 0.061639 | 0.000384 |
| build-list-repeat-0-4-r128-builder | after | 0.032689 | 0.000120 |
| build-list-repeat-4-0-r64-builder | before | 0.061739 | 0.000197 |
| build-list-repeat-4-0-r64-builder | after | 0.032877 | 0.000200 |
| build-list-repeat-4-0-r128-builder | before | 0.061614 | 0.000256 |
| build-list-repeat-4-0-r128-builder | after | 0.033054 | 0.000029 |
| build-list-repeat-4-0-r64-builder-all | before | 0.061833 | 0.000323 |
| build-list-repeat-4-0-r64-builder-all | after | 0.033100 | 0.000061 |
| build-list-repeat-4-0-r128-builder-all | before | 0.062167 | 0.000149 |
| build-list-repeat-4-0-r128-builder-all | after | 0.033124 | 0.000043 |
| build-list-repeat-4-0-r64-concatenate | before | 0.061931 | 0.000218 |
| build-list-repeat-4-0-r64-concatenate | after | 0.033879 | 0.000047 |
| build-list-repeat-4-0-r128-concatenate | before | 0.063200 | 0.000936 |
| build-list-repeat-4-0-r128-concatenate | after | 0.034213 | 0.000057 |
| build-list-repeat-4-0-r64-fold | before | 0.061228 | 0.000020 |
| build-list-repeat-4-0-r64-fold | after | 0.033908 | 0.000077 |
| build-list-repeat-4-0-r128-fold | before | 0.062067 | 0.000021 |
| build-list-repeat-4-0-r128-fold | after | 0.034671 | 0.000149 |
| build-list-repeat-4-1-r64-builder | before | 0.061540 | 0.000001 |
| build-list-repeat-4-1-r64-builder | after | 0.032838 | 0.000007 |
| build-list-repeat-4-1-r128-builder | before | 0.061662 | 0.000157 |
| build-list-repeat-4-1-r128-builder | after | 0.032903 | 0.000006 |
| build-list-repeat-4-4-r64-builder | before | 0.061973 | 0.000148 |
| build-list-repeat-4-4-r64-builder | after | 0.032790 | 0.000037 |
| build-list-repeat-4-4-r128-builder | before | 0.061961 | 0.000092 |
| build-list-repeat-4-4-r128-builder | after | 0.033047 | 0.000019 |
| build-list-single-all-0-0-r64-builder | before | 0.061055 | 0.000053 |
| build-list-single-all-0-0-r64-builder | after | 0.032385 | 0.000015 |
| build-list-single-all-0-0-r128-builder | before | 0.061094 | 0.000221 |
| build-list-single-all-0-0-r128-builder | after | 0.032474 | 0.000097 |
| build-list-single-all-4-0-r64-builder | before | 0.061172 | 0.000156 |
| build-list-single-all-4-0-r64-builder | after | 0.032730 | 0.000089 |
| build-list-single-all-4-0-r128-builder | before | 0.061413 | 0.000059 |
| build-list-single-all-4-0-r128-builder | after | 0.032681 | 0.000071 |
| build-list-prepared-0-0-r64-return | before | 0.060777 | 0.000172 |
| build-list-prepared-0-0-r64-return | after | 0.032178 | 0.000061 |
| build-list-prepared-0-0-r128-return | before | 0.060833 | 0.000187 |
| build-list-prepared-0-0-r128-return | after | 0.032138 | 0.000030 |
| build-list-prepared-4-0-r64-return | before | 0.060729 | 0.000016 |
| build-list-prepared-4-0-r64-return | after | 0.032149 | 0.000030 |
| build-list-prepared-4-0-r128-return | before | 0.060851 | 0.000108 |
| build-list-prepared-4-0-r128-return | after | 0.032349 | 0.000082 |
| build-list-copy-only-0-1-r64-builder | before | 0.061225 | 0.000248 |
| build-list-copy-only-0-1-r64-builder | after | 0.032559 | 0.000029 |
| build-list-copy-only-0-1-r128-builder | before | 0.061164 | 0.000161 |
| build-list-copy-only-0-1-r128-builder | after | 0.032488 | 0.000007 |
| build-list-copy-only-0-4-r64-builder | before | 0.061424 | 0.000229 |
| build-list-copy-only-0-4-r64-builder | after | 0.032563 | 0.000039 |
| build-list-copy-only-0-4-r128-builder | before | 0.061447 | 0.000022 |
| build-list-copy-only-0-4-r128-builder | after | 0.032676 | 0.000037 |
| build-list-copy-only-4-1-r64-builder | before | 0.061949 | 0.000570 |
| build-list-copy-only-4-1-r64-builder | after | 0.032727 | 0.000036 |
| build-list-copy-only-4-1-r128-builder | before | 0.061304 | 0.000276 |
| build-list-copy-only-4-1-r128-builder | after | 0.033118 | 0.000154 |
| build-list-copy-only-4-4-r64-builder | before | 0.061731 | 0.000192 |
| build-list-copy-only-4-4-r64-builder | after | 0.032686 | 0.000015 |
| build-list-copy-only-4-4-r128-builder | before | 0.062267 | 0.000097 |
| build-list-copy-only-4-4-r128-builder | after | 0.033254 | 0.000222 |
| build-bytes-repeat-0-0-r64-builder | before | 0.035376 | 0.000075 |
| build-bytes-repeat-0-0-r64-builder | after | 0.022689 | 0.000012 |
| build-bytes-repeat-0-0-r128-builder | before | 0.035656 | 0.000249 |
| build-bytes-repeat-0-0-r128-builder | after | 0.022904 | 0.000100 |
| build-bytes-repeat-0-0-r64-builder-all | before | 0.035490 | 0.000097 |
| build-bytes-repeat-0-0-r64-builder-all | after | 0.022773 | 0.000106 |
| build-bytes-repeat-0-0-r128-builder-all | before | 0.035697 | 0.000115 |
| build-bytes-repeat-0-0-r128-builder-all | after | 0.023000 | 0.000043 |
| build-bytes-repeat-0-0-r64-concatenate | before | 0.035399 | 0.000141 |
| build-bytes-repeat-0-0-r64-concatenate | after | 0.022612 | 0.000035 |
| build-bytes-repeat-0-0-r128-concatenate | before | 0.035554 | 0.000179 |
| build-bytes-repeat-0-0-r128-concatenate | after | 0.022886 | 0.000091 |
| build-bytes-repeat-0-1-r64-builder | before | 0.035384 | 0.000057 |
| build-bytes-repeat-0-1-r64-builder | after | 0.022683 | 0.000042 |
| build-bytes-repeat-0-1-r128-builder | before | 0.035581 | 0.000016 |
| build-bytes-repeat-0-1-r128-builder | after | 0.022780 | 0.000060 |
| build-bytes-repeat-0-4-r64-builder | before | 0.035497 | 0.000041 |
| build-bytes-repeat-0-4-r64-builder | after | 0.022806 | 0.000044 |
| build-bytes-repeat-0-4-r128-builder | before | 0.035835 | 0.000245 |
| build-bytes-repeat-0-4-r128-builder | after | 0.024218 | 0.000020 |
| build-bytes-repeat-4-0-r64-builder | before | 0.035528 | 0.000031 |
| build-bytes-repeat-4-0-r64-builder | after | 0.022767 | 0.000085 |
| build-bytes-repeat-4-0-r128-builder | before | 0.038726 | 0.000208 |
| build-bytes-repeat-4-0-r128-builder | after | 0.024745 | 0.000052 |
| build-bytes-repeat-4-0-r64-builder-all | before | 0.036196 | 0.000130 |
| build-bytes-repeat-4-0-r64-builder-all | after | 0.023551 | 0.000055 |
| build-bytes-repeat-4-0-r128-builder-all | before | 0.036543 | 0.000156 |
| build-bytes-repeat-4-0-r128-builder-all | after | 0.023856 | 0.000022 |
| build-bytes-repeat-4-0-r64-concatenate | before | 0.036085 | 0.000198 |
| build-bytes-repeat-4-0-r64-concatenate | after | 0.023815 | 0.000070 |
| build-bytes-repeat-4-0-r128-concatenate | before | 0.036458 | 0.000066 |
| build-bytes-repeat-4-0-r128-concatenate | after | 0.024078 | 0.000046 |
| build-bytes-repeat-4-1-r64-builder | before | 0.035618 | 0.000206 |
| build-bytes-repeat-4-1-r64-builder | after | 0.024180 | 0.000116 |
| build-bytes-repeat-4-1-r128-builder | before | 0.036140 | 0.000288 |
| build-bytes-repeat-4-1-r128-builder | after | 0.023171 | 0.000046 |
| build-bytes-repeat-4-4-r64-builder | before | 0.035680 | 0.000029 |
| build-bytes-repeat-4-4-r64-builder | after | 0.023138 | 0.000074 |
| build-bytes-repeat-4-4-r128-builder | before | 0.036069 | 0.000144 |
| build-bytes-repeat-4-4-r128-builder | after | 0.023170 | 0.000135 |
| build-bytes-single-all-0-0-r64-builder | before | 0.035404 | 0.000095 |
| build-bytes-single-all-0-0-r64-builder | after | 0.022866 | 0.000018 |
| build-bytes-single-all-0-0-r128-builder | before | 0.035512 | 0.000038 |
| build-bytes-single-all-0-0-r128-builder | after | 0.022629 | 0.000080 |
| build-bytes-single-all-4-0-r64-builder | before | 0.035473 | 0.000103 |
| build-bytes-single-all-4-0-r64-builder | after | 0.022740 | 0.000001 |
| build-bytes-single-all-4-0-r128-builder | before | 0.035536 | 0.000115 |
| build-bytes-single-all-4-0-r128-builder | after | 0.024112 | 0.000041 |
| build-bytes-prepared-0-0-r64-concatenate | before | 0.035376 | 0.000019 |
| build-bytes-prepared-0-0-r64-concatenate | after | 0.022740 | 0.000004 |
| build-bytes-prepared-0-0-r128-concatenate | before | 0.035497 | 0.000021 |
| build-bytes-prepared-0-0-r128-concatenate | after | 0.024196 | 0.000027 |
| build-bytes-prepared-4-0-r64-concatenate | before | 0.035484 | 0.000133 |
| build-bytes-prepared-4-0-r64-concatenate | after | 0.022791 | 0.000014 |
| build-bytes-prepared-4-0-r128-concatenate | before | 0.035584 | 0.000018 |
| build-bytes-prepared-4-0-r128-concatenate | after | 0.022945 | 0.000045 |
| build-bytes-copy-only-0-1-r64-builder | before | 0.035576 | 0.000019 |
| build-bytes-copy-only-0-1-r64-builder | after | 0.022729 | 0.000114 |
| build-bytes-copy-only-0-1-r128-builder | before | 0.035489 | 0.000086 |
| build-bytes-copy-only-0-1-r128-builder | after | 0.022967 | 0.000120 |
| build-bytes-copy-only-0-4-r64-builder | before | 0.035855 | 0.000051 |
| build-bytes-copy-only-0-4-r64-builder | after | 0.022806 | 0.000052 |
| build-bytes-copy-only-0-4-r128-builder | before | 0.035997 | 0.000057 |
| build-bytes-copy-only-0-4-r128-builder | after | 0.022938 | 0.000030 |
| build-bytes-copy-only-4-1-r64-builder | before | 0.035519 | 0.000092 |
| build-bytes-copy-only-4-1-r64-builder | after | 0.022802 | 0.000037 |
| build-bytes-copy-only-4-1-r128-builder | before | 0.035310 | 0.000008 |
| build-bytes-copy-only-4-1-r128-builder | after | 0.022847 | 0.000075 |
| build-bytes-copy-only-4-4-r64-builder | before | 0.035967 | 0.000001 |
| build-bytes-copy-only-4-4-r64-builder | after | 0.022798 | 0.000005 |
| build-bytes-copy-only-4-4-r128-builder | before | 0.035891 | 0.000114 |
| build-bytes-copy-only-4-4-r128-builder | after | 0.023013 | 0.000068 |
| patterns-empty | before | 0.025874 | 0.000075 |
| patterns-empty | after | 0.014235 | 0.000032 |
| patterns-empty-run | before | 0.033258 | 0.000021 |
| patterns-empty-run | after | 0.016625 | 0.000054 |
| patterns-integer-4 | before | 0.026112 | 0.000120 |
| patterns-integer-4 | after | 0.014980 | 0.000063 |
| patterns-string-4 | before | 0.026108 | 0.000115 |
| patterns-string-4 | after | 0.014944 | 0.000003 |
| patterns-tree-4 | before | 0.034519 | 0.000082 |
| patterns-tree-4 | after | 0.018603 | 0.000067 |
| codegen-empty | before | 0.033832 | 0.000668 |
| codegen-empty | after | 0.016569 | 0.000013 |
| codegen-let-4 | before | 0.033618 | 0.000031 |
| codegen-let-4 | after | 0.017213 | 0.000048 |
| codegen-typeck-chain-4 | before | 0.025722 | 0.000010 |
| codegen-typeck-chain-4 | after | 0.014810 | 0.000024 |
| codegen-typeck-arithmetic-400 | before | 0.035180 | 0.000016 |
| codegen-typeck-arithmetic-400 | after | 0.030493 | 0.000008 |
| codegen-irenv-empty | before | 0.001866 | 0.000003 |
| codegen-irenv-empty | after | 0.001934 | 0.000034 |
| codegen-irenv-4 | before | 0.001879 | 0.000028 |
| codegen-irenv-4 | after | 0.001890 | 0.000074 |
| codegen-holes-1-direct | before | 0.035042 | 0.000134 |
| codegen-holes-1-direct | after | 0.022179 | 0.000046 |
| codegen-holes-1-direct-r64 | before | 0.035041 | 0.000032 |
| codegen-holes-1-direct-r64 | after | 0.022072 | 0.000097 |
| codegen-holes-1-direct-r128 | before | 0.035024 | 0.000164 |
| codegen-holes-1-direct-r128 | after | 0.023327 | 0.000118 |
| codegen-holes-1-indirect | before | 0.035081 | 0.000063 |
| codegen-holes-1-indirect | after | 0.023336 | 0.000074 |
| codegen-holes-1-indirect-r64 | before | 0.035282 | 0.000088 |
| codegen-holes-1-indirect-r64 | after | 0.022157 | 0.000068 |
| codegen-holes-1-indirect-r128 | before | 0.035118 | 0.000108 |
| codegen-holes-1-indirect-r128 | after | 0.022255 | 0.000067 |
| bridge-empty | before | 0.001885 | 0.000015 |
| bridge-empty | after | 0.001844 | 0.000076 |
| bridge-shared-4 | before | 0.001897 | 0.000010 |
| bridge-shared-4 | after | 0.001905 | 0.000016 |
| bridge-nodes-4 | after | 0.001885 | 0.000043 |
| bridge-nodes-8 | after | 0.001869 | 0.000028 |
| external-tests-control-1 | before | 0.033400 | 0.000132 |
| external-tests-control-1 | after | 0.016958 | 0.000032 |
| external-tests-control-2 | before | 0.033836 | 0.000116 |
| external-tests-control-2 | after | 0.017180 | 0.000065 |
| external-tests-normal-1 | before | 0.040309 | 0.001346 |
| external-tests-normal-1 | after | 0.024535 | 0.000328 |
| external-tests-normal-2 | before | 0.039362 | 0.000057 |
| external-tests-normal-2 | after | 0.023164 | 0.000086 |
| external-tests-adapter-1 | before | 0.046233 | 0.000004 |
| external-tests-adapter-1 | after | 0.030016 | 0.000107 |
| external-tests-adapter-2 | before | 0.046611 | 0.000121 |
| external-tests-adapter-2 | after | 0.030403 | 0.000170 |
| external-tests-multiple-entry | before | 0.069907 | 0.000856 |
| external-tests-multiple-entry | after | 0.039240 | 0.001124 |
| external-tests-doc | before | 0.070090 | 0.000152 |
| external-tests-doc | after | 0.037898 | 0.000056 |
| external-tests-stateful | before | 0.050028 | 0.000074 |
| external-tests-stateful | after | 0.033991 | 0.000034 |
| external-tests-adapter-two-keys | before | 0.062662 | 0.001890 |
| external-tests-adapter-two-keys | after | 0.044259 | 0.000066 |
| external-tests-no-external | before | 0.037012 | 0.000010 |
| external-tests-no-external | after | 0.020408 | 0.000006 |
| runtime-fib | before | 0.040445 | 0.001326 |
| runtime-fib | after | 0.026064 | 0.000006 |
| runtime-loop | before | 0.058071 | 0.002366 |
| runtime-loop | after | 0.042335 | 0.001084 |
| runtime-list | before | 0.070603 | 0.000009 |
| runtime-list | after | 0.059333 | 0.000060 |
| runtime-tree | before | 0.040417 | 0.000082 |
| runtime-tree | after | 0.027322 | 0.000083 |
| runtime-eval | before | 0.049682 | 0.000046 |
| runtime-eval | after | 0.036359 | 0.000083 |
| runtime-string | before | 0.036796 | 0.000069 |
| runtime-string | after | 0.023979 | 0.000031 |
| runtime-println | before | 0.036919 | 0.000013 |
| runtime-println | after | 0.024110 | 0.000098 |
| runtime-lines | before | 0.040663 | 0.000115 |
| runtime-lines | after | 0.022711 | 0.000017 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| ir_check | seconds | codegen-irenv-empty | before | 2 | 4.47235e-05 | 8.835e-07 |
| ir_errors | count | codegen-irenv-empty | before | 2 | 0 | 0 |
| sibling_rejected | count | codegen-irenv-empty | before | 2 | 1 | 0 |
| ir_check | seconds | codegen-irenv-empty | after | 2 | 4.7542e-05 | 3.903e-06 |
| ir_errors | count | codegen-irenv-empty | after | 2 | 0 | 0 |
| sibling_rejected | count | codegen-irenv-empty | after | 2 | 1 | 0 |
| ir_check | seconds | codegen-irenv-4 | before | 2 | 6.02325e-05 | 7.035e-07 |
| ir_errors | count | codegen-irenv-4 | before | 2 | 0 | 0 |
| sibling_rejected | count | codegen-irenv-4 | before | 2 | 1 | 0 |
| ir_check | seconds | codegen-irenv-4 | after | 2 | 7.2067e-05 | 7.019e-06 |
| ir_errors | count | codegen-irenv-4 | after | 2 | 0 | 0 |
| sibling_rejected | count | codegen-irenv-4 | after | 2 | 1 | 0 |
| bridge_to_heap | seconds | bridge-empty | before | 2 | 2.4586e-05 | 2.1e-06 |
| bridge_from_heap | seconds | bridge-empty | before | 2 | 2.0975e-06 | 1.6975e-06 |
| bridge_time | seconds | bridge-empty | before | 2 | 2.66835e-05 | 4.025e-07 |
| unique_nodes | count | bridge-empty | before | 2 | 0 | 0 |
| edges | count | bridge-empty | before | 2 | 0 | 0 |
| heap_nodes | count | bridge-empty | before | 2 | 0 | 0 |
| observation | count | bridge-empty | before | 2 | 0 | 0 |
| bridge_to_heap | seconds | bridge-empty | after | 2 | 2.2398e-05 | 7.95e-07 |
| bridge_from_heap | seconds | bridge-empty | after | 2 | 6.58e-07 | 2.48e-07 |
| bridge_time | seconds | bridge-empty | after | 2 | 2.3056e-05 | 5.47e-07 |
| unique_nodes | count | bridge-empty | after | 2 | 0 | 0 |
| edges | count | bridge-empty | after | 2 | 0 | 0 |
| heap_nodes | count | bridge-empty | after | 2 | 0 | 0 |
| observation | count | bridge-empty | after | 2 | 0 | 0 |
| bridge_to_heap | seconds | bridge-shared-4 | before | 2 | 3.94305e-05 | 1.195e-07 |
| bridge_from_heap | seconds | bridge-shared-4 | before | 2 | 4.9585e-06 | 1.305e-07 |
| bridge_time | seconds | bridge-shared-4 | before | 2 | 4.4389e-05 | 1.1e-08 |
| unique_nodes | count | bridge-shared-4 | before | 2 | 5 | 0 |
| edges | count | bridge-shared-4 | before | 2 | 8 | 0 |
| heap_nodes | count | bridge-shared-4 | before | 2 | 5 | 0 |
| observation | count | bridge-shared-4 | before | 2 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-4 | after | 2 | 4.45105e-05 | 1.3565e-06 |
| bridge_from_heap | seconds | bridge-shared-4 | after | 2 | 5.268e-06 | 5.5e-08 |
| bridge_time | seconds | bridge-shared-4 | after | 2 | 4.97785e-05 | 1.4115e-06 |
| unique_nodes | count | bridge-shared-4 | after | 2 | 5 | 0 |
| edges | count | bridge-shared-4 | after | 2 | 8 | 0 |
| heap_nodes | count | bridge-shared-4 | after | 2 | 5 | 0 |
| observation | count | bridge-shared-4 | after | 2 | 7 | 0 |
| bridge_to_heap | seconds | bridge-nodes-4 | after | 2 | 4.6084e-05 | 1.003e-06 |
| bridge_from_heap | seconds | bridge-nodes-4 | after | 2 | 4.464e-06 | 8.6e-08 |
| bridge_time | seconds | bridge-nodes-4 | after | 2 | 5.0548e-05 | 9.17e-07 |
| unique_nodes | count | bridge-nodes-4 | after | 2 | 4 | 0 |
| edges | count | bridge-nodes-4 | after | 2 | 6 | 0 |
| heap_nodes | count | bridge-nodes-4 | after | 2 | 4 | 0 |
| observation | count | bridge-nodes-4 | after | 2 | 7 | 0 |
| bridge_to_heap | seconds | bridge-nodes-8 | after | 2 | 4.84275e-05 | 4.0585e-06 |
| bridge_from_heap | seconds | bridge-nodes-8 | after | 2 | 5.7005e-06 | 2.55e-08 |
| bridge_time | seconds | bridge-nodes-8 | after | 2 | 5.4128e-05 | 4.033e-06 |
| unique_nodes | count | bridge-nodes-8 | after | 2 | 8 | 0 |
| edges | count | bridge-nodes-8 | after | 2 | 14 | 0 |
| heap_nodes | count | bridge-nodes-8 | after | 2 | 8 | 0 |
| observation | count | bridge-nodes-8 | after | 2 | 7 | 0 |
| runtime_compilations | count | external-tests-control-1 | before | 2 | 0 | 0 |
| component_keys | count | external-tests-control-1 | before | 2 | 0 | 0 |
| runtime_compilations | count | external-tests-control-1 | after | 2 | 0 | 0 |
| component_keys | count | external-tests-control-1 | after | 2 | 0 | 0 |
| runtime_compilations | count | external-tests-control-2 | before | 2 | 0 | 0 |
| component_keys | count | external-tests-control-2 | before | 2 | 0 | 0 |
| runtime_compilations | count | external-tests-control-2 | after | 2 | 0 | 0 |
| component_keys | count | external-tests-control-2 | after | 2 | 0 | 0 |
| runtime_compilations | count | external-tests-normal-1 | before | 2 | 1 | 0 |
| component_keys | count | external-tests-normal-1 | before | 2 | 1 | 0 |
| runtime_compilations | count | external-tests-normal-1 | after | 2 | 1 | 0 |
| component_keys | count | external-tests-normal-1 | after | 2 | 1 | 0 |
| runtime_compilations | count | external-tests-normal-2 | before | 2 | 1 | 0 |
| component_keys | count | external-tests-normal-2 | before | 2 | 1 | 0 |
| runtime_compilations | count | external-tests-normal-2 | after | 2 | 1 | 0 |
| component_keys | count | external-tests-normal-2 | after | 2 | 1 | 0 |
| runtime_compilations | count | external-tests-adapter-1 | before | 2 | 1 | 0 |
| component_keys | count | external-tests-adapter-1 | before | 2 | 1 | 0 |
| runtime_compilations | count | external-tests-adapter-1 | after | 2 | 1 | 0 |
| component_keys | count | external-tests-adapter-1 | after | 2 | 1 | 0 |
| runtime_compilations | count | external-tests-adapter-2 | before | 2 | 1 | 0 |
| component_keys | count | external-tests-adapter-2 | before | 2 | 1 | 0 |
| runtime_compilations | count | external-tests-adapter-2 | after | 2 | 1 | 0 |
| component_keys | count | external-tests-adapter-2 | after | 2 | 1 | 0 |
| runtime_compilations | count | external-tests-multiple-entry | before | 2 | 1 | 0 |
| component_keys | count | external-tests-multiple-entry | before | 2 | 1 | 0 |
| runtime_compilations | count | external-tests-multiple-entry | after | 2 | 1 | 0 |
| component_keys | count | external-tests-multiple-entry | after | 2 | 1 | 0 |
| runtime_compilations | count | external-tests-doc | before | 2 | 1 | 0 |
| component_keys | count | external-tests-doc | before | 2 | 1 | 0 |
| runtime_compilations | count | external-tests-doc | after | 2 | 1 | 0 |
| component_keys | count | external-tests-doc | after | 2 | 1 | 0 |
| runtime_compilations | count | external-tests-stateful | before | 2 | 1 | 0 |
| component_keys | count | external-tests-stateful | before | 2 | 1 | 0 |
| runtime_compilations | count | external-tests-stateful | after | 2 | 1 | 0 |
| component_keys | count | external-tests-stateful | after | 2 | 1 | 0 |
| runtime_compilations | count | external-tests-adapter-two-keys | before | 2 | 2 | 0 |
| component_keys | count | external-tests-adapter-two-keys | before | 2 | 2 | 0 |
| runtime_compilations | count | external-tests-adapter-two-keys | after | 2 | 2 | 0 |
| component_keys | count | external-tests-adapter-two-keys | after | 2 | 2 | 0 |
| runtime_compilations | count | external-tests-no-external | before | 2 | 0 | 0 |
| component_keys | count | external-tests-no-external | before | 2 | 0 | 0 |
| runtime_compilations | count | external-tests-no-external | after | 2 | 0 | 0 |
| component_keys | count | external-tests-no-external | after | 2 | 0 | 0 |

## 比較状態と機能

```json
{
  "commits": {
    "before": "80e8127a4f7edff946529153b2002666cc35edc1",
    "after": "5beeec48237a76ea28af6f566c295c8745fdfbb5"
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
  "skipped": [
    {
      "case": "bridge-nodes-4",
      "state": "before",
      "reason": "case excludes this state"
    },
    {
      "case": "bridge-nodes-8",
      "state": "before",
      "reason": "case excludes this state"
    }
  ],
  "unavailable_probes": {}
}
```

## 目標

| 目標 | 判定 | 値 | 上限 |
|---|---|---:|---:|
| functions-main-0-0 | 達成 | -0.011711490573361516 | 0.002592556702438742 |
| functions-main-0-1 | 達成 | -0.011022399528883398 | 0.002566029061563313 |
| functions-main-1-0 | 達成 | -0.011067518964409828 | 0.002564466698095203 |
| functions-main-8-0 | 達成 | -0.011215245118364692 | 0.002601423696614802 |
| functions-main-10-0 | 達成 | -0.011147101409733295 | 0.002593585755676031 |
| functions-main-10-1 | 達成 | -0.011077466537244618 | 0.0025963216437958183 |
| functions-main-32-0 | 達成 | -0.011405772413127124 | 0.0026581189944408835 |
| functions-main-100-0 | 達成 | -0.011598121956922114 | 0.002845810097642243 |
| functions-main-100-1 | 達成 | -0.01151496241800487 | 0.0028317462420091033 |
| functions-args-0-0 | 達成 | -0.011704598437063396 | 0.0025935854413546623 |
| functions-args-0-1 | 達成 | -0.011188405216671526 | 0.002575597807299346 |
| functions-args-10-0 | 達成 | -0.010948360431939363 | 0.0026150495046749715 |
| functions-args-10-1 | 達成 | -0.010837800451554358 | 0.00259761760244146 |
| functions-args-100-0 | 達成 | -0.010936063481494784 | 0.003048617346212268 |
| functions-args-100-1 | 達成 | -0.010683130007237196 | 0.003027514647692442 |
| functions-modules-0-0 | 達成 | -0.011747018899768591 | 0.0025884101050905883 |
| functions-modules-0-1 | 達成 | -0.011091974563896656 | 0.002565808652434498 |
| functions-modules-10-0 | 達成 | -0.011000728001818061 | 0.0026055147056467834 |
| functions-modules-10-1 | 達成 | -0.010896298801526427 | 0.0025992636918090286 |
| functions-modules-100-0 | 達成 | -0.010446875938214362 | 0.002769878448452801 |
| functions-modules-100-1 | 達成 | -0.01015909155830741 | 0.002758027345407754 |
| existing-fib | 達成 | -0.008745148428715765 | 0.00272498979466036 |
| existing-loop | 達成 | -0.008609959157183766 | 0.0027141068014316263 |
| existing-string | 達成 | -0.008573617902584374 | 0.0027374460478313267 |
| higher-0-0 | 達成 | -0.011893604416400194 | 0.0026482817018404605 |
| higher-1-0 | 達成 | -0.014761218917556107 | 0.0029454366536810998 |
| classes-0 | 達成 | -0.021316660102456808 | 0.0043749421602115035 |
| higher-0-32 | 達成 | -0.010112701100297272 | 0.0030314096133224667 |
| higher-1-32 | 達成 | -0.012163795181550086 | 0.003298867458943278 |
| classes-32 | 達成 | -0.01829731254838407 | 0.004931020946241916 |
| depth-0-2 | 達成 | -0.013063687481917441 | 0.0030826019006781284 |
| depth-1-2 | 達成 | -0.01187954714987427 | 0.002879107650369406 |
| f1-nofail-call | 達成 | -0.012758440454490483 | 0.002807703893631697 |
| f1-join-effects | 達成 | -0.01318431505933404 | 0.002778446301817894 |
| control-16.3 | 達成 | -0.01190726540517062 | 0.0026946112979203463 |
| interval-bind-1 | 達成 | -0.011636235518381 | 0.0025943702436052266 |
| interval-bind-8 | 達成 | -0.011259688530117273 | 0.002567986946087331 |
| interval-bind-32 | 達成 | -0.012167298118583858 | 0.002711886900942773 |
| interval-add-1 | 達成 | -0.011239560437388718 | 0.0025569329503923655 |
| interval-add-8 | 達成 | -0.01107168709859252 | 0.002583686949219555 |
| interval-add-32 | 達成 | -0.01132338703610003 | 0.002610241749789566 |
| interval-flow-1 | 達成 | -0.01094181404914707 | 0.002561972802504897 |
| interval-flow-8 | 達成 | -0.011198495049029589 | 0.0026050055050291124 |
| interval-flow-32 | 達成 | -0.010315384017303586 | 0.0026937248068861666 |
| interval-range-0 | 達成 | -0.02230701339431107 | 0.0046200812910683455 |
| interval-range-1 | 達成 | -0.020344723598100245 | 0.004642430657986552 |
| interval-range-8 | 達成 | -0.01815362204797566 | 0.004744896746706218 |
| interval-range-32 | 達成 | -0.01209329953417182 | 0.0051854191464371984 |
| interval-http-0 | 達成 | -0.023434863658621907 | 0.004772101854905487 |
| interval-http-1 | 達成 | -0.022983158705756068 | 0.004775018815416843 |
| interval-http-8 | 達成 | -0.024002263671718538 | 0.0049725510645657785 |
| interval-http-32 | 達成 | -0.02293139335233718 | 0.005231996392831207 |
| interval-width-Integer8-1 | 達成 | -0.011298246099613607 | 0.002568438509479165 |
| interval-width-Integer8-8 | 達成 | -0.010813135071657598 | 0.002595919859595597 |
| interval-width-Integer8-32 | 達成 | -0.010572309489361942 | 0.0027158261975273493 |
| interval-width-Integer16-1 | 達成 | -0.011341481353156269 | 0.0025751476408913732 |
| interval-width-Integer16-8 | 達成 | -0.010883827577345073 | 0.002595677657518536 |
| interval-width-Integer16-32 | 達成 | -0.010688957059755921 | 0.0027178755495697263 |
| interval-width-Integer32-1 | 達成 | -0.012015607790090144 | 0.002637115586549044 |
| interval-width-Integer32-8 | 達成 | -0.011285457527264953 | 0.002690965053625405 |
| interval-width-Integer32-32 | 達成 | -0.010424486012198031 | 0.002736841642763466 |
| interval-width-Integer64-1 | 達成 | -0.011428429512307048 | 0.002581179200205952 |
| interval-width-Integer64-8 | 達成 | -0.011109580053016543 | 0.0026121631963178515 |
| interval-width-Integer64-32 | 達成 | -0.010639631072990596 | 0.0027113153599202635 |
| interval-width-UnsignedInteger16-1 | 達成 | -0.011329468456096947 | 0.0025659175473265352 |
| interval-width-UnsignedInteger16-8 | 達成 | -0.011001087026670575 | 0.0026040890021249655 |
| interval-width-UnsignedInteger16-32 | 達成 | -0.010525760590098798 | 0.0027002927963621914 |
| interval-width-UnsignedInteger32-1 | 達成 | -0.011402027565054595 | 0.0025744007551111283 |
| interval-width-UnsignedInteger32-8 | 達成 | -0.011021005106158555 | 0.0025986653519794348 |
| interval-width-UnsignedInteger32-32 | 達成 | -0.010590380057692528 | 0.0026903523597866298 |
| interval-width-UnsignedInteger64-1 | 達成 | -0.011325086932629347 | 0.002566629252396524 |
| interval-width-UnsignedInteger64-8 | 達成 | -0.011017059558071196 | 0.002600852155592293 |
| interval-width-UnsignedInteger64-32 | 達成 | -0.010480563505552709 | 0.0026912017958238723 |
| property-seven-24-0-0-all-ok | 達成 | -0.041450330638326705 | 0.009831875108648093 |
| property-seven-24-0-0-always-error | 達成 | -0.04154790902975947 | 0.00984192225150764 |
| property-seven-24-1-1-all-ok | 達成 | -0.04198272852227092 | 0.009823366499040276 |
| property-seven-24-1-1-always-error | 達成 | -0.04281830997206271 | 0.00984930305276066 |
| property-seven-24-20-1000-all-ok | 達成 | -0.043755069957114756 | 0.0103630535537377 |
| property-seven-24-20-1000-always-error | 達成 | -0.04278738738503307 | 0.009836397995240987 |
| candidates-seven-24 | 達成 | -0.049597040517255664 | 0.010063076647929848 |
| property-distinct-24-0-0-all-ok | 達成 | -0.04186696687247604 | 0.009870480943936855 |
| property-distinct-24-0-0-always-error | 達成 | -0.042169185588136315 | 0.009803029906470329 |
| property-distinct-24-1-1-all-ok | 達成 | -0.04159424058161676 | 0.009795114304870367 |
| property-distinct-24-1-1-always-error | 達成 | -0.041955186519771814 | 0.009811187256127597 |
| property-distinct-24-20-1000-all-ok | 達成 | -0.0428136910777539 | 0.010003402747679503 |
| property-distinct-24-20-1000-always-error | 達成 | -0.042248187004588544 | 0.009782591951079667 |
| candidates-distinct-24 | 達成 | -0.047825530520640314 | 0.00976448250003159 |
| property-zero-24-0-0-all-ok | 達成 | -0.042267811484634876 | 0.009807577903848142 |
| property-zero-24-0-0-always-error | 達成 | -0.042092954157851636 | 0.00979704250348732 |
| property-zero-24-1-1-all-ok | 達成 | -0.041910945903509855 | 0.009827469801530243 |
| property-zero-24-1-1-always-error | 達成 | -0.0427237837575376 | 0.009836055687628686 |
| property-zero-24-20-1000-all-ok | 達成 | -0.042232830077409744 | 0.010091299458872528 |
| property-zero-24-20-1000-always-error | 達成 | -0.04210348695050925 | 0.009764726948924364 |
| candidates-zero-24 | 達成 | -0.0478344060247764 | 0.009873847244307399 |
| property-max-24-0-0-all-ok | 達成 | -0.042480596457608044 | 0.009862672048620881 |
| property-max-24-0-0-always-error | 達成 | -0.04240729159209877 | 0.009826687502209098 |
| property-max-24-1-1-all-ok | 達成 | -0.04232723661698401 | 0.009804898907896133 |
| property-max-24-1-1-always-error | 達成 | -0.04246820276603103 | 0.009824017540086062 |
| property-max-24-20-1000-all-ok | 達成 | -0.04284602601546794 | 0.010221425548661501 |
| property-max-24-20-1000-always-error | 達成 | -0.04237531160470098 | 0.00979721130570397 |
| candidates-max-24 | 達成 | -0.04847862385213375 | 0.009960604493971915 |
| order-string-candidates | 達成 | -0.0473346704384312 | 0.009697911294642836 |
| order-string-all-ok | 達成 | -0.043492856551893055 | 0.010000658954959364 |
| order-string-always-error | 達成 | -0.04294930107425898 | 0.009741733106784523 |
| order-map-candidates | 達成 | -0.04634520993568003 | 0.009784860350191594 |
| order-map-all-ok | 達成 | -0.04088631027843803 | 0.009901322633959354 |
| order-map-always-error | 達成 | -0.0413604115601629 | 0.009855783206876368 |
| order-record-candidates | 達成 | -0.05584438191726804 | 0.01005938743473962 |
| order-record-all-ok | 達成 | -0.049735878594219685 | 0.009978880966082217 |
| order-record-always-error | 達成 | -0.049666016013361514 | 0.009953417000360787 |
| control-16.4 | 達成 | -0.01657732657622546 | 0.003315631311852485 |
| build-string-builder-0-0 | 達成 | -0.01600989804137498 | 0.003331662144046277 |
| build-string-builder-all-0-0 | 達成 | -0.01607468503061682 | 0.003332040458917618 |
| build-string-concatenate-0-0 | 達成 | -0.016291887615807354 | 0.003448418958578259 |
| build-string-join-0-0 | 達成 | -0.01608413294889033 | 0.003342772601172328 |
| build-string-builder-4-0 | 達成 | -0.017414877889677882 | 0.0035101269371807576 |
| build-string-builder-all-4-0 | 達成 | -0.016313893371261656 | 0.0033889266429468993 |
| build-string-concatenate-4-0 | 達成 | -0.015981993987224996 | 0.0033416280522942546 |
| build-string-join-4-0 | 達成 | -0.01608252990990877 | 0.00333424179116264 |
| build-list-builder-0-0 | 達成 | -0.016257773502729833 | 0.003358329995535314 |
| build-list-builder-all-0-0 | 達成 | -0.016210420872084796 | 0.0033585879951715473 |
| build-list-concatenate-0-0 | 達成 | -0.016088661970570683 | 0.00332850634586066 |
| build-list-fold-0-0 | 達成 | -0.016246738494373858 | 0.003512580250389874 |
| build-list-builder-4-0 | 達成 | -0.015745192067697644 | 0.003368562157265842 |
| build-list-builder-all-4-0 | 達成 | -0.015920830075629056 | 0.00336426894646138 |
| build-list-concatenate-4-0 | 達成 | -0.01539612899068743 | 0.0033660485874861482 |
| build-list-fold-4-0 | 達成 | -0.014737277175299823 | 0.003390078456141055 |
| build-bytes-builder-0-0 | 達成 | -0.01607618760317564 | 0.0033332019578665496 |
| build-bytes-builder-all-0-0 | 達成 | -0.01628607837483287 | 0.0033369146985933185 |
| build-bytes-concatenate-0-0 | 達成 | -0.016252158908173442 | 0.0033538954914547506 |
| build-bytes-builder-4-0 | 達成 | -0.0161927955923602 | 0.0033821472083218397 |
| build-bytes-builder-all-4-0 | 達成 | -0.015659923083148897 | 0.0033700876054354014 |
| build-bytes-concatenate-4-0 | 達成 | -0.016096017556264997 | 0.003423548198770732 |
| control-16.5 | 達成 | -0.01672161277383566 | 0.0033356230356730524 |
| build-string-repeat-0-0-r64-builder | 達成 | -0.01157855847850442 | 0.003533645102288574 |
| build-string-repeat-0-0-r128-builder | 達成 | -0.012938231928274035 | 0.0035393061465583743 |
| build-string-repeat-0-0-r64-builder-all | 達成 | -0.012818231480196118 | 0.0035278977593407035 |
| build-string-repeat-0-0-r128-builder-all | 達成 | -0.012915029074065387 | 0.003541274054441601 |
| build-string-repeat-0-0-r64-concatenate | 達成 | -0.012770680477842689 | 0.0035317094996571543 |
| build-string-repeat-0-0-r128-concatenate | 達成 | -0.014208783395588398 | 0.003660550492350012 |
| build-string-repeat-0-0-r64-join | 達成 | -0.012720937957055867 | 0.0035231626476161185 |
| build-string-repeat-0-0-r128-join | 達成 | -0.012901012552902102 | 0.0035554714500904087 |
| build-string-repeat-0-1-r64-builder | 達成 | -0.012543894350528717 | 0.0035323904477991166 |
| build-string-repeat-0-1-r128-builder | 達成 | -0.012768647400662303 | 0.003536632051691413 |
| build-string-repeat-0-4-r64-builder | 達成 | -0.01325906440615654 | 0.003572423185687512 |
| build-string-repeat-0-4-r128-builder | 達成 | -0.013453879510052502 | 0.0036125040031038226 |
| build-string-repeat-4-0-r64-builder | 達成 | -0.012741406448185444 | 0.003551300393883139 |
| build-string-repeat-4-0-r128-builder | 達成 | -0.01424703886732459 | 0.0036871636519208552 |
| build-string-repeat-4-0-r64-builder-all | 達成 | -0.013032208546064794 | 0.0035822856007143855 |
| build-string-repeat-4-0-r128-builder-all | 達成 | -0.012738768360577524 | 0.0035870105493813753 |
| build-string-repeat-4-0-r64-concatenate | 達成 | -0.012872889870777726 | 0.0035395414452068508 |
| build-string-repeat-4-0-r128-concatenate | 達成 | -0.012534727342426777 | 0.0035334310960024595 |
| build-string-repeat-4-0-r64-join | 達成 | -0.012804590864107013 | 0.003535308036953211 |
| build-string-repeat-4-0-r128-join | 達成 | -0.012876826105639338 | 0.0035466738976538182 |
| build-string-repeat-4-1-r64-builder | 達成 | -0.01270608906634152 | 0.003543555154465139 |
| build-string-repeat-4-1-r128-builder | 達成 | -0.012885144911706448 | 0.0035747652989812197 |
| build-string-repeat-4-4-r64-builder | 達成 | -0.012749149929732084 | 0.0035697739454917613 |
| build-string-repeat-4-4-r128-builder | 達成 | -0.012653391459025443 | 0.0035801803460344672 |
| build-string-single-all-0-0-r64-builder | 達成 | -0.012892138096503913 | 0.003541885002050549 |
| build-string-single-all-0-0-r128-builder | 達成 | -0.012849238468334079 | 0.003552909148856998 |
| build-string-single-all-4-0-r64-builder | 達成 | -0.012732369475997984 | 0.003535760403610766 |
| build-string-single-all-4-0-r128-builder | 達成 | -0.012543630553409457 | 0.003531482454854995 |
| build-string-prepared-0-0-r64-join | 達成 | -0.012995788594707847 | 0.0035388199612498283 |
| build-string-prepared-0-0-r128-join | 達成 | -0.01278646441642195 | 0.0035260273492895068 |
| build-string-prepared-4-0-r64-join | 達成 | -0.012581694056279957 | 0.0035224039107561115 |
| build-string-prepared-4-0-r128-join | 達成 | -0.01269155100453645 | 0.003529192099813372 |
| build-string-copy-only-0-1-r64-builder | 達成 | -0.012954109581187367 | 0.0035396915511228147 |
| build-string-copy-only-0-1-r128-builder | 達成 | -0.014162112143822014 | 0.0036852327059023085 |
| build-string-copy-only-0-4-r64-builder | 達成 | -0.013129910454154015 | 0.003586961643304676 |
| build-string-copy-only-0-4-r128-builder | 達成 | -0.013349327608011663 | 0.0036072650575079026 |
| build-string-copy-only-4-1-r64-builder | 達成 | -0.012777124880813062 | 0.003537133103236556 |
| build-string-copy-only-4-1-r128-builder | 達成 | -0.012680009473115206 | 0.003558399493340403 |
| build-string-copy-only-4-4-r64-builder | 達成 | -0.013145094038918614 | 0.003588634449988604 |
| build-string-copy-only-4-4-r128-builder | 達成 | -0.013246497488580644 | 0.003622093447484076 |
| build-list-repeat-0-0-r64-builder | 達成 | -0.028619377524591982 | 0.006109192047733814 |
| build-list-repeat-0-0-r128-builder | 達成 | -0.028826407971791923 | 0.0061297603067941965 |
| build-list-repeat-0-0-r64-builder-all | 達成 | -0.02864844852592796 | 0.006107716297265142 |
| build-list-repeat-0-0-r128-builder-all | 達成 | -0.02839288185350597 | 0.006117354845628142 |
| build-list-repeat-0-0-r64-concatenate | 達成 | -0.02870259655173868 | 0.006102384254336357 |
| build-list-repeat-0-0-r128-concatenate | 達成 | -0.028770514065399766 | 0.006115461199078709 |
| build-list-repeat-0-0-r64-fold | 達成 | -0.027801112621091306 | 0.006151470297481865 |
| build-list-repeat-0-0-r128-fold | 達成 | -0.027629686053842306 | 0.0061519151553511625 |
| build-list-repeat-0-1-r64-builder | 達成 | -0.02810632041655481 | 0.006086826650425792 |
| build-list-repeat-0-1-r128-builder | 達成 | -0.028418449452146888 | 0.006121289392467588 |
| build-list-repeat-0-4-r64-builder | 達成 | -0.028771325014531612 | 0.006138508953154088 |
| build-list-repeat-0-4-r128-builder | 達成 | -0.02894944546278566 | 0.006163885700516403 |
| build-list-repeat-4-0-r64-builder | 達成 | -0.028862052597105503 | 0.00617392749991268 |
| build-list-repeat-4-0-r128-builder | 達成 | -0.0285599798662588 | 0.006161409942433239 |
| build-list-repeat-4-0-r64-builder-all | 達成 | -0.028733482933603227 | 0.006183318246621639 |
| build-list-repeat-4-0-r128-builder-all | 達成 | -0.02904307853896171 | 0.006216747756116092 |
| build-list-repeat-4-0-r64-concatenate | 達成 | -0.02805179508868605 | 0.006193060346413404 |
| build-list-repeat-4-0-r128-concatenate | 達成 | -0.028987257508561015 | 0.006320006505120546 |
| build-list-repeat-4-0-r64-fold | 達成 | -0.0273192236199975 | 0.0061227529076859355 |
| build-list-repeat-4-0-r128-fold | 達成 | -0.027395871467888355 | 0.006206671404652298 |
| build-list-repeat-4-1-r64-builder | 達成 | -0.02870132843963802 | 0.006153980840463192 |
| build-list-repeat-4-1-r128-builder | 達成 | -0.02875976054929197 | 0.006166234647389502 |
| build-list-repeat-4-4-r64-builder | 達成 | -0.029183595557697117 | 0.006197313102893532 |
| build-list-repeat-4-4-r128-builder | 達成 | -0.028914033086039126 | 0.006196105259004981 |
| build-list-single-all-0-0-r64-builder | 達成 | -0.028670827276073396 | 0.006105537188705057 |
| build-list-single-all-0-0-r128-builder | 達成 | -0.028620114899240434 | 0.0061094034928828485 |
| build-list-single-all-4-0-r64-builder | 達成 | -0.028441916219890118 | 0.006117201060988009 |
| build-list-single-all-4-0-r128-builder | 達成 | -0.028731765458360314 | 0.006141276599373669 |
| build-list-prepared-0-0-r64-return | 達成 | -0.028598655480891466 | 0.006077663647010923 |
| build-list-prepared-0-0-r128-return | 達成 | -0.028694993467070162 | 0.006083277240395546 |
| build-list-prepared-4-0-r64-return | 達成 | -0.028580170939676464 | 0.006072943250183017 |
| build-list-prepared-4-0-r128-return | 達成 | -0.028501838445663452 | 0.0060850728536024695 |
| build-list-copy-only-0-1-r64-builder | 達成 | -0.028666454134508967 | 0.00612252545543015 |
| build-list-copy-only-0-1-r128-builder | 達成 | -0.028675647801719606 | 0.0061163606354966765 |
| build-list-copy-only-0-4-r64-builder | 達成 | -0.028861252474598587 | 0.006142438447568566 |
| build-list-copy-only-0-4-r128-builder | 達成 | -0.028770799632184207 | 0.006144699756987393 |
| build-list-copy-only-4-1-r64-builder | 達成 | -0.029221984557807446 | 0.0061949389055371284 |
| build-list-copy-only-4-1-r128-builder | 達成 | -0.028185463161207736 | 0.006130350905004889 |
| build-list-copy-only-4-4-r64-builder | 達成 | -0.029044491820968688 | 0.006173098192084581 |
| build-list-copy-only-4-4-r128-builder | 達成 | -0.029012996470555663 | 0.006226679251994938 |
| build-bytes-repeat-0-0-r64-builder | 達成 | -0.012686813599430025 | 0.003537616657558829 |
| build-bytes-repeat-0-0-r128-builder | 達成 | -0.012751894886605442 | 0.0035656054969877005 |
| build-bytes-repeat-0-0-r64-builder-all | 達成 | -0.01271719008218497 | 0.0035490168957039714 |
| build-bytes-repeat-0-0-r128-builder-all | 達成 | -0.012696863268502057 | 0.003569717286154628 |
| build-bytes-repeat-0-0-r64-concatenate | 達成 | -0.01278697233647108 | 0.00353992038872093 |
| build-bytes-repeat-0-0-r128-concatenate | 達成 | -0.012668101582676172 | 0.0035553770023398104 |
| build-bytes-repeat-0-1-r64-builder | 達成 | -0.012700532912276685 | 0.0035383855924010278 |
| build-bytes-repeat-0-1-r128-builder | 達成 | -0.012800153461284935 | 0.003558055846951902 |
| build-bytes-repeat-0-4-r64-builder | 達成 | -0.012691507465206087 | 0.003549719252623618 |
| build-bytes-repeat-0-4-r128-builder | 達成 | -0.011617236072197556 | 0.003583479847293347 |
| build-bytes-repeat-4-0-r64-builder | 達成 | -0.01276172953657806 | 0.003552833606954664 |
| build-bytes-repeat-4-0-r128-builder | 達成 | -0.013980732881464064 | 0.003872568893712014 |
| build-bytes-repeat-4-0-r64-builder-all | 達成 | -0.012645542854443192 | 0.003619627142325044 |
| build-bytes-repeat-4-0-r128-builder-all | 達成 | -0.012686903472058475 | 0.00365431965328753 |
| build-bytes-repeat-4-0-r64-concatenate | 達成 | -0.01226961100474 | 0.003608501597773284 |
| build-bytes-repeat-4-0-r128-concatenate | 達成 | -0.012379789724946022 | 0.00364580046152696 |
| build-bytes-repeat-4-1-r64-builder | 達成 | -0.011437416076660156 | 0.0035617697518318895 |
| build-bytes-repeat-4-1-r128-builder | 達成 | -0.012968414463102818 | 0.0036139800446107987 |
| build-bytes-repeat-4-4-r64-builder | 達成 | -0.012542200973257422 | 0.00356800404842943 |
| build-bytes-repeat-4-4-r128-builder | 達成 | -0.012898221961222589 | 0.0036068507935851815 |
| build-bytes-single-all-0-0-r64-builder | 達成 | -0.012537780567072332 | 0.0035403504967689518 |
| build-bytes-single-all-0-0-r128-builder | 達成 | -0.012882536393590271 | 0.003551170288119465 |
| build-bytes-single-all-4-0-r64-builder | 達成 | -0.01273308100644499 | 0.0035473267431370917 |
| build-bytes-single-all-4-0-r128-builder | 達成 | -0.011424346826970577 | 0.003553588583599776 |
| build-bytes-prepared-0-0-r64-concatenate | 達成 | -0.012636226136237383 | 0.0035376460175029936 |
| build-bytes-prepared-0-0-r128-concatenate | 達成 | -0.01130074099637568 | 0.0035496667958796026 |
| build-bytes-prepared-4-0-r64-concatenate | 達成 | -0.012692511081695557 | 0.00354836059268564 |
| build-bytes-prepared-4-0-r128-concatenate | 達成 | -0.012639004504308105 | 0.0035584360943175853 |
| build-bytes-copy-only-0-1-r64-builder | 達成 | -0.012846530531533062 | 0.0035575503134168684 |
| build-bytes-copy-only-0-1-r128-builder | 達成 | -0.012521575554274023 | 0.0035488683497533202 |
| build-bytes-copy-only-0-4-r64-builder | 達成 | -0.013049028464592993 | 0.0035855294438079 |
| build-bytes-copy-only-0-4-r128-builder | 達成 | -0.013058561482466757 | 0.0035996551043353977 |
| build-bytes-copy-only-4-1-r64-builder | 達成 | -0.012716676574200392 | 0.003551855101250112 |
| build-bytes-copy-only-4-1-r128-builder | 達成 | -0.012462999438866973 | 0.003530997200869024 |
| build-bytes-copy-only-4-4-r64-builder | 達成 | -0.01316909200977534 | 0.0035966705414466563 |
| build-bytes-copy-only-4-4-r128-builder | 達成 | -0.012878360110335052 | 0.0035891089588403705 |
| runtime-fib | 達成 | -0.014380662585608661 | 0.004044498701114208 |
| runtime-loop | 達成 | -0.015735674067400396 | 0.005807091051246971 |
| runtime-list | 達成 | -0.011270114104263484 | 0.0070603422587737445 |
| runtime-tree | 達成 | -0.013095488422550261 | 0.00404174184659496 |
| runtime-eval | 達成 | -0.01332349213771522 | 0.004968223557807506 |
| runtime-string | 達成 | -0.012816660106182098 | 0.003679556807037443 |
| runtime-println | 達成 | -0.012808615574613214 | 0.0036918839090503753 |
| runtime-lines | 達成 | -0.01795200805645436 | 0.004066276852972806 |
| patterns-empty | 達成 | -0.011638551484793425 | 0.0025873701088130474 |
| patterns-empty-run | 達成 | -0.016632508602924645 | 0.003325797896832228 |
| patterns-integer-4 | 達成 | -0.011131961015053093 | 0.0026112241088412703 |
| patterns-string-4 | 達成 | -0.01116360747255385 | 0.0026107940473593773 |
| patterns-tree-4 | 達成 | -0.015915361931547523 | 0.003451879438944161 |
| codegen-empty | 達成 | -0.017263005021959543 | 0.003383216646034271 |
| codegen-let-4 | 達成 | -0.016404738766141236 | 0.0033618164830841128 |
| codegen-typeck-chain-4 | 達成 | -0.010911632678471506 | 0.0025721672573126853 |
| codegen-typeck-arithmetic-400 | 達成 | -0.004687051870860159 | 0.003517971292603761 |
| codegen-irenv-empty | 達成 | 6.781856063753366e-05 | 0.002 |
| codegen-irenv-4 | 判定不能 | None | 0.002 |
| codegen-holes-1-direct | 達成 | -0.01286263344809413 | 0.003504151699598879 |
| codegen-holes-1-direct-r64 | 達成 | -0.012969254981726408 | 0.0035040947026573122 |
| codegen-holes-1-direct-r128 | 達成 | -0.011697289533913136 | 0.003502437099814415 |
| codegen-holes-1-indirect | 達成 | -0.011745080002583563 | 0.0035081499023362998 |
| codegen-holes-1-indirect-r64 | 達成 | -0.013124903896823525 | 0.0035282145487144593 |
| codegen-holes-1-indirect-r128 | 達成 | -0.012862605857662857 | 0.0035118103958666326 |
| bridge-empty | 判定不能 | None | 0.002 |
| bridge-shared-4 | 判定不能 | None | 0.002 |
| bridge-nodes-4 | 判定不能 | None | None |
| bridge-nodes-8 | 判定不能 | None | None |
| external-tests-control-1 | 達成 | -0.016442587599158287 | 0.0033400306012481454 |
| external-tests-control-2 | 達成 | -0.016655350918881595 | 0.0033835578477010133 |
| external-tests-normal-1 | 達成 | -0.015774206491187215 | 0.004030913393944502 |
| external-tests-normal-2 | 達成 | -0.01619783358182758 | 0.003936184558551758 |
| external-tests-adapter-1 | 達成 | -0.01621737703680992 | 0.004623311804607511 |
| external-tests-adapter-2 | 達成 | -0.01620813738554716 | 0.004661147249862552 |
| external-tests-multiple-entry | 達成 | -0.03066704992670566 | 0.006990657502319664 |
| external-tests-doc | 達成 | -0.03219226887449622 | 0.007009039446711541 |
| external-tests-stateful | 達成 | -0.016036565881222486 | 0.005002753692679107 |
| external-tests-adapter-two-keys | 達成 | -0.018403102876618505 | 0.006266200391110033 |
| external-tests-no-external | 達成 | -0.0166032153647393 | 0.0037011708947829905 |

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
    "verify": 2.6406062848400325,
    "cli": 3.9857177946250886,
    "warmup": 1.029177965130657,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 6.255707624135539,
    "cli": 8.782766323536634,
    "warmup": 2.4115846168715507,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 5.745076999999583,
    "cli": 15.274574669077992,
    "warmup": 5.750756785273552,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 31.215926250908524,
    "cli": 32.71462031430565,
    "warmup": 9.412399722496048,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.5235083638690412,
    "cli": 0.8909616828896105,
    "warmup": 0.22560819843783975,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 1.616276360116899,
    "cli": 2.2815940903965384,
    "warmup": 0.5577446995303035,
    "probe_warmup": 0.007608637912198901,
    "rss": 0,
    "stages": 0.014897434506565332,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.011170515092089772,
    "cli": 0.28983218339271843,
    "warmup": 0.010954721830785275,
    "probe_warmup": 0.011341501027345657,
    "rss": 0,
    "stages": 0.022978084394708276,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.8470490511972457,
    "cli": 2.7991254134103656,
    "warmup": 0.8441344127058983,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 1.6963655855506659
  },
  "runtime": {
    "verify": 0.6330069650430232,
    "cli": 2.0744418462272733,
    "warmup": 0.6351256812922657,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
