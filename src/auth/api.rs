use super::{
    digest, invoke, invoke_scoped, namespace, oauth_ready, require_manager, secret, Secret,
};
use crate::{
    i18n::t,
    profile::{Accounts, Profile},
};
use anyhow::{anyhow, ensure, Result};
use std::io::{self, IsTerminal};

enum Source {
    Temporary,
    Git,
    Saved(String),
    Entered(String),
}

pub struct ApiToken {
    value: Secret,
    source: Source,
}

impl ApiToken {
    pub fn obtain(p: &Profile, origin: &str, org: &str, once: bool) -> Result<Self> {
        if once {
            eprintln!("{}", t("token_once"));
            return Ok(Self {
                value: secret("hidden_api_token")?,
                source: Source::Temporary,
            });
        }
        // Gitblit 的 RPC 接口使用同一台服务器的 HTTP Basic 认证。
        if matches!(p.mode.as_str(), "token" | "browser")
            || (p.provider == "gitblit" && p.mode == "password")
        {
            oauth_ready(p)?;
            return Ok(Self {
                value: invoke(p, "get", None)?.1,
                source: Source::Git,
            });
        }
        // SSH、Git 密码和外部 Git 助手的凭证不能直接作为 API 令牌。
        require_manager().map_err(|err| anyhow!("{err} {}", t("api_temporary_hint")))?;
        let scope = digest(&format!("{origin}\n{org}"));
        if p.api_scopes.contains(&scope) {
            match invoke_scoped(p, "get", None, Some(&scope)) {
                Ok((_, value)) => {
                    return Ok(Self {
                        value,
                        source: Source::Saved(scope),
                    })
                }
                Err(err) if !io::stdin().is_terminal() => return Err(err),
                Err(_) => eprintln!("{}", t("api_retry")),
            }
        }
        Self::prompt(p, scope)
    }

    fn prompt(p: &Profile, scope: String) -> Result<Self> {
        eprintln!("{}", tr!("api_save", p.account, p.host));
        if p.provider == "gitee" && p.host == "gitee.com" && p.web_base.is_empty() {
            eprintln!("https://gitee.com/profile/personal_access_tokens");
        }
        Ok(Self {
            value: secret("hidden_api_token")?,
            source: Source::Entered(scope),
        })
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn retry(&self, p: &Profile) -> Result<Option<Self>> {
        if let Source::Saved(scope) = &self.source {
            if io::stdin().is_terminal() {
                eprintln!("{}", t("api_retry"));
                return Self::prompt(p, scope.clone()).map(Some);
            }
        }
        Ok(None)
    }

    // 仅在所有分页都校验成功后调用。等待输入和网络请求期间不持有账号锁。
    pub fn save(&self, p: &Profile) -> Result<()> {
        let Source::Entered(scope) = &self.source else {
            return Ok(());
        };
        let mut db = Accounts::load()?;
        db.change(|db| {
            let current = db
                .profiles
                .iter_mut()
                .find(|item| item.id == p.id)
                .ok_or_else(|| anyhow!("{}", t("profiles_changed")))?;
            ensure!(
                namespace(current) == namespace(p),
                "{}",
                t("profiles_changed")
            );
            invoke_scoped(current, "store", Some(&self.value), Some(scope))?;
            current.api_scopes.insert(scope.clone());
            Ok(())
        })?;
        eprintln!("{}", t("api_saved"));
        Ok(())
    }
}
