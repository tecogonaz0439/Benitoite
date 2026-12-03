# 段01の検査コマンド

全て `<repo>/formal` で実行した。単一コマンドは外側の監視で40分を上限にした。200,000 bytesを超えた生ログは指定の外部控えに置き、本書からリンクしない。

## s01-review-witness.log

```sh
lake build Benitoite.Release.Refinement.ExternalRangeWitness Benitoite.Release.Refinement.ExternalRangeModelWitness
```

外側の終了値0、外側時間90.286秒。

## s01-context-base.log

```sh
lake build Benitoite.Release.Refinement.ContextNormEqBase
```

外側の終了値0、外側時間0.725秒。

## s01-context-transport.log

```sh
lake build Benitoite.Release.Refinement.ContextNormTransport
```

外側の終了値1、外側時間5.077秒。

## s01-annotation-01.log

```sh
lake build Benitoite.Release.Refinement.AnnotationNormalize
```

外側の終了値1、外側時間5.938秒。

## s01-context-transport-02.log

```sh
lake build Benitoite.Release.Refinement.ContextNormTransport Benitoite.Release.Refinement.ContextNormEq Benitoite.Release.Refinement.Surface.NormalContext
```

外側の終了値1、外側時間5.095秒。

## s01-annotation-02.log

```sh
lake build Benitoite.Release.Refinement.AnnotationNormalize
```

外側の終了値0、外側時間0.569秒。

## s01-context-transport-03.log

```sh
lake build Benitoite.Release.Refinement.ContextNormTransport Benitoite.Release.Refinement.ContextNormEq Benitoite.Release.Refinement.Surface.NormalContext
```

外側の終了値0、外側時間14.113秒。

## s01-default-build.log

```sh
/usr/bin/time -l python3 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/time-build.py
```

外側の終了値1、外側時間1139.385秒。

timeのsysctl拒否による終了1と、helperのlake_exitを分けて判定する。

## s01-range-base.log

```sh
lake build Benitoite.Release.Refinement.RangeScopedCodeBase Benitoite.Release.Refinement.AnnotationNormalize Benitoite.Release.Refinement.RangeScopedCode Benitoite.Release.Refinement.RangeCommute
```

外側の終了値0、外側時間4.329秒。

## s01-default-build-final.log

```sh
/usr/bin/time -l python3 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/time-build.py
```

外側の終了値1、外側時間1228.641秒。

timeのsysctl拒否による終了1と、helperのlake_exitを分けて判定する。

## s01-annotation-final.log

```sh
lake build Benitoite.Release.Refinement.AnnotationNormalize
```

外側の終了値0、外側時間0.61秒。

## s01-default-build-confirm.log

```sh
/usr/bin/time -l python3 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/time-build.py
```

外側の終了値1、外側時間1.486秒。

timeのsysctl拒否による終了1と、helperのlake_exitを分けて判定する。

## s01-work.log

```sh
../scripts/check.sh --level work --base 63a65a93a --only formal_build
```

外側の終了値0、外側時間0.405秒。

## s01-axioms.log

```sh
lake env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/axioms.lean
```

外側の終了値0、外側時間0.936秒。
