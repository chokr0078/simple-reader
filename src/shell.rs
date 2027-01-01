//! 윈도의 열기·저장·색 고르기 창과, 「연결 프로그램」에 넣는 일

use crate::conf::wide;
use crate::{lang::t, tw};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Controls::Dialogs::*;
use windows::Win32::UI::Shell::{Common::COMDLG_FILTERSPEC, *};

fn path(i: &IShellItem) -> Option<String> { unsafe { let p = i.GetDisplayName(SIGDN_FILESYSPATH).ok()?; let s = p.to_string().ok(); CoTaskMemFree(Some(p.0 as _)); s } }
pub fn pick(owner: HWND) -> Option<String> {
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: tw!("소설 (txt, epub)", "Books (txt, epub)"), pszSpec: w!("*.txt;*.epub") }, COMDLG_FILTERSPEC { pszName: tw!("모든 파일", "All files"), pszSpec: w!("*.*") }]).ok()?;
        d.Show(Some(owner)).ok()?;
        path(&d.GetResult().ok()?)
    }
}
pub fn save_as(owner: HWND, near: &str, name: &str) -> Option<String> {
    unsafe {
        let d: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: tw!("글 (txt)", "Text (txt)"), pszSpec: w!("*.txt") }]).ok()?;
        let _ = d.SetDefaultExtension(w!("txt"));
        let _ = d.SetFileName(&HSTRING::from(name));
        if let Some(p) = std::path::Path::new(near).parent() { if let Ok(i) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(p.as_os_str()), None) { let _ = d.SetFolder(&i); } }
        d.Show(Some(owner)).ok()?;
        path(&d.GetResult().ok()?)
    }
}
/// 색 고르기. 0xRRGGBB 로 주고받는다.
pub fn color(owner: HWND, now: u32) -> Option<u32> {
    let swap = |c: u32| (c & 255) << 16 | c & 0xFF00 | c >> 16 & 255;
    let mut own = [COLORREF(0xFFFFFF); 16];
    for (o, t) in own.iter_mut().zip(crate::conf::THEMES.iter().flat_map(|t| [t.1, t.2])) { *o = COLORREF(swap(t)) }
    let mut c = CHOOSECOLORW { lStructSize: size_of::<CHOOSECOLORW>() as u32, hwndOwner: owner, rgbResult: COLORREF(swap(now)), lpCustColors: own.as_mut_ptr(), Flags: CC_FULLOPEN | CC_RGBINIT | CC_ANYCOLOR, ..Default::default() };
    unsafe { ChooseColorW(&mut c).as_bool().then(|| swap(c.rgbResult.0)) }
}
/// 이 사용자의 「연결 프로그램」 목록에 넣는다. 지금 쓰는 기본 프로그램은 바꾸지 않는다.
pub fn link() -> Result<()> {
    let exe = std::env::current_exe().map_err(|_| Error::from_thread())?.to_string_lossy().into_owned();
    let set = |key: &str, name: &str, v: &str| -> Result<()> { let (k, n, v) = (wide(&format!(r"Software\Classes\{key}")), wide(name), wide(v)); unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, PCWSTR(k.as_ptr()), PCWSTR(n.as_ptr()), REG_SZ.0, Some(v.as_ptr() as _), v.len() as u32 * 2).ok() } };
    let run = format!("\"{exe}\" \"%1\"");
    set("SimpleReader.Book", "", t("소설", "Book"))?;
    set(r"SimpleReader.Book\DefaultIcon", "", &format!("\"{exe}\",0"))?;
    set(r"SimpleReader.Book\shell\open\command", "", &run)?;
    set(r"Applications\SimpleReader.exe", "FriendlyAppName", t("심플리더", "Simple Reader"))?;
    set(r"Applications\SimpleReader.exe\shell\open\command", "", &run)?;
    for e in [".txt", ".epub"] { set(&format!(r"{e}\OpenWithProgids"), "SimpleReader.Book", "")?; set(r"Applications\SimpleReader.exe\SupportedTypes", e, "")? }
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) }
    Ok(())
}
