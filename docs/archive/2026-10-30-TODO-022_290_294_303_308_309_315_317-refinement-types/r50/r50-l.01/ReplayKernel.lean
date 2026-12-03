import ReplayInput

namespace R50L01
open Benitoite.Release.Refinement

theorem replay_checked_pair :
    CertificateKernel.check (Pred.ofConjuncts premises) goal (certificate (-2)) = true ∧
    CertificateKernel.check (Pred.ofConjuncts premises) goal (certificate (-1)) = false := by
  decide

#print axioms premises
#print axioms goal
#print axioms certificate
#print axioms replay
#print axioms replay_checked_pair
end R50L01
