# git-switch

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [Français](README.fr.md) · [Español](README.es.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md)

हर रिपॉज़िटरी के लिए अलग Git खाता चुनें, वैश्विक डिफ़ॉल्ट सेट करें और क्रमांक से क्लोन करें। दोनों कमांड एक ही प्रोफ़ाइल सूची इस्तेमाल करते हैं। `git switch` से पहले की तरह ब्रांच बदलती है।

## स्थापना और अपडेट

यह CLI Rust में बना है। Git और SSH के लिए OpenSSH इंस्टॉल करें। Node.js 18+ और npm के साथ नीचे का कमांड GitHub Releases से macOS, Linux या Windows (x64 और arm64) का नवीनतम स्थिर संस्करण लेकर `git-switch` और `gits` इंस्टॉल करता है। ज़रूरत पड़ने पर npm की ग्लोबल डायरेक्टरी उपयोगकर्ता के PATH में जुड़ जाती है। बदलाव के बाद नया टर्मिनल खोलें। बाइनरी अपडेट करने के लिए `gits -s update` चलाएँ। npm लॉन्चर भी अपडेट करने के लिए फिर से इंस्टॉल करें।

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
git-switch --version
```

पहली रिलीज़ से पहले या स्रोत से बनाने के लिए स्थिर Rust इंस्टॉल करें और रिपॉज़िटरी में यह कमांड चलाएँ। सिर्फ़ एक तरीका चुनें।

```sh
cargo install --path . --locked
```

## शुरुआत

शुरुआती भाषा सरलीकृत चीनी है। चुनी हुई भाषा सहेजी जाती है और सभी सहायता पृष्ठों पर लागू होती है। कहीं भी खाता जोड़ें, फिर Git रिपॉज़िटरी में उसका क्रमांक चुनें। उदाहरण में खाता 1 है।

`↑↓ या अंक  Enter पुष्टि  ⌫ / Del सुधारें  Esc वापस`

प्लेटफ़ॉर्म चुनने के बाद उपलब्ध हो तो होस्टिंग चुनें। सिर्फ़ अपने सर्वर के लिए पता देना होगा। ब्राउज़र में लॉगिन के बाद कमिट के नाम और ईमेल की पुष्टि करें। ईमेल न मिले तो खुद भरें। Esc से अनुमति प्रक्रिया रद्द करें। समय सीमा पाँच मिनट है।

```sh
gits -s language hi
gits -h
gits -a
gits -l
gits 1
gits current
```

## कमांड

| कमांड | शॉर्टकट / दायरा | कार्य |
| --- | --- | --- |
| `gits add` | `gits -a` | क्रेडेंशियल जोड़ें |
| `gits list` | `gits -l` | खाते दिखाएँ |
| `gits list 1` | `gits -l 1` | Git खाते की जानकारी |
| `gits get` | `gits -g` | इस कंप्यूटर के Git खाते और सेटिंग |
| `gits update 2` | `gits -u 2` | खाता या क्रेडेंशियल बदलें |
| `gits del 2` | `gits -d 2` | खाता और प्रबंधित क्रेडेंशियल हटाएँ |
| `gits 1` | `git-switch 1` | इस रिपॉज़िटरी का खाता बदलें |
| `gits --global 1` | `gits -g 1` | वैश्विक डिफ़ॉल्ट |
| `gits 1 repo list` | `gits 1 -r / gits 1 -r -l` | अपनी और साझा रिपॉज़िटरी दिखाएँ |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | पिछली सूची के क्रमांक से क्लोन करें |
| `gits 1 clone URL` | `gits 1 -c URL` | क्लोन करके खाता जोड़ें |
| `gits 1 -r --ask-token` | — | सिर्फ़ इस सूची के लिए API टोकन पूछें, इसे सेव न करें |
| `gits current` | `gits -g current` | जुड़ा खाता |
| `gits reset` | `gits -g reset` | पिछली सेटिंग्स बहाल करें |
| `gits setting` | `gits -s` | सेटिंग्स |
| `gits --version` | `gits -v` | संस्करण दिखाएँ |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

`gits get` या `gits -g` उपयोगकर्ता के होम और अतिरिक्त फ़ोल्डरों में प्रोजेक्ट खोजता है। पहचान बिना दोहराव के `gits list` में जुड़ती हैं और नोट सुरक्षित रहते हैं। छिपे फ़ोल्डर, कैश और डिपेंडेंसी छोड़ दी जाती हैं। पासवर्ड, टोकन या कुंजी आयात नहीं होते। `gits -u ID` से अधूरे खाते पूरे करें। `gits -g 3` ग्लोबल खाता सेट करता है।

`gits -l` में खाता चुनें या सीधे `gits -l 1` चलाएँ। सूची में नाम, पथ और स्थानीय या ग्लोबल खाते का स्रोत दिखता है। खोज केवल `~/WorkSpace`, मौजूदा रिपॉज़िटरी और पहले चुने गए प्रोजेक्ट पढ़ती है। `GIT_SWITCH_SCAN_ROOTS` से और फ़ोल्डर जोड़ें।

क्रमांक इस खाते की पिछली सफल सूची के हैं। सूची दोबारा लाने पर ये बदल सकते हैं। अपनी, साझा और संगठन की सभी सुलभ रिपॉज़िटरी, निजी रिपॉज़िटरी समेत, दिखती हैं। SSH प्रोफ़ाइल को सूची के लिए अलग API टोकन चाहिए। अस्थायी टोकन सहेजा नहीं जाता।

```sh
gits 1 -r
gits 1 -r -c 2
gits 1 -c https://github.com/FischelChern/git-switch.git git-switch-dev
```

## प्रमाणीकरण और दायरा

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

`1` खाते का पासवर्ड / टोकन · `2` ब्राउज़र से साइन इन · `3` SSH निजी कुंजी · `4` मौजूदा Git क्रेडेंशियल

GitHub, GitLab, Bitbucket और Azure DevOps में ब्राउज़र से साइन इन करने के लिए [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) इस्तेमाल होता है। निजी सर्वर पर OAuth सेट करना पड़ सकता है। पासवर्ड और टोकन के लिए GCM और सिस्टम का क्रेडेंशियल स्टोर चाहिए। Linux पर Secret Service चाहिए। SSH मौजूदा निजी कुंजी का पथ लेता है। पुराने क्रेडेंशियल के लिए Git का सहायक इस्तेमाल होता है।

अपने सर्वर के लिए पहले URL दें, जैसे `https://git.example.org:8443/git`। अलग SSH पोर्ट के लिए `ssh://git.example.org:2222` दें। बाकी सेवाओं में ब्राउज़र लॉगिन के लिए सर्वर का समर्थन और [GCM OAuth](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md) कॉन्फ़िगरेशन आवश्यक है।

स्थानीय सेटिंग्स को वैश्विक सेटिंग्स पर प्राथमिकता मिलती है। एक रिपॉज़िटरी के worktree सेटिंग्स साझा करते हैं। पुष्टि से पहले URL जाँचें। HTTP क्रेडेंशियल बिना एन्क्रिप्शन भेजता है। HTTPS चुनें। खाता बदलने के बाद संबंधित रिपॉज़िटरी में उसे फिर चुनें।

## सेटिंग्स और हटाना

`gits -s` · ↑↓ या अंक  Enter पुष्टि  ⌫ / Del सुधारें  Esc वापस

```sh
gits -s
gits -s update
gits -s uninstall
```

मेनू [GitHub Releases](https://github.com/FischelChern/git-switch/releases) पर स्थिर संस्करण खोजता है और पैकेज का SHA-256, नाम और संस्करण जाँचता है। कोई रिलीज़ न हो तो स्रोत से अपडेट करें। ऐप हटाते समय खाते रखें या स्थानीय प्रोफ़ाइल और प्रबंधित क्रेडेंशियल मिटाएँ। बाहरी क्रेडेंशियल, SSH कुंजियाँ और Git सेटिंग्स बनी रहती हैं। हर जुड़ी रिपॉज़िटरी में `gits reset` चलाएँ। वैश्विक डिफ़ॉल्ट चुना था तो एक बार `gits -g reset` भी चलाएँ। केवल npm इंस्टॉलेशन हटाने के लिए चलाएँ

```sh
npm uninstall -g @fischelchern/git-switch
```

## विकास

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
npm test
npm pack --ignore-scripts
```

[Apache-2.0](LICENSE)
