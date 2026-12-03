private def negativeTables : List (String × List ExternalEntry × String) :=
  let badUses := fun name uses => (name, rows nestedHeader uses, "external resource uses mismatch")
  [badUses "different-use-id" (nestedUses.map fun u => { u with typeId := ⟨1⟩ }),
   badUses "borrowed-result" (nestedUses.map fun u => { u with mode := .borrow }),
   badUses "owned-argument" (nestedUses.map fun u => { u with mode := .own }),
   badUses "truncated-path" (nestedUses.map fun u => { u with path := [.value, .element, .field "Box.Full" 1] }),
   badUses "missing-use" (nestedUses.take 1),
   ("surplus-use", rows { pureHeader with eff := state } [⟨.result, [], .own, ⟨0⟩⟩], "external resource uses mismatch"),
   ("duplicate-use", rows nestedHeader (nestedUses ++ nestedUses), "duplicate external resource use"),
   ("unknown-type", rows { nestedHeader with ret := nested 99 } nestedUses, "unknown external type ID: 99"),
   ("different-component", rows { nestedHeader with ret := nested 2 } nestedUses, "external type belongs to a different component: 2"),
   ("type-arguments", rows { nestedHeader with ret := .external 0 [intTy] } nestedUses, "external type argument count mismatch: 0"),
   ("type-arity", .type 3 4 "Generic" 1 7 :: rows nestedHeader nestedUses, "nonzero external type arity: 3"),
   ("duplicate-type", .type 0 4 "AliasA" 0 7 :: rows nestedHeader nestedUses, "duplicate external declaration ID"),
   ("duplicate-function", rows nestedHeader nestedUses ++ [.function 0 4 "other" pureHeader []], "duplicate external declaration ID"),
   ("missing-state", rows { nestedHeader with eff := [] } nestedUses, "external signature effect mismatch"),
   ("extra-effect", rows { nestedHeader with eff := state ++ [.name "Other" .top] } nestedUses, "external signature effect mismatch"),
   ("pure-state", rows { pureHeader with eff := state } [], "external signature effect mismatch"),
   ("path-bases", rows { pureHeader with ret := box .pathBases } [], "unsupported external ABI type")]

def replayMain (output : String) : IO Unit := do
  let dir : System.FilePath := output
  IO.FS.createDirAll dir
  IO.FS.writeFile (dir / "builtins.json") ((toJson builtins).compress ++ "\n")
  for (name, table, expected) in negativeTables do
    let original := input pureHeader 1 table
    IO.FS.writeFile (dir / (name ++ ".json")) ((toJson original).compress ++ "\n")
    match prepare original with
    | .error e =>
      unless e == expected do throw (IO.userError s!"{name}: expected {expected}, got {e}")
      IO.println s!"{name}: {e}"
    | .ok _ => throw (IO.userError s!"{name}: unexpected success")

