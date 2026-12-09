//! 論理の照会に現れる閉じた範囲と対象の交換。
use super::super::{array, exact, field, nat, string};
use super::{SyntaxError, tagged};
use benitoite_core::types::scope::{
    Endpoint, EndpointPattern, Family, HostPattern, HostTarget, IpAddress, IpPattern, Name,
    NameKind, NamePattern, Path, PathKind, PathPattern, Port, PortRange, Range, Target,
};
use serde_json::{Value, json};

fn word(value: &Value) -> Result<Vec<String>, String> {
    array(value)?
        .iter()
        .map(|v| string(v).map(str::to_owned))
        .collect()
}

fn path(value: &Value) -> Result<Path, String> {
    Path::from_parts(word(value)?).map_err(|e| format!("invalid path: {e:?}"))
}

fn name(value: &Value) -> Result<Name, String> {
    let labels = word(value)?;
    let parsed = Name::parse(&labels.join(".")).map_err(|e| format!("invalid host name: {e:?}"))?;
    if parsed.labels() != labels {
        return Err(String::from("noncanonical host labels"));
    }
    Ok(parsed)
}

fn ip(family: &Value, bits: &Value) -> Result<IpAddress, String> {
    let number = bits
        .as_number()
        .and_then(serde_json::Number::as_u128)
        .ok_or_else(|| String::from("expected IP address bits in u128"))?;
    match string(family)? {
        "v4" => u32::try_from(number)
            .map(IpAddress::V4)
            .map_err(|_| String::from("address exceeds IPv4 width")),
        "v6" => Ok(IpAddress::V6(number)),
        name => Err(format!("unknown address family: {name}")),
    }
}

fn read_ip(value: &Value) -> Result<IpAddress, String> {
    exact(value, &["family", "bits"])?;
    ip(field(value, "family")?, field(value, "bits")?)
}

fn family(address: IpAddress) -> &'static str {
    match address.family() {
        Family::V4 => "v4",
        Family::V6 => "v6",
    }
}

fn write_ip(address: IpAddress) -> Value {
    json!({"family":family(address),"bits":address.bits()})
}

fn port(value: &Value) -> Result<Port, String> {
    u16::try_from(nat(value)?)
        .map(Port::new)
        .map_err(|_| String::from("port outside 0..65535"))
}

fn read_host(value: &Value) -> Result<HostTarget, String> {
    let (tag, payload) = tagged(value)?;
    match tag {
        "name" => {
            exact(payload, &["w"])?;
            Ok(HostTarget::Name(name(field(payload, "w")?)?))
        }
        "ip" => {
            exact(payload, &["a"])?;
            Ok(HostTarget::Ip(read_ip(field(payload, "a")?)?))
        }
        _ => Err(format!("unknown host target: {tag}")),
    }
}

fn write_host(value: &HostTarget) -> Value {
    match value {
        HostTarget::Name(name) => json!({"name":{"w":name.labels()}}),
        HostTarget::Ip(addr) => json!({"ip":{"a":write_ip(*addr)}}),
    }
}

pub(super) fn read_target(value: &Value) -> Result<Target, SyntaxError> {
    exact(value, &["bases", "target"])?;
    let (tag, payload) = tagged(field(value, "target")?)?;
    let result = match tag {
        "path" => {
            exact(payload, &["w"])?;
            Target::Path(path(field(payload, "w")?)?)
        }
        "host" => {
            exact(payload, &["h"])?;
            Target::Host(read_host(field(payload, "h")?)?)
        }
        "endpoint" => {
            exact(payload, &["e"])?;
            let endpoint = field(payload, "e")?;
            exact(endpoint, &["host", "port"])?;
            Target::Endpoint(Endpoint {
                host: read_host(field(endpoint, "host")?)?,
                port: port(field(endpoint, "port")?)?,
            })
        }
        _ => return Err(format!("unknown target: {tag}").into()),
    };
    let bases = field(value, "bases")?;
    if !bases.is_null() {
        exact(bases, &["root", "cwd", "home", "work", "tmp", "secrets"])?;
        for field_name in ["root", "cwd", "home"] {
            path(field(bases, field_name)?)?;
        }
        for field_name in ["work", "tmp"] {
            let value = field(bases, field_name)?;
            if !value.is_null() {
                path(value)?;
            }
        }
        let secrets = field(bases, "secrets")?;
        if !secrets.is_null() {
            for pattern in array(secrets)? {
                path_pattern(pattern)?;
            }
        }
        return Err(SyntaxError::Unsupported(String::from(
            "targetValue with a path environment cannot be represented",
        )));
    }
    Ok(result)
}

pub(super) fn write_target(value: &Target) -> Value {
    let target = match value {
        Target::Path(path) => json!({"path":{"w":path.parts()}}),
        Target::Host(host) => json!({"host":{"h":write_host(host)}}),
        Target::Endpoint(e) => {
            json!({"endpoint":{"e":{"host":write_host(&e.host),"port":e.port.value()}}})
        }
    };
    json!({"targetValue":{"bases":null,"target":target}})
}

fn path_pattern(value: &Value) -> Result<PathPattern, String> {
    let (tag, payload) = tagged(value)?;
    let kind = match tag {
        "exact" => PathKind::Exact,
        "tree" => PathKind::Tree,
        _ => return Err(format!("unknown path pattern: {tag}")),
    };
    PathPattern::new(kind, path(payload)?).map_err(|e| format!("invalid path pattern: {e:?}"))
}

fn write_path_pattern(pattern: &PathPattern) -> Value {
    let parts = pattern.stem().parts();
    match pattern.kind() {
        PathKind::Exact => json!({"exact":parts}),
        PathKind::Tree => json!({"tree":parts}),
    }
}

fn host_pattern(value: &Value) -> Result<HostPattern, String> {
    let (tag, payload) = tagged(value)?;
    let (shape, value) = tagged(payload)?;
    match (tag, shape) {
        ("name", "exact" | "one" | "many") => {
            let kind = match shape {
                "exact" => NameKind::Exact,
                "one" => NameKind::One,
                _ => NameKind::Many,
            };
            Ok(HostPattern::Name(NamePattern::new(kind, name(value)?)))
        }
        ("ip", "exact") => Ok(HostPattern::Ip(IpPattern::exact(read_ip(value)?))),
        ("ip", "cidr") => {
            exact(value, &["family", "network", "prefixLen"])?;
            let base = ip(field(value, "family")?, field(value, "network")?)?;
            let prefix = u8::try_from(nat(field(value, "prefixLen")?)?)
                .map_err(|_| String::from("prefix exceeds address width"))?;
            let pattern =
                IpPattern::cidr(base, prefix).map_err(|e| format!("invalid CIDR: {e:?}"))?;
            if pattern.prefix_len() != Some(prefix) {
                return Err(String::from("noncanonical CIDR with a full-width prefix"));
            }
            Ok(HostPattern::Ip(pattern))
        }
        _ => Err(format!("unknown host pattern: {tag}/{shape}")),
    }
}

fn write_host_pattern(pattern: &HostPattern) -> Value {
    match pattern {
        HostPattern::Name(p) => {
            let labels = p.stem().labels();
            let shape = match p.kind() {
                NameKind::Exact => json!({"exact":labels}),
                NameKind::One => json!({"one":labels}),
                NameKind::Many => json!({"many":labels}),
            };
            json!({"name":shape})
        }
        HostPattern::Ip(p) => {
            let address = p.address();
            let shape = match p.prefix_len() {
                Some(prefix) => {
                    json!({"cidr":{"family":family(address),"network":address.bits(),"prefixLen":prefix}})
                }
                None => json!({"exact":write_ip(address)}),
            };
            json!({"ip":shape})
        }
    }
}

pub(super) fn read_range(value: &Value) -> Result<Range, SyntaxError> {
    if let Some(name) = value.as_str() {
        return match name {
            "top" => Ok(Range::Top),
            "secrets" => Err(SyntaxError::Unsupported(String::from(
                "symbolic secrets range",
            ))),
            _ => Err(format!("unknown range: {name}").into()),
        };
    }
    let (tag, payload) = tagged(value)?;
    Ok(match tag {
        "path" => Range::Path(path_pattern(payload)?),
        "host" => Range::Host(host_pattern(payload)?),
        "endpoint" => {
            exact(payload, &["host", "ports"])?;
            let ports = field(payload, "ports")?;
            exact(ports, &["lo", "hi"])?;
            let ports = PortRange::new(port(field(ports, "lo")?)?, port(field(ports, "hi")?)?)
                .map_err(|e| format!("invalid port bounds: {e:?}"))?;
            Range::Endpoint(EndpointPattern {
                host: host_pattern(field(payload, "host")?)?,
                ports,
            })
        }
        "based" => {
            exact(payload, &["base", "pattern"])?;
            match string(field(payload, "base")?)? {
                "root" | "cwd" | "home" | "work" | "tmp" => {}
                base => return Err(format!("unknown path base: {base}").into()),
            }
            path_pattern(field(payload, "pattern")?)?;
            return Err(SyntaxError::Unsupported(String::from(
                "symbolic based range",
            )));
        }
        _ => return Err(format!("unknown range constructor: {tag}").into()),
    })
}

pub(super) fn write_range(range: &Range) -> Value {
    match range {
        Range::Top => json!("top"),
        Range::Path(p) => json!({"path":write_path_pattern(p)}),
        Range::Host(p) => json!({"host":write_host_pattern(p)}),
        Range::Endpoint(p) => json!({"endpoint":{"host":write_host_pattern(&p.host),
            "ports":{"lo":p.ports.lo().value(),"hi":p.ports.hi().value()}}}),
    }
}
