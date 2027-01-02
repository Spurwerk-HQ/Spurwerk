// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user reads about earlier versions.

use std::time::Duration;
use std::time::SystemTime;

use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;

use crate::project_desk::KeptVersion;

const MINUTES_PER_HOUR: usize = 60;
const MINUTES_PER_DAY: usize = 24 * MINUTES_PER_HOUR;
/// From this many hours on, the age is given in days.
const LONGEST_IN_HOURS: usize = 48;

/// The name of the Project of `version`.
pub(crate) fn name(version: &KeptVersion, translator: &Translator) -> String {
    version.name.clone().unwrap_or_else(|| {
        let untitled = MessageId::new("project-untitled");
        translator.text(untitled).into_owned()
    })
}

/// How long ago `version` was kept, seen from `now`.
pub(crate) fn age(version: &KeptVersion, now: SystemTime, translator: &Translator) -> String {
    let age = now.duration_since(version.time).unwrap_or(Duration::ZERO);
    let minutes = age.as_secs() / Duration::from_mins(1).as_secs();
    let minutes = usize::try_from(minutes).unwrap_or(usize::MAX);
    let (unit, count) = if minutes == 0 {
        ("now", minutes)
    } else if minutes < MINUTES_PER_HOUR {
        ("minutes", minutes)
    } else if minutes < LONGEST_IN_HOURS * MINUTES_PER_HOUR {
        ("hours", minutes / MINUTES_PER_HOUR)
    } else {
        ("days", minutes / MINUTES_PER_DAY)
    };
    let arguments = Arguments::new()
        .text("unit", unit)
        .number("count", Number::whole(count));
    translator.text_with(MessageId::new("version-age"), &arguments)
}

#[cfg(test)]
mod tests {
    use spwk_l10n::api::Languages;

    use super::*;
    use crate::project_desk::VersionKey;

    #[test]
    fn an_age_is_given_in_the_unit_that_fits() {
        let languages = Languages::bundled().unwrap();
        let translator = Translator::new(&languages, "en-GB").unwrap();
        let version = KeptVersion {
            key: VersionKey {
                project: 1,
                number: 1,
            },
            name: None,
            time: SystemTime::UNIX_EPOCH + Duration::from_hours(1),
            is_unsaved: false,
        };
        for (minutes, text) in [
            (0, "less than a minute ago"),
            (1, "1 minute ago"),
            (59, "59 minutes ago"),
            (60, "1 hour ago"),
            (47 * 60 + 59, "47 hours ago"),
            (48 * 60, "2 days ago"),
        ] {
            let now = version.time + Duration::from_mins(minutes);
            assert_eq!(age(&version, now, &translator), text);
        }
        let before = SystemTime::UNIX_EPOCH;
        assert_eq!(age(&version, before, &translator), "less than a minute ago");
        assert_eq!(name(&version, &translator), "Untitled");
    }
}
