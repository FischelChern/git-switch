<div align="center">

# 🔀 git-switch

Cambia de cuenta Git por repositorio, elige una cuenta global y clona por número. Ambos comandos comparten los mismos perfiles. `git switch` sigue cambiando de rama.

[![GitHub Release](https://img.shields.io/github/v/release/FischelChern/git-switch?logo=github&color=2563eb)](https://github.com/FischelChern/git-switch/releases/latest) [![npm](https://img.shields.io/npm/v/@fischelchern/git-switch?logo=npm&color=cb3837)](https://www.npmjs.com/package/@fischelchern/git-switch) [![Rust](https://img.shields.io/badge/Rust-stable-73452d?logo=rust)](https://www.rust-lang.org/) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-16704a)](https://github.com/FischelChern/git-switch/blob/main/LICENSE)

[**🚀 Releases**](https://github.com/FischelChern/git-switch/releases) · [**npm**](https://www.npmjs.com/package/@fischelchern/git-switch) · [**SHA256SUMS**](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS)

[English](https://github.com/FischelChern/git-switch/blob/main/README.md) · [简体中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-CN.md) · [繁體中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-TW.md) · [Français](https://github.com/FischelChern/git-switch/blob/main/docs/README.fr.md) · [Español](https://github.com/FischelChern/git-switch/blob/main/docs/README.es.md) · [हिन्दी](https://github.com/FischelChern/git-switch/blob/main/docs/README.hi.md) · [العربية](https://github.com/FischelChern/git-switch/blob/main/docs/README.ar.md) · [বাংলা](https://github.com/FischelChern/git-switch/blob/main/docs/README.bn.md) · [Português](https://github.com/FischelChern/git-switch/blob/main/docs/README.pt.md) · [Bahasa Indonesia](https://github.com/FischelChern/git-switch/blob/main/docs/README.id.md)

</div>

[📥 Instalar](#install) · [🚀 Primeros pasos](#quickstart) · [⌨️ Comandos](#commands) · [👤 Cuentas](#accounts) · [📚 Repositorios](#repositories) · [🔐 Autenticación](#authentication) · [⚙️ Ajustes](#settings) · [🛠️ Desarrollo](#development)

> [!NOTE]
> Con [v1.2.0](https://github.com/FischelChern/git-switch/releases/tag/v1.2.0), inicia sesión en Gitee.com desde el navegador o reutiliza tus credenciales de Git en GitHub, Gitee y Gitea. Usa `--ask-token` para una sola consulta sin guardar el token.

<a name="install"></a>

## 📥 Instalación y actualización

**macOS, Windows y Linux · x64 y ARM64**

Instala Git y elige un método. El lanzador de npm requiere Node.js 18 o superior. Descarga el último binario estable de GitHub Releases, comprueba el SHA-256 y la versión y añade el directorio global de npm al PATH del usuario si hace falta. Abre otra terminal si cambia el PATH.

### 📦 [npm](https://www.npmjs.com/package/@fischelchern/git-switch)

```sh
npm install -g @fischelchern/git-switch
git-switch --version
gits -v
```

| Actualizar | Desinstalar |
| --- | --- |
| `npm update -g @fischelchern/git-switch` · `npm install -g @fischelchern/git-switch@latest` | `npm uninstall -g @fischelchern/git-switch` |

Conserva el prefijo `@fischelchern/`. Usa `git-switch` o `gits`. Para actualizar solo el binario, ejecuta `gits -s update`. Si npm bloquea los scripts, autoriza `postinstall` para este paquete y ejecuta `npm rebuild -g @fischelchern/git-switch`.

Las sesiones de inicio e interactivas de Bash cargan el directorio de comandos de npm. Una instalación anterior situada antes en PATH sigue teniendo prioridad. Comprueba las rutas con `type -a gits git-switch` en Bash o Zsh, o `Get-Command gits, git-switch -All` en PowerShell.

> [!TIP]
> Con [Node.js desde 22.21 en la rama 22.x o desde la versión 24](https://nodejs.org/en/learn/http/enterprise-network-configuration), el instalador usa `HTTPS_PROXY` y respeta `NO_PROXY`. Para desactivar el proxy automático, define `NODE_USE_ENV_PROXY=0`. Las versiones anteriores se conectan directamente. En npm 11.21, añade [`--allow-scripts=@fischelchern/git-switch`](https://docs.npmjs.com/cli/v11/commands/npm-install/#allow-scripts) para permitir el script del paquete solo esta vez.
>
> El instalador realiza hasta tres intentos ante errores temporales de red. Si falla la descarga de los metadatos o del binario, revisa la conexión y el proxy. Si la suma de verificación o la versión no coincide, la instalación se detiene de inmediato.

<details>
<summary>Instalar desde el archivo de GitHub</summary>

El archivo instala el lanzador de la rama principal. El binario sigue procediendo de la versión estable.

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
```

</details>

### 💾 [Descarga directa · Releases](https://github.com/FischelChern/git-switch/releases/latest)

| OS | x64 | ARM64 |
| --- | --- | --- |
| macOS | [macOS x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-x86_64) | [macOS ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-aarch64) |
| Linux | [Linux x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-x86_64) | [Linux ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-aarch64) |
| Windows | [Windows x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-x86_64.exe) | [Windows ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-aarch64.exe) |

Verifica el archivo con [`SHA256SUMS`](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS). Renómbralo a `git-switch` o `git-switch.exe` en Windows. Dale permiso de ejecución en macOS o Linux y colócalo en el PATH. Copia el archivo como `gits` o `gits.exe` para usar el comando corto. Para actualizar o desinstalar, sustituye o borra los dos archivos manualmente.

### 🦀 Compilar desde el código fuente

Con Rust estable y Cargo, ejecuta este comando en la raíz del repositorio para instalar ambos comandos.

```sh
cargo install --path . --locked
```

<a name="quickstart"></a>

## 🚀 Primeros pasos

La interfaz empieza en chino simplificado. Tu elección de idioma se guarda y se aplica a toda la ayuda. Añade una cuenta en cualquier directorio y selecciona su número dentro de un repositorio Git. Los ejemplos usan la cuenta 1.

```sh
gits -s language es
gits -h
gits -a
gits -l
```

### Ejemplo de cuentas

```text
N.º  Plataforma Git  Nombre     Cuenta     Nota
1    GitHub          Alex Chen  alex-dev   Personal
2    GitLab          Alex Chen  alex-work  Trabajo
```

`↑↓ o número  Intro Detalles  U Editar  D Eliminar  Esc Volver`

### En un repositorio existente

Usa el número actual. El ejemplo asigna la cuenta 1 al repositorio actual y muestra la identidad activa.

```sh
gits 1
gits current
```

Usa `--remote upstream` para elegir un remoto. `gits -g 1` establece la cuenta global sin modificar las URL. `gits reset` restaura la configuración local y `gits -g reset` la global.

<a name="commands"></a>

## ⌨️ Comandos

| Comandos | Atajo / alcance | Acción |
| --- | --- | --- |
| `gits` | `git-switch` | Elegir una cuenta en la terminal |
| `gits add` | `gits -a` | Añadir credenciales |
| `gits list` | `gits -l` | Listar cuentas |
| `gits list 1` | `gits -l 1` | Detalles de la cuenta Git |
| `gits get` | `gits -g` | Importar las identidades Git detectadas en este equipo |
| `gits update 2` | `gits -u 2` | Editar cuenta o credenciales |
| `gits del` / `gits del 2` | `gits -d` / `gits -d 2` | Borrar cuenta y credenciales gestionadas |
| `gits 1` | `git-switch 1` | Cambiar cuenta del repositorio |
| `gits --global 1` | `gits -g 1` | Valor global predeterminado |
| `gits 1 repo list` | `gits 1 -r` / `gits 1 -r -l` | Listar repositorios propios y compartidos |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | Clonar por número de la última lista |
| `gits 1 clone URL` | `gits 1 -c URL` | Clonar y vincular la cuenta |
| `gits 1 -r --ask-token` | — | Pedir un token de API solo para esta consulta, sin guardarlo |
| `gits 1 -r --use-git-token` | — | Confirma que la credencial de Git es un token y úsalo una vez sin guardar una copia |
| `gits current` | `gits -g current` | Cuenta vinculada |
| `gits reset` | `gits -g reset` | Restaurar configuración anterior |
| `gits setting` | `gits -s` | Configuración |
| `gits --version` | `gits -v` | Mostrar versión |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

<a name="accounts"></a>

## 👤 Cuentas

### `gits -l`

En `gits -l`, selecciona la cuenta con ↑↓ o su número. Pulsa `Intro` para ver los detalles, `U` para editar y `Esc` para volver. La cuenta sigue seleccionada después de editarla. Al añadir o editar una cuenta, `Esc` vuelve al paso anterior y `Ctrl+C` sale del asistente. Si vuelves al campo de contraseña o token, tendrás que introducirlo de nuevo.

`U` y `D` solo funcionan en la lista de cuentas. Pulsa `D` para revisar qué se eliminará. Escribe `y` y pulsa Intro para eliminar. Pulsa Intro sin escribir nada, `N` o `Esc` para conservar la cuenta.

> [!IMPORTANT]
> Tras una eliminación, las cuentas se renumeran desde 1. Todos los comandos usan los números actuales de `gits -l`. Los repositorios conservan sus cuentas vinculadas. Un número fijo en un script podría apuntar a otra cuenta.

Editar o eliminar una cuenta no reescribe los repositorios. Vuelve a aplicar la cuenta tras editarla. Si la cuenta vinculada se eliminó, `gits current` muestra `—`.

### `gits get` · `gits -g`

`gits get` o `gits -g` busca proyectos accesibles en tu carpeta personal y los directorios adicionales. Importa las identidades en `gits list` sin duplicados y conserva las notas. Omite carpetas ocultas, cachés y dependencias. No importa contraseñas, tokens ni claves. Completa las cuentas por confirmar con `gits -u ID`. `gits -g 3` fija la cuenta global.

Selecciona una cuenta en `gits -l` o usa `gits -l 1` para ver los detalles. La lista indica el nombre, la ruta y si se usa la cuenta local o global. La búsqueda de solo lectura abarca `~/WorkSpace`, el repositorio actual y los proyectos ya seleccionados. Añade carpetas con `GIT_SWITCH_SCAN_ROOTS`.

<a name="repositories"></a>

## 📚 Repositorios

Los números corresponden a la última consulta correcta de esa cuenta y pueden cambiar al actualizar la lista. Se muestran repositorios propios, compartidos y de organizaciones, incluidos los privados con acceso.

Con contraseña o SSH, `gits 1 -r` solicita un token de API con permiso de lectura de repositorios sin mostrar lo que escribes. Si la consulta tiene éxito, Git Credential Manager lo guarda para ese perfil por separado de la contraseña de Git o la clave SSH. Las consultas siguientes lo reutilizan. Si el servidor rechaza el token guardado, introduce otro o pulsa `Esc` para volver. La API RPC de Gitblit utiliza la contraseña de la cuenta con HTTP Basic.

Los perfiles con token o acceso por navegador reutilizan sus credenciales. `gits 1 -r --ask-token` usa un token temporal para una consulta sin modificar las credenciales guardadas. Si introduces un token de Gitee manualmente, utiliza un [token personal](https://gitee.com/profile/personal_access_tokens) de la misma cuenta.

Para credenciales existentes o perfiles antiguos combinados, elige `y` solo si has guardado un token personal. `gits 1 -r` verifica el usuario y guarda una copia para la API tras leer todas las páginas. Elige `n` para introducir otro token. `gits 1 -r --use-git-token` lo usa una vez sin guardar copia. No uses esta opción con contraseñas.

En GitHub, los tokens de permisos detallados necesitan lectura de Metadata y, para clonar repositorios privados, Contents. En Gitee, concede lectura de cuenta y repositorios y usa un token para HTTPS con doble factor. Gitea requiere `read:user` y `read:repository`. `read:organization` permite identificar organizaciones.

```sh
gits 1 -r
```

| N.º | Relación | Visibilidad | Repositorio |
| --- | --- | --- | --- |
| 1 | Personal | Público | dotfiles |
| 2 | Organización/equipo | Privado | studio/api |
| 3 | Colaborador | Privado | mobile |
| 4 | Personal | Privado | notes |

Pulsa Intro para ver los detalles y confirma antes de clonar. Se muestran por separado la relación y la visibilidad. Para otros servicios Git, clona con la URL directa. No hay lista de repositorios para ese modo.

### Ejemplos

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

## 🔐 Autenticación y alcance

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

1. **Contraseña de la cuenta** · `--mode password`
2. **Clave privada SSH** · `--mode ssh`
3. **Token** · `--mode token`
4. **Acceso por navegador** · `--mode browser`

GitHub, Gitee y Gitea admiten `--mode existing` para usar el asistente de credenciales Git. En GitHub.com sustituye a la contraseña en la opción 1 y se elige el token (3) por defecto. En Gitee y Gitea es la opción 5.

Usa una contraseña solo si el servidor la admite. Los perfiles antiguos de contraseña o token se tratan como perfiles de contraseña. Para usar un mismo token con Git y la API, ejecuta `gits -u 1 --mode token --login`.

Elige la plataforma y el tipo de alojamiento si se ofrece. Solo un servidor propio requiere una dirección. Tras la autorización en el navegador, confirma el nombre y correo del commit o añade el correo si falta. Esc cancela la autorización. El tiempo límite es de cinco minutos.

El inicio de sesión por navegador usa [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) para GitHub, GitLab, Bitbucket y Azure DevOps. Las instancias propias pueden necesitar OAuth. Las contraseñas y los tokens requieren GCM y el almacén del sistema, con Secret Service en Linux. OpenSSH usa la ruta de una clave existente.

Para **Gitee.com**, ejecuta `gits add --provider gitee --mode browser`. No necesitas crear un token personal ni configurar Git OAuth.

El [servicio de autorización de git-switch](https://github.com/FischelChern/git-switch/blob/main/services/gitee-oauth/README.md) canjea el código por tokens y los entrega a la CLI. Solicita `user_info` y `projects`. Gitee agrupa en `projects` la consulta, creación y actualización de proyectos. Al listar repositorios solo se leen datos.

En un servidor propio, introduce antes la URL, como `https://git.example.org:8443/git`. Para otro puerto SSH usa `ssh://git.example.org:2222`. Otros servicios requieren un servidor compatible y [OAuth genérico de GCM](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md) para acceder desde el navegador.

Los ajustes locales prevalecen sobre los globales. Los worktrees comparten la configuración del repositorio. Revisa las URL antes de confirmar. HTTP transmite credenciales sin cifrar. Usa HTTPS. Después de editar un perfil, vuelve a seleccionarlo en los repositorios afectados.

> [!TIP]
> Usa `--org` para Azure DevOps, `--api-port` para el puerto web de un perfil SSH y `gits -u 1 --login` para volver a autenticarte. No escribas contraseñas ni tokens en comandos o URL.
>
> `gits 1 -r --api-port 8443` solo cambia el puerto web de esa consulta. Conserva el protocolo y la ruta de despliegue. Cada dirección de API tiene su propio token.

<a name="settings"></a>

## ⚙️ Ajustes y desinstalación

`gits -s` · ↑↓ o número  Intro Confirmar  ⌫ / Del Editar  Esc Volver

| # | Ajustes | Comandos |
| --- | --- | --- |
| 1 | Idioma | `gits -s language` · `gits -s language es` |
| 2 | Buscar actualizaciones | `gits -s update` |
| 3 | Desinstalar | `gits -s uninstall` |

Usa `gits -s` para cambiar el idioma, actualizar o desinstalar. Con npm o Cargo, la herramienta verifica los binarios de [GitHub Releases](https://github.com/FischelChern/git-switch/releases) antes de actualizar. Puedes conservar las cuentas o borrar los perfiles, credenciales gestionadas, listas y preferencias. Las credenciales externas, las claves SSH y la configuración de Git se conservan. Restaura antes las vinculaciones que quieras quitar.

<a name="development"></a>

## 🛠️ Desarrollo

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
