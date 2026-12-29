// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Runs axe-core in a browser over the built guide (ADR-0019 rule 7).

use std::path::Path;
use std::process::Command;

use serde::Deserialize;

use crate::guide::GuideError;

/// The element in which a checked page leaves the result.
const RESULT_START: &str = "<pre id=\"axe-result\">";
const RESULT_END: &str = "</pre>";
/// Checks against WCAG 2.2 AA and the good practice that axe-core knows, then writes the result.
const RUN: &str = "<script>window.addEventListener('load', () => {\
    const menu = document.querySelector('.appearance');\
    if (menu) { menu.open = true; }\
    axe.run({runOnly: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', \
    'wcag22aa', 'best-practice']}).then(({passes, violations}) => {\
    const result = document.createElement('pre');\
    result.id = 'axe-result';\
    result.textContent = JSON.stringify({passes: passes.length, \
    forced_colours: matchMedia('(forced-colors: active)').matches, violations: \
    violations.map(({id, help, nodes}) => ({id, help, reason: nodes.slice(0, 1).flatMap(\
    ({any, all, none}) => [...any, ...all, ...none].map(({message}) => message)).join('; '), \
    places: nodes.map(({target}) => target.join(' '))}))});\
    document.body.append(result);});});</script>";
/// How much time of its own clock the browser gives a page, in milliseconds.
const TIME_BUDGET: u32 = 20_000;

/// A look in which a page is checked.
#[derive(Clone, Copy, Debug)]
struct Look {
    name: &'static str,
    /// The option of the browser that switches it on.
    option: Option<&'static str>,
    has_forced_colours: bool,
}

const LOOKS: [Look; 2] = [
    Look {
        name: "own colours",
        option: None,
        has_forced_colours: false,
    },
    Look {
        name: "forced colours",
        option: Some("--force-high-contrast"),
        has_forced_colours: true,
    },
];

/// What axe-core says about a page.
#[derive(Debug, PartialEq, Eq, Deserialize)]
struct Report {
    /// How many rules the page meets.
    passes: usize,
    /// Whether the browser replaced the colours of the page.
    forced_colours: bool,
    violations: Vec<Violation>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
struct Violation {
    id: String,
    help: String,
    /// What is wrong at the first place.
    reason: String,
    places: Vec<String>,
}

/// The page with axe-core, whose file lies at `script`, at its end.
pub(crate) fn prepared(page: &str, script: &str) -> String {
    let addition = format!("<script src=\"{script}\"></script>{RUN}</body>");
    page.replace("</body>", &addition)
}

/// Opens the prepared page at `path` in `browser`, a Chromium with its profile in `profile`, and
/// names what axe-core finds in each look.
pub(crate) fn problems(
    browser: &str,
    profile: &Path,
    path: &Path,
    name: &str,
) -> Result<Vec<String>, GuideError> {
    let mut problems = Vec::new();
    for look in LOOKS {
        let output = Command::new(browser)
            .args(["--headless=new", "--dump-dom", "--no-first-run"])
            .arg(format!("--virtual-time-budget={TIME_BUDGET}"))
            .arg(format!("--user-data-dir={}", profile.display()))
            .args(look.option)
            .arg(path)
            .output()
            .map_err(GuideError::Browser)?;
        let page = String::from_utf8_lossy(&output.stdout);
        match report(&page, look) {
            Some(report) => problems.extend(sentences(&report, name, look)),
            None => problems.push(format!("{name}, {}: axe-core gave no result", look.name)),
        }
    }
    Ok(problems)
}

/// The result in a page. A page that meets no rule or has another look was not really checked.
fn report(page: &str, look: Look) -> Option<Report> {
    let (_, rest) = page.split_once(RESULT_START)?;
    let (result, _) = rest.split_once(RESULT_END)?;
    let json = result
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", "\u{a0}")
        .replace("&amp;", "&");
    let report: Report = serde_json::from_str(&json).ok()?;
    let is_checked = report.passes > 0 && report.forced_colours == look.has_forced_colours;
    is_checked.then_some(report)
}

fn sentences(report: &Report, name: &str, look: Look) -> Vec<String> {
    let look = look.name;
    let violations = report.violations.iter();
    violations
        .map(
            |Violation {
                 id,
                 help,
                 reason,
                 places,
             }| {
                let places = places.join(", ");
                format!("{name}, {look}: {help} ({id}; {reason}) at {places}")
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_checker_is_the_last_thing_in_a_page() {
        let page = prepared("<body><p>x</p></body></html>", "../axe.js");
        assert!(
            page.starts_with("<body><p>x</p><script src=\"../axe.js\"></script><script>window")
        );
        assert!(page.contains("addEventListener('load'"));
        assert!(page.contains("menu.open = true"));
        assert!(page.contains("axe.run"));
        assert!(page.ends_with("</script></body></html>"));
    }

    #[test]
    fn a_result_names_every_place() {
        let page = "<p>x</p><pre id=\"axe-result\">{\"passes\":3,\
            \"forced_colours\":false,\"violations\":[{\"id\":\"list\",\
            \"help\":\"A &amp;lt;li&amp;gt; needs a list\",\"reason\":\"it has none\",\"places\":[\"ul &gt; p\",\"ol\"]}]}</pre>";
        let found = sentences(&report(page, LOOKS[0]).unwrap(), "de/a.html", LOOKS[0]);
        let expected =
            "de/a.html, own colours: A &lt;li&gt; needs a list (list; it has none) at ul > p, ol";
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_page_without_a_real_result_does_not_pass() {
        let [own, forced] = LOOKS;
        assert_eq!(report("<p>x</p>", own), None);
        for (passes, look, is_checked) in [(0, own, false), (1, own, true), (1, forced, false)] {
            let page = format!(
                "<pre id=\"axe-result\">{{\"passes\":{passes},\"forced_colours\":false,\
                 \"violations\":[]}}</pre>"
            );
            assert_eq!(
                report(&page, look).is_some(),
                is_checked,
                "{passes} {look:?}"
            );
        }
    }
}
