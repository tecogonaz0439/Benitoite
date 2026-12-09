//! 実行する `run` と `test` の起点の登録（設計書 06-01「Options」）。

use std::ffi::OsStr;

use super::{CliEnv, text, usage_error};
use benitoite_core::types::scope::{InvalidScope, PathKind, PathPattern};
use benitoite_vm::runtime::run::{
    PathRegistrations, RegistrationError, RegistrationPath, SecretsRegistration,
};

#[derive(Clone, Copy)]
pub(super) enum RegistrationOption {
    Work,
    Tmp,
    Secrets,
}

impl RegistrationOption {
    pub(super) fn from_name(name: &str) -> Option<Self> {
        match name {
            "--work" => Some(Self::Work),
            "--tmp" => Some(Self::Tmp),
            "--secrets" => Some(Self::Secrets),
            _ => None,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Work => "--work",
            Self::Tmp => "--tmp",
            Self::Secrets => "--secrets",
        }
    }

    pub(super) fn parse(self, word: &OsStr, paths: &mut PathRegistrations) -> Result<(), String> {
        let name = self.name();
        let invalid = || text::INVALID_REGISTRATION_PATH.replace("{name}", name);
        // 損失のある変換を値にも使うと、指定とは別のパスを登録してしまう
        // （設計書 02-09「Fixing path bases and preparing execution」）。
        let (_, value) = word
            .to_str()
            .ok_or_else(invalid)?
            .split_once('=')
            .ok_or_else(|| text::REGISTRATION_REQUIRES_EQUALS.replace("{name}", name))?;

        match self {
            Self::Work => set_directory(&mut paths.work, name, value),
            Self::Tmp => set_directory(&mut paths.tmp, name, value),
            Self::Secrets => match (&mut paths.secrets, value) {
                (secrets @ SecretsRegistration::Unspecified, "") => {
                    *secrets = SecretsRegistration::Empty;
                    Ok(())
                }
                (SecretsRegistration::Empty, "") => {
                    Err(text::DUPLICATE_OPTION.replace("{name}", name))
                }
                (SecretsRegistration::Patterns(_), "") | (SecretsRegistration::Empty, _) => {
                    Err(text::MIXED_SECRETS_REGISTRATION.to_owned())
                }
                (secrets @ SecretsRegistration::Unspecified, value) => {
                    let path = parse_path(value).map_err(|_| invalid())?;
                    *secrets = SecretsRegistration::Patterns(vec![path]);
                    Ok(())
                }
                (SecretsRegistration::Patterns(paths), value) => {
                    paths.push(parse_path(value).map_err(|_| invalid())?);
                    Ok(())
                }
            },
        }
    }
}

// 秘密の指定値を表示せず、どのオプションを解決できなかったかを示す
// （設計書 02-09「Fixing path bases and preparing execution」）。
pub(super) fn report_resolution_error(env: &CliEnv, error: RegistrationError) -> u8 {
    let (option, reason) = match error {
        RegistrationError::Work(reason) => (RegistrationOption::Work, reason),
        RegistrationError::Tmp(reason) => (RegistrationOption::Tmp, reason),
        RegistrationError::Secrets(reason) => (RegistrationOption::Secrets, reason),
    };
    usage_error(
        env,
        &text::UNRESOLVED_REGISTRATION_PATH
            .replace("{name}", option.name())
            .replace("{reason}", &reason),
    )
}

fn set_directory(
    slot: &mut Option<RegistrationPath>,
    name: &str,
    value: &str,
) -> Result<(), String> {
    if slot.is_some() {
        return Err(text::DUPLICATE_OPTION.replace("{name}", name));
    }
    let path =
        parse_path(value).map_err(|_| text::INVALID_REGISTRATION_PATH.replace("{name}", name))?;
    if match &path {
        RegistrationPath::Absolute(pattern) => pattern.kind() == PathKind::Tree,
        RegistrationPath::HomeRelative { kind, .. } => *kind == PathKind::Tree,
    } {
        return Err(text::INVALID_DIRECTORY_REGISTRATION.replace("{name}", name));
    }
    *slot = Some(path);
    Ok(())
}

fn parse_path(value: &str) -> Result<RegistrationPath, InvalidScope> {
    // 登録は完全一致か末尾 /** の木だけなので、他の glob の記号を拒否する。
    // 言語内の範囲の字句は変更しない（設計書 01-07「Closed scope arguments」）。
    if value.contains(['?', '[', ']', '{', '}']) {
        return Err(InvalidScope::PathPattern);
    }
    // 起点をここで補わず、~ の残部にも絶対形と同じ要素の検査を使う
    // （設計書 02-09「Fixing path bases and preparing execution」）。
    if let Some(suffix) = value.strip_prefix('~') {
        let word = match suffix {
            "" => "/",
            "/" => return Err(InvalidScope::PathPattern),
            word => word,
        };
        let pattern = PathPattern::parse(word)?;
        Ok(RegistrationPath::HomeRelative {
            suffix: pattern.stem().parts().to_vec(),
            kind: pattern.kind(),
        })
    } else {
        PathPattern::parse(value).map(RegistrationPath::Absolute)
    }
}
