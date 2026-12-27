use super::{pick, Options};
use crate::{
    ask, auth, consent,
    i18n::t,
    input::Back,
    menu,
    profile::{self, Profile},
    remote, ui, yes,
};
use anyhow::{ensure, Result};

fn validate(key: &str, value: &str) -> Result<()> {
    match key {
        "--name" => profile::validate_name(value)?,
        "--email" => profile::validate_email(value)?,
        "--account" => profile::validate_account(value)?,
        "--key" => {
            ensure!(!value.contains(['%', '$']), "{}", t("bad_key"));
            profile::check_key_file(&profile::expand(value))?;
        }
        "--org" => ensure!(profile::identifier(value), "{}", t("need_org")),
        "--ssh-user" => ensure!(profile::identifier(value), "{}", t("bad_ssh_user")),
        "--host" => {
            let mode = if value.starts_with("ssh://") {
                "ssh"
            } else {
                "password"
            };
            remote::connection(value, mode, true)?;
        }
        _ => {}
    }
    Ok(())
}

// 只记录走过的可见步骤和普通字段。密码始终由认证模块单独读取。
pub(super) struct Form<'a> {
    pub opts: &'a Options,
    answers: Vec<(&'static str, String)>,
    position: usize,
    resume: usize,
    authorization: Option<Authorization>,
}

struct Authorization {
    position: usize,
    identity: Profile,
    grant: auth::Grant,
}

impl<'a> Form<'a> {
    pub fn new(opts: &'a Options) -> Self {
        Self {
            opts,
            answers: vec![],
            position: 0,
            resume: 0,
            authorization: None,
        }
    }

    // 回到上一个实际展示过的步骤，略过官方地址、命令行参数等自动填充项。
    fn rewind(&mut self) -> bool {
        if self.position == 0 {
            return false;
        }
        self.resume = self.position - 1;
        self.position = 0;
        if let Some(login) = &self.authorization {
            if self.resume < login.position {
                self.answers.truncate(login.position);
                self.authorization = None;
            }
        }
        true
    }

    fn answer(
        &mut self,
        key: &'static str,
        read: impl FnOnce(Option<&str>) -> Result<String>,
    ) -> Result<String> {
        let index = self.position;
        let previous = self
            .answers
            .get(index)
            .filter(|a| a.0 == key)
            .map(|a| a.1.as_str());
        if index < self.resume {
            if let Some(value) = previous {
                self.position += 1;
                return Ok(value.to_owned());
            }
        }
        let value = read(previous)?;
        if previous != Some(&value) {
            self.answers.truncate(index);
            self.answers.push((key, value.clone()));
        }
        self.position += 1;
        Ok(value)
    }

    pub fn pick(
        &mut self,
        prompt: &'static str,
        options: &[(&str, &str)],
        default: &str,
    ) -> Result<String> {
        let mut title = t(prompt).to_string();
        if menu::interactive() && self.position > 0 {
            if let Some(&("platform", ref provider)) = self.answers.first() {
                title = format!("{}  /  {title}", super::platform(provider));
            }
        }
        self.answer(prompt, |previous| {
            Ok(pick(&title, options, previous.unwrap_or(default))?.to_owned())
        })
    }

    pub fn field(
        &mut self,
        key: &'static str,
        prompt: &str,
        default: Option<&str>,
    ) -> Result<String> {
        if let Some(v) = self.opts.get(key) {
            return Ok(v.clone());
        }
        if !self.opts.is_empty() {
            if let Some(d) = default {
                return Ok(d.to_owned());
            }
        }
        self.answer(key, |previous| {
            let default = previous.or(default);
            if !menu::interactive() {
                return ask(t(prompt), default);
            }
            loop {
                let value = ask(t(prompt), Some(default.unwrap_or_default()))?;
                match validate(key, &value) {
                    Ok(()) if !value.is_empty() || key == "--note" => return Ok(value),
                    Ok(()) => ui::warning(t("required")),
                    Err(err) => ui::warning(err),
                }
            }
        })
    }

    pub fn consent(&mut self, key: &'static str) -> Result<()> {
        self.answer(key, |_| {
            consent(t(key), false)?;
            Ok(String::new())
        })?;
        Ok(())
    }

    pub fn replace_secret(&mut self, mode: &str) -> Result<bool> {
        let key = if mode == "password" {
            "replace_password"
        } else {
            "replace_token"
        };
        Ok(self.answer(key, |_| Ok(yes(t(key))?.to_string()))? == "true")
    }

    // 在提交信息中来回修改无需再次打开浏览器，退回授权前则丢弃这次授权。
    pub fn authorize(&mut self, profile: &mut Profile) -> Result<()> {
        if let Some(login) = &self.authorization {
            *profile = login.identity.clone();
        } else {
            let grant = auth::authorize(profile)?;
            self.authorization = Some(Authorization {
                position: self.position,
                identity: profile.clone(),
                grant,
            });
        }
        Ok(())
    }

    pub fn login(&mut self, profile: &Profile, required: bool) -> Result<Option<auth::Grant>> {
        if profile.gitee_oauth {
            let grant = self.authorization.take().map(|login| login.grant);
            ensure!(!required || grant.is_some(), "{}", t("gitee_failed"));
            return Ok(grant);
        }
        if let Some(login) = &self.authorization {
            login.grant.store(profile)?;
        } else if required {
            auth::login(profile)?;
        }
        Ok(None)
    }

    pub fn collect<T>(&mut self, mut read: impl FnMut(&mut Self) -> Result<T>) -> Result<T> {
        loop {
            match read(self) {
                Err(err) if err.is::<Back>() && self.rewind() => continue,
                result => return result,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn back_changes_branch_without_reusing_later_answers() {
        let opts = Options::new();
        let mut form = Form::new(&opts);
        let mut visits = 0;
        let result = form
            .collect(|form| {
                visits += 1;
                form.answer("site", |_| {
                    assert_eq!(visits, 1);
                    Ok("gitee".into())
                })?;
                let mode = form.answer("mode", |prior| {
                    if visits == 1 {
                        Ok("token".into())
                    } else {
                        assert_eq!(prior, Some("token"));
                        Ok("ssh".into())
                    }
                })?;
                if visits == 1 {
                    anyhow::bail!(Back)
                }
                Ok(mode)
            })
            .unwrap();
        assert_eq!(result, "ssh");
        assert_eq!(visits, 2);
    }
}
