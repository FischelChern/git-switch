# git-switch

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [Français](README.fr.md) · [Español](README.es.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md)

Mude de conta Git por repositório, escolha uma conta global e clone por número. Os comandos partilham os mesmos perfis. `git switch` continua a mudar de ramo.

## Instalação e atualização

A ferramenta foi escrita em Rust. Instale Git e, para SSH, OpenSSH. Com Node.js 18+ e npm, o comando instala `git-switch` e `gits` com a versão estável mais recente do GitHub Releases para macOS, Linux ou Windows (x64 e arm64). Se necessário, adiciona a pasta global do npm ao PATH do utilizador. Reabra o terminal após a alteração. Use `gits -s update` para atualizar o binário ou repita a instalação para atualizar também o lançador npm.

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
git-switch --version
```

Antes da primeira versão ou para compilar o código fonte, instale Rust estável e execute o comando na raiz do repositório. Escolha apenas um método.

```sh
cargo install --path . --locked
```

## Primeiros passos

O idioma inicial é chinês simplificado. A preferência fica guardada e aplica-se a toda a ajuda. Adicione uma conta em qualquer pasta e escolha o seu número dentro de um repositório Git. Os exemplos usam a conta 1.

Use ↑↓ e Enter ou digite o número. Escolha a plataforma e o tipo de alojamento quando disponível. Só é preciso indicar o endereço para servidores próprios. Após a autorização no navegador, confirme o nome e o email do commit ou preencha o email em falta. Esc cancela a autorização. O limite é de cinco minutos.

```sh
gits -s language pt
gits -h
gits -a
gits -l
gits 1
gits current
```

## Comandos

| Comandos | Atalho / âmbito | Ação |
| --- | --- | --- |
| `gits add` | `gits -a` | Adicionar credenciais |
| `gits list` | `gits -l` | Listar contas |
| `gits update 2` | `gits -u 2` | Editar conta ou credenciais |
| `gits del 2` | `gits -d 2` | Apagar conta e credenciais geridas |
| `gits 1` | `git-switch 1` | Mudar conta do repositório |
| `gits --global 1` | `gits -g 1` | Padrão global |
| `gits 1 repo list` | `gits 1 -r / gits 1 -r -l` | Listar repositórios próprios e partilhados |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | Clonar pelo número da última lista |
| `gits 1 clone URL` | `gits 1 -c URL` | Clonar e associar a conta |
| `gits 1 -r --ask-token` | — | Pedir um token da API só para esta consulta, sem o guardar |
| `gits current` | `gits -g current` | Conta associada |
| `gits reset` | `gits -g reset` | Restaurar configuração anterior |
| `gits setting` | `gits -s` | Definições |
| `gits --version` | `gits -v` | Mostrar versão |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

Os números vêm da última consulta bem-sucedida desta conta e podem mudar ao atualizar a lista. A lista inclui repositórios próprios, partilhados e de organizações, incluindo os privados acessíveis. Os perfis SSH precisam de um token da API para listar. O token temporário não fica guardado.

```sh
gits 1 -r
gits 1 -r -c 2
gits 1 -c https://github.com/FischelChern/git-switch.git git-switch-dev
```

## Autenticação e âmbito

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

A autenticação pelo navegador usa o [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) no GitHub, GitLab, Bitbucket e Azure DevOps. Servidores próprios podem exigir OAuth. Senhas e tokens precisam do GCM e do cofre do sistema, com Secret Service no Linux. O SSH usa o caminho de uma chave existente. As credenciais existentes usam o assistente Git configurado.

As definições locais prevalecem sobre as globais. Os worktrees partilham a configuração do repositório. Verifique os URLs antes de confirmar. O HTTP transmite credenciais em texto simples. Prefira HTTPS. Após editar uma conta, volte a selecioná-la nos repositórios afetados.

## Definições e desinstalação

`gits -s` · ↑↓ Mover  Enter Escolher  Número Atalho  Esc / 0 Voltar

```sh
gits -s
gits -s update
gits -s uninstall
```

O menu consulta versões estáveis no [GitHub Releases](https://github.com/FischelChern/git-switch/releases) e verifica o SHA-256, nome e versão do pacote. Sem versão publicada, atualize pelo código fonte. Ao desinstalar pode manter os perfis ou apagar os perfis locais e as credenciais geridas. As chaves SSH, credenciais externas e configurações Git são mantidas. Execute `gits reset` em cada repositório associado. Se tiver uma conta global, execute também `gits -g reset` uma vez. Para remover apenas a instalação npm execute

```sh
npm uninstall -g @fischelchern/git-switch
```

## Desenvolvimento

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
npm test
npm pack --ignore-scripts
```

[Apache-2.0](LICENSE)
