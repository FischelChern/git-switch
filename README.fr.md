# git-switch

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [Français](README.fr.md) · [Español](README.es.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md)

Changez de compte Git par dépôt, choisissez un compte par défaut et clonez par numéro. Les deux commandes utilisent les mêmes profils. `git switch` continue à changer de branche.

## Installation et mise à jour

L’outil est écrit en Rust. Installez Git et, pour SSH, OpenSSH. Avec Node.js 18+ et npm, la commande ci-dessous installe `git-switch` et `gits` depuis la dernière version stable de GitHub Releases pour macOS, Linux ou Windows (x64 et arm64). Au besoin, elle ajoute le dossier global de npm au PATH utilisateur. Rouvrez le terminal après modification. Utilisez `gits -s update` pour mettre à jour le binaire ou répétez l’installation pour actualiser aussi le lanceur npm.

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
git-switch --version
```

Avant la première publication ou pour compiler les sources, installez Rust stable et lancez cette commande à la racine du dépôt. Choisissez une seule méthode.

```sh
cargo install --path . --locked
```

## Premiers pas

L’interface démarre en chinois simplifié. Votre choix de langue est enregistré et s’applique à toute l’aide. Ajoutez un compte dans n’importe quel répertoire, puis sélectionnez son numéro dans un dépôt Git. Les exemples utilisent le compte 1.

Choisissez avec ↑↓ et Entrée ou tapez le numéro. Sélectionnez la plateforme puis le type d’hébergement si proposé. Seul un serveur personnalisé nécessite une adresse. Après autorisation dans le navigateur, confirmez le nom et l’adresse de commit ou complétez l’adresse manquante. Échap annule l’autorisation, avec un délai maximal de cinq minutes.

```sh
gits -s language fr
gits -h
gits -a
gits -l
gits 1
gits current
```

## Commandes

| Commandes | Raccourci / portée | Action |
| --- | --- | --- |
| `gits add` | `gits -a` | Ajouter des identifiants |
| `gits list` | `gits -l` | Lister les comptes |
| `gits update 2` | `gits -u 2` | Modifier le compte ou les identifiants |
| `gits del 2` | `gits -d 2` | Supprimer le compte et les identifiants gérés |
| `gits 1` | `git-switch 1` | Changer de compte pour ce dépôt |
| `gits --global 1` | `gits -g 1` | Compte global par défaut |
| `gits 1 repo list` | `gits 1 -r / gits 1 -r -l` | Lister les dépôts personnels et partagés |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | Cloner par numéro de la dernière liste |
| `gits 1 clone URL` | `gits 1 -c URL` | Cloner et associer le compte |
| `gits 1 -r --ask-token` | — | Saisir un jeton API pour cette liste sans l’enregistrer |
| `gits current` | `gits -g current` | Compte associé |
| `gits reset` | `gits -g reset` | Rétablir la configuration précédente |
| `gits setting` | `gits -s` | Paramètres |
| `gits --version` | `gits -v` | Afficher la version |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

Les numéros proviennent de la dernière liste obtenue pour ce compte et peuvent changer après actualisation. La liste inclut les dépôts personnels, partagés et d’organisation, y compris les dépôts privés accessibles. Un profil SSH nécessite un jeton API distinct pour la liste. Ce jeton temporaire n’est pas enregistré.

```sh
gits 1 -r
gits 1 -r -c 2
gits 1 -c https://github.com/FischelChern/git-switch.git git-switch-dev
```

## Authentification et portée

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

La connexion par navigateur utilise [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) pour GitHub, GitLab, Bitbucket et Azure DevOps. Une instance privée peut nécessiter OAuth. Les mots de passe et les jetons nécessitent GCM et le trousseau du système, dont Secret Service sous Linux. SSH utilise le chemin d’une clé existante. Les identifiants existants passent par l’assistant Git configuré.

Les paramètres locaux priment sur les paramètres globaux. Les worktrees partagent la configuration du dépôt. Vérifiez les URL avant de confirmer. HTTP transmet les identifiants en clair. Préférez HTTPS. Après modification, sélectionnez de nouveau le profil dans chaque dépôt concerné.

## Paramètres et désinstallation

`gits -s` · ↑↓ Déplacer  Entrée Choisir  Chiffre Accès direct  Esc / 0 Retour

```sh
gits -s
gits -s update
gits -s uninstall
```

Le menu recherche une version stable sur [GitHub Releases](https://github.com/FischelChern/git-switch/releases) et vérifie le SHA-256, le nom et la version du paquet. Sans version publiée, mettez à jour depuis les sources. À la désinstallation, conservez les profils ou supprimez les profils locaux et leurs identifiants gérés. Les clés SSH, identifiants externes et paramètres Git restent en place. Pour rétablir les réglages, lancez `gits reset` dans chaque dépôt concerné, puis `gits -g reset` une fois si vous avez défini un compte global. Pour supprimer uniquement l’installation npm, exécutez

```sh
npm uninstall -g @fischelchern/git-switch
```

## Développement

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
npm test
npm pack --ignore-scripts
```

[Apache-2.0](LICENSE)
