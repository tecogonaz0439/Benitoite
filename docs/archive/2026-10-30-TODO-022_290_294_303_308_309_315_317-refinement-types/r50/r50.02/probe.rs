use benitoite::diag::DiagCode;
use benitoite::external::WitPlan;
use benitoite::pipeline::{self, CheckOptions, CheckResult};
use std::error::Error;
use std::sync::Arc;
use wasmtime::component::types::ComponentItem;
use wasmtime::component::{Component, ResourceType};
use wasmtime::{Config, Engine};

const OPTIONS: CheckOptions = CheckOptions {
    require_main: false,
    deny_warnings: false,
};
const RESOURCES: &str = include_str!("resources.bnt");

fn resource(
    component: &Component,
    engine: &Engine,
    instance_name: &str,
    name: &str,
) -> Result<ResourceType, Box<dyn Error>> {
    let component_type = component.component_type();
    let instance = component_type
        .get_export(engine, instance_name)
        .ok_or("missing component instance")?;
    let ComponentItem::ComponentInstance(instance) = instance.ty else {
        return Err("expected a component instance".into());
    };
    let item = instance
        .get_export(engine, name)
        .ok_or("missing resource")?;
    let ComponentItem::Resource(resource) = item.ty else {
        return Err("expected a resource".into());
    };
    Ok(resource)
}

fn check_resources(source: &str, bytes: &[u8]) -> CheckResult {
    pipeline::check_files(
        &[
            ("main.bnt", source.as_bytes()),
            ("x.wasm", bytes),
            ("copy.wasm", bytes),
        ],
        OPTIONS,
    )
}

fn external() -> Result<(), Box<dyn Error>> {
    let bytes = wat::parse_str(include_str!("resources.wat"))?;
    let engine = Engine::new(Config::new().wasm_component_model(true))?;
    let component = Component::from_binary(&engine, &bytes)?;
    let copy = Component::from_binary(&engine, &bytes)?;
    let cell = resource(&component, &engine, "bnt:test/primary", "cell")?;
    assert_eq!(
        cell,
        resource(&component, &engine, "bnt:test/primary", "cell")?
    );
    assert_eq!(
        cell,
        resource(&component, &engine, "bnt:test/alias", "renamed")?
    );
    assert_ne!(
        cell,
        resource(&component, &engine, "bnt:test/other", "cell")?
    );
    assert_ne!(cell, resource(&copy, &engine, "bnt:test/primary", "cell")?);
    println!(
        "ResourceType: same export equal, renamed export equal, different resource and byte-identical copy unequal"
    );

    let checked = check_resources(RESOURCES, &bytes);
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.ok_or("missing checked program")?;
    let decl = |name| {
        program
            .resolved
            .externals
            .iter()
            .find(|(id, _)| {
                program
                    .resolved
                    .bindings
                    .get(*id)
                    .is_some_and(|b| b.name == name)
            })
            .map(|(_, decl)| decl)
            .ok_or("missing external declaration")
    };
    let ty = |name| {
        decl(name)?
            .external_type
            .as_deref()
            .ok_or("missing external type")
    };
    let ty_names = ["Cell", "CellTwin", "RenamedCell", "OtherCell", "CopyCell"];
    let ids = ty_names
        .iter()
        .map(|name| ty(*name).map(|spec| spec.id))
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(
        ids.iter().collect::<std::collections::BTreeSet<_>>().len(),
        ty_names.len()
    );
    let cell = ty("Cell")?;
    let twin = ty("CellTwin")?;
    let renamed = ty("RenamedCell")?;
    let other = ty("OtherCell")?;
    let copy = ty("CopyCell")?;
    assert_eq!((&cell.instance, &cell.name), (&twin.instance, &twin.name));
    assert_ne!(&cell.name, &renamed.name);
    assert_eq!(&cell.name, &other.name);
    assert_eq!((&cell.instance, &cell.name), (&copy.instance, &copy.name));
    for spec in [twin, renamed, other] {
        assert!(Arc::ptr_eq(&cell.component, &spec.component));
    }
    assert!(!Arc::ptr_eq(&cell.component, &copy.component));
    assert!(decl("CellAlias").is_err());

    for (name, id) in [
        ("readCell", cell.id),
        ("readTwin", twin.id),
        ("readRenamed", renamed.id),
        ("readAlias", cell.id),
    ] {
        let spec = decl(name)?
            .spec
            .as_deref()
            .ok_or("missing external function")?;
        assert_eq!(spec.params, [WitPlan::Borrow(id)], "{name}");
        assert_eq!(spec.result, Some(WitPlan::S64), "{name}");
        assert!(Arc::ptr_eq(&spec.component, &cell.component), "{name}");
        println!("{name}: Borrow({id})");
    }
    let make = decl("makeTwin")?
        .spec
        .as_deref()
        .ok_or("missing makeTwin")?;
    assert!(make.params.is_empty());
    assert_eq!(make.result, Some(WitPlan::Own(twin.id)));
    assert!(Arc::ptr_eq(&make.component, &cell.component));
    println!("makeTwin: Own({})", twin.id);

    for (name, export, declaration, code, type_name) in [
        (
            "other borrow",
            "read",
            "wrong(cell: OtherCell) -> Integer",
            DiagCode::E1008,
            "OtherCell",
        ),
        (
            "copy borrow",
            "read",
            "wrong(cell: CopyCell) -> Integer",
            DiagCode::E1008,
            "CopyCell",
        ),
        (
            "other own",
            "make",
            "wrong() -> OtherCell",
            DiagCode::E1009,
            "OtherCell",
        ),
    ] {
        let source = format!(
            "{RESOURCES}\n@external(\"wasm\", \"x.wasm\", \"{export}\")\nfunction {declaration} uses State\n"
        );
        let checked = check_resources(&source, &bytes);
        let errors = checked
            .diagnostics
            .iter()
            .filter(|d| d.is_error())
            .collect::<Vec<_>>();
        let [error] = errors.as_slice() else {
            return Err(format!("{name}: expected a single error, got {errors:?}").into());
        };
        assert_eq!(error.code, Some(code), "{name}: {error:?}");
        let span = error
            .primary
            .as_ref()
            .ok_or("missing diagnostic span")?
            .span;
        assert_eq!(
            source.get(usize::try_from(span.start.0)?..usize::try_from(span.end.0)?),
            Some(type_name)
        );
        println!("{name}: {code:?} at {type_name}");
    }
    Ok(())
}

fn return_observation() -> Result<(), Box<dyn Error>> {
    let checked = pipeline::check_text("return-u64.bnt", include_bytes!("return-u64.bnt"), OPTIONS);
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.ok_or("missing return program")?;
    let (_, diagnostics, observations) = benitoite::typeck::typecheck_with_interval_observations(
        &program.modules,
        &program.asts,
        &checked.sources,
        &program.resolved,
        false,
    );
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let mut bodies = observations
        .iter()
        .filter(|body| body["definition"] == ".returnMax");
    let body = bodies.next().ok_or("missing returnMax observation")?;
    assert!(bodies.next().is_none());
    println!("{body}");
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    match std::env::args().nth(1).as_deref() {
        Some("external") => external(),
        Some("return") => return_observation(),
        _ => Err("usage: probe external|return".into()),
    }
}
