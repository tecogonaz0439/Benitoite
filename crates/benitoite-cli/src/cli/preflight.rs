//! 実行前に、宣言上限・実行に渡す上限・固定した起点を報告する
//! （設計書 06-01「Pre-execution effect bound checking」「Standard IO」、02-09「Fixing path bases and preparing execution」）。

use serde_json::{Value, json};

use benitoite_core::ir::InternalError;
use benitoite_core::modules::EntrySpec;
use benitoite_core::modules::settings::ExecutionLimits;
use benitoite_core::types::scope::expr::{PathBase, PathEnv};

use super::check_report::{
    ContractPaths, RenderedContract, entry_form_and_root_source, limits_value, path_text,
};
use super::{EffectLimit, PreflightFormat, text};

pub(super) fn parse(setting: Option<&str>) -> Result<PreflightFormat, String> {
    const NAME: &str = "--preflight";
    match setting {
        Some("text") => Ok(PreflightFormat::Text),
        Some("json") => Ok(PreflightFormat::Json),
        Some(value) => Err(text::BAD_VALUE
            .replace("{name}", NAME)
            .replace("{value}", value)),
        None => Err(text::MISSING_OPTION_VALUE.replace("{name}", NAME)),
    }
}

/// 起点と上限は実行と同じ参照を受け取り、報告のために解決し直さない
/// （設計書 02-09「Fixing path bases and preparing execution」）。
pub(super) struct Preflight<'a> {
    pub(super) entry: &'a EntrySpec,
    pub(super) target: Target<'a>,
    pub(super) contract: &'a RenderedContract,
    pub(super) allow_effects: Option<&'a EffectLimit>,
    pub(super) limits: &'a ExecutionLimits,
    pub(super) proof_steps: Value,
    pub(super) path_env: &'a PathEnv,
}

/// 確認の対象。通常の main と、元の例の名前で報告する文書例の main を区別する。
pub(super) enum Target<'a> {
    Main,
    Test(&'a str),
    Doc(&'a str),
}

impl Target<'_> {
    fn kind_and_name(&self) -> (&'static str, Option<&str>) {
        match self {
            Self::Main => ("main", None),
            Self::Test(name) => ("test", Some(name)),
            Self::Doc(name) => ("doc", Some(name)),
        }
    }
}

impl Preflight<'_> {
    /// 同じ報告欄から text と JSON を描画する。絶対の root は固定した値を使う。
    pub(super) fn render(self, format: PreflightFormat) -> Result<String, InternalError> {
        let root = self.required_path(PathBase::Root)?;
        let cwd = self.required_path(PathBase::Cwd)?;
        let (_, root_source) = entry_form_and_root_source(self.entry.form);
        let home = self.path_env.lookup(PathBase::Home).map(path_text);
        let secrets = self.path_env.secrets().map(<[_]>::len);
        let path_bases = json!({
            "at": "run",
            "root": { "source": root_source, "path": root },
            "cwd": { "source": "workingDirectory", "path": cwd },
            "home": { "source": "homeEnvironment", "path": home },
            "work": self.registered_path(PathBase::Work),
            "tmp": self.registered_path(PathBase::Tmp),
            "secrets": {
                "name": "secrets",
                "source": registration_source(secrets.is_some()),
                "count": secrets
            }
        });
        let allow_effects = self
            .allow_effects
            .map(|allowed| Ok(json!({"source": "commandLine", "names": allowed.names()?})))
            .transpose()?;
        let (target_kind, target) = self.target.kind_and_name();
        let fields = [
            ("schemaVersion", text::PREFLIGHT_SCHEMA, json!(1)),
            ("kind", text::PREFLIGHT_KIND, json!("runPreflight")),
            ("executed", text::PREFLIGHT_EXECUTED, json!(false)),
            (
                "requested",
                text::PREFLIGHT_REQUESTED,
                json!(self.entry.requested.display().to_string()),
            ),
            (
                "entry",
                text::PREFLIGHT_ENTRY,
                json!(self.entry.display_name),
            ),
            ("root", text::PREFLIGHT_ROOT, json!(root)),
            (
                "targetKind",
                text::PREFLIGHT_TARGET_KIND,
                json!(target_kind),
            ),
            ("target", text::PREFLIGHT_TARGET, json!(target)),
            (
                "declaredEffects",
                text::PREFLIGHT_DECLARED,
                json!(self.contract.names()),
            ),
            (
                "allowEffects",
                text::PREFLIGHT_ALLOWED,
                json!(allow_effects),
            ),
            (
                "contracts",
                text::PREFLIGHT_CONTRACTS,
                self.contract.value(ContractPaths::Fixed(self.path_env))?,
            ),
            ("limits", text::PREFLIGHT_LIMITS, limits_value(self.limits)),
            ("proofSteps", text::PREFLIGHT_PROOF_STEPS, self.proof_steps),
            ("pathBases", text::PREFLIGHT_PATH_BASES, path_bases),
        ];
        Ok(match format {
            PreflightFormat::Text => {
                let mut output = String::from(text::PREFLIGHT_HEADING);
                for (_, label, value) in fields {
                    if let Value::Object(entries) = value {
                        output.push_str(&format!("{label}:\n"));
                        for (key, value) in entries {
                            output.push_str(&format!("  {key}: {value}\n"));
                        }
                    } else {
                        output.push_str(&format!("{label}: {value}\n"));
                    }
                }
                output
            }
            PreflightFormat::Json => {
                let value = Value::Object(
                    fields
                        .into_iter()
                        .map(|(key, _, value)| (key.into(), value))
                        .collect(),
                );
                format!("{value}\n")
            }
        })
    }

    fn required_path(&self, base: PathBase) -> Result<String, InternalError> {
        self.path_env
            .lookup(base)
            .map(path_text)
            .ok_or_else(|| InternalError {
                stage: "run",
                message: "required path base missing from prepared run input".into(),
            })
    }

    fn registered_path(&self, base: PathBase) -> Value {
        let path = self.path_env.lookup(base).map(path_text);
        json!({"source": registration_source(path.is_some()), "path": path})
    }
}

fn registration_source(registered: bool) -> &'static str {
    if registered {
        "commandLine"
    } else {
        "notRegistered"
    }
}
