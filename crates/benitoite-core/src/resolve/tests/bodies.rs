use crate::base::IdGen;
use crate::modules::load_program;
use crate::pipeline::memory_entry;
use crate::resolve::collect::Resolver;

// 標準も読み込まず、最初から文脈が空でも二度目の走査を見逃さないことを確かめる。
#[test]
#[should_panic(expected = "!self.bodies_walked")]
fn an_empty_module_still_allows_only_one_body_walk() {
    let (entry, fs) = memory_entry(&[("main.bnt", b"")]);
    let mut ids = IdGen::new();
    let load = load_program(&entry, &[], &fs, &mut ids);
    assert!(load.diagnostics.is_empty());
    assert_eq!(load.asts.len(), 1);
    let mut resolver = Resolver::new(&load.modules, &load.asts, &load.sources, &mut ids);
    resolver.declarations();
    resolver.bodies();
    resolver.bodies();
}
