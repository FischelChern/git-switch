# git-switch

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [Français](README.fr.md) · [Español](README.es.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md)

Cambia de cuenta Git por repositorio, elige una cuenta global y clona por número. Ambos comandos comparten los mismos perfiles. `git switch` sigue cambiando de rama.

## Instalación y actualización

La herramienta está escrita en Rust. Instala Git y, para SSH, OpenSSH. Con Node.js 18+ y npm, este comando instala `git-switch` y `gits` desde la última versión estable de GitHub Releases para macOS, Linux o Windows (x64 y arm64). Si hace falta, agrega el directorio global de npm al PATH del usuario. Abre otra terminal tras el cambio. Usa `gits -s update` para actualizar el binario o repite la instalación para renovar también el lanzador de npm.

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
git-switch --version
```

Antes de la primera publicación o para compilar desde el código fuente, instala Rust estable y ejecuta este comando en el repositorio. Elige un solo método.

```sh
cargo install --path . --locked
```

## Primeros pasos

La interfaz empieza en chino simplificado. Tu elección de idioma se guarda y se aplica a toda la ayuda. Añade una cuenta en cualquier directorio y selecciona su número dentro de un repositorio Git. Los ejemplos usan la cuenta 1.

`↑↓ o número  Intro Confirmar  ⌫ / Del Editar  Esc Volver`

En `gits -l`, selecciona la cuenta con ↑↓ o su número. Pulsa `Intro` para ver los detalles, `U` para editar y `Esc` para volver. La cuenta sigue seleccionada después de editarla. Al añadir o editar una cuenta, `Esc` vuelve al paso anterior y `Ctrl+C` sale del asistente. Si vuelves al campo de contraseña o token, tendrás que introducirlo de nuevo.

`U` y `D` solo funcionan en la lista de cuentas. Pulsa `D` para revisar qué se eliminará. Escribe `y` y pulsa Intro para eliminar. Pulsa Intro sin escribir nada, `N` o `Esc` para conservar la cuenta.

Tras una eliminación, las cuentas se renumeran desde 1. Todos los comandos usan los números actuales de `gits -l`. Los repositorios conservan sus cuentas vinculadas. Un número fijo en un script podría apuntar a otra cuenta.

Elige la plataforma y el tipo de alojamiento si se ofrece. Solo un servidor propio requiere una dirección. Tras la autorización en el navegador, confirma el nombre y correo del commit o añade el correo si falta. Esc cancela la autorización. El tiempo límite es de cinco minutos.

```sh
gits -s language es
gits -h
gits -a
gits -l
gits 1
gits current
```

## Comandos

| Comandos | Atajo / alcance | Acción |
| --- | --- | --- |
| `gits add` | `gits -a` | Añadir credenciales |
| `gits list` | `gits -l` | Listar cuentas |
| `gits list 1` | `gits -l 1` | Detalles de la cuenta Git |
| `gits get` | `gits -g` | Cuentas y configuración de Git en este equipo |
| `gits update 2` | `gits -u 2` | Editar cuenta o credenciales |
| `gits del 2` | `gits -d 2` | Borrar cuenta y credenciales gestionadas |
| `gits 1` | `git-switch 1` | Cambiar cuenta del repositorio |
| `gits --global 1` | `gits -g 1` | Valor global predeterminado |
| `gits 1 repo list` | `gits 1 -r / gits 1 -r -l` | Listar repositorios propios y compartidos |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | Clonar por número de la última lista |
| `gits 1 clone URL` | `gits 1 -c URL` | Clonar y vincular la cuenta |
| `gits 1 -r --ask-token` | — | Pedir un token de API solo para esta consulta, sin guardarlo |
| `gits current` | `gits -g current` | Cuenta vinculada |
| `gits reset` | `gits -g reset` | Restaurar configuración anterior |
| `gits setting` | `gits -s` | Configuración |
| `gits --version` | `gits -v` | Mostrar versión |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

`gits get` o `gits -g` busca proyectos accesibles en tu carpeta personal y los directorios adicionales. Importa las identidades en `gits list` sin duplicados y conserva las notas. Omite carpetas ocultas, cachés y dependencias. No importa contraseñas, tokens ni claves. Completa las cuentas por confirmar con `gits -u ID`. `gits -g 3` fija la cuenta global.

Selecciona una cuenta en `gits -l` o usa `gits -l 1` para ver los detalles. La lista indica el nombre, la ruta y si se usa la cuenta local o global. La búsqueda de solo lectura abarca `~/WorkSpace`, el repositorio actual y los proyectos ya seleccionados. Añade carpetas con `GIT_SWITCH_SCAN_ROOTS`.

Los números corresponden a la última consulta correcta de esa cuenta y pueden cambiar al actualizar la lista. Se muestran repositorios propios, compartidos y de organizaciones, incluidos los privados con acceso. Los perfiles SSH requieren un token de API aparte para listar. El token temporal no se guarda.

```sh
gits 1 -r
gits 1 -r -c 2
gits 1 -c https://github.com/FischelChern/git-switch.git git-switch-dev
```

## Autenticación y alcance

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

`1` Contraseña de cuenta / token · `2` Acceso por navegador · `3` Clave privada SSH · `4` Credenciales Git existentes

El inicio de sesión por navegador usa [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) para GitHub, GitLab, Bitbucket y Azure DevOps. Las instancias propias pueden necesitar OAuth. Las contraseñas y los tokens requieren GCM y el almacén del sistema, con Secret Service en Linux. SSH usa la ruta de una clave existente. Las credenciales existentes usan el asistente Git configurado.

En un servidor propio, introduce antes la URL, como `https://git.example.org:8443/git`. Para otro puerto SSH usa `ssh://git.example.org:2222`. Otros servicios requieren un servidor compatible y [OAuth genérico de GCM](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md) para acceder desde el navegador.

Los ajustes locales prevalecen sobre los globales. Los worktrees comparten la configuración del repositorio. Revisa las URL antes de confirmar. HTTP transmite credenciales sin cifrar. Usa HTTPS. Después de editar un perfil, vuelve a seleccionarlo en los repositorios afectados.

## Ajustes y desinstalación

`gits -s` · ↑↓ o número  Intro Confirmar  ⌫ / Del Editar  Esc Volver

```sh
gits -s
gits -s update
gits -s uninstall
```

El menú consulta versiones estables en [GitHub Releases](https://github.com/FischelChern/git-switch/releases) y verifica SHA-256, el nombre y la versión del paquete. Si no hay versión publicada, actualiza desde el código fuente. Al desinstalar puedes conservar los perfiles o borrar los perfiles locales y sus credenciales gestionadas. Se conservan las claves SSH, las credenciales externas y la configuración Git. Ejecuta `gits reset` en cada repositorio vinculado. Si configuraste la cuenta global, ejecuta también `gits -g reset` una vez. Para quitar solo la instalación npm, ejecuta

```sh
npm uninstall -g @fischelchern/git-switch
```

## Desarrollo

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
npm test
npm pack --ignore-scripts
```

[Apache-2.0](LICENSE)
