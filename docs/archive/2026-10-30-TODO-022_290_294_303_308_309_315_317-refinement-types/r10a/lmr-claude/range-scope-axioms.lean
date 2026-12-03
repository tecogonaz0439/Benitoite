import Benitoite.Release.Refinement.RangeScopedRuntime

/-! 段 M・N で追加した主な補題の公理の確認。 -/
open Benitoite.Release.Refinement
#print axioms Ty.rawMapRanges_congr_of_rangesScoped
#print axioms Eff.rawMapRanges_congr_of_rangesScoped
#print axioms Tel.rawMapRanges_congr_of_rangesScoped
#print axioms Val.RangesScoped.mapRangesN_congr
#print axioms Comp.RangesScoped.mapRangesN_congr
#print axioms Val.RangesScoped.rangeIndep
#print axioms Val.SourceScoped.rangesScoped
#print axioms Comp.SourceScoped.rangesScoped
#print axioms Program.WellFormed.def_body_instR_rangesScoped
#print axioms Capture.RangesClosed.rangeIndep
#print axioms Program.WellFormed.def_rangeClosure
