use super::{
    confirmed_git_token, digest, gitee, invoke, invoke_scoped, namespace, oauth_ready,
    require_manager, secret, Secret,
};
use crate::{
    i18n::t,
    profile::{supports_existing, Accounts, Profile},
    ui, yes,
};
use anyhow::{anyhow, ensure, Result};
use std::io::{self, IsTerminal};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TokenRequest {
    Default,
    Ask,
    UseGit,
}

enum Source {
    Temporary,
    Git,
    Gitee,
    Saved(String),
    Entered(String),
}

pub struct ApiToken {
    value: Secret,
    source: Source,
}

impl ApiToken {
    pub fn obtain(p: &Profile, origin: &str, org: &str, request: TokenRequest) -> Result<Self> {
        if request == TokenRequest::Ask {
            ui::hint(t("token_once"));
            return Ok(Self {
                value: secret("hidden_api_token")?,
                source: Source::Temporary,
            });
        }
        if p.gitee_oauth {
            ensure!(origin == "https://gitee.com", "{}", t("bad_host"));
            return Ok(Self {
                value: gitee::access(p, None)?,
                source: Source::Gitee,
            });
        }
        if request == TokenRequest::UseGit && !(p.mode == "token" && supports_existing(&p.provider))
        {
            return Ok(Self {
                value: confirmed_git_token(p)?,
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
        // 不从密码的内容或长度猜测它是否为令牌。
        if let Err(err) = require_manager() {
            if p.mode == "existing" && p.can_confirm_token() {
                ui::hint(format!("--use-git-token  {}", t("api_use_git")));
                if io::stdin().is_terminal() && yes(t("continue"))? {
                    return Ok(Self {
                        value: confirmed_git_token(p)?,
                        source: Source::Temporary,
                    });
                }
            }
            return Err(anyhow!("{err} {}", t("api_temporary_hint")));
        }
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
                Err(_) => ui::warning(t("api_retry")),
            }
        }
        if p.can_confirm_token() {
            if io::stdin().is_terminal() {
                ui::hint(tr!("api_confirm_git", p.account, p.host));
                if yes(t("continue"))? {
                    return Ok(Self {
                        value: confirmed_git_token(p)?,
                        source: Source::Entered(scope),
                    });
                }
            } else {
                ui::hint(format!("--use-git-token  {}", t("api_use_git")));
            }
        }
        Self::prompt(p, scope)
    }

    fn prompt(p: &Profile, scope: String) -> Result<Self> {
        ui::hint(tr!("api_save", p.account, p.host));
        if p.provider == "gitee" && p.host == "gitee.com" && p.web_base.is_empty() {
            eprintln!("https://gitee.com/profile/personal_access_tokens");
        } else if p.provider == "github" && p.host == "github.com" && p.web_base.is_empty() {
            eprintln!("https://github.com/settings/tokens");
        } else if p.provider == "gitea" {
            ui::hint(t("gitea_scope"));
        }
        Ok(Self {
            value: secret("hidden_api_token")?,
            source: Source::Entered(scope),
        })
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn retry(
        &self,
        p: &Profile,
        reason: &impl std::fmt::Display,
        unauthorized: bool,
    ) -> Result<Option<Self>> {
        if unauthorized && matches!(self.source, Source::Gitee) {
            return Ok(Some(Self {
                value: gitee::access(p, Some(&self.value))?,
                source: Source::Gitee,
            }));
        }
        if let Source::Saved(scope) = &self.source {
            if io::stdin().is_terminal() {
                ui::warning(format!("{reason} {}", t("api_retry")));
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
        ui::hint(t("api_saved"));
        Ok(())
    }
}
