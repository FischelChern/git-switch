# git-switch 的 Gitee OAuth 服务

普通用户在 `gits` 中选 **Gitee → 官方托管 → 浏览器授权** 或运行 `gits add --provider gitee --mode browser` 即可。请在运行命令的电脑上打开浏览器并核对账号。Gitee.com 的其他登录方式及自建服务的通用 OAuth 仍然可用。

正式版使用由项目维护者运行的 `https://www.teamcc.net/oauth/gitee/`。Gitee 只向登记的回调地址发送授权码。服务用应用密钥换取令牌，将令牌交给发起登录的 CLI。服务进程可以接触这次交换的令牌，不把它们写入文件或日志。后续查询仓库、拉取和刷新令牌都由本机直接访问 Gitee。

## 本机联调

1. 在 [Gitee 应用管理](https://gitee.com/oauth/applications) 中使用独立的测试应用，设置回调为 `http://127.0.0.1:18783/oauth/gitee/callback`。保留正式应用的回调地址。只启用 `user_info` 和 `projects`。Gitee 将查看、创建、更新项目合并为一项权限，git-switch 的仓库查询只读。
2. 使用仍受支持的 Node.js LTS 版本，在项目根目录运行 `node services/gitee-oauth/server.mjs`。按提示输入测试应用的 Client ID 和 Client Secret。两次输入都隐藏。保持此终端运行，服务只监听本机回环地址。
3. 在同一台机器的另一终端运行下面的命令。需要 Git、Git Credential Manager 和可用的系统凭证库。浏览器授权后，CLI 会校验 Gitee 登录名。如果公开资料里没有提交邮箱，会提示填写。

```sh
GIT_SWITCH_GITEE_OAUTH_ORIGIN=http://127.0.0.1:18783 cargo build --locked --release
./target/release/gits add --provider gitee --mode browser
./target/release/gits 1 -r
```

把 `1` 换成新增档案的编号。重新授权使用 `gits -u1 --login`。授权结果通过随机端口回到发起登录的本机，浏览器和命令行应位于同一台电脑。若取消、等待超时或账号不符，重新运行登录命令即可。测试结束可用 Ctrl+C 停止服务。

## 服务边界

- Gitee 的[授权码交换](https://gitee.com/api/v5/oauth_doc)由服务端完成。浏览器只向 CLI 传递一次性票据，CLI 以 S256 校验值兑换。回调仅允许 `http://127.0.0.1:<高端口>/callback`。服务端校验独立的 state 与 HttpOnly Cookie，不记录请求内容。会话有效期 5 分钟，票据有效期 60 秒，同时最多保留 1024 项，重启即失效。
- CLI 通过 GCM 把访问令牌、刷新令牌和有效期保存在系统凭证库的独立位置。Git 凭证助手仅向匹配的 Gitee HTTPS 账号返回访问令牌。临近到期时 CLI 直接向 Gitee 刷新，重新校验身份。删除本地档案会删除这份本地凭证，如需撤销授权，请在 Gitee 的授权管理中操作。
- 切勿把 Client Secret 放入仓库、前端、CLI 二进制、Git 配置或命令参数。无终端环境可用受保护的服务端变量 `GITEE_CLIENT_ID`、`GITEE_CLIENT_SECRET`，或用 `--secret-stdin` 从匿名管道读取密钥。

## 托管服务

1. 以独立的低权限用户启动服务，设置 `GITEE_CLIENT_ID`，通过 `--secret-stdin` 读取受保护的密钥。把 `GITEE_OAUTH_ORIGIN` 设为公开 HTTPS 来源，例如 `https://login.example.org`，不带路径及结尾斜杠。应用回调为该来源加 `/oauth/gitee/callback`。
2. 仅代理 `/oauth/gitee/` 到 `127.0.0.1:18783`，保留原始 Host、Origin、Content-Type 和本次回调的 Cookie。禁止缓存、请求及响应体日志、查询串日志。限制请求频率和请求体大小，避免向服务转发站点的其他 Cookie 和认证头。当前实现将会话放在内存中，按单实例运行。
3. 重新构建使用自有服务的 CLI 时，把 `GIT_SWITCH_GITEE_OAUTH_ORIGIN` 设为同一个 HTTPS 来源。该地址仅在编译时读取，用户无需配置 Git OAuth 参数。应用密钥始终只交给服务端。
4. 请求 `GET /oauth/gitee/ready` 应收到 HTTP 204。此检查只反映服务进程和反向代理的状态。上线前还需用实际应用完成浏览器登录，核对账号、仓库列表和拉取结果。

在根目录运行 `node --test tests/gitee-oauth.test.mjs` 可用模拟上游测试服务端。Rust 和 Git 凭证助手的测试使用 `cargo test --locked`。这些测试不需要真实密钥，也不会请求 Gitee 的授权。
