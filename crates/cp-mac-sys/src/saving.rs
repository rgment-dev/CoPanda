use std::cell::Cell;
use std::path::{Path, PathBuf};

use block2::RcBlock;
use cp_core::places::{Answer, Answering};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{DefinedClass, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplication, NSModalPanelWindowLevel, NSModalResponse, NSModalResponseCancel,
    NSModalResponseOK, NSOpenSavePanelDelegate, NSSavePanel, NSWindowDidEndSheetNotification,
};
use objc2_foundation::{
    MainThreadMarker, NSArray, NSNotification, NSNotificationCenter, NSObject, NSObjectProtocol,
    NSString,
};
use objc2_uniform_type_identifiers::{UTTagClassFilenameExtension, UTType, UTTypeVolume};

struct Offered {
    kind: Option<Retained<UTType>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CopyPasteSaveNamer"]
    #[ivars = Offered]
    struct Namer;

    unsafe impl NSObjectProtocol for Namer {}

    unsafe impl NSOpenSavePanelDelegate for Namer {
        #[unsafe(method_id(panel:userEnteredFilename:confirmed:))]
        fn typed(
            &self,
            sender: &AnyObject,
            name: &NSString,
            _confirmed: bool,
        ) -> Option<Retained<NSString>> {
            if let Some(panel) = sender.downcast_ref::<NSSavePanel>() {
                aim(panel, self.ivars().kind.as_deref(), &name.to_string());
            }
            Some(name.into())
        }
    }

    impl Namer {
        #[unsafe(method(questionClosed:))]
        fn question_closed(&self, told: &NSNotification) {
            let panel = told.object();
            unsafe {
                let _: () = msg_send![
                    self,
                    performSelector: sel!(freeToRename:),
                    withObject: panel.as_deref(),
                    afterDelay: AFTER_THE_ANSWER
                ];
            }
        }

        #[unsafe(method(freeToRename:))]
        fn free_to_rename(&self, panel: Option<&NSSavePanel>) {
            if let Some(panel) = panel.filter(|panel| panel.isVisible()) {
                aim(panel, None, "");
            }
        }
    }
);

// the question about replacing a file closes just before the window does, if the answer is yes
const AFTER_THE_ANSWER: f64 = 0.3;

impl Namer {
    fn new(kind: Option<Retained<UTType>>, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Offered { kind });
        unsafe { msg_send![super(this), init] }
    }

    fn hears(&self, panel: &NSSavePanel) {
        unsafe { panel.setDelegate(Some(ProtocolObject::from_ref(self))) };
        let closed = unsafe { NSWindowDidEndSheetNotification };
        let center = NSNotificationCenter::defaultCenter();
        unsafe {
            center.addObserver_selector_name_object(
                self,
                sel!(questionClosed:),
                Some(closed),
                Some(panel),
            )
        };
    }
}

pub fn ask_where(name: &str, title: &str, answered: impl FnOnce(Answer) + 'static) {
    let Some(mtm) = MainThreadMarker::new() else {
        return answered(Err("the save window opens only from the main thread".into()));
    };
    let panel = dressed(name, title, mtm);
    let namer = Namer::new(kind_of(name), mtm);
    namer.hears(&panel);
    // NSApp.activate needs macOS 14, and we run from 13.3
    #[allow(deprecated)]
    NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
    let answered = Cell::new(Some(Answering::new(answered)));
    let asked = panel.clone();
    let told = RcBlock::new(move |response: NSModalResponse| {
        let _heard_until_now = &namer;
        if let Some(answering) = answered.take() {
            let chosen = asked.URL().and_then(|url| url.to_file_path());
            answering.answer(answer_of(response, chosen));
        }
    });
    panel.beginWithCompletionHandler(&told);
}

fn dressed(name: &str, title: &str, mtm: MainThreadMarker) -> Retained<NSSavePanel> {
    let panel = NSSavePanel::savePanel(mtm);
    let title = NSString::from_str(title);
    panel.setTitle(Some(&title));
    panel.setMessage(Some(&title));
    panel.setCanCreateDirectories(true);
    panel.setExtensionHidden(false);
    aim(&panel, kind_of(name).as_deref(), name);
    panel.setNameFieldStringValue(&NSString::from_str(name));
    panel.setLevel(NSModalPanelWindowLevel);
    panel.setHidesOnDeactivate(false);
    panel
}

// macOS adds an extension only while no other is allowed, and then it would add it to «nota.md» too
fn aim(panel: &NSSavePanel, kind: Option<&UTType>, name: &str) {
    let kind = kind.filter(|_| extension_of(name).is_none());
    panel.setAllowedContentTypes(&NSArray::from_slice(kind.as_slice()));
    panel.setAllowsOtherFileTypes(kind.is_none());
}

fn extension_of(name: &str) -> Option<&str> {
    let extension = Path::new(name).extension()?.to_str()?;
    let written = extension.bytes().all(|one| one.is_ascii_alphanumeric())
        && extension.bytes().any(|one| one.is_ascii_alphabetic());
    written.then_some(extension)
}

// no file is a volume, so the kind is made up for this extension: the known one for toml writes cfg
fn kind_of(name: &str) -> Option<Retained<UTType>> {
    let extension = NSString::from_str(extension_of(name)?);
    let (by_extension, volume) = unsafe { (UTTagClassFilenameExtension, UTTypeVolume) };
    UTType::typeWithTag_tagClass_conformingToType(&extension, by_extension, Some(volume))
}

fn answer_of(response: NSModalResponse, chosen: Option<PathBuf>) -> Answer {
    if response == NSModalResponseOK {
        chosen
            .map(Some)
            .ok_or_else(|| "the save window gave no path".into())
    } else if response == NSModalResponseCancel {
        Ok(None)
    } else {
        Err(format!("the save window could not open: {response}"))
    }
}

#[cfg(test)]
#[path = "saving_test.rs"]
mod tests;
