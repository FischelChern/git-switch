<div align="center">

# 🔀 git-switch

প্রতি রিপোজিটরির জন্য Git অ্যাকাউন্ট বাছুন, গ্লোবাল ডিফল্ট ঠিক করুন এবং নম্বর দিয়ে ক্লোন করুন। দুটি কমান্ড একই প্রোফাইল ব্যবহার করে। `git switch` আগের মতো ব্রাঞ্চ বদলায়।

[![GitHub Release](https://img.shields.io/github/v/release/FischelChern/git-switch?logo=github&color=2563eb)](https://github.com/FischelChern/git-switch/releases/latest) [![npm](https://img.shields.io/npm/v/@fischelchern/git-switch?logo=npm&color=cb3837)](https://www.npmjs.com/package/@fischelchern/git-switch) [![Rust](https://img.shields.io/badge/Rust-stable-73452d?logo=rust)](https://www.rust-lang.org/) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-16704a)](https://github.com/FischelChern/git-switch/blob/main/LICENSE)

[**🚀 Releases**](https://github.com/FischelChern/git-switch/releases) · [**npm**](https://www.npmjs.com/package/@fischelchern/git-switch) · [**SHA256SUMS**](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS)

[English](https://github.com/FischelChern/git-switch/blob/main/README.md) · [简体中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-CN.md) · [繁體中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-TW.md) · [Français](https://github.com/FischelChern/git-switch/blob/main/docs/README.fr.md) · [Español](https://github.com/FischelChern/git-switch/blob/main/docs/README.es.md) · [हिन्दी](https://github.com/FischelChern/git-switch/blob/main/docs/README.hi.md) · [العربية](https://github.com/FischelChern/git-switch/blob/main/docs/README.ar.md) · [বাংলা](https://github.com/FischelChern/git-switch/blob/main/docs/README.bn.md) · [Português](https://github.com/FischelChern/git-switch/blob/main/docs/README.pt.md) · [Bahasa Indonesia](https://github.com/FischelChern/git-switch/blob/main/docs/README.id.md)

</div>

[📥 ইনস্টল](#install) · [🚀 শুরু করুন](#quickstart) · [⌨️ কমান্ড](#commands) · [👤 অ্যাকাউন্ট](#accounts) · [📚 রিপোজিটরি](#repositories) · [🔐 প্রমাণীকরণ](#authentication) · [⚙️ সেটিংস](#settings) · [🛠️ ডেভেলপমেন্ট](#development)

> [!NOTE]
> [v1.2.0](https://github.com/FischelChern/git-switch/releases/tag/v1.2.0) সংস্করণে ব্রাউজার থেকে Gitee.com-এ প্রবেশ করুন অথবা GitHub, Gitee ও Gitea-তে বিদ্যমান Git পরিচয়পত্র ব্যবহার করুন। টোকেন না রেখে একবার অনুসন্ধানের জন্য `--ask-token` দিন।

<a name="install"></a>

## 📥 ইনস্টল ও আপডেট

**macOS, Windows ও Linux · x64 ও ARM64**

প্রথমে Git ইনস্টল করে একটি পদ্ধতি বেছে নিন। npm লঞ্চারের জন্য Node.js 18 বা নতুন সংস্করণ লাগবে। এটি GitHub Releases থেকে সর্বশেষ স্থিতিশীল বাইনারি নামিয়ে SHA-256 ও সংস্করণ যাচাই করে। প্রয়োজনে ব্যবহারকারীর PATH-এ npm-এর গ্লোবাল কমান্ড ডিরেক্টরি যোগ করে। সেক্ষেত্রে নতুন টার্মিনাল খুলুন।

### 📦 [npm](https://www.npmjs.com/package/@fischelchern/git-switch)

```sh
npm install -g @fischelchern/git-switch
git-switch --version
gits -v
```

| আপডেট | আনইনস্টল |
| --- | --- |
| `npm update -g @fischelchern/git-switch` · `npm install -g @fischelchern/git-switch@latest` | `npm uninstall -g @fischelchern/git-switch` |

প্যাকেজের নামের শুরুতে `@fischelchern/` রাখুন। এরপর `git-switch` বা `gits` ব্যবহার করুন। শুধু বাইনারি আপডেট করতে `gits -s update` চালান। npm স্ক্রিপ্ট আটকে দিলে এই প্যাকেজের `postinstall` চালানোর অনুমতি দিয়ে `npm rebuild -g @fischelchern/git-switch` চালান।

Bash-এর লগইন ও ইন্টার‌্যাক্টিভ সেশন দুটোতেই npm কমান্ডের ডিরেক্টরি লোড হয়। PATH-এ পুরোনো সংস্করণ আগে থাকলে সেটিই চলবে। পাথ যাচাই করতে Bash বা Zsh-এ `type -a gits git-switch` অথবা PowerShell-এ `Get-Command gits, git-switch -All` চালান।

> [!TIP]
> [Node.js 22.x শাখায় 22.21 থেকে এবং 24 বা পরের সংস্করণে](https://nodejs.org/en/learn/http/enterprise-network-configuration) ইনস্টলার `HTTPS_PROXY` ও `NO_PROXY` ব্যবহার করে। স্বয়ংক্রিয় প্রক্সি বন্ধ করতে `NODE_USE_ENV_PROXY=0` সেট করুন। পুরোনো সংস্করণ সরাসরি সংযোগ করে। npm 11.21-এ শুধু এই ইনস্টলের জন্য প্যাকেজের স্ক্রিপ্ট চালানোর অনুমতি দিতে [`--allow-scripts=@fischelchern/git-switch`](https://docs.npmjs.com/cli/v11/commands/npm-install/#allow-scripts) যোগ করুন।
>
> সাময়িক নেটওয়ার্ক সমস্যায় ইনস্টলার সর্বোচ্চ তিনবার চেষ্টা করে। সংস্করণের তথ্য বা বাইনারি ডাউনলোড করা না গেলে নেটওয়ার্ক ও প্রক্সি সেটিংস পরীক্ষা করুন। চেকসাম বা সংস্করণ না মিললে ইনস্টলেশন সঙ্গে সঙ্গে বন্ধ হয়।

<details>
<summary>GitHub আর্কাইভ থেকে ইনস্টল</summary>

আর্কাইভটি মূল ব্রাঞ্চের লঞ্চার ইনস্টল করে। বাইনারি স্থিতিশীল রিলিজ থেকে আসে।

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
```

</details>

### 💾 [সরাসরি ডাউনলোড · Releases](https://github.com/FischelChern/git-switch/releases/latest)

| OS | x64 | ARM64 |
| --- | --- | --- |
| macOS | [macOS x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-x86_64) | [macOS ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-aarch64) |
| Linux | [Linux x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-x86_64) | [Linux ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-aarch64) |
| Windows | [Windows x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-x86_64.exe) | [Windows ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-aarch64.exe) |

[`SHA256SUMS`](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS) দিয়ে ফাইল যাচাই করুন। নাম দিন `git-switch`, Windows-এ `git-switch.exe`। macOS ও Linux-এ চালানোর অনুমতি দিয়ে ফাইলটি PATH-এর কোনো ডিরেক্টরিতে রাখুন। ছোট কমান্ডের জন্য `gits` বা `gits.exe` নামে একটি কপি রাখুন। আপডেট বা আনইনস্টল করতে নিজেই ফাইল দুটি বদলান বা মুছুন।

### 🦀 সোর্স থেকে বিল্ড

স্থিতিশীল Rust ও Cargo দিয়ে রিপোজিটরির মূল ডিরেক্টরিতে এই কমান্ড চালালে দুটো কমান্ডই ইনস্টল হবে।

```sh
cargo install --path . --locked
```

<a name="quickstart"></a>

## 🚀 শুরু করুন

প্রথমে ইন্টারফেস সরলীকৃত চীনা ভাষায় থাকে। পছন্দের ভাষা সংরক্ষিত হবে এবং সব সহায়তা পাতায় দেখা যাবে। যেকোনো ফোল্ডারে অ্যাকাউন্ট যোগ করে Git রিপোজিটরিতে তার নম্বর বাছুন। উদাহরণে ১ নম্বর অ্যাকাউন্ট ব্যবহৃত হয়েছে।

```sh
gits -s language bn
gits -h
gits -a
gits -l
```

### অ্যাকাউন্ট তালিকার উদাহরণ

```text
নং  Git প্ল্যাটফর্ম  নাম         অ্যাকাউন্ট     নোট
1   GitHub       Alex Chen  alex-dev   ব্যক্তিগত
2   GitLab       Alex Chen  alex-work  কাজ
```

`↑↓ বা সংখ্যা  Enter বিবরণ  U সম্পাদনা  D মুছুন  Esc ফিরে যান`

### বিদ্যমান রিপোজিটরিতে

বর্তমান নম্বর ব্যবহার করুন। উদাহরণটি এই রিপোজিটরিতে ১ নম্বর অ্যাকাউন্ট প্রয়োগ করে পরিচয় দেখায়।

```sh
gits 1
gits current
```

রিমোট বেছে নিতে `--remote upstream` ব্যবহার করুন। `gits -g 1` URL না বদলে গ্লোবাল অ্যাকাউন্ট সেট করে। `gits reset` স্থানীয় সেটিংস আর `gits -g reset` গ্লোবাল সেটিংস ফিরিয়ে আনে।

<a name="commands"></a>

## ⌨️ কমান্ড

| কমান্ড | সংক্ষিপ্ত রূপ / পরিধি | কাজ |
| --- | --- | --- |
| `gits` | `git-switch` | টার্মিনাল থেকে অ্যাকাউন্ট বাছুন |
| `gits add` | `gits -a` | লগইন তথ্য যোগ করুন |
| `gits list` | `gits -l` | অ্যাকাউন্ট দেখুন |
| `gits list 1` | `gits -l 1` | Git অ্যাকাউন্টের তথ্য |
| `gits get` | `gits -g` | এই কম্পিউটারে শনাক্ত করা Git পরিচয় আমদানি করুন |
| `gits update 2` | `gits -u 2` | অ্যাকাউন্ট বা লগইন তথ্য বদলান |
| `gits del` / `gits del 2` | `gits -d` / `gits -d 2` | অ্যাকাউন্ট ও পরিচালিত লগইন তথ্য মুছুন |
| `gits 1` | `git-switch 1` | এই রিপোজিটরির অ্যাকাউন্ট বদলান |
| `gits --global 1` | `gits -g 1` | গ্লোবাল ডিফল্ট |
| `gits 1 repo list` | `gits 1 -r` / `gits 1 -r -l` | নিজস্ব ও অংশীদারির রিপোজিটরি দেখুন |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | শেষ তালিকার নম্বর দিয়ে ক্লোন করুন |
| `gits 1 clone URL` | `gits 1 -c URL` | ক্লোন করে অ্যাকাউন্ট যুক্ত করুন |
| `gits 1 -r --ask-token` | — | শুধু এই তালিকার জন্য API টোকেন নিন, সংরক্ষণ করবেন না |
| `gits 1 -r --use-git-token` | — | সংরক্ষিত Git পরিচয়পত্রটি টোকেন নিশ্চিত করে কপি না রেখে একবার ব্যবহার করুন |
| `gits current` | `gits -g current` | যুক্ত অ্যাকাউন্ট |
| `gits reset` | `gits -g reset` | আগের সেটিংস ফেরান |
| `gits setting` | `gits -s` | সেটিংস |
| `gits --version` | `gits -v` | সংস্করণ দেখুন |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

<a name="accounts"></a>

## 👤 অ্যাকাউন্ট

### `gits -l`

`gits -l` তালিকায় ↑↓ দিয়ে বা নম্বর লিখে অ্যাকাউন্ট বাছুন। বিস্তারিত দেখতে `Enter`, সম্পাদনা করতে `U` এবং ফিরে যেতে `Esc` চাপুন। সম্পাদনার পরও একই অ্যাকাউন্ট নির্বাচিত থাকে। অ্যাকাউন্ট যোগ বা সম্পাদনার সময় `Esc` আগের ধাপে ফেরায়, `Ctrl+C` পুরো প্রক্রিয়া বন্ধ করে। পাসওয়ার্ড বা টোকেনের ঘরে ফিরলে আবার লিখুন।

`U` ও `D` কেবল অ্যাকাউন্ট তালিকায় কাজ করে। কী কী মুছে যাবে তা দেখতে `D` চাপুন। মুছতে `y` লিখে Enter চাপুন। অ্যাকাউন্ট রাখতে কিছু না লিখে Enter, `N` বা `Esc` চাপুন।

> [!IMPORTANT]
> কোনো অ্যাকাউন্ট মুছলে বাকিগুলোর নম্বর ১ থেকে আবার সাজানো হয়। সব কমান্ড `gits -l`-এর বর্তমান নম্বর ব্যবহার করে। বিদ্যমান রিপোজিটরির সংযোগ বদলায় না। স্ক্রিপ্টে লেখা নির্দিষ্ট নম্বরটি এখন অন্য অ্যাকাউন্ট নির্দেশ করতে পারে।

অ্যাকাউন্ট সম্পাদনা বা মুছে ফেললে রিপোজিটরির সেটিংস বদলায় না। সম্পাদনার পর আবার প্রয়োগ করুন। মুছে ফেলা অ্যাকাউন্টের নম্বর `gits current`-এ `—` দেখায়।

### `gits get` · `gits -g`

`gits get` বা `gits -g` ব্যবহারকারীর হোম ও অতিরিক্ত ফোল্ডারের প্রকল্প খোঁজে। নোট অক্ষত রেখে পরিচয় একবার করে `gits list`-এ যোগ হয়। গোপন ফোল্ডার, ক্যাশ ও নির্ভরতা বাদ যায়। পাসওয়ার্ড, টোকেন বা চাবি আমদানি করা হয় না। `gits -u ID` দিয়ে অসম্পূর্ণ তথ্য পূরণ করুন। `gits -g 3` গ্লোবাল অ্যাকাউন্ট সেট করে।

`gits -l` থেকে অ্যাকাউন্ট বাছুন বা সরাসরি `gits -l 1` চালান। তালিকায় নাম, পাথ এবং স্থানীয় বা গ্লোবাল অ্যাকাউন্টের উৎস দেখায়। অনুসন্ধান কেবল `~/WorkSpace`, বর্তমান রিপোজিটরি ও আগে বাছাই করা প্রকল্প পড়ে। `GIT_SWITCH_SCAN_ROOTS` দিয়ে আরও ফোল্ডার যোগ করুন।

<a name="repositories"></a>

## 📚 রিপোজিটরি

নম্বরগুলি এই অ্যাকাউন্টের শেষ সফল তালিকা অনুযায়ী। তালিকা নতুন করে আনলে এগুলি বদলাতে পারে। ব্যক্তিগত, অংশীদারির ও সংস্থার রিপোজিটরি এবং অনুমতিপ্রাপ্ত গোপন রিপোজিটরিও দেখা যায়।

পাসওয়ার্ড বা SSH প্রোফাইলের জন্য `gits 1 -r` রিপোজিটরি পড়ার অনুমতিসহ API টোকেন চায়। ইনপুট দেখা যায় না। অনুরোধ সফল হলে Git Credential Manager এই প্রোফাইলের টোকেনটি Git পাসওয়ার্ড বা SSH কী থেকে আলাদা করে সংরক্ষণ করে। পরের বার একই টোকেন ব্যবহার করা হয়। সার্ভার সংরক্ষিত টোকেন প্রত্যাখ্যান করলে নতুন টোকেন দিন বা ফিরে যেতে `Esc` চাপুন। Gitblit-এর RPC API, HTTP Basic দিয়ে অ্যাকাউন্টের পাসওয়ার্ড ব্যবহার করে।

টোকেন ও ব্রাউজার প্রোফাইলে লগইনের তথ্য পুনরায় ব্যবহার করা হয়। `gits 1 -r --ask-token` সংরক্ষিত তথ্য না বদলে একবারের জন্য অস্থায়ী টোকেন ব্যবহার করে। Gitee টোকেন নিজে দিলে একই অ্যাকাউন্টের [ব্যক্তিগত টোকেন](https://gitee.com/profile/personal_access_tokens) ব্যবহার করুন।

বিদ্যমান পরিচয়পত্র বা পুরোনো যৌথ প্রোফাইলে ব্যক্তিগত টোকেন সংরক্ষিত আছে নিশ্চিত হলেই `y` বাছুন। `gits 1 -r` অ্যাকাউন্ট মিলিয়ে সব পৃষ্ঠা পড়ার পর API-এর জন্য আলাদা কপি রাখে। অন্য টোকেন দিতে `n` বাছুন। `gits 1 -r --use-git-token` কপি না রেখে একবার টোকেন ব্যবহার করে। পাসওয়ার্ডের জন্য এই বিকল্প ব্যবহার করবেন না।

GitHub-এর সূক্ষ্ম অনুমতির টোকেনে Metadata এবং ব্যক্তিগত রিপোজিটরি ক্লোনের জন্য Contents পড়ার অনুমতি প্রয়োজন। Gitee-তে অ্যাকাউন্ট ও রিপোজিটরি পড়ার অনুমতি দিন এবং দ্বি-স্তর যাচাইকরণ চালু থাকলে HTTPS-এ টোকেন ব্যবহার করুন। Gitea-তে `read:user` ও `read:repository` দরকার। `read:organization` দিয়ে সংগঠন চেনা যায়।

```sh
gits 1 -r
```

| নং | সম্পর্ক | দৃশ্যমানতা | রিপোজিটরি |
| --- | --- | --- | --- |
| 1 | ব্যক্তিগত | সবার জন্য | dotfiles |
| 2 | সংস্থা/দল | গোপন | studio/api |
| 3 | সহযোগী | গোপন | mobile |
| 4 | ব্যক্তিগত | গোপন | notes |

বিস্তারিত দেখতে Enter চাপুন এবং ক্লোন করার আগে নিশ্চিত করুন। সম্পর্ক ও দৃশ্যমানতা আলাদা কলামে থাকে। অন্যান্য Git সেবায় তালিকার বদলে সরাসরি URL দিয়ে ক্লোন করুন।

### উদাহরণ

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

## 🔐 প্রমাণীকরণ ও পরিধি

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

1. **অ্যাকাউন্টের পাসওয়ার্ড** · `--mode password`
2. **SSH ব্যক্তিগত কী** · `--mode ssh`
3. **টোকেন** · `--mode token`
4. **ব্রাউজারে লগইন** · `--mode browser`

GitHub, Gitee ও Gitea-তে `--mode existing` দিয়ে বিদ্যমান Git ক্রেডেনশিয়াল হেল্পার ব্যবহার করুন। GitHub.com-এ পাসওয়ার্ডের জায়গায় এটি ১ নম্বর বিকল্প, ডিফল্ট টোকেন (৩)। Gitee ও Gitea-তে এটি ৫ নম্বর বিকল্প।

সার্ভার অনুমতি দিলেই কেবল পাসওয়ার্ড ব্যবহার করুন। পুরোনো পাসওয়ার্ড বা টোকেনের মিলিত বিকল্পকে পাসওয়ার্ড হিসেবে গণ্য করা হয়। Git ও API-এর জন্য একই টোকেন ব্যবহার করতে `gits -u 1 --mode token --login` চালান।

প্ল্যাটফর্মের পর হোস্টিং বিকল্প থাকলে সেটি বাছুন। শুধু নিজস্ব সার্ভারের জন্য ঠিকানা লাগবে। ব্রাউজারে অনুমোদনের পর কমিটের নাম ও ইমেল নিশ্চিত করুন। ইমেল না পেলে নিজে লিখুন। Esc দিয়ে বাতিল করুন। সময়সীমা পাঁচ মিনিট।

GitHub, GitLab, Bitbucket ও Azure DevOps-এ ব্রাউজারে লগইন করতে [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) ব্যবহৃত হয়। নিজস্ব সার্ভারে OAuth সেট করতে হতে পারে। পাসওয়ার্ড বা টোকেনের জন্য GCM ও সিস্টেমের লগইন তথ্যভাণ্ডার লাগে। Linux-এ Secret Service প্রয়োজন। OpenSSH বিদ্যমান ব্যক্তিগত কী-এর পাথ নেয়।

**Gitee.com**-এ প্রবেশ করতে `gits add --provider gitee --mode browser` চালান। ব্যক্তিগত টোকেন তৈরি বা Git OAuth কনফিগার করার প্রয়োজন নেই।

[git-switch অনুমোদন পরিষেবা](https://github.com/FischelChern/git-switch/blob/main/services/gitee-oauth/README.md) অনুমোদন কোডের বিনিময়ে টোকেন নিয়ে CLI-তে পাঠায়। এটি `user_info` ও `projects` অনুমতি চায়। Gitee-তে প্রকল্প দেখা, তৈরি ও হালনাগাদের অনুমতি `projects`-এর অন্তর্ভুক্ত। সংগ্রহস্থলের তালিকা দেখানোর সময় শুধু তথ্য পড়া হয়।

নিজস্ব সার্ভারের জন্য আগে URL লিখুন, যেমন `https://git.example.org:8443/git`। অন্য SSH পোর্টের জন্য `ssh://git.example.org:2222` দিন। অন্য সেবায় ব্রাউজার লগইনের জন্য সার্ভারের সমর্থন ও [GCM OAuth](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md) সেটিং প্রয়োজন।

স্থানীয় সেটিংস গ্লোবাল সেটিংসের ওপর অগ্রাধিকার পায়। একই রিপোজিটরির সব worktree এক সেটিংস ব্যবহার করে। নিশ্চিত করার আগে URL পরীক্ষা করুন। HTTP এনক্রিপশন ছাড়া লগইন তথ্য পাঠায়। HTTPS বেছে নিন। অ্যাকাউন্ট সম্পাদনার পর সংশ্লিষ্ট রিপোজিটরিতে আবার বাছুন।

> [!TIP]
> Azure DevOps প্রতিষ্ঠানের জন্য `--org`, SSH প্রোফাইলের ওয়েব API পোর্টের জন্য `--api-port` এবং আবার লগইন করতে `gits -u 1 --login` ব্যবহার করুন। কমান্ড বা URL-এ পাসওয়ার্ড ও টোকেন লিখবেন না।
>
> `gits 1 -r --api-port 8443` শুধু এই অনুরোধের ওয়েব পোর্ট বদলায়। প্রোটোকল ও ডিপ্লয়মেন্ট পাথ অপরিবর্তিত থাকে। প্রতিটি API ঠিকানার টোকেন আলাদা করে সংরক্ষণ করা হয়।

<a name="settings"></a>

## ⚙️ সেটিংস ও আনইনস্টল

`gits -s` · ↑↓ বা সংখ্যা  Enter নিশ্চিত  ⌫ / Del সম্পাদনা  Esc ফিরে যান

| # | সেটিংস | কমান্ড |
| --- | --- | --- |
| 1 | ভাষা | `gits -s language` · `gits -s language bn` |
| 2 | আপডেট দেখুন | `gits -s update` |
| 3 | আনইনস্টল করুন | `gits -s uninstall` |

ভাষা বদলাতে, আপডেট বা আনইনস্টল করতে `gits -s` চালান। npm বা Cargo দিয়ে ইনস্টল করলে আপডেটের আগে [GitHub Releases](https://github.com/FischelChern/git-switch/releases)-এর বাইনারি যাচাই করা হয়। অ্যাকাউন্ট রাখতে পারেন অথবা প্রোফাইল, সংরক্ষিত পরিচয়পত্র, তালিকা ও পছন্দ মুছে ফেলতে পারেন। বাইরের পরিচয়পত্র, SSH কী এবং Git সেটিংস অক্ষত থাকে। সংযোগ সরাতে আগে সেটিংস ফিরিয়ে নিন।

<a name="development"></a>

## 🛠️ ডেভেলপমেন্ট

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
