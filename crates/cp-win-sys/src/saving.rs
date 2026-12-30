use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use cp_core::places::{Answer, Answering};
use windows::Win32::Foundation::{ERROR_CANCELLED, HWND};
use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR, FOS_OVERWRITEPROMPT, FileSaveDialog, IFileSaveDialog,
    SHFILEINFOW, SHGFI_TYPENAME, SHGFI_USEFILEATTRIBUTES, SHGetFileInfoW, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::{Error, PCWSTR, w};

use crate::frontmost::{is_alive, pull_forward};

pub fn ask_where(
    owner: isize,
    name: &str,
    title: &str,
    answered: impl FnOnce(Answer) + Send + 'static,
) {
    let (name, title) = (name.to_owned(), title.to_owned());
    let answering = Answering::new(answered);
    // a thread that never starts drops the closure, and the drop is what answers
    let _ = std::thread::Builder::new().spawn(move || {
        answering.answer(asked(owner, &name, &title).map_err(|why| why.to_string()));
    });
}

fn asked(owner: isize, name: &str, title: &str) -> windows::core::Result<Option<PathBuf>> {
    let _apartment = crate::com::Apartment::enter();
    let dialog = dressed(name, title)?;
    let owner = Some(HWND(owner as *mut std::ffi::c_void)).filter(|window| is_alive(*window));
    let stand_in = owner.is_none().then(StandIn::new).flatten();
    if let Some(ours) = owner.or(stand_in.as_ref().map(|one| one.0)) {
        pull_forward(ours);
    }
    match unsafe { dialog.Show(owner) } {
        Ok(()) => chosen_in(&dialog).map(Some),
        Err(why) => none_if_cancelled(why),
    }
}

fn dressed(name: &str, title: &str) -> windows::core::Result<IFileSaveDialog> {
    let dialog: IFileSaveDialog =
        unsafe { CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER) }?;
    let options = unsafe { dialog.GetOptions() }?;
    let options = options | FOS_FORCEFILESYSTEM | FOS_OVERWRITEPROMPT | FOS_NOCHANGEDIR;
    unsafe { dialog.SetOptions(options) }?;
    let title = wide(title);
    unsafe { dialog.SetTitle(PCWSTR(title.as_ptr())) }?;
    if let Some(extension) = Path::new(name).extension().and_then(|one| one.to_str()) {
        only_of(&dialog, extension)?;
    }
    let name = wide(name);
    unsafe { dialog.SetFileName(PCWSTR(name.as_ptr())) }?;
    Ok(dialog)
}

fn only_of(dialog: &IFileSaveDialog, extension: &str) -> windows::core::Result<()> {
    let pattern = format!("*.{extension}");
    let called = wide(&type_name(extension).unwrap_or_else(|| pattern.clone()));
    let pattern = wide(&pattern);
    let types = [COMDLG_FILTERSPEC {
        pszName: PCWSTR(called.as_ptr()),
        pszSpec: PCWSTR(pattern.as_ptr()),
    }];
    unsafe { dialog.SetFileTypes(&types) }?;
    let extension = wide(extension);
    unsafe { dialog.SetDefaultExtension(PCWSTR(extension.as_ptr())) }
}

fn type_name(extension: &str) -> Option<String> {
    let named = wide(&format!("a.{extension}"));
    let mut told = SHFILEINFOW::default();
    let found = unsafe {
        SHGetFileInfoW(
            PCWSTR(named.as_ptr()),
            FILE_ATTRIBUTE_NORMAL,
            Some(&mut told),
            u32::try_from(size_of::<SHFILEINFOW>()).ok()?,
            SHGFI_TYPENAME | SHGFI_USEFILEATTRIBUTES,
        )
    };
    let end = told.szTypeName.iter().position(|unit| *unit == 0)?;
    (found != 0 && end > 0).then(|| String::from_utf16_lossy(&told.szTypeName[..end]))
}

fn chosen_in(dialog: &IFileSaveDialog) -> windows::core::Result<PathBuf> {
    let item = unsafe { dialog.GetResult() }?;
    let said = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }?;
    let path = PathBuf::from(OsString::from_wide(unsafe { said.as_wide() }));
    unsafe { CoTaskMemFree(Some(said.0.cast())) };
    Ok(path)
}

fn none_if_cancelled(why: Error) -> windows::core::Result<Option<PathBuf>> {
    if why.code() == ERROR_CANCELLED.to_hresult() {
        Ok(None)
    } else {
        Err(why)
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

// with the panel hidden no window of ours could come forward, and the dialog would open behind
struct StandIn(HWND);

impl StandIn {
    fn new() -> Option<Self> {
        unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                None,
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )
        }
        .ok()
        .map(Self)
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

#[cfg(test)]
#[path = "saving_test.rs"]
mod tests;
