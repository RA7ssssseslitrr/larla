//! Saving the settings when the system says no to a part of them: the keys of the quick window can be of another
//! program, and some systems have no place for an icon beside the clock. The rest is saved all the same.

use app_shared::*;

use crate::transport::call;

/// A part of the settings that the system did not accept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The keys of the quick window belong to another program, or are not good for that.
    QuickKeys,
    AtLogin,
    Background,
}

impl Refusal {
    pub fn of(error: &ApiError) -> Option<Refusal> {
        use ErrorCode::*;
        // The part of the settings, with the group where it is or without it.
        let field = error.field.as_deref()?.rsplit('.').next()?;
        match (error.code, field) {
            (AlreadyExists | Invalid, "quick_window") => Some(Refusal::QuickKeys),
            (_, "open_at_login") => Some(Refusal::AtLogin),
            (_, "keep_in_background") => Some(Refusal::Background),
            _ => None,
        }
    }

    /// Takes the refused part out of what is wanted: it stays as it was or, if that is what does not work, off.
    fn take_out(self, wanted: &mut Settings, before: &Settings) {
        match self {
            Refusal::QuickKeys => {
                let old = &before.shortcuts.quick_window;
                wanted.shortcuts.quick_window.clone_from(old);
            }
            Refusal::AtLogin => {
                let (now, old) = (
                    &mut wanted.running.open_at_login,
                    before.running.open_at_login,
                );
                *now = old && !*now;
            }
            Refusal::Background => {
                let (now, old) = (
                    &mut wanted.running.keep_in_background,
                    before.running.keep_in_background,
                );
                *now = old && !*now;
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Refused {
    pub what: Refusal,
    /// The keys, when it is about them.
    pub keys: String,
    pub error: ApiError,
}

impl Refused {
    /// The sentence about some keys, with `{keys}`. The system only tells sometimes that they are of another program.
    pub fn why_not(&self) -> &'static str {
        match self.error.code {
            ErrorCode::AlreadyExists => "settings.keys_other_program",
            _ if is_of_every_program(&self.keys) => "settings.keys_of_every_program",
            _ => "settings.keys_no_good",
        }
    }
}

pub struct Saved {
    pub settings: Settings,
    pub refused: Vec<Refused>,
}

/// Saves the settings and, if the system refuses a part, everything else.
pub async fn save(mut wanted: Settings) -> ApiResult<Saved> {
    let mut refused: Vec<Refused> = Vec::new();
    let mut before = None;
    loop {
        let error = match call(SaveSettings {
            settings: wanted.clone(),
        })
        .await
        {
            Ok(settings) => return Ok(Saved { settings, refused }),
            Err(error) => error,
        };
        // What there was before can be refused too, so each part gets two chances and no more.
        let Some(what) = Refusal::of(&error)
            .filter(|what| refused.iter().filter(|r| r.what == *what).count() < 2)
        else {
            return Err(error);
        };
        refused.push(Refused {
            what,
            keys: wanted.shortcuts.quick_window.clone(),
            error,
        });
        if before.is_none() {
            before = Some(call(GetSettings {}).await?);
        }
        if let Some(before) = &before {
            what.take_out(&mut wanted, before);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_keys(keys: &str) -> Settings {
        let mut settings = Settings::default();
        settings.shortcuts.quick_window = keys.into();
        settings
    }

    #[test]
    fn it_is_known_which_part_was_refused() {
        let of = |code, field: &str| Refusal::of(&ApiError::new(code).field(field));
        use ErrorCode::*;
        for code in [AlreadyExists, Invalid] {
            let keys = Some(Refusal::QuickKeys);
            assert_eq!(of(code, "shortcuts.quick_window"), keys);
        }
        assert_eq!(
            of(Unsupported, "running.open_at_login"),
            Some(Refusal::AtLogin)
        );
        assert_eq!(
            of(Unsupported, "running.keep_in_background"),
            Some(Refusal::Background)
        );
        assert_eq!(of(DiskFailed, "offline"), None);
        assert_eq!(of(DiskFailed, "shortcuts.quick_window"), None);
        assert_eq!(Refusal::of(&DiskFailed.into()), None);
    }

    #[test]
    fn the_refused_part_stays_as_it_was_and_the_rest_does_not() {
        let before = with_keys("Ctrl+1");
        let mut wanted = with_keys("Ctrl+2");
        wanted.shortcuts.search = "Ctrl+9".into();
        Refusal::QuickKeys.take_out(&mut wanted, &before);
        assert_eq!(wanted.shortcuts.quick_window, "Ctrl+1");
        assert_eq!(wanted.shortcuts.search, "Ctrl+9");
    }

    #[test]
    fn what_the_system_cannot_do_is_not_left_on() {
        let on = |at_login, background| {
            let mut settings = Settings::default();
            settings.running.open_at_login = at_login;
            settings.running.keep_in_background = background;
            settings
        };
        let mut wanted = on(true, true);
        Refusal::AtLogin.take_out(&mut wanted, &on(false, true));
        Refusal::Background.take_out(&mut wanted, &on(false, true));
        assert_eq!(wanted.running, on(false, false).running);
        // It could not be turned off: it is still on.
        let mut wanted = on(false, false);
        Refusal::AtLogin.take_out(&mut wanted, &on(true, false));
        assert!(wanted.running.open_at_login);
    }
}
