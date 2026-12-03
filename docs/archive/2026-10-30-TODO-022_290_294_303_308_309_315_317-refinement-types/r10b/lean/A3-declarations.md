# 段A3の追加した定義・補題の言明

開始版`f6708d194482150cb9ce4ead6659d793a9f5e106`にない名前を記す。旧は「なし」、新は以下の言明である。privateの補助は公開の読者の公理依存に含める。既存の変更はresults.mdの旧・新の表に記す。

## ValueSlotSyntax.lean

```lean
def termFree (i : Nat) (t : Term) : Bool
```

```lean
def predFree (i : Nat) (p : Pred) : Bool
```

```lean
def image (i : Nat) (u : Term) (j : Nat) : Option Term
```

```lean
def replaceTerm (i : Nat) (u t : Term) : Term
```

```lean
def replacePred (i : Nat) (u : Term) (p : Pred) : Pred
```

```lean
def measured (s : «Sort») (m : Measure) : Bool
```

```lean
def integerPosition (s : «Sort») (i : Nat) (t : Term) : Bool
```

```lean
def directPosition (i : Nat) (t : Term) : Bool
```

```lean
instance scalarDecidable (s : «Sort») : Decidable (FieldRelation.Scalar s)
```

```lean
def retainableAt (s : «Sort») (cs : List ConName) (i : Nat) (p : Pred) : Bool
```

```lean
theorem replaceTerm_free {i u t} (h : termFree i t = true) : replaceTerm i u t = t
```

```lean
theorem replacePred_free {i u p} (h : predFree i p = true) : replacePred i u p = p
```

```lean
def hasPremise (facts : List Pred) (p : Pred) : Bool
```

```lean
def transferCheck (facts : List Pred) (s : «Sort») (cs : List ConName)
    (i : Nat) (p : Pred) (u : Term) (goal : Pred) : Bool
```

## ValueSlotSound.lean

```lean
theorem measured_sound {s m a b ν η} (hm : measured s m = true)
    (h : (predBind ν (fieldRelation s [] none a b)).interpret η = true) :
    integerAs η (termBind ν (.measure m a)) = integerAs η (termBind ν (.measure m b))
```

```lean
theorem measured_sound_cs {s cs m a b ν η} (hm : measured s m = true)
    (h : (predBind ν (fieldRelation s cs none a b)).interpret η = true) :
    integerAs η (termBind ν (.measure m a)) = integerAs η (termBind ν (.measure m b))
```

```lean
theorem integerPosition_sound {s cs i u t ν η} (hp : integerPosition s i t = true)
    (hr : (predBind ν (fieldRelation s cs none (.var i) u)).interpret η = true) :
    integerAs η (termBind ν t) = integerAs η (termBind ν (replaceTerm i u t))
```

```lean
theorem directPosition_relation {s cs i u t ν η} (hp : directPosition i t = true)
    (hr : (predBind ν (fieldRelation s cs none (.var i) u)).interpret η = true) :
    (fieldRelation s cs none (termBind ν t) (termBind ν (replaceTerm i u t))).interpret η = true
```

```lean
theorem retainableAt_sound {s cs i u p ν η} (hp : retainableAt s cs i p = true)
    (hr : (predBind ν (fieldRelation s cs none (.var i) u)).interpret η = true) :
    (predBind ν p).interpret η = (predBind ν (replacePred i u p)).interpret η
```

```lean
theorem hasPremise_sound {facts p ν η} (h : hasPremise facts p = true)
    (hf : ∀ q ∈ facts, (predBind ν q).interpret η = true) :
    (predBind ν p).interpret η = true
```

```lean
theorem transferCheck_sound {facts s cs i p u goal ν η}
    (h : transferCheck facts s cs i p u goal = true)
    (hf : ∀ q ∈ facts, (predBind ν q).interpret η = true) :
    (predBind ν goal).interpret η = true
```

## ValueSlotStable.lean

```lean
private theorem image_free {i j u} (hu : termFree j u = true) {k v}
    (hk : k ≠ j) (hv : image i u k = some v) : v.VarsIn (· ≠ j)
```

```lean
theorem termFree_replace {i j u t} (ht : termFree j t = true) (hu : termFree j u = true) :
    termFree j (replaceTerm i u t) = true
```

```lean
theorem predFree_replace {i j u p} (hp : predFree j p = true) (hu : termFree j u = true) :
    predFree j (replacePred i u p) = true
```

```lean
theorem directPosition_replace {i j u t} (hij : i ≠ j) (hu : termFree j u = true)
    (ht : directPosition j t = true) : directPosition j (replaceTerm i u t) = true
```

```lean
private theorem integerPosition_free {s j t} (h : termFree j t = true) :
    integerPosition s j t = true
```

```lean
private theorem retainableAt_free {s cs j p} (h : predFree j p = true) :
    retainableAt s cs j p = true
```

```lean
theorem integerPosition_replace {s i j u t} (hij : i ≠ j) (hu : termFree j u = true)
    (ht : integerPosition s j t = true) : integerPosition s j (replaceTerm i u t) = true
```

```lean
theorem retainableAt_replace {s cs i j u p} (hij : i ≠ j) (hu : termFree j u = true)
    (hp : retainableAt s cs j p = true) : retainableAt s cs j (replacePred i u p) = true
```

```lean
private theorem image_total (i u t) :
    termBind? (image i u) t = some (termBind (image i u) t)
```

```lean
theorem replacePred_commute {i j u v p} (hij : i ≠ j)
    (hu : termFree j u = true) (hv : termFree i v = true) :
    replacePred j v (replacePred i u p) = replacePred i u (replacePred j v p)
```

## Surface/CheckOuterValues.lean

```lean
def Slot.retainable (slot : Slot) (p : Pred) : Bool
```

```lean
def retainableLayer (slots : List Slot) (p : Pred) : Bool
```

```lean
def slots (D : Declarations) (n : Nat) (types : List Ty) (terms : List (Option Term)) : List Slot
```

```lean
def valueSlotsFree (n c : Nat) : Ty → Bool
    | .refined a p => valueSlotsFree n c a && decide (p.VarsIn (fun i => i < c+1 ∨ c+n+1 ≤ i))
    | .data _ as | .tapp _ as | .external _ as => typesSlotsFree n c as
    | .list a | .reference a | .lazy a | .set a | .dict _ a => valueSlotsFree n c a
    | .fn _ ps r e => typesSlotsFree n c ps && valueSlotsFree n c r && effectSlotsFree n c e
    | .cont b t e => valueSlotsFree n c b && valueSlotsFree n c t && effectSlotsFree n c e
    | .map a b => valueSlotsFree n c a && valueSlotsFree n c b
    | .dependentFn t => telSlotsFree n c t
    | _ => true
  def typesSlotsFree (n c : Nat) : List Ty → Bool
    | [] => true
    | a :: as => valueSlotsFree n c a && typesSlotsFree n c as
  def effectSlotsFree (n c : Nat) : Eff → Bool
    | .mk _ fs => typesSlotsFree n c fs
  def telSlotsFree (n c : Nat) : Tel → Bool
    | .done r e => valueSlotsFree n c r && effectSlotsFree n c e
    | .param _ a t => valueSlotsFree n c a && telSlotsFree n (c+1) t
end

def dropBound (n : Nat) : Ty → Ty
  | .refined a p =>
      if decide (p.VarsIn (fun i => i = 0 ∨ n < i)) then .refined (dropBound n a) p else dropBound n a
  | a => a

def outerType (n : Nat) (a : Ty) : Ty
```

```lean
def typesSlotsFree (n c : Nat) : List Ty → Bool
    | [] => true
    | a :: as => valueSlotsFree n c a && typesSlotsFree n c as
  def effectSlotsFree (n c : Nat) : Eff → Bool
    | .mk _ fs => typesSlotsFree n c fs
  def telSlotsFree (n c : Nat) : Tel → Bool
    | .done r e => valueSlotsFree n c r && effectSlotsFree n c e
    | .param _ a t => valueSlotsFree n c a && telSlotsFree n (c+1) t
end

def dropBound (n : Nat) : Ty → Ty
  | .refined a p =>
      if decide (p.VarsIn (fun i => i = 0 ∨ n < i)) then .refined (dropBound n a) p else dropBound n a
  | a => a

def outerType (n : Nat) (a : Ty) : Ty
```

```lean
def effectSlotsFree (n c : Nat) : Eff → Bool
    | .mk _ fs => typesSlotsFree n c fs
  def telSlotsFree (n c : Nat) : Tel → Bool
    | .done r e => valueSlotsFree n c r && effectSlotsFree n c e
    | .param _ a t => valueSlotsFree n c a && telSlotsFree n (c+1) t
end

def dropBound (n : Nat) : Ty → Ty
  | .refined a p =>
      if decide (p.VarsIn (fun i => i = 0 ∨ n < i)) then .refined (dropBound n a) p else dropBound n a
  | a => a

def outerType (n : Nat) (a : Ty) : Ty
```

```lean
def telSlotsFree (n c : Nat) : Tel → Bool
    | .done r e => valueSlotsFree n c r && effectSlotsFree n c e
    | .param _ a t => valueSlotsFree n c a && telSlotsFree n (c+1) t
end

def dropBound (n : Nat) : Ty → Ty
  | .refined a p =>
      if decide (p.VarsIn (fun i => i = 0 ∨ n < i)) then .refined (dropBound n a) p else dropBound n a
  | a => a

def outerType (n : Nat) (a : Ty) : Ty
```

```lean
def dropBound (n : Nat) : Ty → Ty
  | .refined a p =>
      if decide (p.VarsIn (fun i => i = 0 ∨ n < i)) then .refined (dropBound n a) p else dropBound n a
  | a => a

def outerType (n : Nat) (a : Ty) : Ty
```

```lean
def outerType (n : Nat) (a : Ty) : Ty
```

```lean
def transferred (slot : Slot) (p : Pred) : Pred
```

```lean
def simultaneousImage (slots : List Slot) (i : Nat) : Option Term
```

```lean
def replaceLayer (slots : List Slot) (p : Pred) : Pred
```

```lean
def transferActions (p : Pred) : List StepAccounting.Action
```

```lean
def identityProof (p : Pred) : LogicCertificate
```

```lean
def retainedLayerCertificate (slot : Slot) (p : Pred) : LogicCertificate
```

```lean
def transferLayer (a : Ty) (p : Pred) : List Slot → Pred × LeCertificate
  | [] => (p, .refl (.refined a p))
  | slot :: rest =>
      let q
```

```lean
def closeLayers (slots : List Slot) : Ty → Ty × LeCertificate
  | .refined a p =>
      let (b,inner)
```

```lean
def eligible (n : Nat) (types : List Ty) (terms : List (Option Term)) (a : Ty) : Bool
```

```lean
def outerValues? (D : Declarations) (n : Nat) (types : List Ty)
    (terms : List (Option Term)) (a : Ty) : Option (Ty × LeCertificate)
```

```lean
def outerTypeWithValues (D : Declarations) (n : Nat) (types : List Ty)
    (terms : List (Option Term)) (a : Ty) : Ty
```

```lean
def certificateQueries (Γ : Ctx) (Φ : List Pred) (path : List Nat) : LeCertificate → LeCertificate
  | .trans a b => .trans (certificateQueries Γ Φ path a) (certificateQueries Γ Φ path b)
  | .refine c p q proof =>
      .refine (certificateQueries Γ Φ path c) p q
        {proof with query := some ⟨path, p :: assumptions Γ Φ c.source, q⟩}
  | .introduce a p proof =>
      .introduce a p {proof with query := some ⟨path, assumptions Γ Φ a, p⟩}
  | c => c

/-- 新候補、A2Lの候補、ordinaryの順で実際のcheckerへ渡す。 -/
def preferClosing {ε α : Type} (test : α → Bool) (preferred : Except ε α)
    (middle legacy : Unit → Except ε α) : Except ε α
```

```lean
def preferClosing {ε α : Type} (test : α → Bool) (preferred : Except ε α)
    (middle legacy : Unit → Except ε α) : Except ε α
```

```lean
theorem preferClosing_legacy {ε α : Type} (test : α → Bool) (preferred : Except ε α)
    (middle legacy : Unit → Except ε α) (v : α)
    (hl : legacy () = .ok v) (hc : test v = true) :
    ∃ result, preferClosing test preferred middle legacy = .ok result ∧ test result = true
```

```lean
theorem preferClosing_middle {ε α : Type} (test : α → Bool) (preferred : Except ε α)
    (middle legacy : Unit → Except ε α) (v : α)
    (hm : middle () = .ok v) (hc : test v = true) :
    ∃ result, preferClosing test preferred middle legacy = .ok result ∧ test result = true
```

## Surface/CheckOuterValuesFree.lean

```lean
private theorem up_agrees {n c ξ ζ}
    (h : ∀ i, i < c ∨ c+n ≤ i → ξ i = ζ i) :
    ∀ i, i < c+1 ∨ c+n+1 ≤ i → valueUp ξ i = valueUp ζ i
```

```lean
theorem valueSlotsFree_rename {n c a} (h : valueSlotsFree n c a = true)
      (ξ ζ : Nat → Nat) (agree : ∀ i, i < c ∨ c+n ≤ i → ξ i = ζ i) :
      a.renameValues ξ = a.renameValues ζ
```

```lean
theorem typesSlotsFree_rename {n c as} (h : typesSlotsFree n c as = true)
      (ξ ζ : Nat → Nat) (agree : ∀ i, i < c ∨ c+n ≤ i → ξ i = ζ i) :
      renameValueTys ξ as = renameValueTys ζ as
```

```lean
theorem effectSlotsFree_rename {n c e} (h : effectSlotsFree n c e = true)
      (ξ ζ : Nat → Nat) (agree : ∀ i, i < c ∨ c+n ≤ i → ξ i = ζ i) :
      Eff.renameValues ξ e = Eff.renameValues ζ e
```

```lean
theorem telSlotsFree_rename {n c t} (h : telSlotsFree n c t = true)
      (ξ ζ : Nat → Nat) (agree : ∀ i, i < c ∨ c+n ≤ i → ξ i = ζ i) :
      t.renameValues ξ = t.renameValues ζ
```

```lean
theorem valueSlotsFree_roundtrip {n c a} (h : valueSlotsFree n c a = true) :
    (a.renameValues (unshiftValue n c)).shiftV n c = a
```

## Surface/CheckOuterValuesSound.lean

```lean
theorem retainableLayer_perm {xs ys : List Slot} (h : xs.Perm ys) (p : Pred) :
    retainableLayer xs p = retainableLayer ys p
```

```lean
theorem transferLayer_source (a : Ty) (p : Pred) (xs : List Slot) :
    (transferLayer a p xs).2.source = .refined a p
```

```lean
theorem transferLayer_target (a : Ty) (p : Pred) (xs : List Slot) :
    (transferLayer a p xs).2.target = .refined a (transferLayer a p xs).1
```

```lean
theorem closeLayers_source (xs : List Slot) (a : Ty) :
    (closeLayers xs a).2.source = a
```

```lean
theorem closeLayers_target (xs : List Slot) (a : Ty) :
    (closeLayers xs a).2.target = (closeLayers xs a).1
```

```lean
theorem closeLayers_core (xs : List Slot) (a : Ty) :
    (closeLayers xs a).1.core = a.core
```

```lean
theorem outerValues_endpoints {D n types terms a result cert}
    (h : outerValues? D n types terms a = some (result,cert)) :
    cert.source = a ∧ cert.target = result.shiftV n 0
```

```lean
theorem outerValues_sound {D n types terms a result cert atoms P Γ Φ limit}
    (h : outerValues? D n types terms a = some (result,cert))
    (support : cert.Supported atoms)
    (checked : cert.check atoms P Γ Φ limit = true) :
    Ty.LeQ P Γ Φ a (result.shiftV n 0)
```

```lean
theorem slots_unique (D : Declarations) (n : Nat) (types : List Ty) (terms : List (Option Term))
    {a b : Slot} (ha : a ∈ slots D n types terms) (hb : b ∈ slots D n types terms)
    (hi : a.index = b.index) : a = b
```

```lean
theorem simultaneousImage_perm {xs ys : List Slot} (h : xs.Perm ys)
    (unique : ∀ a ∈ xs, ∀ b ∈ xs, a.index = b.index → a = b) :
    simultaneousImage xs = simultaneousImage ys
```

```lean
theorem replaceLayer_slots_perm (D : Declarations) (n : Nat) (types : List Ty)
    (terms : List (Option Term)) {xs : List Slot} (h : (slots D n types terms).Perm xs) (p : Pred) :
    replaceLayer (slots D n types terms) p = replaceLayer xs p
```

```lean
theorem replacePred_self (i : Nat) (p : Pred) : replacePred i (.var i) p = p
```

```lean
theorem transferCheck_complete {facts s cs i p u}
    (retained : retainableAt s cs i p = true)
    (source : hasPremise facts p = true)
    (relation : hasPremise facts (fieldRelation s cs none (.var i) u) = true) :
    transferCheck facts s cs i p u (replacePred i u p) = true
```

```lean
theorem hasPremise_mem {facts : List Pred} {p : Pred} (h : p ∈ facts) :
    hasPremise facts p = true
```

```lean
theorem transferLeaf_check {facts s cs i p u}
    (retained : retainableAt s cs i p = true)
    (source : hasPremise facts p = true)
    (relation : hasPremise facts (fieldRelation s cs none (.var i) u) = true) :
    (Certificate.leaf ⟨replacePred i u p, .valueSlotTransfer s cs i p,[u],[]⟩).check
      facts (replacePred i u p) = true
```

```lean
theorem transferLeaf_complete (facts : List Pred) (s : «Sort») (cs : List ConName)
    (i : Nat) (p : Pred) (u : Term) (retained : retainableAt s cs i p = true) :
    (Certificate.leaf ⟨replacePred i u p, .valueSlotTransfer s cs i p,[u],[]⟩).check
      (p :: fieldRelation s cs none (.var i) u :: facts) (replacePred i u p) = true
```

```lean
private theorem term_varsTrue (t : Term) : t.VarsIn (fun _ => True)
```

```lean
private theorem slot_varsTrue (o : Option Term) : varsInSlot (fun _ => True) o
```

```lean
private theorem slots_varsTrue (os : List (Option Term)) : varsInSlots (fun _ => True) os
```

```lean
theorem lifted_image_free (n j : Nat) (t : Term) (hj : j ≤ n) :
    termFree j (termBind (fun i => some (.var (i+n+1))) t) = true
```

## Surface/OuterValueExamples.lean

```lean
private def int : Ty
```

```lean
private def one : Expr
```

```lean
private def two : Expr
```

```lean
private def equalTo (u : Term) : Ty
```

```lean
private def builtins : Builtins
```

```lean
private def identity : FunDecl
```

```lean
private def sum : FunDecl
```

```lean
private def nanIdentity : FunDecl
```

```lean
private def input : Check.Input
```

```lean
private def call (e : Expr) : Expr
```

```lean
private def checked (q : Check.Input) (Γ : Ctx) (e : Expr) (target : Ty) : Bool
```

```lean
private def checkedOpen (q : Check.Input) (Γ : Ctx) (e : Expr) (target : Ty) (allowed : Eff := Eff.empty) : Bool
```

```lean
private def checkedExpected (q : Check.Input) (e : Expr) (target : Ty) (allowed : Eff) : Bool
```

```lean
private def inferredLegacy (e : Expr) (target : Ty) : Bool
```

```lean
theorem literal_result :
    checked input [] (call one) (equalTo (.integer 1)) = true ∧
    checkedOpen input [] (call one) (equalTo (.integer 1)) = true ∧
    inferredLegacy (call one) int = true
```

```lean
theorem caller_local :
    checked input [some int] (call (.local 0)) (equalTo (.var 1)) = true ∧
    checkedOpen input [some int] (call (.local 0)) (equalTo (.var 1)) = true
```

```lean
private def namedSum : Expr
```

```lean
theorem named_result :
    checked input [] namedSum (equalTo (.add (.integer 2) (.integer 1))) = true ∧
    checkedOpen input [] namedSum (equalTo (.add (.integer 2) (.integer 1))) = true
```

```lean
theorem non_value_drops :
    checked input [] (call (.block (.last one))) int = true ∧
    checked input [] (call (.block (.last one))) (equalTo (.integer 1)) = false
```

```lean
theorem pipe_result :
    checked input [] (.pipe one (.funName "id" [] [])) (equalTo (.integer 1)) = true ∧
    checkedOpen input [] (.pipe one (.funName "id" [] [])) (equalTo (.integer 1)) = true
```

```lean
theorem external_table_independent :
    checked {input with logicCertificates := fun path _ => if path = [18] then some {certificate := .use 999, actions := []} else none}
      [] (call one) (equalTo (.integer 1)) = true
```

```lean
theorem nan_result :
    checked input [] (.call (.funName "nan" [] []) [some "n"] [0]
      (.cons (.literal (.float32 0x7fc00001)) .nil))
      (.refined (.base .float32) (.floatClass .binary32 .nan (.float32 0x7fc00001))) = true
```

```lean
private def dynamic : Expr
```

```lean
private def dynamicType : Ty
```

```lean
theorem dynamic_result :
    checked input [some dynamicType] dynamic (equalTo (.integer 1)) = true ∧
    checkedOpen input [some dynamicType] dynamic (equalTo (.integer 1)) = true ∧
    checked input [some dynamicType] (.pipe one (.local 0)) (equalTo (.integer 1)) = true
```

```lean
private def pipedSum (f : Expr) : Expr
```

```lean
private def sumType : Ty
```

```lean
theorem piped_call_result :
    checked input [] (pipedSum (.funName "sum" [] []))
      (equalTo (.add (.integer 2) (.integer 1))) = true ∧
    checked input [some sumType] (pipedSum (.local 0))
      (equalTo (.add (.integer 2) (.integer 1))) = true
```

```lean
private def material : CheckTables.Materials
```

```lean
private def acceptance : CheckAccept.AcceptInput
```

```lean
private def inferredProgram : Option Program
```

```lean
theorem program_accepted :
    (match inferredProgram with
     | none => false
     | some p => (CheckAccept.checkProgramAccepted (material.input input) acceptance p).toBool) = true
```

```lean
theorem effect_widening :
    checkedExpected input (call one) (equalTo (.integer 1)) (Eff.singleFail int) = true ∧
    checkedOpen input [] (call one) (equalTo (.integer 1)) (Eff.singleFail int) = true
```

```lean
theorem named_original_local :
    checked input [some int]
      (.call (.funName "sum" [] []) [some "b",some "a"] [1,0]
        (.cons (.local 0) (.cons two .nil)))
      (equalTo (.add (.integer 2) (.var 1))) = true
```

```lean
theorem low_budget_fallback :
    checked {input with proofSteps := 0} [] (call one) int = true
```

## Surface/OuterValueCases.lean

```lean
private def int : Ty
```

```lean
private def builtins : Builtins
```

```lean
private def input : Check.Input
```

```lean
private def observation (arg result : Ty) (predicate : Pred) : Bool
```

```lean
theorem measurements :
    observation (.base .character) int (.eq (.var 0) (.measure .characterCode (.var 1))) = true ∧
    observation (.base .string) int (.eq (.var 0) (.measure .stringBytes (.var 1))) = true ∧
    observation (.base .string) int (.eq (.var 0) (.measure .stringCharacters (.var 1))) = true ∧
    observation (.list int) int (.eq (.var 0) (.measure .listLength (.var 1))) = true ∧
    observation .bytes int (.eq (.var 0) (.measure .bytesLength (.var 1))) = true ∧
    observation (.map int int) int (.eq (.var 0) (.measure .mapSize (.var 1))) = true ∧
    observation (.set int) int (.eq (.var 0) (.measure .setSize (.var 1))) = true
```

```lean
theorem scalar_and_data :
    observation (.base .string) (.base .unit) (.charactersIn (.var 1) 'a' 'z') = true ∧
    observation (.base .character) (.base .unit) (.compare .character .lt (.var 1) (.character 'd')) = true ∧
    observation (.base .decimal) (.base .unit) (.compare .decimal .le (.decimal 3 0) (.var 1)) = true ∧
    observation (.base .float) (.base .unit) (.floatClass .binary64 .negativeZero (.var 1)) = true ∧
    observation (.base .float32) (.base .unit) (.or (.floatClass .binary32 .nan (.var 1))
      (.not (.compare .float32 .eq (.var 1) (.float32 0)))) = true ∧
    observation (.data "Choice" []) (.base .unit) (.constructorIs (.var 1) "First") = true
```

```lean
private def slot (i : Nat) (s : «Sort») (u : Term) : Slot
```

```lean
theorem simultaneous_original_images :
    replaceLayer [slot 1 .integer (.var 4),slot 2 .integer (.integer 7)]
      (.eq (.var 1) (.var 2)) = .eq (.var 4) (.integer 7) ∧
    replaceLayer [slot 2 .integer (.integer 7),slot 1 .integer (.var 4)]
      (.eq (.var 1) (.var 2)) = .eq (.var 4) (.integer 7)
```

```lean
theorem whole_layer_drop :
    outerTypeWithValues input.D 1 [.base .decimal] [some (.decimal 2 0)]
      (.refined int (.and (.le (.integer 0) (.var 0)) (.decimalRepresented (.var 1)))) = int ∧
    outerTypeWithValues input.D 1 [.base .decimal] [some (.decimal 2 0)]
      (.refined (.refined int (.le (.integer 0) (.var 0))) (.decimalRepresented (.var 1))) =
      .refined int (.le (.integer 0) (.var 0))
```

```lean
theorem rejected_positions :
    ValueSlot.retainableAt .data ["First","Second"] 1 (.eq (.var 0) (.field ⟨"Choice","First",0,.integer⟩ (.var 1))) = false ∧
    ValueSlot.retainableAt .data ["First","Second"] 1 (.constructorIs (.var 1) "Missing") = false ∧
    ValueSlot.retainableAt .list [] 1 (.member .path (.var 1) .top) = false
```

```lean
theorem nested_fallback_and_binders :
    (outerValues? input.D 1 [int] [some (.integer 1)]
      (.list (.refined int (.eq (.var 0) (.var 1))))).isSome = false ∧
    valueSlotsFree 1 0 (.dependentFn (.param "own" int
      (.done (.refined int (.eq (.var 0) (.var 1))) Eff.empty))) = true ∧
    outerTypeWithValues input.D 1 [int] [some (.integer 1)]
      (.list (.refined int (.eq (.var 0) (.var 1)))) =
      outerType 1 (.list (.refined int (.eq (.var 0) (.var 1))))
```

```lean
theorem open_ranges :
    outerTypeWithValues input.D 1 [int] [some (.integer 1)]
      (.refined (.scoped "Scope.PathIn" .path (.rvar 0)) (.eq (.integer 1) (.var 1))) =
      .refined (.scoped "Scope.PathIn" .path (.rvar 0)) (.eq (.integer 1) (.integer 1))
```

```lean
theorem forged_transfer :
    (PreparedLeaf.mk (.eq (.var 0) (.integer 1)) (.valueSlotTransfer .integer [] 1 (.eq (.var 0) (.var 1)))
      [.integer 1] []).checkRaw [.eq (.var 0) (.var 1)] = false ∧
    (PreparedLeaf.mk (.eq (.var 0) (.integer 2)) (.valueSlotTransfer .integer [] 1 (.eq (.var 0) (.var 1)))
      [.integer 2] []).checkRaw [.eq (.var 0) (.var 1), .eq (.var 1) (.integer 1)] = false ∧
    (PreparedLeaf.mk (.decimalRepresented (.decimal 1 0)) (.valueSlotTransfer .decimal [] 1 (.decimalRepresented (.var 1)))
      [.decimal 1 0] []).checkRaw [.decimalRepresented (.var 1), fieldRelation .decimal [] none (.var 1) (.decimal 1 0)] = false
```

```lean
private def rangeCall : Bool
```

```lean
theorem open_range_call : rangeCall = true
```

## 既存ファイルに追加した内部補助

旧はなし。公開の読者の公理依存で監査する。

### PreparedLeafSyntax.lean:slotPredicateDecidableEq

```lean
private def slotPredicateDecidableEq (p q : Pred) : Decidable (p = q)
```

### Surface/CheckInfer.lean:closeCallResult

```lean
private def closeCallResult (q : Check.Input) (certs : Certificates) (env : Ctx)
    (facts : List Pred) (path : List Nat) (n : Nat) (types : List Ty)
    (terms : List (Option Term)) (r : Ty) : Ty × LeCertificate
```

### Surface/CheckOpenInfer.lean:closeCallResult

```lean
private def closeCallResult (q : Check.Input) (certs : Certificates) (env : Ctx)
    (facts : List Pred) (path : List Nat) (n : Nat) (types : List Ty)
    (terms : List (Option Term)) (r : Ty) : Ty × LeCertificate
```
