# git-switch

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [Français](README.fr.md) · [Español](README.es.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md)

প্রতি রিপোজিটরির জন্য Git অ্যাকাউন্ট বাছুন, গ্লোবাল ডিফল্ট ঠিক করুন এবং নম্বর দিয়ে ক্লোন করুন। দুটি কমান্ড একই প্রোফাইল ব্যবহার করে। `git switch` আগের মতো ব্রাঞ্চ বদলায়।

## ইনস্টল ও আপডেট

CLI-টি Rust দিয়ে তৈরি। Git এবং SSH ব্যবহারের জন্য OpenSSH ইনস্টল করুন। Node.js 18+ ও npm দিয়ে নিচের কমান্ডটি GitHub Releases থেকে macOS, Linux বা Windows-এর (x64 ও arm64) সর্বশেষ স্থিতিশীল সংস্করণ নিয়ে `git-switch` ও `gits` ইনস্টল করে। প্রয়োজনে npm-এর গ্লোবাল ডিরেক্টরি ব্যবহারকারীর PATH-এ যোগ হয়। পরিবর্তনের পর নতুন টার্মিনাল খুলুন। বাইনারি আপডেট করতে `gits -s update` চালান। npm লঞ্চারও আপডেট করতে আবার ইনস্টল করুন।

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
git-switch --version
```

প্রথম রিলিজের আগে বা সোর্স থেকে তৈরি করতে স্থিতিশীল Rust ইনস্টল করে রিপোজিটরিতে নিচের কমান্ডটি চালান। একটি পদ্ধতি বেছে নিন।

```sh
cargo install --path . --locked
```

## শুরু করুন

প্রথমে ইন্টারফেস সরলীকৃত চীনা ভাষায় থাকে। পছন্দের ভাষা সংরক্ষিত হবে এবং সব সহায়তা পাতায় দেখা যাবে। যেকোনো ফোল্ডারে অ্যাকাউন্ট যোগ করে Git রিপোজিটরিতে তার নম্বর বাছুন। উদাহরণে ১ নম্বর অ্যাকাউন্ট ব্যবহৃত হয়েছে।

`↑↓ বা সংখ্যা  Enter নিশ্চিত  ⌫ / Del সম্পাদনা  Esc ফিরে যান`

প্ল্যাটফর্মের পর হোস্টিং বিকল্প থাকলে সেটি বাছুন। শুধু নিজস্ব সার্ভারের জন্য ঠিকানা লাগবে। ব্রাউজারে অনুমোদনের পর কমিটের নাম ও ইমেল নিশ্চিত করুন। ইমেল না পেলে নিজে লিখুন। Esc দিয়ে বাতিল করুন। সময়সীমা পাঁচ মিনিট।

```sh
gits -s language bn
gits -h
gits -a
gits -l
gits 1
gits current
```

## কমান্ড

| কমান্ড | সংক্ষিপ্ত রূপ / পরিধি | কাজ |
| --- | --- | --- |
| `gits add` | `gits -a` | লগইন তথ্য যোগ করুন |
| `gits list` | `gits -l` | অ্যাকাউন্ট দেখুন |
| `gits list 1` | `gits -l 1` | Git অ্যাকাউন্টের তথ্য |
| `gits get` | `gits -g` | এই কম্পিউটারের Git অ্যাকাউন্ট ও সেটিংস |
| `gits update 2` | `gits -u 2` | অ্যাকাউন্ট বা লগইন তথ্য বদলান |
| `gits del 2` | `gits -d 2` | অ্যাকাউন্ট ও পরিচালিত লগইন তথ্য মুছুন |
| `gits 1` | `git-switch 1` | এই রিপোজিটরির অ্যাকাউন্ট বদলান |
| `gits --global 1` | `gits -g 1` | গ্লোবাল ডিফল্ট |
| `gits 1 repo list` | `gits 1 -r / gits 1 -r -l` | নিজস্ব ও অংশীদারির রিপোজিটরি দেখুন |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | শেষ তালিকার নম্বর দিয়ে ক্লোন করুন |
| `gits 1 clone URL` | `gits 1 -c URL` | ক্লোন করে অ্যাকাউন্ট যুক্ত করুন |
| `gits 1 -r --ask-token` | — | শুধু এই তালিকার জন্য API টোকেন নিন, সংরক্ষণ করবেন না |
| `gits current` | `gits -g current` | যুক্ত অ্যাকাউন্ট |
| `gits reset` | `gits -g reset` | আগের সেটিংস ফেরান |
| `gits setting` | `gits -s` | সেটিংস |
| `gits --version` | `gits -v` | সংস্করণ দেখুন |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

`gits get` বা `gits -g` ব্যবহারকারীর হোম ও অতিরিক্ত ফোল্ডারের প্রকল্প খোঁজে। নোট অক্ষত রেখে পরিচয় একবার করে `gits list`-এ যোগ হয়। গোপন ফোল্ডার, ক্যাশ ও নির্ভরতা বাদ যায়। পাসওয়ার্ড, টোকেন বা চাবি আমদানি করা হয় না। `gits -u ID` দিয়ে অসম্পূর্ণ তথ্য পূরণ করুন। `gits -g 3` গ্লোবাল অ্যাকাউন্ট সেট করে।

`gits -l` থেকে অ্যাকাউন্ট বাছুন বা সরাসরি `gits -l 1` চালান। তালিকায় নাম, পাথ এবং স্থানীয় বা গ্লোবাল অ্যাকাউন্টের উৎস দেখায়। অনুসন্ধান কেবল `~/WorkSpace`, বর্তমান রিপোজিটরি ও আগে বাছাই করা প্রকল্প পড়ে। `GIT_SWITCH_SCAN_ROOTS` দিয়ে আরও ফোল্ডার যোগ করুন।

নম্বরগুলি এই অ্যাকাউন্টের শেষ সফল তালিকা অনুযায়ী। তালিকা নতুন করে আনলে এগুলি বদলাতে পারে। ব্যক্তিগত, অংশীদারির ও সংস্থার রিপোজিটরি এবং অনুমতিপ্রাপ্ত গোপন রিপোজিটরিও দেখা যায়। SSH প্রোফাইলে তালিকার জন্য আলাদা API টোকেন লাগে। অস্থায়ী টোকেন সংরক্ষিত হয় না।

```sh
gits 1 -r
gits 1 -r -c 2
gits 1 -c https://github.com/FischelChern/git-switch.git git-switch-dev
```

## প্রমাণীকরণ ও পরিধি

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

`1` অ্যাকাউন্টের পাসওয়ার্ড / টোকেন · `2` ব্রাউজারে লগইন · `3` SSH ব্যক্তিগত কী · `4` বিদ্যমান Git লগইন তথ্য

GitHub, GitLab, Bitbucket ও Azure DevOps-এ ব্রাউজারে লগইন করতে [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) ব্যবহৃত হয়। নিজস্ব সার্ভারে OAuth সেট করতে হতে পারে। পাসওয়ার্ড বা টোকেনের জন্য GCM ও সিস্টেমের লগইন তথ্যভাণ্ডার লাগে। Linux-এ Secret Service প্রয়োজন। SSH বিদ্যমান ব্যক্তিগত কী-এর পাথ নেয়। বিদ্যমান লগইন তথ্যের জন্য Git সহায়ক ব্যবহৃত হয়।

নিজস্ব সার্ভারের জন্য আগে URL লিখুন, যেমন `https://git.example.org:8443/git`। অন্য SSH পোর্টের জন্য `ssh://git.example.org:2222` দিন। অন্য সেবায় ব্রাউজার লগইনের জন্য সার্ভারের সমর্থন ও [GCM OAuth](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md) সেটিং প্রয়োজন।

স্থানীয় সেটিংস গ্লোবাল সেটিংসের ওপর অগ্রাধিকার পায়। একই রিপোজিটরির সব worktree এক সেটিংস ব্যবহার করে। নিশ্চিত করার আগে URL পরীক্ষা করুন। HTTP এনক্রিপশন ছাড়া লগইন তথ্য পাঠায়। HTTPS বেছে নিন। অ্যাকাউন্ট সম্পাদনার পর সংশ্লিষ্ট রিপোজিটরিতে আবার বাছুন।

## সেটিংস ও আনইনস্টল

`gits -s` · ↑↓ বা সংখ্যা  Enter নিশ্চিত  ⌫ / Del সম্পাদনা  Esc ফিরে যান

```sh
gits -s
gits -s update
gits -s uninstall
```

মেনু [GitHub Releases](https://github.com/FischelChern/git-switch/releases) থেকে স্থিতিশীল সংস্করণ খোঁজে এবং প্যাকেজের SHA-256, নাম ও সংস্করণ যাচাই করে। রিলিজ না থাকলে সোর্স থেকে আপডেট করুন। সরানোর সময় অ্যাকাউন্ট রাখতে বা স্থানীয় প্রোফাইল ও পরিচালিত লগইন তথ্য মুছতে পারেন। বাইরের লগইন তথ্য, SSH কী ও Git সেটিংস থাকবে। প্রতি যুক্ত রিপোজিটরিতে `gits reset` চালান। গ্লোবাল ডিফল্ট থাকলে একবার `gits -g reset` চালান। শুধু npm ইনস্টলেশন সরাতে চালান

```sh
npm uninstall -g @fischelchern/git-switch
```

## ডেভেলপমেন্ট

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
npm test
npm pack --ignore-scripts
```

[Apache-2.0](LICENSE)
