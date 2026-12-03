import Benitoite.Release.Refinement.StandardDecimal

open Benitoite.Release.Refinement
open Benitoite.Release.Refinement.StandardScalar

private def isTrue : Outcome → Bool
  | .val (.const (.boolean true)) => true
  | _ => false

-- IEEE 754 のビット列と分類を、閉じた値に対する標準の応答で確かめる。
#guard [(0x7fc00000, FloatClass.nan), (0, .positiveZero), (0x80000000, .negativeZero),
  (0x7f800000, .positiveInfinity), (0xff800000, .negativeInfinity)].all
  (fun (bits, kind) => isTrue (float32ClassReply kind bits))
#guard [(0x7ff8000000000000, FloatClass.nan), (0, .positiveZero),
  (0x8000000000000000, .negativeZero), (0x7ff0000000000000, .positiveInfinity),
  (0xfff0000000000000, .negativeInfinity)].all
  (fun (bits, kind) => isTrue (float64ClassReply kind bits))
#guard isTrue (float32CompareReply .eq 0 0x80000000)
#guard isTrue (float64CompareReply .eq 0 0x8000000000000000)
#guard isTrue (float32CompareReply .ne 0x7fc00000 0x7fc00000)
#guard isTrue (float64CompareReply .ne 0x7ff8000000000000 0x7ff8000000000000)

#guard decimalChecked 79228162514264337593543950335 0 ==
  some (79228162514264337593543950335, 0)
#guard (decimalChecked 79228162514264337593543950336 0).isNone
#guard (decimalChecked 1 29).isNone
#guard match decimalRoundReply 125 2 1 .halfToEven with
  | .val (.const (.decimal 12 1)) => true
  | _ => false
#guard match decimalRoundReply 79228162514264337593543950335 0 1 .halfToEven with
  | .err "DecimalOverflow" => true
  | _ => false

#eval "Float classifications: 10; Float comparisons: 4; Decimal checks: 5"
