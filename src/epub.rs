//! 전자책(EPUB)에서 글과 목차를 꺼낸다. 그림은 싣지 않고 그 자리에 「[그림]」이라고 적는다.

use crate::lang::t;
use crate::tf;
use crate::chapter::Chapter;
use crate::text::Book;
use std::collections::HashMap;
use std::io::{Cursor, Read};

type Zip = zip::ZipArchive<Cursor<Vec<u8>>>;
fn get(z: &mut Zip, name: &str) -> Option<String> {
    let real = z.file_names().find(|n| *n == name).or_else(|| z.file_names().find(|n| n.eq_ignore_ascii_case(name)))?.to_string();
    let mut b = vec![];
    z.by_name(&real).ok()?.take(64 << 20).read_to_end(&mut b).ok()?;
    Some(crate::text::decode(&b).0)
}
/// 「../글/1%20화.xhtml#a」 → (압축 속 경로, 그 안의 표시)
fn path(base: &str, href: &str) -> (String, String) {
    let (p, frag) = href.split_once('#').unwrap_or((href, ""));
    let mut b = vec![];
    let s = p.as_bytes();
    let mut i = 0;
    while i < s.len() {
        if s[i] == b'%' { if let Some(x) = p.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) { b.push(x); i += 3; continue } }
        b.push(s[i]); i += 1;
    }
    let p = String::from_utf8_lossy(&b).into_owned();
    let mut v: Vec<&str> = if p.starts_with('/') { vec![] } else { base.split('/').collect() };
    if !v.is_empty() { v.pop(); }
    for x in p.split('/') { match x { "" | "." => {} ".." => { v.pop(); } x => v.push(x) } }
    (v.join("/"), frag.into())
}

/// 꼬리표 하나 또는 그 사이의 글
enum Bit<'a> { Tag { name: &'a str, close: bool, alone: bool, attr: &'a str }, Text(&'a str) }
fn bits(s: &str) -> impl Iterator<Item = Bit<'_>> {
    let mut i = 0;
    std::iter::from_fn(move || loop {
        let r = s.get(i..).filter(|r| !r.is_empty())?;
        if !r.starts_with('<') { let n = r.find('<').unwrap_or(r.len()); i += n; return Some(Bit::Text(&r[..n])) }
        if r.starts_with("<!--") { i += r.find("-->").map_or(r.len(), |n| n + 3); continue }
        if let Some(c) = r.strip_prefix("<![CDATA[") { let n = c.find("]]>").unwrap_or(c.len()); i += 9 + (n + 3).min(c.len()); return Some(Bit::Text(&c[..n])) }
        let Some(n) = r.find('>') else { i = s.len(); continue };
        i += n + 1;
        let t = &r[1..n];
        if t.starts_with(['!', '?']) { continue }
        let (close, t) = match t.strip_prefix('/') { Some(t) => (true, t), None => (false, t) };
        let (alone, t) = match t.strip_suffix('/') { Some(t) => (true, t), None => (false, t) };
        let (name, attr) = t.split_once(|c: char| c.is_whitespace()).unwrap_or((t, ""));
        return Some(Bit::Tag { name: name.rsplit(':').next().unwrap_or(name), close, alone, attr });
    })
}
fn attr(s: &str, want: &str) -> Option<String> {
    let mut r = s;
    while let Some(e) = r.find('=') {
        let name = r[..e].trim().rsplit(|c: char| c.is_whitespace()).next().unwrap_or("");
        let v = r[e + 1..].trim_start();
        let q = v.chars().next().filter(|c| *c == '"' || *c == '\'')?;
        let end = v[1..].find(q)? + 1;
        if name.eq_ignore_ascii_case(want) { return Some(plain(&v[1..end])) }
        r = &v[end + 1..];
    }
    None
}
fn plain(s: &str) -> String {
    let mut o = String::new();
    let mut r = s;
    while let Some(i) = r.find('&') {
        o.push_str(&r[..i]);
        r = &r[i..];
        let end = r.bytes().take(12).position(|b| b == b';');
        let c = end.and_then(|e| match &r[1..e] {
            "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some('\''), "nbsp" => Some('\u{A0}'), "hellip" => Some('…'), "ldquo" => Some('“'), "rdquo" => Some('”'), "lsquo" => Some('‘'), "rsquo" => Some('’'), "mdash" => Some('—'), "ndash" => Some('–'), "middot" => Some('·'), "copy" => Some('©'),
            n => { let n = n.strip_prefix('#')?; char::from_u32(match n.strip_prefix(['x', 'X']) { Some(h) => u32::from_str_radix(h, 16).ok()?, None => n.parse().ok()? }) }
        });
        match (c, end) { (Some(c), Some(e)) => { o.push(c); r = &r[e + 1..] } _ => { o.push('&'); r = &r[1..] } }
    }
    o.push_str(r);
    o
}

struct Out { s: String, ids: HashMap<(String, String), usize>, heads: Vec<Chapter> }
fn body(file: &str, x: &str, o: &mut Out) {
    let (mut skip, mut gap, mut head) = (0, false, None::<usize>);
    let line = |o: &mut Out| if !o.s.is_empty() && !o.s.ends_with('\n') { o.s.push('\n') };
    for b in bits(x) {
        match b {
            Bit::Tag { name, close, alone, attr: a } => {
                let n = name.to_ascii_lowercase();
                if matches!(n.as_str(), "head" | "script" | "style" | "rt" | "rp") { if !alone { skip = if close { 0 } else { 1 } } continue }
                if skip > 0 { continue }
                let block = matches!(n.as_str(), "p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "li" | "blockquote" | "section" | "tr" | "table" | "ul" | "ol" | "hr" | "dt" | "dd" | "figure" | "body" | "pre" | "aside" | "header" | "footer");
                if block { line(o); gap = false }
                if n == "br" { o.s.push('\n'); gap = false }
                if !close { if let Some(id) = attr(a, "id") { o.ids.insert((file.into(), id), o.s.len()); } }
                if matches!(n.as_str(), "img" | "image") && !close { line(o); o.s.push_str(t("[그림]\n", "[figure]\n")) }
                if matches!(n.as_str(), "h1" | "h2" | "h3") {
                    if !close { o.s.push('\n'); head = Some(o.s.len()) }
                    else if let Some(h) = head.take() { let t = o.s[h..].replace('\n', " ").trim().to_string(); if !t.is_empty() { o.heads.push(Chapter { at: h, title: t, level: 0 }) } o.s.push('\n') }
                }
            }
            Bit::Text(t) if skip == 0 => for c in plain(t).chars() {
                if c.is_whitespace() && c != '\u{A0}' && c != '\u{3000}' { gap = true; continue }
                if gap && !o.s.is_empty() && !o.s.ends_with(['\n', ' ']) { o.s.push(' ') }
                gap = false;
                o.s.push(c);
            },
            _ => {}
        }
    }
    line(o);
}
/// 차례 파일에서 (제목, 가리키는 곳, 깊이)
fn contents(x: &str, ncx: bool) -> Vec<(String, String, u8)> {
    let (mut v, mut deep, mut on) = (Vec::<(String, String, u8)>::new(), 0u8, ncx);
    let (mut text, mut href, mut inside) = (String::new(), None::<String>, false);
    for b in bits(x) {
        match b {
            Bit::Tag { name: "navPoint", close, .. } if ncx => { if close { deep = deep.saturating_sub(1) } else { deep += 1; text.clear() } }
            Bit::Tag { name: "text", close, .. } if ncx => inside = !close,
            Bit::Tag { name: "content", attr: a, .. } if ncx && deep > 0 => if let Some(h) = attr(a, "src") { v.push((text.trim().into(), h, deep - 1)); text.clear() },
            // nav 이 여럿이면(쪽 목록·처음 읽을 곳) 차례만 읽는다.
            Bit::Tag { name: "nav", close, attr: a, .. } if !ncx => on = !close && (attr(a, "type").is_some_and(|t| t.contains("toc")) || attr(a, "epub:type").is_some_and(|t| t.contains("toc"))),
            Bit::Tag { name: "ol", close, .. } if on && !ncx => deep = if close { deep.saturating_sub(1) } else { deep + 1 },
            Bit::Tag { name: "a", close, attr: a, .. } if on && !ncx => if close { if let Some(h) = href.take() { v.push((text.trim().into(), h, deep.max(1) - 1)) } inside = false } else { href = attr(a, "href"); text.clear(); inside = true },
            Bit::Text(t) if inside => text.push_str(&plain(t)),
            _ => {}
        }
    }
    v.retain(|x| !x.0.is_empty());
    for x in &mut v { x.0 = x.0.split_whitespace().collect::<Vec<_>>().join(" ") }
    v
}

pub fn read(b: Vec<u8>) -> Result<Book, String> {
    let bad = |s: &str| tf!("전자책을 읽지 못했습니다.\n{s}", "Could not read the e-book.\n{s}");
    let mut z = zip::ZipArchive::new(Cursor::new(b)).map_err(|_| bad(t("압축이 깨졌습니다.", "The archive is damaged.")))?;
    let c = get(&mut z, "META-INF/container.xml").ok_or(t("압축 파일이지만 전자책(epub)이 아닙니다.", "This is an archive, but not an epub e-book."))?;
    let opf = bits(&c).find_map(|b| match b { Bit::Tag { name: "rootfile", attr: a, .. } => attr(a, "full-path"), _ => None }).ok_or_else(|| bad(t("책의 구성을 찾지 못했습니다.", "The structure of the book was not found.")))?;
    let x = get(&mut z, &opf).ok_or_else(|| bad(t("책의 구성을 찾지 못했습니다.", "The structure of the book was not found.")))?;
    let (mut items, mut spine, mut nav, mut ncx) = (HashMap::new(), vec![], None, None);
    for b in bits(&x) {
        match b {
            Bit::Tag { name: "item", close: false, attr: a, .. } => if let (Some(id), Some(h)) = (attr(a, "id"), attr(a, "href")) {
                let p = path(&opf, &h).0;
                if attr(a, "properties").is_some_and(|p| p.split(' ').any(|p| p == "nav")) { nav = Some(p.clone()) }
                if attr(a, "media-type").is_some_and(|m| m.contains("ncx")) { ncx = Some(p.clone()) }
                items.insert(id, p);
            },
            Bit::Tag { name: "itemref", close: false, attr: a, .. } => if let Some(p) = attr(a, "idref").and_then(|i| items.get(&i)) { if attr(a, "linear").as_deref() != Some("no") || Some(p) != nav.as_ref() { spine.push(p.clone()) } },
            _ => {}
        }
    }
    // 글이 잠긴 책(DRM). 글꼴만 섞어 둔 책도 이 파일이 있어, 잠긴 것이 본문인지 본다.
    if let Some(e) = get(&mut z, "META-INF/encryption.xml") {
        let locked = bits(&e).filter_map(|b| match b { Bit::Tag { name: "CipherReference", attr: a, .. } => attr(a, "URI"), _ => None }).any(|u| spine.contains(&path("", &u).0));
        if locked { return Err(t("서점에서 잠근 전자책(DRM)이라 열 수 없습니다.", "This e-book is locked by its store (DRM) and cannot be opened.").into()) }
    }
    let mut o = Out { s: String::new(), ids: HashMap::new(), heads: vec![] };
    for f in &spine {
        if Some(f) == nav.as_ref() { continue }
        let Some(x) = get(&mut z, f) else { continue };
        if !o.s.is_empty() { while !o.s.ends_with("\n\n\n") { o.s.push('\n') } }
        o.ids.insert((f.clone(), String::new()), o.s.len());
        body(f, &x, &mut o);
    }
    if o.s.trim().is_empty() { return Err(bad(t("책 안에 글이 없습니다.", "There is no text in this book."))) }
    let mut toc = vec![];
    for (p, is) in [(nav, false), (ncx, true)] {
        let Some(p) = p else { continue };
        let Some(x) = get(&mut z, &p) else { continue };
        for (title, h, level) in contents(&x, is) {
            let (f, id) = path(&p, &h);
            if let Some(&at) = o.ids.get(&(f.clone(), id)).or_else(|| o.ids.get(&(f, String::new()))) { toc.push(Chapter { at, title, level }) }
        }
        if !toc.is_empty() { break }
    }
    if toc.len() < 2 && o.heads.len() > toc.len() { toc = o.heads }
    toc.sort_by_key(|c| c.at);
    // 파일 첫머리의 빈 줄이 아니라 제목이 있는 곳을 가리키게 한다.
    for c in &mut toc { let r = &o.s[c.at.min(o.s.len())..]; c.at += r.len() - r.trim_start().len() }
    Ok(Book { raw: o.s, enc: encoding_rs::UTF_8, toc, epub: true })
}
