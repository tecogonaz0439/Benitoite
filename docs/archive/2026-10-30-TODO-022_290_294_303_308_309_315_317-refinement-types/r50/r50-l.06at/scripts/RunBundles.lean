import Benitoite.Exchange.StandardBodyBundles.Bundle1
import Benitoite.Exchange.StandardBodyBundles.Bundle2
import Benitoite.Exchange.StandardBodyBundles.Bundle3
import Benitoite.Exchange.StandardBodyBundles.Bundle4
import Benitoite.Exchange.StandardBodyBundles.Bundle5
import Benitoite.Exchange.StandardBodyBundles.Bundle6
import Benitoite.Exchange.StandardBodyBundles.Bundle7
import Benitoite.Exchange.StandardBodyBundles.Bundle8

/-! R50-L.06at の一時実行器。束ごとに `StandardBodyBundles.check` と `Summary.agrees` を呼ぶ。
束 7 だけは R50-L.06ak の二つの固定証明書を付ける。 -/

open Lean Benitoite.Exchange Benitoite.Exchange.StandardBodyBundles
open Benitoite.Release.Refinement

private def contradictLength (index : Nat) : Refutation :=
  .consume (.derive (.combine [(index, 1), (10, 1)] ⟨List.replicate 10 0, -1⟩)
    (.closeLinear 11))

private def branchCertificate : Certificate :=
  .refute ((List.range 20).foldl (fun proof _ => .consume proof)
    (.cases (.consume (.closeAtom 3 10))
      (.cases (.cases (contradictLength 5) (contradictLength 4))
        (.cases (contradictLength 7) (contradictLength 6)))))

private def withCertificates (m : Material) : Except String Material := do
  let original ← m.input.getObjValAs? (List LogicCertificateEntry) "logicCertificates"
  unless original.isEmpty do throw "expected the unmodified capture with no logic certificates"
  let path := [0, 11, 1, 0, 0, 1, 1, 0, 0]
  let entries : List LogicCertificateEntry :=
    [⟨path, 1, branchCertificate, []⟩, ⟨path, 5, branchCertificate, []⟩]
  return {m with input := m.input.setObjVal! "logicCertificates" (toJson entries)}

private def total (c : Counts) : Nat := c.functions + c.accessors + c.methods + c.implementations

private def counts (c : Counts) : String :=
  s!"functions={c.functions} accessors={c.accessors} methods={c.methods} implementations={c.implementations} parents={c.parents}"

def main (args : List String) : IO UInt32 := do
  let [n, input, builtins, operators] := args | throw (IO.userError "usage: runBundles N input builtins operators")
  let bundles := [Bundle1.bundle, Bundle2.bundle, Bundle3.bundle, Bundle4.bundle, Bundle5.bundle,
    Bundle6.bundle, Bundle7.bundle, Bundle8.bundle]
  let some k := n.toNat? | throw (IO.userError "invalid bundle number")
  let some b := bundles[k - 1]? | throw (IO.userError "unknown bundle")
  let loaded ← load input builtins operators
  let m ← if k == 7 then IO.ofExcept (withCertificates loaded) else pure loaded
  let start ← IO.monoNanosNow
  match check b m with
  | .error e =>
    IO.println s!"bundle {b.name}: check failed: {e}"
    return 1
  | .ok s =>
    let stop ← IO.monoNanosNow
    IO.println s!"bundle {b.name}: rows={b.rows.length} selected={s.selected} core={s.core} ns={stop - start}"
    IO.println s!"  realized: {counts s.realized}"
    IO.println s!"  accepted: {counts s.accepted}"
    IO.println s!"  rejected items: {s.rejected}"
    IO.println s!"  totals: realized={total s.realized} accepted={total s.accepted} deferred={s.rejected.length}"
    IO.println s!"  agrees with the bundle file: {s.agrees b}"
    return if s.agrees b then 0 else 1
