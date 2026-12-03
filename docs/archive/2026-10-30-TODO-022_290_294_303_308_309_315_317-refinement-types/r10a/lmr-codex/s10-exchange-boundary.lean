import Benitoite.Exchange.Syntax

open Lean Benitoite.Exchange

-- 現行の空列の式を実際に復号し、同じpayloadへ新しい欄を足すと拒否する。
#eval do
  let cases : List (String × Benitoite.Exchange.Expr) := [
    ("methName", .methName (.local 0) "m" [] [] [] [] [] []),
    ("opName", .opName "o" []),
    ("opDicts", .opDicts "o" [] [] [] [] [])]
  for (tag, expr) in cases do
    let original := encodeExpr expr
    let .ok _ := decodeExpr original | throw (IO.userError s!"old expression rejected: {tag}")
    let .ok payload := original.getObjVal? tag | throw (IO.userError "missing payload")
    let .ok obj := payload.getObj? | throw (IO.userError "not an object")
    for ranges in [Json.arr #[], Json.arr #[Json.mkObj [("rvar", toJson (0 : Nat))]]] do
      let extended := Json.mkObj [(tag, Json.mkObj (obj.toArray.toList ++ [("ranges", ranges)]))]
      match decodeExpr extended with
      | .error message =>
          if message != s!"unsupported {tag} field: ranges" then throw (IO.userError message)
      | .ok _ => throw (IO.userError s!"new range field silently accepted: {tag}")
    IO.println s!"{tag}: old accepted; empty/nonempty new range fields rejected"
  let original := encodeSurfaceClause (.mk (.user "o") 0 0 .empty 0 none)
  let .ok _ := decodeSurfaceClause original | throw (IO.userError "old clause rejected")
  let .ok obj := original.getObj? | throw (IO.userError "clause is not an object")
  for n in [0, 1] do
    let extended := Json.mkObj (obj.toArray.toList ++ [("nranges", toJson n)])
    match decodeSurfaceClause extended with
    | .error message =>
        if message != "unsupported surface clause field: nranges" then throw (IO.userError message)
    | .ok _ => throw (IO.userError "new binder count silently accepted")
  IO.println "clause: old accepted; zero/nonzero new binder fields rejected"
