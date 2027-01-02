// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How the user reads grades.

use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::Grade;

/// The decimals of a grade in per cent.
const DECIMALS: usize = 1;
/// Grades below this, in per cent, read as level.
const LEVEL: f64 = 0.05;

/// A grade in words, such as "2.5 % up".
#[must_use]
pub fn grade_in_words(grade: Grade, translator: &Translator) -> String {
    text(MessageId::new("grade-in-words"), grade, translator)
}

/// A grade with its sign, such as "+2.5 %".
pub(crate) fn signed_grade(grade: Grade, translator: &Translator) -> String {
    text(MessageId::new("grade-signed"), grade, translator)
}

fn text(id: MessageId, grade: Grade, translator: &Translator) -> String {
    let percent = grade.percent();
    let way = if percent.abs() < LEVEL {
        "level"
    } else if percent > 0.0 {
        "up"
    } else {
        "down"
    };
    let amount = Number {
        value: percent.abs(),
        decimals: DECIMALS,
    };
    let values = Arguments::new().text("way", way).number("percent", amount);
    translator.text_with(id, &values)
}

#[cfg(test)]
mod tests {
    use spwk_l10n::api::Languages;
    use spwk_shared_kernel::api::Length;

    use super::*;

    #[test]
    fn a_grade_reads_with_its_direction() {
        let translator = Translator::new(&Languages::bundled().unwrap(), "de-DE").unwrap();
        let mm = Length::from_millimetres;
        for (rise, words, signed) in [
            (2.5, "2,5\u{a0}% steigend", "+2,5\u{a0}%"),
            (-2.5, "2,5\u{a0}% fallend", "\u{2212}2,5\u{a0}%"),
            (-0.04, "Eben", "0\u{a0}%"),
        ] {
            let grade = Grade::of(mm(rise), mm(100.0)).unwrap();
            assert_eq!(grade_in_words(grade, &translator), words);
            assert_eq!(signed_grade(grade, &translator), signed);
        }
    }
}
