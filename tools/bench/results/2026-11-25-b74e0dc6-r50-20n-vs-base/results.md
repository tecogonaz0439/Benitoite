# 版どうしの性能比較

候補: `b74e0dc6918890b5867955f1cd7a459a6451b916`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.009702 | 0.000197 |
| functions-main-0-0 | after | 0.009511 | 0.000190 |
| functions-main-0-1 | before | 0.009734 | 0.000179 |
| functions-main-0-1 | after | 0.009858 | 0.000519 |
| functions-main-64-0 | before | 0.010089 | 0.000390 |
| functions-main-64-0 | after | 0.010089 | 0.000394 |
| functions-main-256-0 | before | 0.011678 | 0.000238 |
| functions-main-256-0 | after | 0.011499 | 0.000166 |
| functions-main-1000-0 | before | 0.016985 | 0.000285 |
| functions-main-1000-0 | after | 0.017233 | 0.000207 |
| functions-main-1000-1 | before | 0.017466 | 0.000935 |
| functions-main-1000-1 | after | 0.017727 | 0.000233 |
| functions-args-0-0 | before | 0.009905 | 0.000269 |
| functions-args-0-0 | after | 0.009471 | 0.000337 |
| functions-args-0-1 | before | 0.009851 | 0.000302 |
| functions-args-0-1 | after | 0.009616 | 0.000589 |
| functions-args-1000-0 | before | 0.025686 | 0.000634 |
| functions-args-1000-0 | after | 0.025074 | 0.000592 |
| functions-args-1000-1 | before | 0.025307 | 0.000496 |
| functions-args-1000-1 | after | 0.025271 | 0.000481 |
| functions-modules-0-0 | before | 0.009688 | 0.000866 |
| functions-modules-0-0 | after | 0.009445 | 0.000222 |
| functions-modules-0-1 | before | 0.009503 | 0.000205 |
| functions-modules-0-1 | after | 0.009568 | 0.000391 |
| functions-modules-1000-0 | before | 0.018361 | 0.000378 |
| functions-modules-1000-0 | after | 0.018193 | 0.000631 |
| functions-modules-1000-1 | before | 0.018107 | 0.000229 |
| functions-modules-1000-1 | after | 0.018233 | 0.000428 |
| existing-fib | before | 0.011161 | 0.000204 |
| existing-fib | after | 0.011295 | 0.000395 |
| existing-loop | before | 0.011244 | 0.000700 |
| existing-loop | after | 0.011352 | 0.000347 |
| existing-string | before | 0.011714 | 0.000335 |
| existing-string | after | 0.011076 | 0.000438 |
| higher-0-0 | before | 0.009811 | 0.000160 |
| higher-0-0 | after | 0.009880 | 0.000367 |
| higher-1-0 | before | 0.009962 | 0.000225 |
| higher-1-0 | after | 0.009611 | 0.000303 |
| classes-0 | before | 0.012398 | 0.000276 |
| classes-0 | after | 0.012210 | 0.000410 |
| higher-0-300 | before | 0.030449 | 0.000303 |
| higher-0-300 | after | 0.029179 | 0.000757 |
| higher-1-300 | before | 0.034238 | 0.000828 |
| higher-1-300 | after | 0.033731 | 0.000687 |
| classes-300 | before | 0.041502 | 0.000538 |
| classes-300 | after | 0.039583 | 0.000491 |
| depth-0-8 | before | 0.010777 | 0.000476 |
| depth-0-8 | after | 0.010667 | 0.000333 |
| depth-1-8 | before | 0.011054 | 0.000363 |
| depth-1-8 | after | 0.011135 | 0.000293 |
| f1-nofail-call | before | 0.010497 | 0.000457 |
| f1-nofail-call | after | 0.009851 | 0.000260 |
| f1-join-effects | before | 0.009811 | 0.000822 |
| f1-join-effects | after | 0.009741 | 0.000303 |
| control-16.3 | before | 0.009614 | 0.000559 |
| control-16.3 | after | 0.009615 | 0.000294 |
| interval-bind-64 | before | 0.009949 | 0.000528 |
| interval-bind-64 | after | 0.009847 | 0.000350 |
| interval-bind-256 | before | 0.010513 | 0.000154 |
| interval-bind-256 | after | 0.010407 | 0.000463 |
| interval-add-64 | before | 0.009894 | 0.000217 |
| interval-add-64 | after | 0.010211 | 0.000101 |
| interval-add-256 | before | 0.012470 | 0.000515 |
| interval-add-256 | after | 0.012688 | 0.001257 |
| interval-flow-64 | before | 0.011331 | 0.000268 |
| interval-flow-64 | after | 0.010907 | 0.000544 |
| interval-flow-256 | before | 0.015712 | 0.000343 |
| interval-flow-256 | after | 0.015905 | 0.000222 |
| interval-range-0 | before | 0.013020 | 0.000543 |
| interval-range-0 | after | 0.012780 | 0.000375 |
| interval-range-64 | before | 0.025396 | 0.000153 |
| interval-range-64 | after | 0.025485 | 0.000543 |
| interval-range-256 | before | 0.065254 | 0.000850 |
| interval-range-256 | after | 0.064056 | 0.000906 |
| interval-http-0 | before | 0.012980 | 0.000418 |
| interval-http-0 | after | 0.012447 | 0.000259 |
| interval-http-64 | before | 0.017829 | 0.000487 |
| interval-http-64 | after | 0.017260 | 0.000407 |
| interval-http-256 | before | 0.029159 | 0.000547 |
| interval-http-256 | after | 0.028355 | 0.001218 |
| interval-width-Integer8-64 | before | 0.011171 | 0.000251 |
| interval-width-Integer8-64 | after | 0.011161 | 0.000217 |
| interval-width-Integer8-256 | before | 0.016251 | 0.000462 |
| interval-width-Integer8-256 | after | 0.016408 | 0.000527 |
| interval-width-Integer16-64 | before | 0.011607 | 0.000743 |
| interval-width-Integer16-64 | after | 0.011390 | 0.000337 |
| interval-width-Integer16-256 | before | 0.016169 | 0.001343 |
| interval-width-Integer16-256 | after | 0.015855 | 0.000383 |
| interval-width-Integer32-64 | before | 0.011572 | 0.000720 |
| interval-width-Integer32-64 | after | 0.011015 | 0.000261 |
| interval-width-Integer32-256 | before | 0.016666 | 0.000387 |
| interval-width-Integer32-256 | after | 0.016201 | 0.000175 |
| interval-width-Integer64-64 | before | 0.011340 | 0.000147 |
| interval-width-Integer64-64 | after | 0.011065 | 0.000340 |
| interval-width-Integer64-256 | before | 0.016408 | 0.000441 |
| interval-width-Integer64-256 | after | 0.016330 | 0.000148 |
| interval-width-UnsignedInteger16-64 | before | 0.011180 | 0.000191 |
| interval-width-UnsignedInteger16-64 | after | 0.011058 | 0.000360 |
| interval-width-UnsignedInteger16-256 | before | 0.016050 | 0.000247 |
| interval-width-UnsignedInteger16-256 | after | 0.015682 | 0.000374 |
| interval-width-UnsignedInteger32-64 | before | 0.011103 | 0.000227 |
| interval-width-UnsignedInteger32-64 | after | 0.011027 | 0.000455 |
| interval-width-UnsignedInteger32-256 | before | 0.015965 | 0.000709 |
| interval-width-UnsignedInteger32-256 | after | 0.015736 | 0.000460 |
| interval-width-UnsignedInteger64-64 | before | 0.011290 | 0.000375 |
| interval-width-UnsignedInteger64-64 | after | 0.011095 | 0.000273 |
| interval-width-UnsignedInteger64-256 | before | 0.015792 | 0.000244 |
| interval-width-UnsignedInteger64-256 | after | 0.015764 | 0.000273 |
| property-seven-24-20-1000-all-ok | before | 0.025948 | 0.000196 |
| property-seven-24-20-1000-all-ok | after | 0.025738 | 0.000529 |
| property-seven-24-20-1000-always-error | before | 0.024830 | 0.000603 |
| property-seven-24-20-1000-always-error | after | 0.024698 | 0.001124 |
| property-distinct-24-20-1000-all-ok | before | 0.025545 | 0.000476 |
| property-distinct-24-20-1000-all-ok | after | 0.024798 | 0.000496 |
| property-distinct-24-20-1000-always-error | before | 0.024821 | 0.000743 |
| property-distinct-24-20-1000-always-error | after | 0.024601 | 0.000332 |
| property-zero-24-20-1000-all-ok | before | 0.025738 | 0.000910 |
| property-zero-24-20-1000-all-ok | after | 0.025533 | 0.000402 |
| property-zero-24-20-1000-always-error | before | 0.024945 | 0.000502 |
| property-zero-24-20-1000-always-error | after | 0.024374 | 0.000552 |
| property-max-24-20-1000-all-ok | before | 0.026528 | 0.000730 |
| property-max-24-20-1000-all-ok | after | 0.025890 | 0.000611 |
| property-max-24-20-1000-always-error | before | 0.024652 | 0.000317 |
| property-max-24-20-1000-always-error | after | 0.024646 | 0.000427 |
| order-string-candidates | before | 0.022434 | 0.000258 |
| order-string-candidates | after | 0.022078 | 0.000756 |
| order-string-all-ok | before | 0.024948 | 0.000977 |
| order-string-all-ok | after | 0.023988 | 0.000620 |
| order-string-always-error | before | 0.024720 | 0.000382 |
| order-string-always-error | after | 0.023833 | 0.000337 |
| order-map-candidates | before | 0.023142 | 0.000408 |
| order-map-candidates | after | 0.022673 | 0.000485 |
| order-map-all-ok | before | 0.025590 | 0.000333 |
| order-map-all-ok | after | 0.025439 | 0.000348 |
| order-map-always-error | before | 0.025485 | 0.000550 |
| order-map-always-error | after | 0.025209 | 0.000402 |
| order-record-candidates | before | 0.020492 | 0.001592 |
| order-record-candidates | after | 0.020130 | 0.000984 |
| order-record-all-ok | before | 0.022456 | 0.000360 |
| order-record-all-ok | after | 0.022270 | 0.000506 |
| order-record-always-error | before | 0.022561 | 0.000286 |
| order-record-always-error | after | 0.022228 | 0.000206 |
| patterns-integer-100 | before | 0.011212 | 0.000300 |
| patterns-integer-100 | after | 0.011014 | 0.000261 |
| codegen-let-100 | before | 0.012841 | 0.000633 |
| codegen-let-100 | after | 0.012259 | 0.000417 |
| external-tests-normal-1 | before | 0.012935 | 0.000321 |
| external-tests-normal-1 | after | 0.012839 | 0.000518 |
| runtime-fib-short | before | 0.014133 | 0.000300 |
| runtime-fib-short | after | 0.014153 | 0.000351 |
| runtime-loop-short | before | 0.018896 | 0.000330 |
| runtime-loop-short | after | 0.018787 | 0.000309 |
| runtime-list-short | before | 0.030862 | 0.000784 |
| runtime-list-short | after | 0.030533 | 0.000684 |
| runtime-tree-short | before | 0.014970 | 0.000340 |
| runtime-tree-short | after | 0.014759 | 0.000204 |
| runtime-eval-short | before | 0.018373 | 0.000225 |
| runtime-eval-short | after | 0.018038 | 0.001181 |
| runtime-string-short | before | 0.013330 | 0.001548 |
| runtime-string-short | after | 0.013364 | 0.003167 |
| runtime-println-short | before | 0.013408 | 0.000327 |
| runtime-println-short | after | 0.013169 | 0.000422 |
| runtime-lines-short | before | 0.012952 | 0.000396 |
| runtime-lines-short | after | 0.012827 | 0.000148 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| runtime_compilations | count | external-tests-normal-1 | before | 5 | 1 | 0 |
| component_keys | count | external-tests-normal-1 | before | 5 | 1 | 0 |
| runtime_compilations | count | external-tests-normal-1 | after | 5 | 1 | 0 |
| component_keys | count | external-tests-normal-1 | after | 5 | 1 | 0 |

## 比較状態と機能

```json
{
  "commits": {
    "before": "00afbf01e334c946b10ac6c6810338078ff770fc",
    "after": "b74e0dc6918890b5867955f1cd7a459a6451b916"
  },
  "features": {
    "before": {
      "shrink_steps": true,
      "builders": true,
      "timing_probe": false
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
      "state": "before",
      "reason": "missing features: timing_probe"
    },
    {
      "case": "bridge-shared-8",
      "state": "after",
      "reason": "missing features: timing_probe"
    }
  ],
  "unavailable_probes": {
    "before": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite-perf-fix/target/bench/builds/00afbf01e334c946b10ac6c6810338078ff770fc-default/build.log",
    "after": "public API helper build failed (1); see /Users/tecogonaz/src/Benitoite-perf-fix/target/bench/builds/b74e0dc6918890b5867955f1cd7a459a6451b916-default/build.log"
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
| functions-main-1000-0 | 判定不能 | None | 0.002 |
| functions-main-1000-1 | 判定不能 | None | 0.002 |
| functions-args-0-0 | 判定不能 | None | 0.002 |
| functions-args-0-1 | 判定不能 | None | 0.002 |
| functions-args-1000-0 | 判定不能 | None | 0.0025686040999998386 |
| functions-args-1000-1 | 判定不能 | None | 0.0025306750000000378 |
| functions-modules-0-0 | 判定不能 | None | 0.002 |
| functions-modules-0-1 | 判定不能 | None | 0.002 |
| functions-modules-1000-0 | 判定不能 | None | 0.002 |
| functions-modules-1000-1 | 判定不能 | None | 0.002 |
| existing-fib | 判定不能 | None | 0.002 |
| existing-loop | 判定不能 | None | 0.002 |
| existing-string | 判定不能 | None | 0.002 |
| higher-0-0 | 判定不能 | None | 0.002 |
| higher-1-0 | 判定不能 | None | 0.002 |
| classes-0 | 判定不能 | None | 0.002 |
| higher-0-300 | 達成 | -0.001270375000000712 | 0.003044925000000021 |
| higher-1-300 | 判定不能 | None | 0.0034238249999999585 |
| classes-300 | 達成 | -0.0019194589999997902 | 0.00415021669999991 |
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
| interval-flow-256 | 判定不能 | None | 0.002 |
| interval-range-0 | 判定不能 | None | 0.002 |
| interval-range-64 | 判定不能 | None | 0.002539587500000096 |
| interval-range-256 | 判定不能 | None | 0.0065254041999999405 |
| interval-http-0 | 判定不能 | None | 0.002 |
| interval-http-64 | 判定不能 | None | 0.002 |
| interval-http-256 | 判定不能 | None | 0.002915925000000286 |
| interval-width-Integer8-64 | 判定不能 | None | 0.002 |
| interval-width-Integer8-256 | 判定不能 | None | 0.002 |
| interval-width-Integer16-64 | 判定不能 | None | 0.002 |
| interval-width-Integer16-256 | 判定不能 | None | 0.002 |
| interval-width-Integer32-64 | 判定不能 | None | 0.002 |
| interval-width-Integer32-256 | 判定不能 | None | 0.002 |
| interval-width-Integer64-64 | 判定不能 | None | 0.002 |
| interval-width-Integer64-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger16-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger32-256 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-64 | 判定不能 | None | 0.002 |
| interval-width-UnsignedInteger64-256 | 判定不能 | None | 0.002 |
| property-seven-24-20-1000-all-ok | 判定不能 | None | 0.002594837499999869 |
| property-seven-24-20-1000-always-error | 判定不能 | None | 0.0024829584000002573 |
| property-distinct-24-20-1000-all-ok | 判定不能 | None | 0.0025545042000000963 |
| property-distinct-24-20-1000-always-error | 判定不能 | None | 0.002482095899999948 |
| property-zero-24-20-1000-all-ok | 判定不能 | None | 0.0025737917000000724 |
| property-zero-24-20-1000-always-error | 判定不能 | None | 0.002494450000000015 |
| property-max-24-20-1000-all-ok | 判定不能 | None | 0.0026528416999997972 |
| property-max-24-20-1000-always-error | 判定不能 | None | 0.002465154200000086 |
| order-string-candidates | 判定不能 | None | 0.002243375000000114 |
| order-string-all-ok | 判定不能 | None | 0.002494837499999747 |
| order-string-always-error | 達成 | -0.0008868749999990655 | 0.002471966699999939 |
| order-map-candidates | 判定不能 | None | 0.002314187500000031 |
| order-map-all-ok | 判定不能 | None | 0.002559025000000048 |
| order-map-always-error | 判定不能 | None | 0.0025484708999997 |
| order-record-candidates | 判定不能 | None | 0.0020491916000001 |
| order-record-all-ok | 判定不能 | None | 0.0022455500000003073 |
| order-record-always-error | 判定不能 | None | 0.0022560708000000317 |
| build-string-builder-8-0 | 判定不能 | None | None |
| build-string-builder-all-8-0 | 判定不能 | None | None |
| build-string-concatenate-8-0 | 判定不能 | None | None |
| build-string-join-8-0 | 判定不能 | None | None |
| build-list-builder-8-0 | 判定不能 | None | None |
| build-list-builder-all-8-0 | 判定不能 | None | None |
| build-list-concatenate-8-0 | 判定不能 | None | None |
| build-list-fold-8-0 | 判定不能 | None | None |
| build-bytes-builder-8-0 | 判定不能 | None | None |
| build-bytes-builder-all-8-0 | 判定不能 | None | None |
| build-bytes-concatenate-8-0 | 判定不能 | None | None |
| runtime-fib-short | 判定不能 | None | 0.002 |
| runtime-loop-short | 判定不能 | None | 0.002 |
| runtime-list-short | 判定不能 | None | 0.0030862083000000595 |
| runtime-tree-short | 判定不能 | None | 0.002 |
| runtime-eval-short | 判定不能 | None | 0.002 |
| runtime-string-short | 判定不能 | None | 0.002 |
| runtime-println-short | 判定不能 | None | 0.002 |
| runtime-lines-short | 判定不能 | None | 0.002 |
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
    "verify": 0.4746865840000001,
    "cli": 4.035977001000001,
    "warmup": 0.4710144980000024,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 1.260942167,
    "cli": 9.828342787999997,
    "warmup": 1.2378265839999827,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 0.8596556250000003,
    "cli": 5.96607395800001,
    "warmup": 0.827311250999994,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.04904104200000026,
    "cli": 0.2094250829999993,
    "warmup": 0.02268749999999997,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.025055749999999932,
    "cli": 0.23781408400000004,
    "warmup": 0.025376749999999504,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 9.791999999730905e-06,
    "cli": 3.2920000023750617e-06,
    "warmup": 0,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.026153708999999914,
    "cli": 0.23710250000000244,
    "warmup": 0.025773707999999118,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.13174412400000435
  },
  "runtime": {
    "verify": 0.27654458299999995,
    "cli": 2.2359124589999997,
    "warmup": 0.2754605389999991,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
