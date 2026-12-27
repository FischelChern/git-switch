<div align="center">

# 🔀 git-switch

اختر حساب Git لكل مستودع، وعيّن حسابًا افتراضيًا عامًا واستنسخ بالرقم. يشترك الأمران في ملفات الحسابات نفسها. يبقى `git switch` لتبديل الفروع.

[![GitHub Release](https://img.shields.io/github/v/release/FischelChern/git-switch?logo=github&color=2563eb)](https://github.com/FischelChern/git-switch/releases/latest) [![npm](https://img.shields.io/npm/v/@fischelchern/git-switch?logo=npm&color=cb3837)](https://www.npmjs.com/package/@fischelchern/git-switch) [![Rust](https://img.shields.io/badge/Rust-stable-73452d?logo=rust)](https://www.rust-lang.org/) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-16704a)](https://github.com/FischelChern/git-switch/blob/main/LICENSE)

[**🚀 Releases**](https://github.com/FischelChern/git-switch/releases) · [**npm**](https://www.npmjs.com/package/@fischelchern/git-switch) · [**SHA256SUMS**](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS)

[English](https://github.com/FischelChern/git-switch/blob/main/README.md) · [简体中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-CN.md) · [繁體中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-TW.md) · [Français](https://github.com/FischelChern/git-switch/blob/main/docs/README.fr.md) · [Español](https://github.com/FischelChern/git-switch/blob/main/docs/README.es.md) · [हिन्दी](https://github.com/FischelChern/git-switch/blob/main/docs/README.hi.md) · [العربية](https://github.com/FischelChern/git-switch/blob/main/docs/README.ar.md) · [বাংলা](https://github.com/FischelChern/git-switch/blob/main/docs/README.bn.md) · [Português](https://github.com/FischelChern/git-switch/blob/main/docs/README.pt.md) · [Bahasa Indonesia](https://github.com/FischelChern/git-switch/blob/main/docs/README.id.md)

</div>

[📥 التثبيت](#install) · [🚀 البدء](#quickstart) · [⌨️ الأوامر](#commands) · [👤 الحسابات](#accounts) · [📚 المستودعات](#repositories) · [🔐 المصادقة](#authentication) · [⚙️ الإعدادات](#settings) · [🛠️ التطوير](#development)

> [!NOTE]
> يتيح لك [v1.2.0](https://github.com/FischelChern/git-switch/releases/tag/v1.2.0) تسجيل الدخول إلى Gitee.com عبر المتصفح أو إعادة استخدام بيانات اعتماد Git في GitHub وGitee وGitea. استخدم `--ask-token` لاستعلام واحد دون حفظ الرمز.

<a name="install"></a>

## 📥 التثبيت والتحديث

**macOS وWindows وLinux · x64 وARM64**

ثبّت Git ثم اختر طريقة واحدة. يتطلب مشغّل npm إصدار Node.js 18 أو أحدث. ينزّل أحدث ملف تنفيذي مستقر من GitHub Releases ويتحقق من SHA-256 ورقم الإصدار. يضيف مجلد أوامر npm العام إلى PATH الخاص بالمستخدم عند الحاجة. افتح نافذة طرفية جديدة بعد تغيير المسار.

### 📦 [npm](https://www.npmjs.com/package/@fischelchern/git-switch)

```sh
npm install -g @fischelchern/git-switch
git-switch --version
gits -v
```

| تحديث | إزالة |
| --- | --- |
| `npm update -g @fischelchern/git-switch` · `npm install -g @fischelchern/git-switch@latest` | `npm uninstall -g @fischelchern/git-switch` |

أبقِ البادئة `@fischelchern/` في اسم الحزمة. استخدم `git-switch` أو `gits` بعد التثبيت. لتحديث الملف التنفيذي وحده شغّل `gits -s update`. إذا منع npm تشغيل البرامج النصية فاسمح بتشغيل `postinstall` لهذه الحزمة ثم نفّذ `npm rebuild -g @fischelchern/git-switch`.

تُحمّل جلسات تسجيل الدخول والجلسات التفاعلية في Bash مجلد أوامر npm. تبقى الأولوية لأي نسخة أقدم تظهر قبله في PATH. تحقّق من المسارات باستخدام `type -a gits git-switch` في Bash أو Zsh أو `Get-Command gits, git-switch -All` في PowerShell.

> [!TIP]
> يستخدم المثبّت `HTTPS_PROXY` ويراعي `NO_PROXY` تلقائيًا في [Node.js 22.x بدءًا من 22.21 وفي الإصدار 24 وما بعده](https://nodejs.org/en/learn/http/enterprise-network-configuration). لتعطيل الوكيل التلقائي اضبط `NODE_USE_ENV_PROXY=0`. تتصل الإصدارات الأقدم مباشرةً. في npm 11.21 أضف [`--allow-scripts=@fischelchern/git-switch`](https://docs.npmjs.com/cli/v11/commands/npm-install/#allow-scripts) للسماح بتشغيل برنامج تثبيت هذه الحزمة مرة واحدة فقط.
>
> يحاول برنامج التثبيت التنزيل حتى ثلاث مرات عند حدوث خطأ مؤقت في الشبكة. إذا فشل تنزيل معلومات الإصدار أو الملف التنفيذي، فتحقّق من الاتصال وإعدادات الوكيل. يتوقف التثبيت فورًا إذا لم يتطابق المجموع الاختباري أو الإصدار.

<details>
<summary>التثبيت من أرشيف GitHub</summary>

يثبّت الأرشيف المشغّل من الفرع الرئيسي. يأتي الملف التنفيذي من الإصدار المستقر.

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
```

</details>

### 💾 [تنزيل مباشر · Releases](https://github.com/FischelChern/git-switch/releases/latest)

| OS | x64 | ARM64 |
| --- | --- | --- |
| macOS | [macOS x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-x86_64) | [macOS ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-aarch64) |
| Linux | [Linux x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-x86_64) | [Linux ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-aarch64) |
| Windows | [Windows x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-x86_64.exe) | [Windows ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-aarch64.exe) |

طابق الملف مع [`SHA256SUMS`](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS). سمّه `git-switch` أو `git-switch.exe` على Windows. امنحه صلاحية التنفيذ على macOS وLinux وضعه في مجلد ضمن PATH. انسخ الملف باسم `gits` أو `gits.exe` للأمر المختصر. للتحديث أو الإزالة استبدل الملفين أو احذفهما يدويًا.

### 🦀 البناء من المصدر

بعد تثبيت Rust المستقر وCargo، نفّذ هذا الأمر في جذر المستودع لتثبيت الأمرين.

```sh
cargo install --path . --locked
```

<a name="quickstart"></a>

## 🚀 البدء

لغة الواجهة الأولى هي الصينية المبسطة. يُحفظ اختيارك ويسري على جميع صفحات المساعدة. أضف الحساب من أي مجلد ثم اختر رقمه داخل مستودع Git. تستخدم الأمثلة الحساب 1.

```sh
gits -s language ar
gits -h
gits -a
gits -l
```

### مثال لقائمة الحسابات

```text
الرقم  منصة Git  الاسم       الحساب     ملاحظة
1      GitHub    Alex Chen  alex-dev   شخصي
2      GitLab    Alex Chen  alex-work  عمل
```

`↑↓ أو رقم  Enter التفاصيل  U تعديل  D حذف  Esc رجوع`

### داخل مستودع موجود

استخدم الرقم الحالي. يطبّق المثال الحساب 1 على المستودع الحالي ويعرض الهوية المستخدمة.

```sh
gits 1
gits current
```

اختر الوجهة البعيدة عبر `--remote upstream`. يضبط `gits -g 1` الحساب العام دون تغيير العناوين. يستعيد `gits reset` الإعدادات المحلية ويستعيد `gits -g reset` الإعدادات العامة.

<a name="commands"></a>

## ⌨️ الأوامر

| الأوامر | اختصار / نطاق | الإجراء |
| --- | --- | --- |
| `gits` | `git-switch` | اختيار حساب من الطرفية |
| `gits add` | `gits -a` | إضافة بيانات الدخول |
| `gits list` | `gits -l` | عرض الحسابات |
| `gits list 1` | `gits -l 1` | تفاصيل حساب Git |
| `gits get` | `gits -g` | استيراد هويات Git التي عُثر عليها على هذا الجهاز |
| `gits update 2` | `gits -u 2` | تعديل الحساب أو بيانات الدخول |
| `gits del` / `gits del 2` | `gits -d` / `gits -d 2` | حذف الحساب وبيانات الدخول المُدارة |
| `gits 1` | `git-switch 1` | تبديل حساب المستودع الحالي |
| `gits --global 1` | `gits -g 1` | الإعداد العام الافتراضي |
| `gits 1 repo list` | `gits 1 -r` / `gits 1 -r -l` | عرض المستودعات المملوكة والمشتركة |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | استنساخ حسب الرقم في آخر قائمة |
| `gits 1 clone URL` | `gits 1 -c URL` | استنساخ وربط الحساب |
| `gits 1 -r --ask-token` | — | طلب رمز API لهذه القائمة فقط دون حفظه |
| `gits 1 -r --use-git-token` | — | أكّد أن بيانات اعتماد Git هي رمز واستخدمه مرة واحدة دون حفظ نسخة |
| `gits current` | `gits -g current` | الحساب المرتبط |
| `gits reset` | `gits -g reset` | استعادة الإعدادات السابقة |
| `gits setting` | `gits -s` | الإعدادات |
| `gits --version` | `gits -v` | عرض الإصدار |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

<a name="accounts"></a>

## 👤 الحسابات

### `gits -l`

في `gits -l` اختر الحساب بالسهمين ↑↓ أو اكتب رقمه. اضغط `Enter` لعرض التفاصيل، و`U` للتعديل، و`Esc` للرجوع. يظل الحساب محددًا بعد التعديل. عند إضافة حساب أو تعديله، يعيدك `Esc` إلى الخطوة السابقة وينهي `Ctrl+C` العملية بالكامل. إذا رجعت إلى حقل كلمة المرور أو الرمز، أدخل القيمة من جديد.

يعمل `U` و`D` في قائمة الحسابات فقط. اضغط `D` لمراجعة ما سيُحذف. اكتب `y` ثم اضغط Enter للحذف. للاحتفاظ بالحساب اضغط Enter دون كتابة شيء، أو `N` أو `Esc`.

> [!IMPORTANT]
> بعد الحذف تُرقّم الحسابات من جديد بدءًا من 1. تستخدم جميع الأوامر الأرقام الحالية في `gits -l`، وتبقى ارتباطات المستودعات كما هي. قد يشير رقم ثابت في برنامج نصي إلى حساب آخر.

لا يغيّر تعديل الحساب أو حذفه إعدادات المستودعات القائمة. أعد تطبيق الحساب بعد التعديل. يظهر رقم الحساب المحذوف في `gits current` على هيئة `—`.

### `gits get` · `gits -g`

يفحص `gits get` أو `gits -g` المشاريع المتاحة في المجلد الشخصي والمجلدات الإضافية. تُستورد الهويات إلى `gits list` دون تكرار مع حفظ الملاحظات، وتُستثنى المجلدات المخفية والذاكرة المؤقتة والتبعيات. لا تُستورد كلمات المرور أو الرموز أو المفاتيح. أكمل الحسابات عبر `gits -u ID`. يحدّد `gits -g 3` الحساب العام.

اختر حسابًا من `gits -l` أو استخدم `gits -l 1` لعرض التفاصيل. تظهر أسماء المستودعات ومساراتها ومصدر الحساب المحلي أو العام. يشمل البحث للقراءة فقط `~/WorkSpace` والمستودع الحالي والمشاريع المختارة سابقًا. أضف مجلدات عبر `GIT_SWITCH_SCAN_ROOTS`.

<a name="repositories"></a>

## 📚 المستودعات

تخص الأرقام آخر قائمة حُمّلت بنجاح لهذا الحساب وقد تتغير عند تحديثها. تشمل القائمة مستودعاتك والمستودعات المشتركة ومستودعات المؤسسات، بما فيها الخاصة التي تستطيع الوصول إليها.

عند استخدام كلمة مرور أو SSH، يطلب `gits 1 -r` رمز API يتيح قراءة المستودعات ويخفي ما تكتبه. بعد نجاح الاستعلام، يحفظ Git Credential Manager الرمز لهذا الحساب بشكل منفصل عن كلمة مرور Git أو مفتاح SSH. يُستخدم الرمز تلقائيًا في الاستعلامات التالية. إذا رفض الخادم الرمز المحفوظ، فأدخل رمزًا جديدًا أو اضغط `Esc` للرجوع. تستخدم واجهة RPC في Gitblit كلمة مرور الحساب عبر HTTP Basic.

تُعيد حسابات الرمز والمتصفح استخدام بيانات تسجيل الدخول. يستخدم `gits 1 -r --ask-token` رمزًا مؤقتًا لاستعلام واحد دون تغيير البيانات المحفوظة. عند إدخال رمز Gitee يدويًا، استخدم [رمز وصول شخصيًا](https://gitee.com/profile/personal_access_tokens) من الحساب نفسه.

مع بيانات الاعتماد الحالية أو الملف القديم المدمج، اختر `y` فقط إذا تأكدت أن المحفوظ رمز وصول شخصي. يتحقق `gits 1 -r` من الحساب ويحفظ نسخة منفصلة لواجهة API بعد قراءة جميع الصفحات. اختر `n` لإدخال رمز آخر. يستخدم `gits 1 -r --use-git-token` الرمز مرة واحدة دون حفظ نسخة. لا تستخدم هذا الخيار مع كلمة مرور.

تحتاج رموز GitHub الدقيقة إلى قراءة Metadata وإلى قراءة Contents لاستنساخ المستودعات الخاصة. في Gitee امنح إذن قراءة الحساب والمستودعات واستخدم رمزاً لاتصالات HTTPS عند تفعيل المصادقة الثنائية. تتطلب Gitea صلاحيتي `read:user` و`read:repository` وتساعد `read:organization` في تمييز المؤسسات.

```sh
gits 1 -r
```

| الرقم | الملكية | الرؤية | المستودع |
| --- | --- | --- | --- |
| 1 | شخصي | عام | dotfiles |
| 2 | منظمة/فريق | خاص | studio/api |
| 3 | متعاون | خاص | mobile |
| 4 | شخصي | خاص | notes |

اضغط Enter لعرض التفاصيل وأكّد قبل الاستنساخ. تظهر علاقتك بالمستودع ومستوى إتاحته في عمودين. لخدمات Git الأخرى استخدم العنوان مباشرة، إذ لا يتوفر عرض القائمة.

### أمثلة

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

## 🔐 المصادقة والنطاق

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

1. **كلمة مرور الحساب** · `--mode password`
2. **مفتاح SSH خاص** · `--mode ssh`
3. **رمز وصول** · `--mode token`
4. **الدخول بالمتصفح** · `--mode browser`

تدعم GitHub وGitee وGitea الخيار `--mode existing` لاستخدام مساعد بيانات اعتماد Git الحالي. في GitHub.com يحل محل كلمة المرور في الخيار 1 ويكون الرمز (3) هو الافتراضي. في Gitee وGitea رقمه 5.

استخدم كلمة المرور فقط إذا كان الخادم يدعمها. تُعامل الحسابات القديمة التي جمعت بين كلمة المرور والرمز كحسابات بكلمة مرور. لاستخدام رمز واحد مع Git وواجهة API، نفّذ `gits -u 1 --mode token --login`.

اختر المنصة ونوع الاستضافة إن توفر. الخادم الخاص وحده يحتاج إلى عنوان. بعد التفويض في المتصفح أكّد اسم صاحب التغيير وبريده أو أدخل البريد إن لم يتوفر. اضغط Esc للإلغاء. تنتهي المهلة بعد خمس دقائق.

يستخدم تسجيل الدخول بالمتصفح [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) ‏(GCM) على GitHub وGitLab وBitbucket وAzure DevOps. قد يتطلب الخادم الخاص إعداد OAuth. تحتاج كلمات المرور والرموز إلى GCM ومخزن بيانات النظام، مع Secret Service على Linux. يستخدم OpenSSH مسار المفتاح الخاص الموجود.

للدخول إلى **Gitee.com** استخدم `gits add --provider gitee --mode browser`. لا يحتاج المستخدم إلى رمز شخصي أو إعداد Git OAuth.

تستبدل [خدمة تفويض git-switch](https://github.com/FischelChern/git-switch/blob/main/services/gitee-oauth/README.md) رمز التفويض برموز الوصول والتحديث وترسلها إلى أداة سطر الأوامر. تطلب الخدمة صلاحيتي `user_info` و`projects`. يجمع Gitee عرض المشاريع وإنشاءها وتحديثها ضمن `projects`. عند سرد المستودعات تكتفي الأداة بقراءة البيانات.

للخادم الخاص أدخل العنوان أولًا مثل `https://git.example.org:8443/git`. لمنفذ SSH مخصص استخدم `ssh://git.example.org:2222`. تتطلب الخدمات الأخرى خادمًا متوافقًا وإعداد [OAuth العام في GCM](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md) للدخول عبر المتصفح.

تتقدم الإعدادات المحلية على العامة وتشترك أشجار العمل في إعدادات المستودع. راجع الرابط قبل التأكيد. يرسل HTTP بيانات الدخول بلا تشفير. استخدم HTTPS. بعد تعديل حساب أعد اختياره في المستودعات المعنية.

> [!TIP]
> استخدم `--org` لمؤسسة Azure DevOps و`--api-port` لمنفذ واجهة الويب لحساب SSH و`gits -u 1 --login` لإعادة المصادقة. لا تضع كلمات المرور أو الرموز في الأوامر والعناوين.
>
> يغيّر `gits 1 -r --api-port 8443` منفذ الويب لهذا الاستعلام فقط، ويحتفظ بالبروتوكول ومسار النشر. يُحفظ رمز منفصل لكل عنوان API.

<a name="settings"></a>

## ⚙️ الإعدادات وإزالة البرنامج

`gits -s` · ↑↓ أو رقم  Enter تأكيد  ⌫ / Del تعديل  Esc رجوع

| # | الإعدادات | الأوامر |
| --- | --- | --- |
| 1 | اللغة | `gits -s language` · `gits -s language ar` |
| 2 | التحقق من التحديثات | `gits -s update` |
| 3 | إلغاء التثبيت | `gits -s uninstall` |

استخدم `gits -s` لاختيار اللغة أو التحديث أو الإزالة. يتحقق البرنامج المثبت بواسطة npm أو Cargo من الملفات التنفيذية في [GitHub Releases](https://github.com/FischelChern/git-switch/releases) قبل التحديث. يمكنك إبقاء الحسابات أو إزالة الملفات الشخصية وبيانات الاعتماد المُدارة والقوائم والتفضيلات. تبقى بيانات الاعتماد الخارجية ومفاتيح SSH وإعدادات Git. استعد الإعدادات السابقة أولًا لفك أي ارتباط لا تريده.

<a name="development"></a>

## 🛠️ التطوير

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
