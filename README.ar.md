# git-switch

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [Français](README.fr.md) · [Español](README.es.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md)

اختر حساب Git لكل مستودع، وعيّن حسابًا افتراضيًا عامًا واستنسخ بالرقم. يشترك الأمران في ملفات الحسابات نفسها. يبقى `git switch` لتبديل الفروع.

## التثبيت والتحديث

كُتبت الأداة بلغة Rust. ثبّت Git وOpenSSH عند استخدام SSH. باستخدام Node.js 18+ وnpm، يثبّت الأمر التالي `git-switch` و`gits` من أحدث إصدار مستقر في GitHub Releases لأنظمة macOS وLinux وWindows بمعماريتَي x64 وarm64. يُضاف مجلد أوامر npm العام إلى PATH الخاص بالمستخدم عند الحاجة. افتح طرفية جديدة بعد التغيير. استخدم `gits -s update` لتحديث البرنامج أو أعد التثبيت لتحديث مشغّل npm أيضًا.

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
git-switch --version
```

قبل أول إصدار أو للبناء من المصدر، ثبّت النسخة المستقرة من Rust وشغّل الأمر التالي في مجلد المستودع. اختر طريقة واحدة.

```sh
cargo install --path . --locked
```

## البدء

لغة الواجهة الأولى هي الصينية المبسطة. يُحفظ اختيارك ويسري على جميع صفحات المساعدة. أضف الحساب من أي مجلد ثم اختر رقمه داخل مستودع Git. تستخدم الأمثلة الحساب 1.

`↑↓ أو رقم  Enter تأكيد  ⌫ / Del تعديل  Esc رجوع`

في `gits -l` اختر الحساب بالسهمين ↑↓ أو اكتب رقمه. اضغط `Enter` لعرض التفاصيل، و`U` للتعديل، و`Esc` للرجوع. يظل الحساب محددًا بعد التعديل. عند إضافة حساب أو تعديله، يعيدك `Esc` إلى الخطوة السابقة وينهي `Ctrl+C` العملية بالكامل. إذا رجعت إلى حقل كلمة المرور أو الرمز، أدخل القيمة من جديد.

يعمل `U` و`D` في قائمة الحسابات فقط. اضغط `D` لمراجعة ما سيُحذف. اكتب `y` ثم اضغط Enter للحذف. للاحتفاظ بالحساب اضغط Enter دون كتابة شيء، أو `N` أو `Esc`.

بعد الحذف تُرقّم الحسابات من جديد بدءًا من 1. تستخدم جميع الأوامر الأرقام الحالية في `gits -l`، وتبقى ارتباطات المستودعات كما هي. قد يشير رقم ثابت في برنامج نصي إلى حساب آخر.

اختر المنصة ونوع الاستضافة إن توفر. الخادم الخاص وحده يحتاج إلى عنوان. بعد التفويض في المتصفح أكّد اسم صاحب التغيير وبريده أو أدخل البريد إن لم يتوفر. اضغط Esc للإلغاء. تنتهي المهلة بعد خمس دقائق.

```sh
gits -s language ar
gits -h
gits -a
gits -l
gits 1
gits current
```

## الأوامر

| الأوامر | اختصار / نطاق | الإجراء |
| --- | --- | --- |
| `gits add` | `gits -a` | إضافة بيانات الدخول |
| `gits list` | `gits -l` | عرض الحسابات |
| `gits list 1` | `gits -l 1` | تفاصيل حساب Git |
| `gits get` | `gits -g` | حسابات Git وإعداداتها على هذا الجهاز |
| `gits update 2` | `gits -u 2` | تعديل الحساب أو بيانات الدخول |
| `gits del 2` | `gits -d 2` | حذف الحساب وبيانات الدخول المُدارة |
| `gits 1` | `git-switch 1` | تبديل حساب المستودع الحالي |
| `gits --global 1` | `gits -g 1` | الإعداد العام الافتراضي |
| `gits 1 repo list` | `gits 1 -r / gits 1 -r -l` | عرض المستودعات المملوكة والمشتركة |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | استنساخ حسب الرقم في آخر قائمة |
| `gits 1 clone URL` | `gits 1 -c URL` | استنساخ وربط الحساب |
| `gits 1 -r --ask-token` | — | طلب رمز API لهذه القائمة فقط دون حفظه |
| `gits current` | `gits -g current` | الحساب المرتبط |
| `gits reset` | `gits -g reset` | استعادة الإعدادات السابقة |
| `gits setting` | `gits -s` | الإعدادات |
| `gits --version` | `gits -v` | عرض الإصدار |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

يفحص `gits get` أو `gits -g` المشاريع المتاحة في المجلد الشخصي والمجلدات الإضافية. تُستورد الهويات إلى `gits list` دون تكرار مع حفظ الملاحظات، وتُستثنى المجلدات المخفية والذاكرة المؤقتة والتبعيات. لا تُستورد كلمات المرور أو الرموز أو المفاتيح. أكمل الحسابات عبر `gits -u ID`. يحدّد `gits -g 3` الحساب العام.

اختر حسابًا من `gits -l` أو استخدم `gits -l 1` لعرض التفاصيل. تظهر أسماء المستودعات ومساراتها ومصدر الحساب المحلي أو العام. يشمل البحث للقراءة فقط `~/WorkSpace` والمستودع الحالي والمشاريع المختارة سابقًا. أضف مجلدات عبر `GIT_SWITCH_SCAN_ROOTS`.

تخص الأرقام آخر قائمة حُمّلت بنجاح لهذا الحساب وقد تتغير عند تحديثها. تشمل القائمة مستودعاتك والمستودعات المشتركة ومستودعات المؤسسات، بما فيها الخاصة التي تستطيع الوصول إليها. يتطلب عرض القائمة لحساب SSH رمز API منفصلًا. لا يُحفظ الرمز المؤقت.

```sh
gits 1 -r
gits 1 -r -c 2
gits 1 -c https://github.com/FischelChern/git-switch.git git-switch-dev
```

## المصادقة والنطاق

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

`1` كلمة مرور الحساب / رمز · `2` الدخول بالمتصفح · `3` مفتاح SSH خاص · `4` بيانات Git الحالية

يستخدم تسجيل الدخول بالمتصفح [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) ‏(GCM) على GitHub وGitLab وBitbucket وAzure DevOps. قد يتطلب الخادم الخاص إعداد OAuth. تحتاج كلمات المرور والرموز إلى GCM ومخزن بيانات النظام، مع Secret Service على Linux. يستخدم SSH مسار المفتاح الخاص الموجود. تستخدم بيانات الدخول الحالية مساعد Git المضبوط مسبقًا.

للخادم الخاص أدخل العنوان أولًا مثل `https://git.example.org:8443/git`. لمنفذ SSH مخصص استخدم `ssh://git.example.org:2222`. تتطلب الخدمات الأخرى خادمًا متوافقًا وإعداد [OAuth العام في GCM](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md) للدخول عبر المتصفح.

تتقدم الإعدادات المحلية على العامة وتشترك أشجار العمل في إعدادات المستودع. راجع الرابط قبل التأكيد. يرسل HTTP بيانات الدخول بلا تشفير. استخدم HTTPS. بعد تعديل حساب أعد اختياره في المستودعات المعنية.

## الإعدادات وإزالة البرنامج

`gits -s` · ↑↓ أو رقم  Enter تأكيد  ⌫ / Del تعديل  Esc رجوع

```sh
gits -s
gits -s update
gits -s uninstall
```

تبحث القائمة عن إصدار مستقر في [GitHub Releases](https://github.com/FischelChern/git-switch/releases) وتتحقق من SHA-256 واسم الحزمة وإصدارها. إن لم يتوفر إصدار، حدّث من المصدر. يمكنك عند الإزالة حفظ الحسابات أو حذف الملفات المحلية وبيانات الدخول المُدارة. تبقى مفاتيح SSH وبيانات الدخول الخارجية وإعدادات Git. شغّل `gits reset` في كل مستودع مرتبط. إن عيّنت حسابًا عامًا فشغّل `gits -g reset` مرة واحدة أيضًا. لإزالة تثبيت npm وحده شغّل

```sh
npm uninstall -g @fischelchern/git-switch
```

## التطوير

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
npm test
npm pack --ignore-scripts
```

[Apache-2.0](LICENSE)
