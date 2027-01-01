//! 지어낸 글로 하는 시험
use simple_reader::{chapter, clean, epub, text};
use text::Kind;

fn ink(s: &str) -> String { s.chars().filter(|c| !c.is_whitespace()).collect() }
/// 글자를 하나도 잃거나 더하지 않았고, 모든 글자가 원래 위치를 바로 가리키는가
fn whole(raw: &str) -> Vec<text::Para> {
    let v = clean::clean(raw);
    assert_eq!(ink(&v.iter().map(|p| p.text.as_str()).collect::<String>()), ink(raw));
    let mut last = 0;
    for p in &v {
        for (i, c) in p.text.char_indices() {
            if c == ' ' { continue }
            let r = p.raw(i);
            assert_eq!(raw[r..].chars().next(), Some(c), "{:?} {i} {:?}", p.text, p.map);
            assert!(r >= last); last = r;
            assert_eq!(p.local(r), i, "{:?}", p.map);
        }
    }
    v
}
fn texts(v: &[text::Para]) -> Vec<&str> { v.iter().map(|p| p.text.as_str()).collect() }

const STORY: &[&str] = &[
    "비가 내리는 저녁이었다. 등대지기 노인은 낡은 우산을 접고 언덕 위의 작은 집으로 천천히 걸음을 옮겼다. 바다에서는 아직 바람이 불고 있었다.",
    "\"오늘은 배가 한 척도 들어오지 않았군요.\"",
    "문 앞에서 기다리던 소년이 말했다. 노인은 고개를 끄덕이고 젖은 외투를 벽에 걸었다. 난로 위의 주전자가 조용히 끓고 있었고, 창밖의 불빛은 안개 속에서 희미하게 흔들렸다.",
    "\"내일은 들어올 거다. 바람이 바뀌고 있으니까, 새벽이면 모두 항구로 돌아올 게다.\"",
    "소년은 대답하지 않았다. 다만 창가에 앉아 먼바다를 오래 바라보았다. 어딘가에서 종소리가 들리는 것 같았지만, 그것은 파도에 부딪힌 쇠줄이 우는 소리였다.",
    "밤이 깊어지자 등대의 불이 한 번 꺼졌다가 다시 켜졌다. 노인은 계단을 올라가 기름을 채우고 유리를 닦았으며, 소년은 그 곁에서 말없이 등불을 들어 주었다.",
];
fn w(s: &str) -> usize { s.chars().map(|c| if (c as u32) < 0x1100 { 1 } else { 2 }).sum() }
/// 글자 폭에서 자른다. `keep` 이면 잘린 곳의 빈칸을 남긴다.
fn hard(p: &str, max: usize, keep: bool) -> Vec<String> {
    let (mut v, mut l) = (vec![], String::new());
    for c in p.chars() {
        if w(&l) + w(&c.to_string()) > max { v.push(std::mem::take(&mut l)); }
        l.push(c);
    }
    v.push(l);
    if keep { v } else { v.iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect() }
}
fn soft(p: &str, max: usize) -> Vec<String> {
    let (mut v, mut l) = (vec![], String::new());
    for x in p.split(' ') { if !l.is_empty() && w(&l) + 1 + w(x) > max { v.push(std::mem::take(&mut l)) } if !l.is_empty() { l.push(' ') } l += x }
    v.push(l); v
}

#[test] fn joins_words_cut_at_a_width() {
    let story: Vec<&str> = STORY.iter().cycle().take(18).copied().collect();
    for blank in ["\n", "\n\n"] {
        let raw = story.iter().map(|p| soft(p, 60).join("\n")).collect::<Vec<_>>().join(blank);
        assert!(clean::messy(&raw));
        let v = whole(&raw);
        if blank == "\n\n" { assert_eq!(texts(&v), story); assert!(v.iter().skip(1).all(|p| p.gap == 1)); }
        else { let same = texts(&v).iter().filter(|t| story.contains(t)).count(); assert!(same * 10 >= v.len() * 8, "{:#?}", texts(&v)); }
    }
}
#[test] fn joins_letters_cut_at_a_width() {
    let story: Vec<&str> = STORY.iter().cycle().take(18).copied().collect();
    // 잘린 곳에 빈칸이 남은 글은 원래대로 돌아와야 한다.
    let raw = story.iter().map(|p| hard(p, 40, true).join("\n")).collect::<Vec<_>>().join("\n\n");
    assert_eq!(texts(&whole(&raw)), story);
    // 빈칸까지 없어진 글은 짐작이라 조금 틀릴 수 있다. 글자는 잃지 않는다.
    let raw = story.iter().map(|p| hard(p, 40, false).join("\n")).collect::<Vec<_>>().join("\n\n");
    let v = whole(&raw);
    assert_eq!(v.len(), story.len());
    let (mut good, mut all) = (0, 0);
    for (a, b) in v.iter().zip(&story) { let (a, b): (Vec<&str>, Vec<&str>) = (a.text.split(' ').collect(), b.split(' ').collect()); all += b.len(); good += b.iter().filter(|x| a.contains(x)).count() }
    println!("낱말 {good}/{all}");
    assert!(good * 100 >= all * 85, "{good}/{all}");
}
#[test] fn indented_paragraphs() {
    let story: Vec<&str> = STORY.iter().cycle().take(18).copied().collect();
    let raw = story.iter().map(|p| format!(" {}", soft(p, 60).join("\n"))).collect::<Vec<_>>().join("\n");
    assert_eq!(texts(&whole(&raw)), story);
}
#[test] fn healthy_text_is_left_alone() {
    let raw = STORY.join("\n\n") + "\n\n\n\n" + &STORY.join("\n\n");
    assert!(!clean::messy(&raw));
    let v = whole(&raw);
    assert_eq!(texts(&v), [STORY, STORY].concat());
    assert_eq!(v.iter().filter(|p| p.gap == 2).count(), 1); // 장면이 바뀌는 곳
    let raw = STORY.join("\n");
    assert_eq!(texts(&whole(&raw)), STORY);
}
#[test] fn poem_stays() {
    let poem = ["바람이 불면", "나는 창을 열고", "먼 산을", "바라보았네", "", "그대는 없고", "빈 들에는", "눈이 내리네"];
    let raw = poem.join("\n");
    assert_eq!(texts(&whole(&raw)), poem.iter().filter(|l| !l.is_empty()).copied().collect::<Vec<_>>());
}
#[test] fn status_window_stays() {
    let raw = "[상태창]\n이름: 홍길동\n직업: 등대지기\n힘: 12\n민첩: 9\n\n그는 창을 닫았다.\n<A> 등급이었다.";
    assert_eq!(whole(raw).len(), 7);
}
#[test] fn lump_is_split() {
    let raw = format!("{} 제2화 항구 {}", [STORY, STORY].concat().join(" "), [STORY, STORY].concat().join(" "));
    assert!(clean::messy(&raw));
    let v = whole(&raw);
    assert!(v.len() > 16);
    assert!(v.iter().any(|p| p.text == "\"오늘은 배가 한 척도 들어오지 않았군요.\""), "{:#?}", texts(&v));
    assert!(v.iter().any(|p| p.text == "제2화" && p.kind == Kind::Head));
}
#[test] fn partly_broken() {
    let good: Vec<String> = (0..60).flat_map(|_| STORY.iter().map(|s| s.to_string())).collect();
    let mid = STORY.iter().map(|p| soft(p, 60).join("\n")).collect::<Vec<_>>().join("\n\n");
    let raw = format!("{}\n\n{}\n\n{}", good.join("\n\n"), mid, good.join("\n\n"));
    let v = whole(&raw);
    let n = v.iter().filter(|p| STORY.contains(&p.text.as_str())).count();
    println!("{n}/{}", v.len());
    assert!(n + 6 >= 121 * 6);
}
#[test] fn web_marks() {
    let v = clean::clean("<p>안녕&nbsp;하세요.</p><P>&quot;네.&quot;</P>\u{200B}가<br>나 <b>다</b>   라\u{3000}마\n<상태창> &있음");
    assert_eq!(texts(&v), ["안녕 하세요.", "\"네.\"", "가", "나 다 라 마", "<상태창> &있음"]);
}
#[test] fn odd_input() {
    for s in ["", "\n", " ", "가", "\n\n\n", "<", "&", "<p>", "&#x;", "\"", "가\"나", "<br><br>"] { let v = clean::clean(s); assert!(!v.is_empty(), "{s:?}"); let _ = clean::messy(s); let _ = chapter::detect(chapter::rows(s)); assert!(!text::plain(s, &[]).is_empty()); }
}
fn heads(s: &str) -> Vec<String> { chapter::detect(chapter::rows(s)).into_iter().map(|c| c.title).collect() }
fn body(n: usize) -> String { "그는 문을 열고 밖으로 나갔다.\n".repeat(n) }
#[test] fn chapters() {
    for f in [&["1화", "2화", "3화"][..], &["제1화 만남", "제2화 항구", "제3화 밤"], &["1화. 만남", "2화. 항구"], &["001", "002", "003", "004"], &["1. 만남", "2. 항구", "3. 밤"], &["#001화. 만남", "#002화. 항구"], &["등대의 밤 12화", "등대의 밤 13화"], &["제일장 만남", "제이장 항구"],
        &["第一章 만남", "第二章 항구"], &["Chapter 1", "Chapter 2"], &["프롤로그", "1화", "2화", "에필로그", "작가 후기"], &["[12화] 만남", "[13화] 항구"], &["등대의 밤 001", "등대의 밤 002"], &["1회차 (1)", "1회차 (2)", "2회차 (1)"]] {
        let raw: String = f.iter().map(|h| format!("{h}\n\n{}\n", body(10))).collect();
        let want: Vec<String> = f.iter().map(|s| s.to_string()).collect();
        assert_eq!(heads(&raw), want);
    }
}
#[test] fn english_chapters() {
    let all = ["Foreword", "PART ONE", "Chapter 1. The Lighthouse", "Chapter Two", "CHAPTER III", "Chapter Four: The Bay", "Chapter V The Storm", "Chapter Twenty-One", "Chapter XLII — Home", "Epilogue"];
    let s: String = all.iter().map(|h| format!("{h}\n\nThe rain had been falling since noon, and the keeper waited.\n\n")).collect();
    assert_eq!(heads(&s), all);
    let s: String = ["Chapter one of her life was over", "Chapter mix", "Chapter iiii", "Part two of the plan failed", "Chapters IV"].iter().map(|h| format!("{h}\n\nThe keeper waited.\n\n")).collect();
    assert!(heads(&s).is_empty(), "{:?}", heads(&s));
}
#[test] fn not_chapters() {
    let raw = format!("1화 시작\n{b}12화 만에 돌아온 그가 웃었다.\n{b}3장 남았다.\n2회 연속이었다.\n007 가방을 들었다.\n2024. 3. 1.\n{b}1. 사과\n2. 배\n3. 감\n4. 귤\n{b}30장 남짓\n후기를 읽었다\n{b}2화 다음\n{b}", b = body(10));
    assert_eq!(heads(&raw), ["1화 시작", "2화 다음"]);
}
#[test] fn front_contents_are_dropped() {
    let list: String = (1..=9).map(|i| format!("제{i}화 이야기\n")).collect();
    let raw = format!("차례\n{list}\n{}", (1..=9).map(|i| format!("제{i}화 이야기\n{}", body(6))).collect::<String>());
    let v = chapter::detect(chapter::rows(&raw));
    assert_eq!(v.len(), 9);
    assert!(v[0].at > list.len());
}
#[test] fn levels() {
    let raw = format!("제1권 바다\n제1화 항구\n{b}제2화 밤\n{b}제2권 산\n제3화 고개\n{b}", b = body(5));
    assert_eq!(chapter::detect(chapter::rows(&raw)).iter().map(|c| c.level).collect::<Vec<_>>(), [0, 1, 1, 0, 1]);
}
#[test] fn encodings() {
    let s = "제1화 만남\r\n\r\n똠방각하 펲시콜라. 아침이 밝았다.\r\n".repeat(20);
    let want = s.replace("\r\n", "\n");
    let k = encoding_rs::EUC_KR.encode(&s).0.into_owned();
    let u16le: Vec<u8> = s.encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
    let u16be: Vec<u8> = s.encode_utf16().flat_map(|c| c.to_be_bytes()).collect();
    for b in [k.clone(), s.clone().into_bytes(), [b"\xEF\xBB\xBF", s.as_bytes()].concat(), u16le.clone(), u16be.clone(), [b"\xFF\xFE".to_vec(), u16le].concat(), [b"\xFE\xFF".to_vec(), u16be].concat()] { assert_eq!(text::decode(&b).0, want) }
    // 몇 글자가 깨져도 읽는다.
    let mut x = k.clone(); x.insert(200, 0xFF); assert_eq!(text::decode(&x).1, encoding_rs::EUC_KR);
    let mut x = s.clone().into_bytes(); x.insert(1, 0xFF); assert_eq!(text::decode(&x).1, encoding_rs::UTF_8);
    let v = clean::clean(&want);
    let out = text::save(&v, encoding_rs::EUC_KR);
    assert_eq!(ink(&text::decode(&out).0), ink(&want)); assert_eq!(text::decode(&out).1, encoding_rs::EUC_KR);
    assert!(text::save(&clean::clean("이모지 😀"), encoding_rs::EUC_KR).starts_with(b"\xEF\xBB\xBF"));
}
#[test] fn long_paragraph_is_cut_for_drawing() {
    let raw = STORY.join(" ").repeat(200);
    let v = text::plain(&raw, &[]);
    assert!(v.len() > 5 && v.iter().all(|p| p.text.len() < 13000));
    assert_eq!(v.iter().map(|p| p.text.as_str()).collect::<String>(), raw);
    for p in &v { assert!(raw[p.start()..].starts_with(&p.text)) }
    let i = text::find(&v, raw.len() / 2); assert!(v[i].start() <= raw.len() / 2);
}
#[test] fn epub_book() {
    use std::io::Write;
    let make = |lock: bool| {
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
        let o = zip::write::SimpleFileOptions::default();
        let mut f = |n: &str, s: &str| { z.start_file(n, o).unwrap(); z.write_all(s.as_bytes()).unwrap() };
        f("META-INF/container.xml", r#"<container><rootfiles><rootfile full-path="OEBPS/a.opf"/></rootfiles></container>"#);
        f("OEBPS/a.opf", r#"<package><manifest><item id="n" href="nav.xhtml" properties="nav"/><item id="a" href="t/1%20a.xhtml"/><item id="b" href="t/2.xhtml"/></manifest><spine><itemref idref="n"/><itemref idref="a"/><itemref idref="b"/></spine></package>"#);
        f("OEBPS/nav.xhtml", r#"<html><body><nav epub:type="toc"><ol><li><a href="t/1%20a.xhtml">첫 <b>이야기</b></a><ol><li><a href="t/1%20a.xhtml#m">가운데</a></li></ol></li><li><a href="t/2.xhtml">둘째</a></li></ol></nav><nav epub:type="landmarks"><ol><li><a href="t/2.xhtml">본문</a></li></ol></nav></body></html>"#);
        f("OEBPS/t/1 a.xhtml", "<html><head><title>x</title></head><body><h1>첫 이야기</h1><p>비가  내렸다.&#160;&hellip;</p>\n<p id=\"m\">그는 <ruby>漢<rt>한</rt></ruby> 글자를\n썼다.</p><img src=\"x.png\"/></body></html>");
        f("OEBPS/t/2.xhtml", "<html><body><h1>둘째</h1><p>끝.</p></body></html>");
        f("META-INF/encryption.xml", if lock { r#"<e><CipherReference URI="OEBPS/t/2.xhtml"/></e>"# } else { r#"<e><CipherReference URI="OEBPS/f.otf"/></e>"# });
        z.finish().unwrap().into_inner()
    };
    let b = epub::read(make(false)).unwrap();
    assert_eq!(b.toc.iter().map(|c| (c.title.as_str(), c.level)).collect::<Vec<_>>(), [("첫 이야기", 0), ("가운데", 1), ("둘째", 0)]);
    assert!(b.raw[b.toc[1].at..].starts_with("그는 漢 글자를 썼다."), "{:?}", b.raw);
    assert!(b.raw[b.toc[2].at..].starts_with("둘째"));
    assert!(b.raw.contains("[그림]") && !b.raw.contains('한') || b.raw.contains("한") == false);
    assert!(epub::read(make(true)).is_err_and(|e| e.contains("DRM")));
    assert!(epub::read(b"PK\x03\x04xx".to_vec()).is_err());
}
#[test] fn speed() {
    let raw = (1..=300).map(|i| format!("제{i}화 이야기\n\n{}\n\n", [STORY; 12].concat().iter().map(|p| soft(p, 60).join("\n")).collect::<Vec<_>>().join("\n\n"))).collect::<String>();
    let t = std::time::Instant::now(); let c = chapter::detect(chapter::rows(&raw)); let a = t.elapsed();
    let v = clean::clean(&raw); let b = t.elapsed();
    println!("{}만 자 회차 {:?} 정리 {:?} 문단 {}", raw.chars().count() / 10000, a, b - a, v.len());
    assert_eq!(c.len(), 300);
}
