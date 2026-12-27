<div align="center">

# 🔀 git-switch

Changez de compte Git par dépôt, choisissez un compte par défaut et clonez par numéro. Les deux commandes utilisent les mêmes profils. `git switch` continue à changer de branche.

[![GitHub Release](https://img.shields.io/github/v/release/FischelChern/git-switch?logo=github&color=2563eb)](https://github.com/FischelChern/git-switch/releases/latest) [![npm](https://img.shields.io/npm/v/@fischelchern/git-switch?logo=npm&color=cb3837)](https://www.npmjs.com/package/@fischelchern/git-switch) [![Rust](https://img.shields.io/badge/Rust-stable-73452d?logo=rust)](https://www.rust-lang.org/) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-16704a)](https://github.com/FischelChern/git-switch/blob/main/LICENSE)

[**🚀 Releases**](https://github.com/FischelChern/git-switch/releases) · [**npm**](https://www.npmjs.com/package/@fischelchern/git-switch) · [**SHA256SUMS**](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS)

[English](https://github.com/FischelChern/git-switch/blob/main/README.md) · [简体中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-CN.md) · [繁體中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-TW.md) · [Français](https://github.com/FischelChern/git-switch/blob/main/docs/README.fr.md) · [Español](https://github.com/FischelChern/git-switch/blob/main/docs/README.es.md) · [हिन्दी](https://github.com/FischelChern/git-switch/blob/main/docs/README.hi.md) · [العربية](https://github.com/FischelChern/git-switch/blob/main/docs/README.ar.md) · [বাংলা](https://github.com/FischelChern/git-switch/blob/main/docs/README.bn.md) · [Português](https://github.com/FischelChern/git-switch/blob/main/docs/README.pt.md) · [Bahasa Indonesia](https://github.com/FischelChern/git-switch/blob/main/docs/README.id.md)

</div>

[📥 Installation](#install) · [🚀 Premiers pas](#quickstart) · [⌨️ Commandes](#commands) · [👤 Comptes](#accounts) · [📚 Dépôts](#repositories) · [🔐 Authentification](#authentication) · [⚙️ Paramètres](#settings) · [🛠️ Développement](#development)

> [!NOTE]
> Avec [v1.2.0](https://github.com/FischelChern/git-switch/releases/tag/v1.2.0), connectez-vous à Gitee.com dans le navigateur ou réutilisez vos identifiants Git pour GitHub, Gitee et Gitea. L’option `--ask-token` permet de lister les dépôts une seule fois sans enregistrer le jeton.

<a name="install"></a>

## 📥 Installation et mise à jour

**macOS, Windows et Linux · x64 et ARM64**

Installez Git, puis choisissez une méthode. Le lanceur npm nécessite Node.js 18 ou plus récent. Il récupère le binaire stable depuis GitHub Releases, vérifie sa somme SHA-256 et sa version, puis ajoute le répertoire global de npm au PATH utilisateur si nécessaire. Dans ce cas, ouvrez un nouveau terminal.

### 📦 [npm](https://www.npmjs.com/package/@fischelchern/git-switch)

```sh
npm install -g @fischelchern/git-switch
git-switch --version
gits -v
```

| Mettre à jour | Désinstaller |
| --- | --- |
| `npm update -g @fischelchern/git-switch` · `npm install -g @fischelchern/git-switch@latest` | `npm uninstall -g @fischelchern/git-switch` |

Gardez le préfixe `@fischelchern/`. Après installation, utilisez `git-switch` ou `gits`. Pour mettre à jour uniquement le binaire, lancez `gits -s update`. Si npm bloque les scripts, autorisez le `postinstall` de ce paquet et lancez `npm rebuild -g @fischelchern/git-switch`.

Les sessions Bash de connexion et interactives chargent le dossier des commandes npm. Une ancienne installation placée avant ce dossier dans le PATH reste prioritaire. Vérifiez les chemins avec `type -a gits git-switch` dans Bash ou Zsh, ou `Get-Command gits, git-switch -All` dans PowerShell.

> [!TIP]
> Avec [Node.js 22.x à partir de 22.21 ou les versions 24 et ultérieures](https://nodejs.org/en/learn/http/enterprise-network-configuration), le programme d’installation utilise `HTTPS_PROXY` et respecte `NO_PROXY`. Définissez `NODE_USE_ENV_PROXY=0` pour désactiver le proxy automatique. Les versions antérieures se connectent directement. Avec npm 11.21, ajoutez [`--allow-scripts=@fischelchern/git-switch`](https://docs.npmjs.com/cli/v11/commands/npm-install/#allow-scripts) pour autoriser le script de ce paquet une seule fois.
>
> En cas d’erreur réseau temporaire, le programme fait jusqu’à trois tentatives. Si le téléchargement des métadonnées ou du binaire échoue, vérifiez le réseau et le proxy. Une somme de contrôle ou une version incorrecte interrompt immédiatement l’installation.

<details>
<summary>Installation depuis l’archive GitHub</summary>

Cette archive installe le lanceur de la branche principale. Le binaire provient toujours de la dernière version stable.

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
```

</details>

### 💾 [Téléchargement direct · Releases](https://github.com/FischelChern/git-switch/releases/latest)

| OS | x64 | ARM64 |
| --- | --- | --- |
| macOS | [macOS x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-x86_64) | [macOS ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-aarch64) |
| Linux | [Linux x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-x86_64) | [Linux ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-aarch64) |
| Windows | [Windows x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-x86_64.exe) | [Windows ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-aarch64.exe) |

Vérifiez le fichier avec [`SHA256SUMS`](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS). Renommez-le en `git-switch` ou `git-switch.exe` sous Windows. Rendez-le exécutable sous macOS ou Linux et placez-le dans le PATH. Copiez-le sous le nom `gits` ou `gits.exe` pour la commande courte. Remplacez ou supprimez les deux fichiers manuellement.

### 🦀 Compiler le code source

Avec Rust stable et Cargo, exécutez la commande à la racine du dépôt pour installer les deux commandes.

```sh
cargo install --path . --locked
```

<a name="quickstart"></a>

## 🚀 Premiers pas

L’interface démarre en chinois simplifié. Votre choix de langue est enregistré et s’applique à toute l’aide. Ajoutez un compte dans n’importe quel répertoire, puis sélectionnez son numéro dans un dépôt Git. Les exemples utilisent le compte 1.

```sh
gits -s language fr
gits -h
gits -a
gits -l
```

### Exemple de comptes

```text
Nº  Plateforme Git  Nom        Compte     Note
1   GitHub          Alex Chen  alex-dev   Personnel
2   GitLab          Alex Chen  alex-work  Travail
```

`↑↓ ou numéro  Entrée Détails  U Modifier  D Supprimer  Échap Retour`

### Dans un dépôt existant

Utilisez le numéro actuel. Cet exemple associe le compte 1 au dépôt courant et vérifie l’identité.

```sh
gits 1
gits current
```

Utilisez `--remote upstream` pour préciser le dépôt distant. `gits -g 1` définit le compte global sans changer les URL. `gits reset` restaure la configuration locale et `gits -g reset` la configuration globale.

<a name="commands"></a>

## ⌨️ Commandes

| Commandes | Raccourci / portée | Action |
| --- | --- | --- |
| `gits` | `git-switch` | Choisir un compte dans le terminal |
| `gits add` | `gits -a` | Ajouter des identifiants |
| `gits list` | `gits -l` | Lister les comptes |
| `gits list 1` | `gits -l 1` | Détails du compte Git |
| `gits get` | `gits -g` | Importer les identités Git détectées sur cet ordinateur |
| `gits update 2` | `gits -u 2` | Modifier le compte ou les identifiants |
| `gits del` / `gits del 2` | `gits -d` / `gits -d 2` | Supprimer le compte et les identifiants gérés |
| `gits 1` | `git-switch 1` | Changer de compte pour ce dépôt |
| `gits --global 1` | `gits -g 1` | Compte global par défaut |
| `gits 1 repo list` | `gits 1 -r` / `gits 1 -r -l` | Lister les dépôts personnels et partagés |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | Cloner par numéro de la dernière liste |
| `gits 1 clone URL` | `gits 1 -c URL` | Cloner et associer le compte |
| `gits 1 -r --ask-token` | — | Saisir un jeton API pour cette liste sans l’enregistrer |
| `gits 1 -r --use-git-token` | — | Confirmez que l’identifiant Git est un jeton et utilisez-le une fois sans le copier |
| `gits current` | `gits -g current` | Compte associé |
| `gits reset` | `gits -g reset` | Rétablir la configuration précédente |
| `gits setting` | `gits -s` | Paramètres |
| `gits --version` | `gits -v` | Afficher la version |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

<a name="accounts"></a>

## 👤 Comptes

### `gits -l`

Dans `gits -l`, choisissez un compte avec ↑↓ ou son numéro. Appuyez sur `Entrée` pour voir les détails, `U` pour modifier et `Échap` pour revenir. Le compte reste sélectionné après modification. Pendant l’ajout ou la modification, `Échap` revient à l’étape précédente et `Ctrl+C` quitte l’assistant. Saisissez à nouveau le mot de passe ou le jeton si vous revenez à ce champ.

`U` et `D` fonctionnent uniquement dans la liste des comptes. Appuyez sur `D` pour vérifier les éléments à supprimer. Tapez `y` et validez avec Entrée pour supprimer. Entrée sans saisie, `N` ou `Échap` conservent le compte.

> [!IMPORTANT]
> Après une suppression, les comptes sont renumérotés à partir de 1. Toutes les commandes utilisent les numéros actuels de `gits -l`. Les associations des dépôts restent inchangées. Un numéro fixe dans un script peut désigner un autre compte.

Les modifications et suppressions ne réécrivent pas les dépôts. Appliquez à nouveau un compte après modification. Une association à un compte supprimé affiche `—` dans `gits current`.

### `gits get` · `gits -g`

`gits get` ou `gits -g` analyse les projets accessibles du dossier personnel et des dossiers ajoutés. Les identités Git sont importées dans `gits list` sans doublons et les notes sont conservées. Les dossiers cachés, caches et dépendances sont ignorés. Aucun mot de passe, jeton ou contenu de clé n’est importé. Complétez les identités à confirmer avec `gits -u ID`. `gits -g 3` définit le compte global.

Dans `gits -l`, sélectionnez un compte ou utilisez `gits -l 1` pour afficher ses détails. La liste indique les noms, les chemins et l’origine locale ou globale du compte. La recherche en lecture seule couvre `~/WorkSpace`, le dépôt courant et les projets déjà sélectionnés. Ajoutez des dossiers avec `GIT_SWITCH_SCAN_ROOTS`.

<a name="repositories"></a>

## 📚 Dépôts

Les numéros proviennent de la dernière liste obtenue pour ce compte et peuvent changer après actualisation. La liste inclut les dépôts personnels, partagés et d’organisation, y compris les dépôts privés accessibles.

Avec un mot de passe ou SSH, `gits 1 -r` demande un jeton API autorisé à lire les dépôts. La saisie est masquée. Après une requête réussie, Git Credential Manager le conserve pour ce profil, séparément du mot de passe Git ou de la clé SSH. Il sera réutilisé automatiquement. En cas de refus du jeton enregistré, saisissez un nouveau jeton ou appuyez sur `Esc` pour revenir. Avec Gitblit, l’API RPC utilise le mot de passe du compte via HTTP Basic.

Les profils avec jeton ou connexion par navigateur réutilisent leurs identifiants. `gits 1 -r --ask-token` utilise un jeton temporaire pour cette seule requête sans modifier les identifiants enregistrés. Pour saisir un jeton Gitee manuellement, utilisez un [jeton personnel](https://gitee.com/profile/personal_access_tokens) du même compte.

Avec un identifiant existant ou un ancien profil combiné, répondez `y` uniquement si vous avez enregistré un jeton personnel. `gits 1 -r` vérifie le compte et enregistre une copie pour l’API après lecture de toutes les pages. Répondez `n` pour fournir un autre jeton. `gits 1 -r --use-git-token` réutilise le jeton une fois sans le copier. N’utilisez jamais cette option avec un mot de passe.

Sur GitHub, les jetons à permissions précises nécessitent la lecture de Metadata et, pour cloner des dépôts privés, de Contents. Sur Gitee, autorisez la lecture du compte et des dépôts et utilisez un jeton HTTPS avec la double authentification. Gitea requiert `read:user` et `read:repository`. `read:organization` permet d’identifier les organisations.

```sh
gits 1 -r
```

| Nº | Appartenance | Visibilité | Dépôt |
| --- | --- | --- | --- |
| 1 | Personnel | Public | dotfiles |
| 2 | Organisation/équipe | Privé | studio/api |
| 3 | Collaborateur | Privé | mobile |
| 4 | Personnel | Privé | notes |

Appuyez sur Entrée pour voir les détails et confirmez avant de cloner. La relation et la visibilité sont séparées. Pour un autre service Git, utilisez directement son URL, sans passer par la liste.

### Exemples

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

## 🔐 Authentification et portée

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

1. **Mot de passe du compte** · `--mode password`
2. **Clé privée SSH** · `--mode ssh`
3. **Jeton** · `--mode token`
4. **Connexion par navigateur** · `--mode browser`

GitHub, Gitee et Gitea acceptent `--mode existing` pour utiliser votre assistant Git. Sur GitHub.com, ce choix remplace le mot de passe en position 1 et le jeton (3) est sélectionné par défaut. Sur Gitee et Gitea, c’est le choix 5.

Utilisez un mot de passe uniquement si le serveur l’accepte. Les anciens profils combinés sont traités comme des profils avec mot de passe. Pour utiliser un jeton pour Git et l’API, exécutez `gits -u 1 --mode token --login`.

Sélectionnez la plateforme puis le type d’hébergement si proposé. Seul un serveur personnalisé nécessite une adresse. Après autorisation dans le navigateur, confirmez le nom et l’adresse de commit ou complétez l’adresse manquante. Échap annule l’autorisation, avec un délai maximal de cinq minutes.

La connexion par navigateur utilise [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) pour GitHub, GitLab, Bitbucket et Azure DevOps. Une instance privée peut nécessiter OAuth. Les mots de passe et les jetons nécessitent GCM et le trousseau du système, dont Secret Service sous Linux. OpenSSH utilise le chemin d’une clé existante.

Pour **Gitee.com**, exécutez `gits add --provider gitee --mode browser`. Aucun jeton personnel ni paramètre Git OAuth n’est nécessaire.

Le [service d’autorisation de git-switch](https://github.com/FischelChern/git-switch/blob/main/services/gitee-oauth/README.md) échange le code contre des jetons et les transmet à la CLI. Il demande `user_info` et `projects`. Gitee regroupe la consultation, la création et la mise à jour des projets dans `projects`. L’affichage des dépôts se limite à la lecture.

Pour un serveur autohébergé, saisissez d’abord l’URL, par exemple `https://git.example.org:8443/git`. Pour un port SSH personnalisé, utilisez `ssh://git.example.org:2222`. Les autres services nécessitent un serveur compatible et [OAuth générique GCM](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md) pour la connexion par navigateur.

Les paramètres locaux priment sur les paramètres globaux. Les worktrees partagent la configuration du dépôt. Vérifiez les URL avant de confirmer. HTTP transmet les identifiants en clair. Préférez HTTPS. Après modification, sélectionnez de nouveau le profil dans chaque dépôt concerné.

> [!TIP]
> Utilisez `--org` pour une organisation Azure DevOps, `--api-port` pour le port de l’API d’un profil SSH et `gits -u 1 --login` pour vous authentifier à nouveau. Gardez les mots de passe et jetons hors des commandes et URL.
>
> `gits 1 -r --api-port 8443` change uniquement le port web de cette requête. Le protocole et le chemin de déploiement sont conservés. Chaque adresse API a son propre jeton.

<a name="settings"></a>

## ⚙️ Paramètres et désinstallation

`gits -s` · ↑↓ ou numéro  Entrée Valider  ⌫ / Del Modifier  Esc Retour

| # | Paramètres | Commandes |
| --- | --- | --- |
| 1 | Langue | `gits -s language` · `gits -s language fr` |
| 2 | Rechercher des mises à jour | `gits -s update` |
| 3 | Désinstaller | `gits -s uninstall` |

Dans `gits -s`, changez de langue, mettez à jour ou désinstallez. Avec npm ou Cargo, le programme vérifie les mises à jour de [GitHub Releases](https://github.com/FischelChern/git-switch/releases). Vous pouvez garder les comptes ou supprimer aussi les profils, les identifiants gérés, les listes et les réglages. Les identifiants externes, les fichiers de clés SSH et la configuration Git sont conservés. Restaurez d’abord les associations à retirer.

<a name="development"></a>

## 🛠️ Développement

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
