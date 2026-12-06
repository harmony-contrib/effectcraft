//! Compatibility with native Ability hosts that implement the original four picker requests.

use crate::{FileDialogCallback, FileDialogRequest, Hooks};

/// A picker provided by an embedding Ability. Empty paths mean the user cancelled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileDialog {
    Open { exts: Vec<String>, many: bool },
    OpenProject,
    Folder,
    Save { default: String, ext: String, project: bool },
}

impl FileDialog {
    pub fn save(default: &str) -> Self {
        FileDialogRequest::save(default).into()
    }
}

impl From<FileDialogRequest> for FileDialog {
    fn from(request: FileDialogRequest) -> Self {
        match request {
            FileDialogRequest::Open { exts, many } => Self::Open { exts, many },
            FileDialogRequest::OpenProject => Self::OpenProject,
            FileDialogRequest::Folder | FileDialogRequest::ScriptFolder { .. } => Self::Folder,
            FileDialogRequest::Save { default, ext, project } => Self::Save { default, ext, project },
            FileDialogRequest::Script { exts, any, many, .. } => Self::Open { exts: if any { Vec::new() } else { exts }, many },
            FileDialogRequest::ScriptSave { default, exts, any, .. } => {
                let ext = if any {
                    String::new()
                } else {
                    exts.into_iter()
                        .next()
                        .unwrap_or_else(|| std::path::Path::new(&default).extension().map(|ext| ext.to_string_lossy().into_owned()).unwrap_or_default())
                };
                Self::Save { default, ext, project: false }
            }
        }
    }
}

/// Completion callback for the original Ability file picker.
pub type DialogDone = Box<dyn FnOnce(Vec<String>) + Send>;

impl Hooks {
    pub(crate) fn async_dialog(&self) -> Option<impl Fn(FileDialogRequest, FileDialogCallback) + '_> {
        let detailed = self.file_dialog_async_with_options.as_deref();
        let basic = self.file_dialog_async.as_deref();
        (detailed.is_some() || basic.is_some()).then_some(move |request: FileDialogRequest, done: FileDialogCallback| {
            if let Some(pick) = detailed {
                pick(request, done);
            } else if let Some(pick) = basic {
                pick(request.into(), Box::new(move |paths| done(Ok(paths))));
            }
        })
    }
}
