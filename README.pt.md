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

`↑↓ ou número  Enter Confirmar  ⌫ / Del Editar  Esc Voltar`

Em `gits -l`, selecione a conta com ↑↓ ou pelo número. Prima `Enter` para ver os detalhes, `U` para editar e `Esc` para voltar. A conta continua selecionada após a edição. Ao adicionar ou editar uma conta, `Esc` volta ao passo anterior e `Ctrl+C` sai do assistente. Ao voltar ao campo da palavra-passe ou do token, introduza o valor novamente.

`U` e `D` funcionam apenas na lista de contas. Prima `D` para verificar o que será removido. Digite `y` e prima Enter para excluir. Prima Enter sem escrever nada, `N` ou `Esc` para manter a conta.

Após uma exclusão, as contas são renumeradas a partir de 1. Todos os comandos usam os números atuais de `gits -l`. Os repositórios mantêm as associações existentes. Um número fixo num script pode passar a apontar para outra conta.

Escolha a plataforma e o tipo de alojamento quando disponível. Só é preciso indicar o endereço para servidores próprios. Após a autorização no navegador, confirme o nome e o email do commit ou preencha o email em falta. Esc cancela a autorização. O limite é de cinco minutos.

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
| `gits list 1` | `gits -l 1` | Detalhes da conta Git |
| `gits get` | `gits -g` | Contas e configurações Git neste computador |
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

`gits get` ou `gits -g` pesquisa os projetos acessíveis na pasta pessoal e nas pastas adicionais. Importa as identidades para `gits list` sem duplicados e conserva as notas. Ignora pastas ocultas, caches e dependências. Não importa senhas, tokens ou chaves. Complete as contas por confirmar com `gits -u ID`. `gits -g 3` define a conta global.

Escolha uma conta em `gits -l` ou use `gits -l 1` para ver os detalhes. A lista mostra nomes, caminhos e a origem local ou global da conta. A pesquisa de leitura abrange `~/WorkSpace`, o repositório atual e os projetos já selecionados. Adicione pastas com `GIT_SWITCH_SCAN_ROOTS`.

Os números vêm da última consulta bem-sucedida desta conta e podem mudar ao atualizar a lista. A lista inclui repositórios próprios, partilhados e de organizações, incluindo os privados acessíveis. Os perfis SSH precisam de um token da API para listar. O token temporário não fica guardado.

```sh
gits 1 -r
gits 1 -r -c 2
gits 1 -c https://github.com/FischelChern/git-switch.git git-switch-dev
```

## Autenticação e âmbito

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

`1` Senha da conta / token · `2` Entrar pelo navegador · `3` Chave privada SSH · `4` Credenciais Git existentes

A autenticação pelo navegador usa o [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) no GitHub, GitLab, Bitbucket e Azure DevOps. Servidores próprios podem exigir OAuth. Senhas e tokens precisam do GCM e do cofre do sistema, com Secret Service no Linux. O SSH usa o caminho de uma chave existente. As credenciais existentes usam o assistente Git configurado.

Para um servidor próprio, indique primeiro o URL, como `https://git.example.org:8443/git`. Para outra porta SSH, use `ssh://git.example.org:2222`. Outros serviços exigem um servidor compatível e [OAuth genérico do GCM](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md) para iniciar sessão no navegador.

As definições locais prevalecem sobre as globais. Os worktrees partilham a configuração do repositório. Verifique os URLs antes de confirmar. O HTTP transmite credenciais em texto simples. Prefira HTTPS. Após editar uma conta, volte a selecioná-la nos repositórios afetados.

## Definições e desinstalação

`gits -s` · ↑↓ ou número  Enter Confirmar  ⌫ / Del Editar  Esc Voltar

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
