use std::cell::Cell;
use std::path::{Path, PathBuf};

use block2::RcBlock;
use cp_core::places::{Answer, Answering};
use objc2::rc::Retained;
use objc2_app_kit::{
    NSApplication, NSModalPanelWindowLevel, NSModalResponse, NSModalResponseCancel,
    NSModalResponseOK, NSSavePanel,
};
use objc2_foundation::{MainThreadMarker, NSArray, NSString};
use objc2_uniform_type_identifiers::UTType;

pub fn ask_where(name: &str, title: &str, answered: impl FnOnce(Answer) + 'static) {
    let Some(mtm) = MainThreadMarker::new() else {
        return answered(Err("the save window opens only from the main thread".into()));
    };
    let panel = dressed(name, title, mtm);
    // NSApp.activate needs macOS 14, and we run from 13.3
    #[allow(deprecated)]
    NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
    let answered = Cell::new(Some(Answering::new(answered)));
    let asked = panel.clone();
    let told = RcBlock::new(move |response: NSModalResponse| {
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
    if let Some(kind) = kind_of(name) {
        panel.setAllowedContentTypes(&NSArray::from_retained_slice(&[kind]));
        panel.setAllowsOtherFileTypes(true);
    }
    panel.setNameFieldStringValue(&NSString::from_str(name));
    panel.setLevel(NSModalPanelWindowLevel);
    panel.setHidesOnDeactivate(false);
    panel
}

fn kind_of(name: &str) -> Option<Retained<UTType>> {
    let extension = NSString::from_str(Path::new(name).extension()?.to_str()?);
    let kind = UTType::typeWithFilenameExtension(&extension)?;
    // a bare name gets the kind's own extension, and for toml that is cfg
    (kind.preferredFilenameExtension()? == extension).then_some(kind)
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
