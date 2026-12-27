<div align="center">

# 🔀 git-switch

Mude de conta Git por repositório, escolha uma conta global e clone por número. Os comandos partilham os mesmos perfis. `git switch` continua a mudar de ramo.

[![GitHub Release](https://img.shields.io/github/v/release/FischelChern/git-switch?logo=github&color=2563eb)](https://github.com/FischelChern/git-switch/releases/latest) [![npm](https://img.shields.io/npm/v/@fischelchern/git-switch?logo=npm&color=cb3837)](https://www.npmjs.com/package/@fischelchern/git-switch) [![Rust](https://img.shields.io/badge/Rust-stable-73452d?logo=rust)](https://www.rust-lang.org/) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-16704a)](https://github.com/FischelChern/git-switch/blob/main/LICENSE)

[**🚀 Releases**](https://github.com/FischelChern/git-switch/releases) · [**npm**](https://www.npmjs.com/package/@fischelchern/git-switch) · [**SHA256SUMS**](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS)

[English](https://github.com/FischelChern/git-switch/blob/main/README.md) · [简体中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-CN.md) · [繁體中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-TW.md) · [Français](https://github.com/FischelChern/git-switch/blob/main/docs/README.fr.md) · [Español](https://github.com/FischelChern/git-switch/blob/main/docs/README.es.md) · [हिन्दी](https://github.com/FischelChern/git-switch/blob/main/docs/README.hi.md) · [العربية](https://github.com/FischelChern/git-switch/blob/main/docs/README.ar.md) · [বাংলা](https://github.com/FischelChern/git-switch/blob/main/docs/README.bn.md) · [Português](https://github.com/FischelChern/git-switch/blob/main/docs/README.pt.md) · [Bahasa Indonesia](https://github.com/FischelChern/git-switch/blob/main/docs/README.id.md)

</div>

[📥 Instalar](#install) · [🚀 Primeiros passos](#quickstart) · [⌨️ Comandos](#commands) · [👤 Contas](#accounts) · [📚 Repositórios](#repositories) · [🔐 Autenticação](#authentication) · [⚙️ Definições](#settings) · [🛠️ Desenvolvimento](#development)

> [!NOTE]
> Com [v1.2.0](https://github.com/FischelChern/git-switch/releases/tag/v1.2.0), entre no Gitee.com pelo navegador ou reutilize as credenciais do Git no GitHub, Gitee e Gitea. Use `--ask-token` para uma consulta sem salvar o token.

<a name="install"></a>

## 📥 Instalação e atualização

**macOS, Windows e Linux · x64 e ARM64**

Instale o Git e escolha um método. O lançador npm requer Node.js 18 ou superior. Obtém o binário estável mais recente no GitHub Releases, verifica o SHA-256 e a versão e adiciona a pasta global do npm ao PATH do utilizador se necessário. Nesse caso, abra um novo terminal.

### 📦 [npm](https://www.npmjs.com/package/@fischelchern/git-switch)

```sh
npm install -g @fischelchern/git-switch
git-switch --version
gits -v
```

| Atualizar | Desinstalar |
| --- | --- |
| `npm update -g @fischelchern/git-switch` · `npm install -g @fischelchern/git-switch@latest` | `npm uninstall -g @fischelchern/git-switch` |

Mantenha o prefixo `@fischelchern/`. Use `git-switch` ou `gits`. Para atualizar apenas o binário, execute `gits -s update`. Se o npm bloquear os scripts, permita o `postinstall` deste pacote e execute `npm rebuild -g @fischelchern/git-switch`.

As sessões de login e as sessões interativas do Bash carregam o diretório de comandos do npm. Uma instalação antiga que apareça antes no PATH mantém a prioridade. Confira os caminhos com `type -a gits git-switch` no Bash ou Zsh, ou `Get-Command gits, git-switch -All` no PowerShell.

> [!TIP]
> Com [Node.js 22.x a partir de 22.21 ou versão 24 e posteriores](https://nodejs.org/en/learn/http/enterprise-network-configuration), o instalador usa `HTTPS_PROXY` e respeita `NO_PROXY`. Defina `NODE_USE_ENV_PROXY=0` para desativar o proxy automático. As versões anteriores usam conexão direta. No npm 11.21, acrescente [`--allow-scripts=@fischelchern/git-switch`](https://docs.npmjs.com/cli/v11/commands/npm-install/#allow-scripts) para permitir o script deste pacote apenas desta vez.
>
> O instalador faz até três tentativas em caso de erro temporário de rede. Se o download dos metadados ou do binário falhar, verifique a conexão e o proxy. Se a soma de verificação ou a versão não corresponder, a instalação será interrompida imediatamente.

<details>
<summary>Instalar a partir do arquivo do GitHub</summary>

O arquivo instala o lançador do ramo principal. O binário continua a vir da versão estável.

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
```

</details>

### 💾 [Transferência direta · Releases](https://github.com/FischelChern/git-switch/releases/latest)

| OS | x64 | ARM64 |
| --- | --- | --- |
| macOS | [macOS x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-x86_64) | [macOS ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-aarch64) |
| Linux | [Linux x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-x86_64) | [Linux ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-aarch64) |
| Windows | [Windows x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-x86_64.exe) | [Windows ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-aarch64.exe) |

Verifique o ficheiro com [`SHA256SUMS`](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS). Dê-lhe o nome `git-switch` ou `git-switch.exe` no Windows. Torne-o executável no macOS ou Linux e coloque-o numa pasta do PATH. Crie uma cópia chamada `gits` ou `gits.exe` para o comando curto. Substitua ou elimine os dois ficheiros manualmente.

### 🦀 Compilar a partir do código fonte

Com Rust estável e Cargo, execute o seguinte na raiz do repositório para instalar ambos os comandos.

```sh
cargo install --path . --locked
```

<a name="quickstart"></a>

## 🚀 Primeiros passos

O idioma inicial é chinês simplificado. A preferência fica guardada e aplica-se a toda a ajuda. Adicione uma conta em qualquer pasta e escolha o seu número dentro de um repositório Git. Os exemplos usam a conta 1.

```sh
gits -s language pt
gits -h
gits -a
gits -l
```

### Exemplo de contas

```text
N.º  Plataforma Git  Nome       Conta      Nota
1    GitHub          Alex Chen  alex-dev   Pessoal
2    GitLab          Alex Chen  alex-work  Trabalho
```

`↑↓ ou número  Enter Detalhes  U Editar  D Excluir  Esc Voltar`

### Num repositório existente

Use o número atual. O exemplo associa a conta 1 ao repositório atual e mostra a identidade ativa.

```sh
gits 1
gits current
```

Use `gits 1 --remote upstream` para escolher o remoto. `gits -g 1` define a conta global sem alterar os endereços. `gits reset` repõe a configuração local e `gits -g reset` a global.

<a name="commands"></a>

## ⌨️ Comandos

| Comandos | Atalho / âmbito | Ação |
| --- | --- | --- |
| `gits` | `git-switch` | Escolher uma conta no terminal |
| `gits add` | `gits -a` | Adicionar credenciais |
| `gits list` | `gits -l` | Listar contas |
| `gits list 1` | `gits -l 1` | Detalhes da conta Git |
| `gits get` | `gits -g` | Importar as identidades Git detetadas neste computador |
| `gits update 2` | `gits -u 2` | Editar conta ou credenciais |
| `gits del` / `gits del 2` | `gits -d` / `gits -d 2` | Apagar conta e credenciais geridas |
| `gits 1` | `git-switch 1` | Mudar conta do repositório |
| `gits --global 1` | `gits -g 1` | Padrão global |
| `gits 1 repo list` | `gits 1 -r` / `gits 1 -r -l` | Listar repositórios próprios e partilhados |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | Clonar pelo número da última lista |
| `gits 1 clone URL` | `gits 1 -c URL` | Clonar e associar a conta |
| `gits 1 -r --ask-token` | — | Pedir um token da API só para esta consulta, sem o guardar |
| `gits 1 -r --use-git-token` | — | Confirme que a credencial Git é um token e use-o uma vez sem guardar uma cópia |
| `gits current` | `gits -g current` | Conta associada |
| `gits reset` | `gits -g reset` | Restaurar configuração anterior |
| `gits setting` | `gits -s` | Definições |
| `gits --version` | `gits -v` | Mostrar versão |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

<a name="accounts"></a>

## 👤 Contas

### `gits -l`

Em `gits -l`, selecione a conta com ↑↓ ou pelo número. Prima `Enter` para ver os detalhes, `U` para editar e `Esc` para voltar. A conta continua selecionada após a edição. Ao adicionar ou editar uma conta, `Esc` volta ao passo anterior e `Ctrl+C` sai do assistente. Ao voltar ao campo da palavra-passe ou do token, introduza o valor novamente.

`U` e `D` funcionam apenas na lista de contas. Prima `D` para verificar o que será removido. Digite `y` e prima Enter para excluir. Prima Enter sem escrever nada, `N` ou `Esc` para manter a conta.

> [!IMPORTANT]
> Após uma exclusão, as contas são renumeradas a partir de 1. Todos os comandos usam os números atuais de `gits -l`. Os repositórios mantêm as associações existentes. Um número fixo num script pode passar a apontar para outra conta.

Editar ou excluir uma conta não altera os repositórios. Volte a aplicar a conta depois de a editar. Uma conta excluída aparece como `—` em `gits current`.

### `gits get` · `gits -g`

`gits get` ou `gits -g` pesquisa os projetos acessíveis na pasta pessoal e nas pastas adicionais. Importa as identidades para `gits list` sem duplicados e conserva as notas. Ignora pastas ocultas, caches e dependências. Não importa senhas, tokens ou chaves. Complete as contas por confirmar com `gits -u ID`. `gits -g 3` define a conta global.

Escolha uma conta em `gits -l` ou use `gits -l 1` para ver os detalhes. A lista mostra nomes, caminhos e a origem local ou global da conta. A pesquisa de leitura abrange `~/WorkSpace`, o repositório atual e os projetos já selecionados. Adicione pastas com `GIT_SWITCH_SCAN_ROOTS`.

<a name="repositories"></a>

## 📚 Repositórios

Os números vêm da última consulta bem-sucedida desta conta e podem mudar ao atualizar a lista. A lista inclui repositórios próprios, partilhados e de organizações, incluindo os privados acessíveis.

Com senha ou SSH, `gits 1 -r` pede um token da API com permissão de leitura dos repositórios. A entrada fica oculta. Após uma consulta bem-sucedida, o Git Credential Manager salva o token para esse perfil, separado da senha do Git ou da chave SSH. As consultas seguintes o reutilizam. Se o servidor recusar o token salvo, informe outro ou pressione `Esc` para voltar. A API RPC do Gitblit usa a senha da conta com HTTP Basic.

Os perfis com token ou login pelo navegador reutilizam suas credenciais. `gits 1 -r --ask-token` usa um token temporário para uma única consulta, sem alterar as credenciais salvas. Ao fornecer um token do Gitee manualmente, use um [token pessoal](https://gitee.com/profile/personal_access_tokens) da mesma conta.

Para credenciais existentes ou perfis antigos combinados, escolha `y` apenas se a credencial salva for um token pessoal. `gits 1 -r` verifica a conta e salva uma cópia para a API após ler todas as páginas. Escolha `n` para fornecer outro token. `gits 1 -r --use-git-token` usa o token uma vez sem salvar cópia. Nunca use essa opção com senhas.

No GitHub, tokens de acesso granular precisam de leitura de Metadata e, para clonar repositórios privados, de Contents. No Gitee, conceda leitura de conta e repositórios e use um token HTTPS com autenticação de dois fatores. O Gitea exige `read:user` e `read:repository`. `read:organization` permite identificar organizações.

```sh
gits 1 -r
```

| N.º | Vínculo | Visibilidade | Repositório |
| --- | --- | --- | --- |
| 1 | Pessoal | Público | dotfiles |
| 2 | Organização/equipa | Privado | studio/api |
| 3 | Colaborador | Privado | mobile |
| 4 | Pessoal | Privado | notes |

Prima Enter para ver os detalhes e confirme a clonagem. A relação e a visibilidade aparecem separadamente. Para outros serviços Git, clone pelo endereço, sem listagem de repositórios.

### Exemplos

**`alex-dev` → `studio/api`**

```sh
gits 1 -r -c 2
```

**HTTPS**

```sh
gits 1 -c https://github.com/FischelChern/git-switch.git git-switch-dev
```

**SSH**

```sh
gits 1 -c git@github.com:FischelChern/git-switch.git git-switch-ssh
```

<a name="authentication"></a>

## 🔐 Autenticação e âmbito

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

1. **Senha da conta** · `--mode password`
2. **Chave privada SSH** · `--mode ssh`
3. **Token** · `--mode token`
4. **Entrar pelo navegador** · `--mode browser`

GitHub, Gitee e Gitea aceitam `--mode existing` para usar o assistente de credenciais Git. No GitHub.com, essa opção substitui a senha na posição 1 e o token (3) é o padrão. No Gitee e no Gitea, é a opção 5.

Use uma senha somente se o servidor aceitar. Os antigos perfis de senha ou token passam a usar senha por padrão. Para usar o mesmo token no Git e na API, execute `gits -u 1 --mode token --login`.

Escolha a plataforma e o tipo de alojamento quando disponível. Só é preciso indicar o endereço para servidores próprios. Após a autorização no navegador, confirme o nome e o email do commit ou preencha o email em falta. Esc cancela a autorização. O limite é de cinco minutos.

A autenticação pelo navegador usa o [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) no GitHub, GitLab, Bitbucket e Azure DevOps. Servidores próprios podem exigir OAuth. Senhas e tokens precisam do GCM e do cofre do sistema, com Secret Service no Linux. O OpenSSH usa o caminho de uma chave existente.

Para entrar no **Gitee.com**, execute `gits add --provider gitee --mode browser`. Não é preciso criar um token pessoal nem configurar o Git OAuth.

O [serviço de autorização do git-switch](https://github.com/FischelChern/git-switch/blob/main/services/gitee-oauth/README.md) troca o código por tokens e os envia à CLI. Ele solicita `user_info` e `projects`. O Gitee reúne em `projects` a visualização, a criação e a atualização de projetos. A listagem dos repositórios só lê dados.

Para um servidor próprio, indique primeiro o URL, como `https://git.example.org:8443/git`. Para outra porta SSH, use `ssh://git.example.org:2222`. Outros serviços exigem um servidor compatível e [OAuth genérico do GCM](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md) para iniciar sessão no navegador.

As definições locais prevalecem sobre as globais. Os worktrees partilham a configuração do repositório. Verifique os URLs antes de confirmar. O HTTP transmite credenciais em texto simples. Prefira HTTPS. Após editar uma conta, volte a selecioná-la nos repositórios afetados.

> [!TIP]
> Use `--org` para o Azure DevOps, `--api-port` para a porta da API de um perfil SSH e `gits -u 1 --login` para voltar a autenticar-se. Não inclua palavras-passe nem tokens em comandos ou endereços.
>
> `gits 1 -r --api-port 8443` altera apenas a porta web dessa consulta. O protocolo e o caminho de implantação são mantidos. Cada endereço da API tem seu próprio token.

<a name="settings"></a>

## ⚙️ Definições e desinstalação

`gits -s` · ↑↓ ou número  Enter Confirmar  ⌫ / Del Editar  Esc Voltar

| # | Definições | Comandos |
| --- | --- | --- |
| 1 | Idioma | `gits -s language` · `gits -s language pt` |
| 2 | Verificar atualizações | `gits -s update` |
| 3 | Desinstalar | `gits -s uninstall` |

Use `gits -s` para escolher o idioma, atualizar ou desinstalar. Com npm ou Cargo, o programa verifica os binários do [GitHub Releases](https://github.com/FischelChern/git-switch/releases) antes da atualização. Pode manter as contas ou remover perfis, credenciais geridas, listas e preferências. As credenciais externas, chaves SSH e configurações Git são mantidas. Reponha primeiro as associações que pretende remover.

<a name="development"></a>

## 🛠️ Desenvolvimento

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
cargo run --release --locked --bin gits -- add -h
npm test
npm pack --ignore-scripts
```

⚖️ [Apache-2.0](https://github.com/FischelChern/git-switch/blob/main/LICENSE)
