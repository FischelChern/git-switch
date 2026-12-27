<div align="center">

# 🔀 git-switch

हर रिपॉज़िटरी के लिए अलग Git खाता चुनें, वैश्विक डिफ़ॉल्ट सेट करें और क्रमांक से क्लोन करें। दोनों कमांड एक ही प्रोफ़ाइल सूची इस्तेमाल करते हैं। `git switch` से पहले की तरह ब्रांच बदलती है।

[![GitHub Release](https://img.shields.io/github/v/release/FischelChern/git-switch?logo=github&color=2563eb)](https://github.com/FischelChern/git-switch/releases/latest) [![npm](https://img.shields.io/npm/v/@fischelchern/git-switch?logo=npm&color=cb3837)](https://www.npmjs.com/package/@fischelchern/git-switch) [![Rust](https://img.shields.io/badge/Rust-stable-73452d?logo=rust)](https://www.rust-lang.org/) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-16704a)](https://github.com/FischelChern/git-switch/blob/main/LICENSE)

[**🚀 Releases**](https://github.com/FischelChern/git-switch/releases) · [**npm**](https://www.npmjs.com/package/@fischelchern/git-switch) · [**SHA256SUMS**](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS)

[English](https://github.com/FischelChern/git-switch/blob/main/README.md) · [简体中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-CN.md) · [繁體中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-TW.md) · [Français](https://github.com/FischelChern/git-switch/blob/main/docs/README.fr.md) · [Español](https://github.com/FischelChern/git-switch/blob/main/docs/README.es.md) · [हिन्दी](https://github.com/FischelChern/git-switch/blob/main/docs/README.hi.md) · [العربية](https://github.com/FischelChern/git-switch/blob/main/docs/README.ar.md) · [বাংলা](https://github.com/FischelChern/git-switch/blob/main/docs/README.bn.md) · [Português](https://github.com/FischelChern/git-switch/blob/main/docs/README.pt.md) · [Bahasa Indonesia](https://github.com/FischelChern/git-switch/blob/main/docs/README.id.md)

</div>

[📥 इंस्टॉल करें](#install) · [🚀 शुरुआत](#quickstart) · [⌨️ कमांड](#commands) · [👤 खाते](#accounts) · [📚 रिपॉज़िटरी](#repositories) · [🔐 प्रमाणीकरण](#authentication) · [⚙️ सेटिंग](#settings) · [🛠️ विकास](#development)

> [!NOTE]
> [v1.2.0](https://github.com/FischelChern/git-switch/releases/tag/v1.2.0) में ब्राउज़र से Gitee.com पर साइन इन करें या GitHub, Gitee और Gitea के लिए मौजूदा Git क्रेडेंशियल इस्तेमाल करें। टोकन सहेजे बिना एक बार खोजने के लिए `--ask-token` जोड़ें।

<a name="install"></a>

## 📥 स्थापना और अपडेट

**macOS, Windows और Linux · x64 और ARM64**

पहले Git इंस्टॉल करें और नीचे का कोई एक तरीका चुनें। npm के लिए Node.js 18 या नया संस्करण चाहिए। इंस्टॉलर GitHub Releases से नवीनतम स्थिर बाइनरी डाउनलोड करके उसका SHA-256 और संस्करण जाँचता है। ज़रूरत पड़ने पर यह npm की ग्लोबल कमांड डायरेक्टरी को यूज़र PATH में जोड़ता है। बदलाव के बाद नया टर्मिनल खोलें।

### 📦 [npm](https://www.npmjs.com/package/@fischelchern/git-switch)

```sh
npm install -g @fischelchern/git-switch
git-switch --version
gits -v
```

| अपडेट | अनइंस्टॉल |
| --- | --- |
| `npm update -g @fischelchern/git-switch` · `npm install -g @fischelchern/git-switch@latest` | `npm uninstall -g @fischelchern/git-switch` |

पैकेज के नाम में `@fischelchern/` रखें। इंस्टॉल करने के बाद `git-switch` या `gits` चलाएँ। केवल बाइनरी अपडेट करने के लिए `gits -s update` चलाएँ। यदि npm स्क्रिप्ट रोकता है, तो इस पैकेज के `postinstall` को अनुमति दें और `npm rebuild -g @fischelchern/git-switch` चलाएँ।

Bash के लॉगिन और इंटरैक्टिव सत्र npm कमांड की डायरेक्टरी लोड करते हैं। PATH में पुराना इंस्टॉलेशन पहले हो तो वही चलेगा। पथ जाँचने के लिए Bash या Zsh में `type -a gits git-switch` और PowerShell में `Get-Command gits, git-switch -All` चलाएँ।

> [!TIP]
> [Node.js 22.x में 22.21 से और 24 या उसके बाद के संस्करणों में](https://nodejs.org/en/learn/http/enterprise-network-configuration) इंस्टॉलर `HTTPS_PROXY` और `NO_PROXY` का उपयोग करता है। स्वचालित प्रॉक्सी बंद करने के लिए `NODE_USE_ENV_PROXY=0` सेट करें। पुराने संस्करण सीधे जुड़ते हैं। npm 11.21 में इस पैकेज की स्क्रिप्ट को सिर्फ़ एक बार अनुमति देने के लिए [`--allow-scripts=@fischelchern/git-switch`](https://docs.npmjs.com/cli/v11/commands/npm-install/#allow-scripts) जोड़ें।
>
> अस्थायी नेटवर्क समस्या होने पर इंस्टॉलर अधिकतम तीन बार कोशिश करता है। संस्करण की जानकारी या बाइनरी डाउनलोड न हो तो नेटवर्क और प्रॉक्सी सेटिंग जाँचें। चेकसम या संस्करण मेल न खाने पर इंस्टॉलेशन तुरंत रुक जाता है।

<details>
<summary>GitHub आर्काइव से इंस्टॉल करें</summary>

आर्काइव से मुख्य ब्रांच का लॉन्चर इंस्टॉल होता है। बाइनरी स्थिर रिलीज़ से मिलती है।

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
```

</details>

### 💾 [सीधे डाउनलोड करें · Releases](https://github.com/FischelChern/git-switch/releases/latest)

| OS | x64 | ARM64 |
| --- | --- | --- |
| macOS | [macOS x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-x86_64) | [macOS ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-aarch64) |
| Linux | [Linux x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-x86_64) | [Linux ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-aarch64) |
| Windows | [Windows x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-x86_64.exe) | [Windows ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-aarch64.exe) |

फ़ाइल को [`SHA256SUMS`](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS) से जाँचें। उसका नाम `git-switch` रखें, Windows पर `git-switch.exe`। macOS और Linux पर चलाने की अनुमति दें और फ़ाइल को PATH में रखें। छोटे कमांड के लिए इसकी एक कॉपी `gits` या `gits.exe` नाम से रखें। अपडेट या हटाने के लिए दोनों फ़ाइलें खुद बदलें या हटाएँ।

### 🦀 सोर्स से बिल्ड करें

स्थिर Rust और Cargo के साथ रिपॉज़िटरी की रूट डायरेक्टरी में यह कमांड चलाकर दोनों कमांड इंस्टॉल करें।

```sh
cargo install --path . --locked
```

<a name="quickstart"></a>

## 🚀 शुरुआत

शुरुआती भाषा सरलीकृत चीनी है। चुनी हुई भाषा सहेजी जाती है और सभी सहायता पृष्ठों पर लागू होती है। कहीं भी खाता जोड़ें, फिर Git रिपॉज़िटरी में उसका क्रमांक चुनें। उदाहरण में खाता 1 है।

```sh
gits -s language hi
gits -h
gits -a
gits -l
```

### खातों का उदाहरण

```text
क्रमांक  Git प्लेटफ़ॉर्म  नाम        खाता       टिप्पणी
1      GitHub       Alex Chen  alex-dev   निजी
2      GitLab       Alex Chen  alex-work  काम
```

`↑↓ या अंक  Enter विवरण  U संपादन  D हटाएँ  Esc वापस`

### किसी मौजूदा रिपॉज़िटरी में

वर्तमान नंबर इस्तेमाल करें। यह उदाहरण मौजूदा रिपॉज़िटरी पर खाता 1 लागू करके सक्रिय पहचान दिखाता है।

```sh
gits 1
gits current
```

रिमोट चुनने के लिए `--remote upstream` इस्तेमाल करें। `gits -g 1` URL बदले बिना ग्लोबल खाता सेट करता है। `gits reset` से लोकल और `gits -g reset` से ग्लोबल सेटिंग बहाल करें।

<a name="commands"></a>

## ⌨️ कमांड

| कमांड | शॉर्टकट / दायरा | कार्य |
| --- | --- | --- |
| `gits` | `git-switch` | टर्मिनल में खाता चुनें |
| `gits add` | `gits -a` | क्रेडेंशियल जोड़ें |
| `gits list` | `gits -l` | खाते दिखाएँ |
| `gits list 1` | `gits -l 1` | Git खाते की जानकारी |
| `gits get` | `gits -g` | इस कंप्यूटर पर मिली Git पहचान आयात करें |
| `gits update 2` | `gits -u 2` | खाता या क्रेडेंशियल बदलें |
| `gits del` / `gits del 2` | `gits -d` / `gits -d 2` | खाता और प्रबंधित क्रेडेंशियल हटाएँ |
| `gits 1` | `git-switch 1` | इस रिपॉज़िटरी का खाता बदलें |
| `gits --global 1` | `gits -g 1` | वैश्विक डिफ़ॉल्ट |
| `gits 1 repo list` | `gits 1 -r` / `gits 1 -r -l` | अपनी और साझा रिपॉज़िटरी दिखाएँ |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | पिछली सूची के क्रमांक से क्लोन करें |
| `gits 1 clone URL` | `gits 1 -c URL` | क्लोन करके खाता जोड़ें |
| `gits 1 -r --ask-token` | — | सिर्फ़ इस सूची के लिए API टोकन पूछें, इसे सेव न करें |
| `gits 1 -r --use-git-token` | — | पुष्टि करें कि सहेजा गया Git क्रेडेंशियल टोकन है और उसे बिना कॉपी सहेजे एक बार इस्तेमाल करें |
| `gits current` | `gits -g current` | जुड़ा खाता |
| `gits reset` | `gits -g reset` | पिछली सेटिंग्स बहाल करें |
| `gits setting` | `gits -s` | सेटिंग्स |
| `gits --version` | `gits -v` | संस्करण दिखाएँ |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

<a name="accounts"></a>

## 👤 खाते

### `gits -l`

`gits -l` में ↑↓ या नंबर से खाता चुनें। विवरण के लिए `Enter`, बदलाव के लिए `U` और वापस जाने के लिए `Esc` दबाएँ। बदलाव के बाद वही खाता चुना रहता है। खाता जोड़ते या बदलते समय `Esc` पिछले चरण पर ले जाता है और `Ctrl+C` पूरी प्रक्रिया बंद करता है। पासवर्ड या टोकन वाले फ़ील्ड पर लौटने पर उसे फिर से दर्ज करें।

`U` और `D` केवल खाता सूची में काम करते हैं। `D` दबाकर देखें कि क्या हटेगा। हटाने के लिए `y` लिखकर Enter दबाएँ। खाता बनाए रखने के लिए बिना कुछ लिखे Enter, `N` या `Esc` दबाएँ।

> [!IMPORTANT]
> खाता हटाने के बाद सभी खातों को 1 से फिर क्रमांक दिए जाते हैं। सभी कमांड `gits -l` के मौजूदा नंबर इस्तेमाल करते हैं। पहले से जुड़े रिपॉज़िटरी के खाते नहीं बदलते। किसी स्क्रिप्ट में तय नंबर अब किसी दूसरे खाते को दिखा सकता है।

खाता बदलने या हटाने से पुरानी रिपॉज़िटरी में बदलाव नहीं होता। बदलाव के बाद खाता दोबारा लागू करें। हटाए गए खाते का नंबर `gits current` में `—` दिखता है।

### `gits get` · `gits -g`

`gits get` या `gits -g` उपयोगकर्ता के होम और अतिरिक्त फ़ोल्डरों में प्रोजेक्ट खोजता है। पहचान बिना दोहराव के `gits list` में जुड़ती हैं और नोट सुरक्षित रहते हैं। छिपे फ़ोल्डर, कैश और डिपेंडेंसी छोड़ दी जाती हैं। पासवर्ड, टोकन या कुंजी आयात नहीं होते। `gits -u ID` से अधूरे खाते पूरे करें। `gits -g 3` ग्लोबल खाता सेट करता है।

`gits -l` में खाता चुनें या सीधे `gits -l 1` चलाएँ। सूची में नाम, पथ और स्थानीय या ग्लोबल खाते का स्रोत दिखता है। खोज केवल `~/WorkSpace`, मौजूदा रिपॉज़िटरी और पहले चुने गए प्रोजेक्ट पढ़ती है। `GIT_SWITCH_SCAN_ROOTS` से और फ़ोल्डर जोड़ें।

<a name="repositories"></a>

## 📚 रिपॉज़िटरी

क्रमांक इस खाते की पिछली सफल सूची के हैं। सूची दोबारा लाने पर ये बदल सकते हैं। अपनी, साझा और संगठन की सभी सुलभ रिपॉज़िटरी, निजी रिपॉज़िटरी समेत, दिखती हैं।

पासवर्ड या SSH प्रोफ़ाइल के लिए `gits 1 -r` रिपॉज़िटरी पढ़ने की अनुमति वाला API टोकन माँगता है। टाइप किया हुआ टोकन दिखाई नहीं देता। क्वेरी सफल होने पर Git Credential Manager इसे इस प्रोफ़ाइल के लिए Git पासवर्ड या SSH कुंजी से अलग सेव करता है। अगली बार यही टोकन इस्तेमाल होगा। अगर सर्वर सेव किया गया टोकन अस्वीकार करे, तो नया टोकन दर्ज करें या वापस जाने के लिए `Esc` दबाएँ। Gitblit की RPC API, HTTP Basic के ज़रिए खाते का पासवर्ड इस्तेमाल करती है।

टोकन और ब्राउज़र प्रोफ़ाइल में लॉगिन क्रेडेंशियल ही इस्तेमाल होते हैं। `gits 1 -r --ask-token` एक क्वेरी के लिए अस्थायी टोकन लेता है और सेव किए गए क्रेडेंशियल नहीं बदलता। Gitee टोकन मैन्युअल रूप से देते समय उसी खाते का [निजी टोकन](https://gitee.com/profile/personal_access_tokens) इस्तेमाल करें।

मौजूदा क्रेडेंशियल या पुराने संयुक्त प्रोफ़ाइल के लिए `y` तभी चुनें जब सहेजी गई जानकारी निजी टोकन हो। `gits 1 -r` खाते की पुष्टि करके सभी पेज मिलने पर API के लिए अलग कॉपी सहेजता है। दूसरा टोकन देने के लिए `n` चुनें। `gits 1 -r --use-git-token` बिना कॉपी सहेजे टोकन एक बार उपयोग करता है। पासवर्ड के लिए यह विकल्प न चुनें।

GitHub के सीमित अनुमति वाले टोकन को Metadata पढ़ने की और निजी रिपॉज़िटरी क्लोन करने के लिए Contents पढ़ने की अनुमति चाहिए। Gitee में खाते और रिपॉज़िटरी को पढ़ने की अनुमति दें और दो-चरणीय सत्यापन के साथ HTTPS के लिए टोकन इस्तेमाल करें। Gitea में `read:user` और `read:repository` ज़रूरी हैं। `read:organization` से संगठन पहचानने में मदद मिलती है।

```sh
gits 1 -r
```

| क्रमांक | संबंध | दृश्यता | रिपॉज़िटरी |
| --- | --- | --- | --- |
| 1 | व्यक्तिगत | सार्वजनिक | dotfiles |
| 2 | संगठन/टीम | निजी | studio/api |
| 3 | सहयोगी | निजी | mobile |
| 4 | व्यक्तिगत | निजी | notes |

विवरण के लिए Enter दबाएँ और क्लोन करने से पहले पुष्टि करें। संबंध और दृश्यता अलग दिखते हैं। दूसरे Git सर्वर के लिए सीधे URL से क्लोन करें। वहाँ रिपॉज़िटरी की सूची उपलब्ध नहीं है।

### उदाहरण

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

## 🔐 प्रमाणीकरण और दायरा

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

1. **खाते का पासवर्ड** · `--mode password`
2. **SSH निजी कुंजी** · `--mode ssh`
3. **टोकन** · `--mode token`
4. **ब्राउज़र से साइन इन** · `--mode browser`

GitHub, Gitee और Gitea में `--mode existing` से मौजूदा Git क्रेडेंशियल हेल्पर का उपयोग करें। GitHub.com पर यह विकल्प 1 में पासवर्ड की जगह है और टोकन (3) डिफ़ॉल्ट है। Gitee और Gitea में यह विकल्प 5 है।

पासवर्ड तभी इस्तेमाल करें जब सर्वर इसकी अनुमति दे। पुराने पासवर्ड या टोकन वाले संयुक्त विकल्प को पासवर्ड माना जाता है। Git और API के लिए एक ही टोकन इस्तेमाल करने के लिए `gits -u 1 --mode token --login` चलाएँ।

प्लेटफ़ॉर्म चुनने के बाद उपलब्ध हो तो होस्टिंग चुनें। सिर्फ़ अपने सर्वर के लिए पता देना होगा। ब्राउज़र में लॉगिन के बाद कमिट के नाम और ईमेल की पुष्टि करें। ईमेल न मिले तो खुद भरें। Esc से अनुमति प्रक्रिया रद्द करें। समय सीमा पाँच मिनट है।

GitHub, GitLab, Bitbucket और Azure DevOps में ब्राउज़र से साइन इन करने के लिए [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) इस्तेमाल होता है। निजी सर्वर पर OAuth सेट करना पड़ सकता है। पासवर्ड और टोकन के लिए GCM और सिस्टम का क्रेडेंशियल स्टोर चाहिए। Linux पर Secret Service चाहिए। OpenSSH मौजूदा निजी कुंजी का पथ लेता है।

**Gitee.com** पर साइन इन करने के लिए `gits add --provider gitee --mode browser` चलाएँ। निजी टोकन या Git OAuth सेटिंग की ज़रूरत नहीं है।

[git-switch प्राधिकरण सेवा](https://github.com/FischelChern/git-switch/blob/main/services/gitee-oauth/README.md) कोड के बदले टोकन लेकर CLI को भेजती है। यह `user_info` और `projects` की अनुमति माँगती है। Gitee में `projects` के तहत प्रोजेक्ट देखने, बनाने और अपडेट करने की अनुमति एक साथ मिलती है। रिपॉज़िटरी की सूची बनाते समय केवल डेटा पढ़ा जाता है।

अपने सर्वर के लिए पहले URL दें, जैसे `https://git.example.org:8443/git`। अलग SSH पोर्ट के लिए `ssh://git.example.org:2222` दें। बाकी सेवाओं में ब्राउज़र लॉगिन के लिए सर्वर का समर्थन और [GCM OAuth](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md) कॉन्फ़िगरेशन आवश्यक है।

स्थानीय सेटिंग्स को वैश्विक सेटिंग्स पर प्राथमिकता मिलती है। एक रिपॉज़िटरी के worktree सेटिंग्स साझा करते हैं। पुष्टि से पहले URL जाँचें। HTTP क्रेडेंशियल बिना एन्क्रिप्शन भेजता है। HTTPS चुनें। खाता बदलने के बाद संबंधित रिपॉज़िटरी में उसे फिर चुनें।

> [!TIP]
> Azure DevOps के लिए `--org`, SSH प्रोफ़ाइल के वेब API पोर्ट के लिए `--api-port` और दोबारा लॉगिन करने के लिए `gits -u 1 --login` चलाएँ। कमांड या URL में पासवर्ड और टोकन न लिखें।
>
> `gits 1 -r --api-port 8443` सिर्फ़ इस क्वेरी का वेब पोर्ट बदलता है। प्रोटोकॉल और डिप्लॉयमेंट पथ वही रहते हैं। हर API पते का टोकन अलग सेव होता है।

<a name="settings"></a>

## ⚙️ सेटिंग्स और हटाना

`gits -s` · ↑↓ या अंक  Enter पुष्टि  ⌫ / Del सुधारें  Esc वापस

| # | सेटिंग | कमांड |
| --- | --- | --- |
| 1 | भाषा | `gits -s language` · `gits -s language hi` |
| 2 | अपडेट जाँचें | `gits -s update` |
| 3 | अनइंस्टॉल करें | `gits -s uninstall` |

भाषा, अपडेट या अनइंस्टॉल के लिए `gits -s` चलाएँ। npm या Cargo से इंस्टॉल करने पर प्रोग्राम अपडेट से पहले [GitHub Releases](https://github.com/FischelChern/git-switch/releases) की बाइनरी जाँचता है। आप खाते रख सकते हैं या प्रोफ़ाइल, प्रबंधित क्रेडेंशियल, सूचियाँ और सेटिंग हटा सकते हैं। बाहरी क्रेडेंशियल, SSH कुंजियाँ और Git कॉन्फ़िगरेशन सुरक्षित रहते हैं। जिन खातों को अलग करना है उनकी सेटिंग पहले बहाल करें।

<a name="development"></a>

## 🛠️ विकास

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
