# functions-args-1000-0 の check の CPU プロファイル（取りまとめが sandbox の外で採取、2026-11-16）

samply record --rate 20000（BENITOITE_DEV_IO_MODE=direct）。before は群 C の前の版 35f7b097b の release、after は段4 の作業中の版（f02ab9286 の上の未コミットの変更）の release。集計は tools/bench/profile_summary.py の上位 40 行。

## before

```text
before.json.gz: 1142 samples (excluded 2235 waiting samples)
  self  total  function
 19.8%  26.9%  <libsystem_malloc.dylib>
  5.1%   5.1%  mach_absolute_time
  4.8%   4.8%  _platform_memmove
  2.8%  10.7%  <benitoite::typeck::solve::Solver>::zonk_checked
  2.6%   2.6%  <alloc::vec::Vec<benitoite::base::BindingId> as alloc::vec::spec_from_iter::SpecFromIter<benitoite::base::Bind
  1.7%   1.7%  _platform_memcmp
  1.3%   1.5%  <benitoite::syntax::lexer::Lexer>::push
  1.3%   1.3%  benitoite::typeck::generate::declaration_params
  1.1%   1.2%  core::ptr::drop_glue::<benitoite::types::Ty>
  0.9%   3.4%  <benitoite::syntax::lexer::Lexer>::step
  0.9%   2.6%  <benitoite::syntax::lambda_bounds::Bounds>::new
  0.9%   2.0%  <benitoite::syntax::token::TokenValue as core::clone::Clone>::clone
  0.9%   4.7%  benitoite::syntax::newline::resolve_newlines
  0.9%   0.9%  __rustc::__rdl_alloc
  0.9%   3.6%  <benitoite::resolve::collect::Resolver>::collect
  0.8%   0.8%  <core::hash::sip::Hasher<core::hash::sip::Sip13Rounds> as core::hash::Hasher>::write
  0.7%   1.0%  <alloc::collections::btree::map::IntoIter<u32, alloc::vec::Vec<u32>>>::dying_next
  0.7%   1.1%  <benitoite::resolve::collect::Resolver>::upper
  0.7%  18.4%  <benitoite::typeck::solve::Solver>::solve
  0.6%   0.6%  <alloc::vec::Vec<usize> as alloc::vec::spec_from_iter_nested::SpecFromIterNested<usize, core::iter::adapters::
  0.6%   0.6%  benitoite::pipeline::source_location::expand
  0.6%   7.4%  benitoite::typeck::decls::check_declarations
  0.5%   1.8%  core::ptr::drop_glue::<benitoite::typeck::TypeckOutput>
  0.5%   0.5%  benitoite::syntax::parser::header::parse_header
  0.5%   1.4%  core::ptr::drop_glue::<benitoite::typeck::infer::ITy>
  0.5%   0.8%  <hashbrown::map::HashMap<benitoite::base::NodeId, benitoite::base::Span, std::hash::random::RandomState>>::ins
  0.5%   0.5%  <benitoite::base::NodeMap<alloc::vec::Vec<benitoite::types::builtin::RangeIndex>>>::insert
  0.5%   0.8%  <benitoite::base::NodeMap<benitoite::typeck::HandleInfo>>::insert
  0.4%   0.4%  core::ptr::drop_glue::<core::option::Option<benitoite::types::ImplDef>>
  0.4%   3.7%  <alloc::string::String as core::clone::Clone>::clone
  0.4%   9.5%  benitoite::syntax::parser::decls::parse_module
  0.4%   0.4%  <core::str::pattern::CharSearcher as core::str::pattern::Searcher>::next_match
  0.4%   0.4%  <benitoite::syntax::lambda_bounds::Cursor>::uses
  0.4%   0.4%  <alloc::vec::Vec<benitoite::syntax::ast::TypeParamDecl>>::retain::<benitoite::syntax::parser::effects::push_op
  0.4%   0.4%  <core::iter::adapters::copied::Copied<core::slice::iter::Iter<&str>> as core::iter::traits::iterator::Iterator
  0.4%   0.4%  <benitoite::resolve::BindingKind as core::cmp::PartialEq>::eq
  0.4%   9.4%  benitoite::typeck::decls::declaration_context
  0.4%   0.6%  <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&benitoite::base::Span>
  0.4%   0.5%  core::ptr::drop_glue::<benitoite::types::EffectSet>
  0.4%   0.5%  <benitoite::typeck::solve::Solver>::fresh_ty
```

## after

```text
after.json.gz: 1884 samples (excluded 3719 waiting samples)
  self  total  function
 35.2%  39.0%  <libsystem_malloc.dylib>
  3.8%   3.8%  _platform_memmove
  2.4%   6.7%  <benitoite::types::refine::Term as core::clone::Clone>::clone
  2.4%   2.4%  <alloc::vec::Vec<benitoite::base::BindingId> as alloc::vec::spec_from_iter::SpecFromIter<benitoite::base::Bind
  2.3%   2.3%  mach_absolute_time
  2.2%  12.8%  <benitoite::typeck::solve::Solver>::zonk_checked
  1.6%   1.6%  _platform_memcmp
  1.6%   5.3%  core::ptr::drop_glue::<benitoite::typeck::infer::ITy>
  1.5%   2.4%  benitoite::types::refine::take_term_children
  1.1%   2.1%  <benitoite::syntax::lambda_bounds::Bounds>::new
  1.0%   1.1%  <benitoite::syntax::lexer::Lexer>::push
  1.0%  13.0%  <alloc::raw_vec::RawVecInner>::finish_grow
  0.9%   3.3%  benitoite::syntax::newline::resolve_newlines
  0.8%   0.8%  <benitoite+0x123f684>
  0.8%   4.2%  <benitoite::types::refine::Term as core::ops::drop::Drop>::drop
  0.8%   0.8%  __rustc::__rdl_alloc
  0.8%   0.8%  <core::hash::sip::Hasher<core::hash::sip::Sip13Rounds> as core::hash::Hasher>::write
  0.7%   0.7%  __rustc::__rust_no_alloc_shim_is_unstable_v2
  0.7%   1.2%  <benitoite::typeck::infer::ITy as core::clone::Clone>::clone
  0.6%   0.6%  <alloc::vec::Vec<usize> as alloc::vec::spec_from_iter_nested::SpecFromIterNested<usize, core::iter::adapters::
  0.5%   0.7%  <alloc::collections::btree::map::IntoIter<u32, alloc::vec::Vec<u32>>>::dying_next
  0.5%   0.5%  <benitoite+0x123f7c8>
  0.5%  16.0%  <benitoite::typeck::solve::layers::LayerState>::finish
  0.5%   0.5%  <benitoite::typeck::solve::Solver>::follow_type_links
  0.5%   7.3%  <benitoite::types::refine::Pred as core::clone::Clone>::clone
  0.5%   0.5%  <benitoite::types::refine::CloneRebuild as benitoite::types::refine::RebuildTerm>::leaf
  0.5%   4.1%  benitoite::typeck::decls::check_declarations
  0.5%   0.5%  benitoite::typeck::generate::declaration_params
  0.4%   1.5%  <benitoite::syntax::token::TokenValue as core::clone::Clone>::clone
  0.4%   0.4%  <benitoite+0x123f7d4>
  0.4%   1.5%  core::ptr::drop_glue::<benitoite::types::Ty>
  0.4%   3.2%  <benitoite::syntax::lexer::Lexer>::step
  0.4%   3.6%  <alloc::string::String as core::clone::Clone>::clone
  0.4%   2.2%  <benitoite::resolve::collect::Resolver>::collect
  0.4%   0.5%  <alloc::vec::Vec<core::option::Option<benitoite::resolve::lookup::Ctx>>>::resize_with::<<benitoite::base::Node
  0.4%   1.0%  <benitoite::types::Ty as core::clone::Clone>::clone
  0.4%   0.4%  <alloc::collections::btree::map::BTreeMap<benitoite::base::NodeId, benitoite::typeck::decls::Scope>>::get::<be
  0.4%  15.6%  <benitoite::typeck::context::Body>::finish
  0.3%   0.6%  <alloc::vec::Vec<&benitoite::syntax::token::Token> as alloc::vec::spec_from_iter_nested::SpecFromIterNested<&b
  0.3%   0.3%  <benitoite+0x123f680>
```
