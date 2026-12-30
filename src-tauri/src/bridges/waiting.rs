//! The one chat of a bridge that waits for the member's word. It is held until the member settles it, so
//! the name on the card never changes under their finger, and a press only ever settles the chat the
//! card showed.

use std::sync::Mutex;

/// Said when the card showed another chat than the one that waits now.
const CHANGED: &str = "Another chat is waiting now. Look at the name again before you approve.";

/// Holds a chat that wrote and is not approved. True when it is new here (it is then told to wait);
/// while another one waits, false and nothing changes.
pub fn hold<T>(pending: &Mutex<Option<T>>, chat: T, id: impl Fn(&T) -> String) -> bool {
    let mut pending = pending.lock().unwrap();
    match pending.as_ref() {
        Some(waiting) if id(waiting) != id(&chat) => false,
        held => {
            let new = held.is_none();
            *pending = Some(chat);
            new
        }
    }
}

/// Settles the chat waiting when it is the one the card `shown`; `keep` saves the choice. A choice that
/// could not be saved leaves the chat waiting.
pub fn settle<T>(pending: &Mutex<Option<T>>, shown: &str, id: impl Fn(&T) -> String, keep: impl FnOnce(&T) -> Result<(), String>) -> Result<(), String> {
    let mut pending = pending.lock().unwrap();
    let waiting = pending.as_ref().ok_or("There is no chat waiting to be approved.")?;
    if id(waiting) != shown {
        return Err(CHANGED.into());
    }
    keep(waiting)?;
    *pending = None;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    type Chat = (i64, &'static str);
    fn id(chat: &Chat) -> String {
        chat.0.to_string()
    }

    #[test]
    fn a_stranger_who_writes_later_does_not_take_the_place_of_the_one_shown() {
        let pending = Mutex::new(None);
        assert!(hold(&pending, (7, "Rin"), id), "told to wait");
        assert!(!hold(&pending, (7, "Rin A."), id), "once");
        assert!(!hold(&pending, (99, "Rin"), id));
        assert_eq!(*pending.lock().unwrap(), Some((7, "Rin A.")), "their newer name, still their chat");
        let kept = Mutex::new(None);
        settle(&pending, "7", id, |c| { *kept.lock().unwrap() = Some(c.0); Ok(()) }).unwrap();
        assert_eq!(*kept.lock().unwrap(), Some(7));
        assert_eq!(*pending.lock().unwrap(), None);
    }

    #[test]
    fn a_press_settles_only_the_chat_the_card_showed() {
        let pending = Mutex::new(Some((99, "Rin")));
        let never = |_: &Chat| -> Result<(), String> { panic!("nothing is approved") };
        assert_eq!(settle(&pending, "7", id, never), Err(CHANGED.to_string()));
        assert_eq!(settle(&pending, "", id, never), Err(CHANGED.to_string()));
        assert!(pending.lock().unwrap().is_some(), "it still waits");
        assert_eq!(settle(&pending, "99", id, |_| Err("The choice could not be saved.".into())), Err("The choice could not be saved.".to_string()));
        assert!(pending.lock().unwrap().is_some(), "not saved: it still waits");
        let none: Mutex<Option<Chat>> = Mutex::new(None);
        assert!(settle(&none, "7", id, never).unwrap_err().contains("no chat waiting"));
    }
}
