//! 회차 제목을 찾는다. 「제1화」·「12화 재회」·「작품 이름 12화」·「001」·「프롤로그」 같은 것.

#[derive(Clone, Debug, PartialEq)]
pub struct Chapter { pub at: usize, pub title: String, pub level: u8 }

#[derive(Clone, Debug, PartialEq)]
enum Form { Unit(char, String), Number, Word }
struct Cand { at: usize, row: usize, title: String, form: Form, num: u32, sure: bool }

const DECO: &[char] = &['[', ']', '【', '】', '〔', '〕', '<', '>', '《', '》', '〈', '〉', '「', '」', '『', '』', '#', '*', '=', '-', '–', '—', '―', '─', '━', '~', '◆', '◇', '■', '□', '●', '○', '★', '☆', '▶', '▷', '※', '·', '•', '|', '│', '┃', '_', ' ', '\t', '\u{3000}'];
const WORDS: &[&str] = &["프롤로그", "에필로그", "외전", "번외", "서장", "종장", "막간", "서문", "후기", "작가 후기", "작가후기", "작가의 말", "작가의말", "완결 후기", "prologue", "epilogue", "foreword", "preface", "interlude", "afterword"];

fn number(s: &str) -> Option<(u32, &str)> {
    let n = s.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=5).contains(&n) { Some((s[..n].parse().ok()?, &s[n..])) } else { None }
}
/// 「일」·「십이」·「三十一」. 「제」 뒤에서만 쓴다.
fn worded(s: &str) -> Option<(u32, &str)> {
    let (mut sum, mut one, mut end) = (0, 0, 0);
    for (i, c) in s.char_indices() {
        if let Some(d) = "일이삼사오육칠팔구".chars().position(|x| x == c).or_else(|| "一二三四五六七八九".chars().position(|x| x == c)) { one = d as u32 + 1 }
        else if let Some(k) = match c { '십' | '十' => Some(10), '백' | '百' => Some(100), _ => None } { sum += one.max(1) * k; one = 0 }
        else { break }
        end = i + c.len_utf8();
    }
    (end > 0).then_some((sum + one, &s[end..]))
}
/// 영어 「Chapter」 뒤의 「Four」·「Twenty-One」·「XIV」. 소문자로 바꾼 글을 받는다.
fn spelled(s: &str) -> Option<(u32, &str)> {
    const ONES: [&str; 19] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
    const TENS: [&str; 8] = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    let word = |s: &str| s.bytes().take_while(u8::is_ascii_lowercase).count();
    let (w, rest) = s.split_at(word(s));
    if let Some(i) = ONES.iter().position(|x| *x == w) { return Some((i as u32 + 1, rest)) }
    if let Some(i) = TENS.iter().position(|x| *x == w) {
        let n = (i as u32 + 2) * 10;
        if let Some(r) = rest.strip_prefix(['-', ' ']) { let k = word(r); if let Some(j) = ONES[..9].iter().position(|x| *x == &r[..k]) { return Some((n + j as u32 + 1, &r[k..])) } }
        return Some((n, rest));
    }
    // 로마 숫자. 만든 값을 다시 적어 같을 때만 받아, 「mix」 같은 낱말을 거른다.
    const ROMAN: [(u32, &str); 9] = [(100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")];
    (1..=399).find(|n| { let (mut n, mut o) = (*n, String::new()); for (k, c) in ROMAN { while n >= k { o += c; n -= k } } o == w }).map(|n| (n, rest))
}
fn unit(s: &str) -> Option<(char, &str)> {
    let s = s.trim_start();
    if let Some(r) = s.strip_prefix("회차") { return Some(('화', r)) }
    let c = s.chars().next()?;
    let k = match c { '화' | '話' => '화', '장' | '章' => '장', '회' | '回' => '회', '편' => '편', '권' | '卷' => '권', '부' => '부', '막' => '막', _ => return None };
    Some((k, &s[c.len_utf8()..]))
}
/// 수와 단위 뒤에 다른 말이 바로 붙지 않았는가. 「3장남았다」를 거른다.
fn free(s: &str) -> bool { s.chars().next().is_none_or(|c| !c.is_alphanumeric()) }
fn counted(s: &str) -> Option<(char, u32, bool, &str)> {
    let r = s.strip_prefix('제').or_else(|| s.strip_prefix('第')).map(str::trim_start);
    let (n, rest) = match r { Some(r) => number(r).or_else(|| worded(r))?, None => number(s)? };
    let (u, rest) = unit(rest)?;
    if !free(rest) { return None }
    // 「1권 : 제1장 재회」는 뒤의 것으로 센다.
    if matches!(u, '권' | '부' | '막') { if let Some(x) = counted(rest.trim_start_matches([' ', ':', '-', '.', ',', '·'])) { return Some(x) } }
    Some((u, n, r.is_some(), rest))
}
/// 문장으로 끝나는가. 회차 제목은 「~다.」로 끝나는 일이 드물다.
fn sentence(s: &str) -> bool {
    let mut c = s.chars().rev();
    match c.next() { Some(',') => true, Some('.') => c.next().is_some_and(|c| "다요까죠지네군나라오음함임".contains(c)), _ => false }
}

fn parse(line: &str) -> Option<(Form, u32, bool)> {
    let full = line.trim();
    if full.is_empty() || full.len() > 200 || full.chars().count() > 60 { return None }
    let t = full.trim_matches(DECO);
    if t.is_empty() || sentence(t) { return None }
    if let Some((u, n, sure, _)) = counted(t) { return Some((Form::Unit(u, String::new()), n, sure)) }
    let low = t.to_lowercase();
    for w in WORDS {
        if let Some(r) = low.strip_prefix(w) {
            // 「후기를 쓴다」는 거르고 「외전 3화」·「후기」는 받는다.
            if free(r) && t.chars().count() <= 40 { return Some((Form::Word, 0, true)) }
        }
    }
    for w in ["episode", "chapter", "ep", "part"] {
        if let Some((n, r)) = low.strip_prefix(w).and_then(|r| number(r.trim_start_matches(['.', ' ', '-', '#']))) { if free(r) { return Some((Form::Unit(if w == "part" { '부' } else { 'E' }, String::new()), n, w != "part")) } }
    }
    for (w, u) in [("chapter", 'E'), ("part", '부')] {
        if let Some((n, r)) = low.strip_prefix(w).and_then(|r| r.strip_prefix(' ')).and_then(|r| spelled(r.trim_start())) {
            // 「Chapter one of her life」는 거르고, 부호나 큰 글자로 시작하는 제목이 붙은 것만 받는다.
            let more = t.get(t.len().saturating_sub(r.len())..).unwrap_or("a").trim_start();
            if free(r) && !more.starts_with(|c: char| c.is_lowercase()) { return Some((Form::Unit(u, String::new()), n, u == 'E')) }
        }
    }
    if let Some((n, r)) = number(t) {
        let digits = t.len() - r.len();
        let dot = r.starts_with(['.', ')', ':']);
        let rest = r.trim_start_matches(['.', ')', ':']).trim_start();
        let ok = digits <= 4 && !rest.starts_with(|c: char| c.is_ascii_digit()) && (rest.is_empty() || dot || (digits >= 3 && t.starts_with('0') && r.starts_with(' ')));
        if ok { return Some((Form::Number, n, false)) }
    }
    // 「작품 이름 12화 재회」·「작품 이름 001」
    for (i, _) in t.match_indices(' ') {
        if t[..i].chars().count() > 30 { break }
        let r = t[i..].trim_start();
        if let Some((u, n, _, _)) = counted(r) { if !matches!(u, '권' | '부' | '막') { return Some((Form::Unit(u, t[..i].trim().into()), n, false)) } }
        if let Some((n, "")) = number(r) { if r.len() >= 3 { return Some((Form::Unit('N', t[..i].trim().into()), n, false)) } }
    }
    None
}

/// `rows` 는 (원래 글의 위치, 글). 빈 것은 건너뛴다.
pub fn detect<'a>(rows: impl Iterator<Item = (usize, &'a str)>) -> Vec<Chapter> {
    let mut v: Vec<Cand> = vec![];
    let mut row = 0;
    for (at, line) in rows {
        let t = line.trim();
        if t.is_empty() { continue }
        row += 1;
        if let Some((form, num, sure)) = parse(line) { v.push(Cand { at, row, title: t.trim_matches(['\u{3000}', '=', '-', '─', '━', '*', ' ', '\t']).into(), form, num, sure }) }
    }
    // 확실하지 않은 것은 가까이에 앞뒤 번호가 있을 때만 받는다.
    let near = |i: usize, far: usize| {
        let c = &v[i];
        let same = |o: &&Cand| o.form == c.form;
        let ok = |o: &Cand| o.num.abs_diff(c.num) == 1 && o.row.abs_diff(c.row) >= far;
        v[..i].iter().rev().filter(same).take(3).any(ok) || v[i + 1..].iter().filter(same).take(3).any(ok)
    };
    let mut keep: Vec<bool> = (0..v.len()).map(|i| match v[i].form {
        Form::Word => true,
        Form::Number => near(i, 8),
        _ => v[i].sure || v[i].row <= 5 || near(i, 1),
    }).collect();
    // 다른 회차 제목이 있으면 숫자만 있는 것은 본문의 절 번호로 본다.
    let count = |keep: &[bool], f: &dyn Fn(&Form) -> bool| v.iter().zip(keep).filter(|(c, k)| **k && f(&c.form)).count();
    let units = count(&keep, &|f| matches!(f, Form::Unit(..)));
    let numbers = count(&keep, &|f| *f == Form::Number);
    if numbers < 3 || units >= 3 { for (c, k) in v.iter().zip(&mut keep) { if c.form == Form::Number { *k = false } } }
    let mut v: Vec<Cand> = v.into_iter().zip(keep).filter(|x| x.1).map(|x| x.0).collect();
    // 글 앞에 적힌 차례. 본문 없이 제목만 붙어 있으면 뺀다.
    let mut i = 0;
    while i < v.len() {
        let mut j = i + 1;
        while j < v.len() && v[j].row == v[j - 1].row + 1 { j += 1 }
        // 차례의 마지막 제목 바로 뒤가 본문의 첫 제목인 일이 있어, 번호가 되돌아가는 곳에서 멈춘다.
        if let Some(k) = (i + 1..j).find(|&k| v[k].form == v[i].form && v[k].num <= v[i].num && v[i].form != Form::Word) { j = k }
        if j - i >= 4 && v.len() > j { v.drain(i..j); } else { i = j }
    }
    // 같은 제목을 두 번 적은 곳
    v.dedup_by(|b, a| b.row - a.row <= 2 && b.form == a.form && b.num == a.num && (b.title == a.title || a.title.starts_with(&b.title) || b.title.starts_with(&a.title)));
    let top = v.iter().any(|c| matches!(c.form, Form::Unit('권' | '부' | '막', _)));
    v.into_iter().map(|c| Chapter { level: (top && !matches!(c.form, Form::Unit('권' | '부' | '막', _) | Form::Word)) as u8, at: c.at, title: c.title }).collect()
}
/// 줄마다의 (위치, 글)
pub fn rows(raw: &str) -> impl Iterator<Item = (usize, &str)> { raw.split('\n').scan(0, |at, l| { let p = *at; *at += l.len() + 1; Some((p, l)) }) }
/// 제목으로 보이는가(앞뒤 번호는 보지 않는다)
pub fn is_head(line: &str) -> bool { parse(line).is_some_and(|p| p.2 || matches!(p.0, Form::Unit(..))) }
/// 뭉친 글 속에 묻힌 「제2화」. 그 길이를 준다.
pub fn buried(s: &str) -> Option<usize> { let (u, _, sure, rest) = counted(s)?; (sure && matches!(u, '화' | '장' | '회')).then(|| s.len() - rest.len()) }
