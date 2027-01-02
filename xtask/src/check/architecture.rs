// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules of the crate structure (04 §3.1, 07 §2.2).

use crate::workspace::Crate;
use crate::workspace::Kind;
use crate::workspace::Role;
use crate::workspace::Use;

/// Checks the dependencies between `crates` and describes every violation.
pub(crate) fn check(crates: &[Crate]) -> Vec<String> {
    let mut findings = Vec::new();
    for user in crates {
        let role = match &user.role {
            Ok(role) => role,
            Err(problem) => {
                findings.push(format!("{}: {problem}", user.name));
                continue;
            }
        };
        for dependency in &user.dependencies {
            let used = crates.iter().find(|used| used.name == dependency.name);
            let Some(Ok(used_role)) = used.map(|used| &used.role) else {
                continue;
            };
            let problems = problems(role, used_role, dependency.usage);
            findings.extend(problems.into_iter().map(|problem| {
                format!(
                    "{} must not depend on {}: {problem}",
                    user.name, dependency.name
                )
            }));
        }
    }
    findings.extend(cycles(crates));
    findings
}

/// What is wrong with a crate of the role `dependent` that depends on one of the role `used`.
fn problems(dependent: &Role, used: &Role, usage: Use) -> Vec<&'static str> {
    let mut problems = Vec::new();
    let is_test_support = usage == Use::Tests && used.is(Kind::Support);
    if used.layer > dependent.layer && !is_test_support {
        problems.push("it is in a higher layer");
    }
    let composes = dependent.is(Kind::App) || dependent.is(Kind::Support);
    if (used.is_implementation() || used.is(Kind::ExtensionHost)) && !composes {
        problems.push("only `app` and support crates name an implementation of a port");
    }
    if dependent.is(Kind::Protocol) && !is_test_support {
        problems.push("a protocol crate stands apart from the workspace");
    }
    let speaks_protocols = dependent.is(Kind::Backend)
        || dependent.is(Kind::Connection)
        || dependent.is(Kind::Support);
    if used.is(Kind::Protocol) && !speaks_protocols {
        problems.push("only backends, connections and support crates speak a protocol");
    }
    problems
}

/// Every cycle of dependencies outside tests, each found once.
fn cycles(crates: &[Crate]) -> Vec<String> {
    let mut search = CycleSearch {
        crates,
        path: Vec::new(),
        done: Vec::new(),
        found: Vec::new(),
    };
    for start in crates {
        search.visit(start);
    }
    search.found
}

/// A depth-first search along the dependencies.
struct CycleSearch<'crates> {
    crates: &'crates [Crate],
    /// The crates between the start and the one being visited.
    path: Vec<&'crates str>,
    done: Vec<&'crates str>,
    found: Vec<String>,
}

impl<'crates> CycleSearch<'crates> {
    fn visit(&mut self, visited: &'crates Crate) {
        let name = visited.name.as_str();
        if self.done.contains(&name) {
            return;
        }
        if let Some(start) = self.path.iter().position(|on_path| *on_path == name) {
            let cycle: Vec<&str> = self.path.iter().skip(start).copied().collect();
            let cycle = cycle.join(" -> ");
            self.found.push(format!(
                "the crates depend on each other: {cycle} -> {name}"
            ));
            return;
        }
        self.path.push(name);
        for dependency in &visited.dependencies {
            let used = self.crates.iter().find(|used| used.name == dependency.name);
            if let Some(used) = used
                && dependency.usage == Use::Build
            {
                self.visit(used);
            }
        }
        self.path.pop();
        self.done.push(name);
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::workspace::Dependency;

    use super::*;

    fn krate(name: &str, layer: u8, kind: Kind, dependencies: &[&str]) -> Crate {
        Crate {
            name: name.to_owned(),
            manifest: PathBuf::new(),
            role: Ok(Role {
                layer,
                kinds: vec![kind],
            }),
            dependencies: dependencies
                .iter()
                .map(|name| Dependency {
                    name: (*name).to_owned(),
                    usage: Use::Build,
                })
                .collect(),
        }
    }

    fn in_tests(mut user: Crate) -> Crate {
        for dependency in &mut user.dependencies {
            dependency.usage = Use::Tests;
        }
        user
    }

    fn findings(crates: &[Crate]) -> usize {
        check(crates).len()
    }

    #[test]
    fn accepts_dependencies_to_the_same_or_a_lower_layer() {
        let crates = [
            krate("kernel", 0, Kind::Kernel, &[]),
            krate("geometry", 1, Kind::Domain, &["kernel"]),
            krate("track", 1, Kind::Domain, &["geometry", "kernel"]),
            krate("app", 4, Kind::App, &["track"]),
        ];
        assert_eq!(check(&crates), Vec::<String>::new());
    }

    #[test]
    fn refuses_a_dependency_to_a_higher_layer() {
        let crates = [
            krate("theme", 3, Kind::Adapter, &[]),
            krate("track", 1, Kind::Domain, &["theme"]),
        ];
        assert_eq!(findings(&crates), 1);
        assert_eq!(findings(&crates.map(in_tests)), 1);
    }

    #[test]
    fn lets_tests_of_any_layer_use_a_support_crate() {
        let testkit = krate("testkit", 4, Kind::Support, &[]);
        let track = krate("track", 1, Kind::Domain, &["testkit"]);
        assert_eq!(findings(&[testkit.clone(), in_tests(track.clone())]), 0);
        assert_eq!(findings(&[testkit, track]), 1);
    }

    #[test]
    fn refuses_a_cycle_once() {
        let crates = [
            krate("a", 1, Kind::Domain, &["b"]),
            krate("b", 1, Kind::Domain, &["c"]),
            krate("c", 1, Kind::Domain, &["a"]),
            krate("d", 1, Kind::Domain, &["a"]),
        ];
        let found = check(&crates);
        assert_eq!(found, ["the crates depend on each other: a -> b -> c -> a"]);
    }

    #[test]
    fn keeps_implementations_apart_and_behind_the_app() {
        let store = krate("store", 3, Kind::Storage, &[]);
        for (kind, layer, expected) in [
            (Kind::Backend, 3, 1),
            (Kind::Ui, 4, 1),
            (Kind::Adapter, 3, 1),
            (Kind::App, 4, 0),
            (Kind::Support, 4, 0),
        ] {
            let user = krate("user", layer, kind, &["store"]);
            assert_eq!(findings(&[store.clone(), user]), expected, "{kind:?}");
        }
    }

    #[test]
    fn keeps_the_extension_host_behind_the_app() {
        let host = krate("host", 3, Kind::ExtensionHost, &[]);
        let ui = krate("ui", 4, Kind::Ui, &["host"]);
        let app = krate("app", 4, Kind::App, &["host"]);
        assert_eq!(findings(&[host.clone(), ui]), 1);
        assert_eq!(findings(&[host, app]), 0);
    }

    #[test]
    fn keeps_a_protocol_apart_from_the_workspace() {
        let link = krate("link", 0, Kind::Protocol, &[]);
        let kernel = krate("kernel", 0, Kind::Kernel, &[]);
        let dependent_link = krate("link", 0, Kind::Protocol, &["kernel"]);
        assert_eq!(findings(&[kernel, dependent_link]), 1);
        for (kind, layer, expected) in [
            (Kind::Backend, 3, 0),
            (Kind::Connection, 3, 0),
            (Kind::Support, 4, 0),
            (Kind::Engine, 2, 1),
            (Kind::App, 4, 1),
        ] {
            let user = krate("user", layer, kind, &["link"]);
            assert_eq!(findings(&[link.clone(), user]), expected, "{kind:?}");
        }
    }

    #[test]
    fn refuses_a_crate_without_a_role() {
        let mut nameless = krate("nameless", 1, Kind::Domain, &[]);
        nameless.role = Err("no metadata".to_owned());
        let user = krate("user", 1, Kind::Domain, &["nameless"]);
        assert_eq!(check(&[nameless, user]), ["nameless: no metadata"]);
    }
}
