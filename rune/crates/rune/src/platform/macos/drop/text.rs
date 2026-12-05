//! What a drag carrying no files drops as text (`El::on_drop_text`): plain text, else a bare
//! URL (a link dragged from a browser's address bar or a page), else rich text's characters.

use objc2::rc::Allocated;

use super::*;

const URL: &str = "public.url";
const RTF: &str = "public.rtf";

/// The text types a window's content view registers for, so AppKit offers it a drag carrying
/// only a URL or only rich text too.
pub(super) const TYPES: [&str; 4] = [UTF8_TEXT, PLAIN_TEXT, URL, RTF];

pub(super) fn has_text_item(pb: &NSPasteboard) -> bool {
    let Some(list) = pb.pasteboardItems() else { return false };
    list.to_vec().into_iter().any(|item| item.types().iter().any(|t| TYPES.contains(&&*t.to_string())))
}

/// The text of every item that has some, a line each.
pub(super) fn text_from_pasteboard(pb: &NSPasteboard) -> Option<String> {
    let list = pb.pasteboardItems()?;
    let text: Vec<String> = list.to_vec().iter().filter_map(|item| item_text(item)).collect();
    (!text.is_empty()).then(|| text.join("\n"))
}

/// An item's plain text, else its URL, else its rich text's characters.
fn item_text(item: &NSPasteboardItem) -> Option<String> {
    let read = |kind: &str| item.stringForType(&NSString::from_str(kind)).map(|s| s.to_string()).filter(|s| !s.is_empty());
    read(UTF8_TEXT).or_else(|| read(PLAIN_TEXT)).or_else(|| read(URL)).or_else(|| rich_text(item))
}

fn rich_text(item: &NSPasteboardItem) -> Option<String> {
    let data = item.dataForType(&NSString::from_str(RTF))?;
    // SAFETY: `-[NSAttributedString initWithRTF:documentAttributes:]` on a fresh allocation,
    // with live RTF data and no attributes wanted; `-string` returns its characters.
    let text: Retained<NSString> = unsafe {
        let alloc: Allocated<AnyObject> = msg_send![class!(NSAttributedString), alloc];
        let rich: Option<Retained<AnyObject>> = msg_send![alloc, initWithRTF: &*data, documentAttributes: std::ptr::null_mut::<*mut AnyObject>()];
        msg_send![&*rich?, string]
    };
    Some(text.to_string()).filter(|s| !s.is_empty())
}
