// 公開の読み込み・名前解決・型検査だけで出力を観察する調査用の台本。
use benitoite::{base::{IdGen,NodeId}, modules, pipeline, prelude, resolve, typeck};
use benitoite::types::TypeArg;
use std::collections::{BTreeMap,BTreeSet};
use std::path::Path;
fn main() {
    let path = std::env::args().nth(1).expect("probe path");
    let mut ids = IdGen::new();
    let loaded = modules::load_program(&pipeline::entry_spec(Path::new(&path)).expect("entry"), prelude::STDLIB, &modules::RealFs, &mut ids);
    assert!(!loaded.diagnostics.iter().any(|d|d.is_error()));
    let resolved = resolve::resolve(&loaded.modules,&loaded.asts,&loaded.sources,&mut ids);
    assert!(!resolved.diagnostics.iter().any(|d|d.is_error()));
    let (out, diagnostics) = typeck::typecheck(&loaded.modules,&loaded.asts,&loaded.sources,&resolved,false);
    println!("errors={:?}", diagnostics.iter().filter(|d|d.is_error()).map(|d|d.code).collect::<Vec<_>>());
    let mut owner=BTreeMap::new();
    // AST の Debug に出る番号を所属モジュールへ対応させる。型検査の判定には使わない。
    for ast in &loaded.asts {
        let name=loaded.modules.modules.iter().find(|m|m.id.file()==ast.file).expect("module").name.dotted();
        let debug=format!("{ast:?}");
        for part in debug.split("NodeId(").skip(1) {
            if let Some((n,_))=part.split_once(')') {
                if let Ok(n)=n.parse::<u32>(){owner.insert(NodeId(n),name.clone());}
            }
        }
    }
    let mut counts=BTreeMap::<String,usize>::new();
    for (node,ty) in out.expr_types.iter().filter(|(_,ty)|ty.has_refinement()) {
        let name=owner.get(&node).cloned().unwrap_or_else(||"<generated>".to_string());
        *counts.entry(name.clone()).or_default()+=1;
        if !name.starts_with("Benitoite.") {println!("refined-user {node:?} {ty:?}");}
    }
    println!("refined-expression-counts={counts:?}");
    for (node,args) in out.type_args.iter() {
        let name=owner.get(&node).cloned().unwrap_or_else(||"<generated>".to_string());
        if name.starts_with("Benitoite."){continue;}
        let refined=args.tys.iter().any(|a|matches!(a,TypeArg::Ty(t) if t.has_refinement()));
        if refined{println!("refined-user-type-args {node:?} {args:?}");}
    }
    let user_nodes: BTreeSet<_>=owner.iter().filter(|(_,n)|!n.starts_with("Benitoite.")).map(|(n,_)|*n).collect();
    println!("refined-user-expressions={}",out.expr_types.iter().filter(|(n,t)|user_nodes.contains(n)&&t.has_refinement()).count());
}
