# 심플리더 (Simple Reader)

눈이 편한 윈도용 소설 뷰어입니다. txt 와 epub 을 엽니다. 광고도, 계정도 없고 원본 파일은 고치지 않습니다.

- 배색 열다섯 가지를 색 견본으로 보고 고릅니다. 바탕과 글자 색을 직접 정할 수도 있습니다.
- 글꼴, 크기, 줄 간격, 본문 폭, 여백, 들여쓰기를 바꾸면 바로 보입니다.
- 회차 제목을 스스로 찾아 목차를 만듭니다. 「제1화」, 「12화 재회」, 「001」, 「프롤로그」, 영어의 「Chapter Four」 같은 것을 알아봅니다.
- 줄이 흐트러진 글을 정리해서 보여 줍니다. 마음에 들면 새 파일로 저장합니다.
- 책마다 읽던 곳을 기억합니다. 파일을 다른 폴더로 옮겨도 이름과 크기가 같으면 찾아갑니다.
- 문서 편집기나 전자책 단말기처럼 보이는 스킨이 있습니다.
- 윈도 화면 언어가 한국어면 한국어로, 아니면 영어로 나옵니다. 「더 보기」에서 직접 고를 수도 있습니다.

## 받기

[가장 새 버전 받기](https://github.com/chokr0078/simple-reader/releases/latest)

**English** — Simple Reader is an easy-on-the-eyes novel reader for Windows. It opens txt and epub, offers fifteen color schemes plus your own, finds chapter headings by itself, tidies text with broken line breaks, and remembers your place in every book. It never changes your original files. No ads, no account. The program is in English unless Windows is in Korean.

## 쓰는 법

설치는 없습니다. 압축을 풀어 원하는 곳에 두고 `SimpleReader.exe` 를 실행한 뒤, 소설 파일을 창에 끌어다 놓으세요.

| 하는 일 | 방법 |
|---|---|
| 파일 열기 | Ctrl+O, 왼쪽 위의 열기 단추, 끌어다 놓기 |
| 다음 쪽 | 스페이스, →, PgDn, 글을 누르기 |
| 앞쪽 | Shift+스페이스, ←, PgUp, 글의 왼쪽을 누르기 |
| 조금씩 옮기기 | ↑ ↓, 마우스 휠 |
| 앞뒤 회차 | Ctrl+←, Ctrl+→ |
| 회차 목차 | T. 번호를 치고 Enter 를 누르면 그 회차로 갑니다 |
| 찾기 | Ctrl+F. Enter 는 다음 것, Shift+Enter 는 앞의 것 |
| 글자 크기 | Ctrl+휠, Ctrl 과 + − |
| 글 정리 켜고 끄기 | R |
| 정리한 글을 새 파일로 저장 | 글 정리를 켠 채 Ctrl+S |
| 화면 설정 | V |
| 전체 화면 | F11 |

탐색기에서 바로 열려면 「더 보기」의 「「연결 프로그램」에 심플리더 넣기」를 누르세요. 누르기 전에는 윈도 설정을 건드리지 않습니다.

## 열 수 있는 것과 없는 것

- txt 는 UTF-8, UTF-16, CP949(EUC-KR) 를 저절로 알아봅니다.
- epub 은 글만 보여 줍니다. 그림이 있는 곳에는 「[그림]」이라고 적습니다.
- 서점에서 잠근 전자책(DRM)은 열지 못합니다.
- pdf, hwp, docx 는 열지 못합니다.

## 저장하는 것

설정과 읽던 곳은 `%APPDATA%\SimpleReader\설정.txt` 에만 적습니다. 여기에는 최근에 읽은 책 300권까지의 파일 위치와 읽던 곳이 들어 있습니다. 「읽던 책」 목록에서 빼면 지워집니다. 읽는 글의 내용은 적지도, 보내지도 않습니다.

지우려면 프로그램 폴더와 `%APPDATA%\SimpleReader` 폴더를 지우면 됩니다.

## 정보와 새 버전

「더 보기」의 「심플리더 정보」에 버전과 라이선스가 나옵니다. 하루에 한 번 깃허브에 접속해 새 버전이 있는지 봅니다. 보내는 정보는 프로그램 이름뿐이고, 「정보」에서 끌 수 있습니다. 새 버전은 알리기만 하며, 「받아서 바꾸기」를 누를 때만 받습니다.

## 백신이 경고할 때

1.0.0 판의 파일을 여러 백신으로 검사하는 [VirusTotal](https://www.virustotal.com)에 올린 결과입니다(2027년 1월 1일 확인).

`SimpleReader.exe`는 백신 69곳 가운데 **65곳이 정상으로 판단했고, Bkav Pro, Microsoft, SecureAge, Trapmine 네 곳만 경고했습니다.**

**이런 경고는 잘못된 것(오탐)입니다.** 바이러스나 정보를 빼내는 기능은 없습니다.

- **Microsoft**의 경고 이름은 `Trojan:Win32/Wacatac.B!ml`, **Trapmine**의 경고 이름은 `Suspicious.low.ml.score`입니다. `ml`은 기계 학습(machine learning)을 뜻합니다. 파일의 특징만 보고 짐작한 결과라는 표시입니다.
- **SecureAge**는 `Malicious`라고만 적고 이유를 밝히지 않았습니다.
- **Bkav Pro**의 `W32.Malware.8ECF072F`는 바이러스의 이름 없이 번호만 붙인 것입니다.
- 윈도 11에 든 Microsoft Defender로 직접 검사했을 때는 걸리지 않았습니다. 그래도 컴퓨터에 따라 윈도가 받는 것을 막을 수 있습니다.
- 개인이 만든 새 프로그램이라 받은 사람이 적고, 만든 곳을 증명하는 유료 전자 서명이 없습니다. 짐작으로 검사하는 백신은 이런 파일을 의심하곤 합니다.
- 소스 코드를 모두 공개하니 무엇을 하는 프로그램인지 누구나 확인할 수 있습니다.
- 이 저장소의 [Releases](https://github.com/chokr0078/simple-reader/releases) 와 [연장통(= 툴박스)](https://tools.chokyoungrae.com/)에서 받은 파일에만 해당하는 말입니다. 다른 곳에서 받았다면 지우고 다시 받으세요. 백신은 끄지 마세요.

**Antivirus warnings** — Results for version 1.0.0 on [VirusTotal](https://www.virustotal.com), checked on January 1, 2027. `SimpleReader.exe`: **65 of 69 engines found nothing. Only Bkav Pro, Microsoft, SecureAge and Trapmine gave a warning.** **Such a warning is a false alarm.** The program contains no virus and nothing that steals your information. **Microsoft** reported `Trojan:Win32/Wacatac.B!ml` and **Trapmine** reported `Suspicious.low.ml.score`. The `ml` stands for machine learning. It means the result is a guess based on what the file looks like. **SecureAge** reported only `Malicious` and gave no reason. **Bkav Pro** reported `W32.Malware.8ECF072F`, which is a number and not the name of a known virus. Microsoft Defender in Windows 11 found nothing when I scanned the file with it. Even so, Windows may block the download on some computers. It is a new program by one person, so few people have downloaded it, and it has no paid digital signature to prove who made it. Engines that rely on guesses often suspect such files. All of the source code is public, so anyone can check what the program does. This applies only to files from this repository's Releases page or the Toolbox (= Yeonjangtong) site. Please keep your antivirus on.

## 만들기

Rust 와 윈도 SDK 가 있으면 `python -X utf8 tools/build.py` 로 빌드합니다. 글을 다루는 부분의 시험은 `cargo test`, 창 시험은 `python -X utf8 tests/window_check.py <부분> <빈 폴더>` 입니다.

## 라이선스

MIT. 만든 사람은 Cho Kyoung Rae 입니다. 함께 든 부품의 라이선스는 `THIRD-PARTY.txt` 에 있습니다.
