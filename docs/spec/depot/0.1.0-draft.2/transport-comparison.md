# Transport decisions for the two Depot clients

> **Doc type:** Living spec — isolated checks for draft.2. Last reviewed: 2026-12-22.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Destination and access](README.md#destination-and-access) ·
[Joint comparison](comparison-suite.md) ·
[ADR-0046](../../../adr/0046-tls-with-aws-lc-rs-and-the-platform-verifier.md)

## Scope

Run this module with the [joint procedure](comparison-suite.md#assemble-the-models).
The service test and its separate Windows handshake trial share the
[same twelve cases](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/d1562fb51dca151751dfe74b74b936b10c8ee0bc11abe0f5b799d8768dcf6150/docs/i0-tls.md#offline-comparison-of-the-twelve-cases).
The procedure takes only the reviewed test output. It does not open a
connection, run OpenSSL, call a system verifier or load keys.

For each seven-byte row, compare both offers, the served certificate,
the explicit test trust file, the selected pin, the name or time check
and the expected outcome. Keep the two identity changes in both directions.
A rotated pin succeeds only after a new comparison. The explicit trust
file belongs to the CLI probe. It does not add a trust source to D7.

All sessions here assume TLS 1.3. Only a fresh verified hybrid result
can qualify. A browser offering both groups can obtain that result.
A successful classical browser session still fails D7. The actual
adapter must offer only the required group.

Apply the same checks to desktop on Windows, macOS and Linux and to
headless on Linux. Use the [D7 and D9 register](../../../plan/04-architecture.md)
to check the source of each observation. A proxy or redirect on D7 fails.
For a compared certificate require local verification without a lookup.
For system trust require the platform verifier. A certificate lookup means
an operating-system request to a certificate-named address during the
approved connection. Only Windows can also fetch roots through Windows
Update. Neither Linux target permits a lookup. Linux performs no revocation
check. Verify actual platform calls and the absence of fallback on each
target before treating a running pair as compatible.

## Offline module

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic D7 admission decisions and the separate platform lookup boundary.

#[derive(Clone, Copy)]
enum Target {
    Windows,
    Mac,
    LinuxDesktop,
    LinuxServer,
}

const CASE_WIDTH: usize = 7;

const TARGETS: [Target; 4] = [
    Target::Windows,
    Target::Mac,
    Target::LinuxDesktop,
    Target::LinuxServer,
];

#[derive(Clone, Copy)]
enum Route {
    Direct,
    Proxy,
    Redirect,
}

#[derive(Clone, Copy)]
enum Trust {
    Compared,
    System,
}

#[derive(Clone, Copy)]
enum Verifier {
    Local,
    Platform,
}

#[derive(Clone, Copy)]
enum Lookup {
    None,
    Certificate,
    WindowsRoot,
    Other,
}

#[derive(Clone, Copy)]
enum Session {
    Hybrid,
    Classical,
    Failed,
    WrongName,
    Expired,
    ChangedPin,
    Untrusted,
}

#[derive(Clone, Copy)]
struct Attempt {
    route: Route,
    trust: Trust,
    verifier: Verifier,
    lookup: Lookup,
    session: Session,
}

const PIN: Attempt = Attempt {
    route: Route::Direct,
    trust: Trust::Compared,
    verifier: Verifier::Local,
    lookup: Lookup::None,
    session: Session::Hybrid,
};

const SYSTEM: Attempt = Attempt {
    trust: Trust::System,
    verifier: Verifier::Platform,
    ..PIN
};

impl Attempt {
    fn admits(self, target: Target) -> bool {
        if !matches!(self.route, Route::Direct) || !matches!(self.session, Session::Hybrid) {
            return false;
        }
        match (self.trust, self.verifier) {
            (Trust::Compared, Verifier::Local) => matches!(self.lookup, Lookup::None),
            (Trust::System, Verifier::Platform) => match self.lookup {
                Lookup::None => true,
                Lookup::Certificate => matches!(target, Target::Windows | Target::Mac),
                Lookup::WindowsRoot => matches!(target, Target::Windows),
                Lookup::Other => false,
            },
            (Trust::System, Verifier::Local) | (Trust::Compared, Verifier::Platform) => false,
        }
    }
}

#[test]
fn transport_cases() {
    use Session::{ChangedPin, Classical, Expired, Failed, Hybrid, Untrusted, WrongName};

    // Each row describes the fixture and the independent client observation.
    let rows = [
        (b"SSAAAVH", Hybrid),
        (b"BBAAAVH", Hybrid),
        (b"SCAAAVG", Failed),
        (b"CSAAAVG", Failed),
        (b"BCAAAVC", Classical),
        (b"SSAAANN", WrongName),
        (b"SSAAAEE", Expired),
        (b"SSBAAVU", Untrusted),
        (b"SSBBAVP", ChangedPin),
        (b"SSBBBVH", Hybrid),
        (b"SSAABVP", ChangedPin),
        (b"SSABAVU", Untrusted),
    ];
    let observed = include_bytes!("../transport.bin");
    let (samples, tail) = observed.as_chunks::<CASE_WIDTH>();
    assert_eq!(tail, []);
    assert_eq!(samples.len(), rows.len());
    for (sample, (expected, session)) in samples.iter().zip(rows) {
        assert_eq!(sample, expected);
        for target in TARGETS {
            let attempt = Attempt { session, ..PIN };
            assert_eq!(attempt.admits(target), expected.ends_with(b"H"));
        }
    }
}

#[test]
fn trust_paths_never_substitute_for_one_another() {
    for target in TARGETS {
        for (setup, wrong) in [(PIN, Verifier::Platform), (SYSTEM, Verifier::Local)] {
            assert!(setup.admits(target));
            assert!(
                !Attempt {
                    verifier: wrong,
                    ..setup
                }
                .admits(target)
            );
            for route in [Route::Proxy, Route::Redirect] {
                assert!(!Attempt { route, ..setup }.admits(target));
            }
            for session in [
                Session::WrongName,
                Session::Expired,
                Session::Classical,
                Session::Untrusted,
            ] {
                assert!(!Attempt { session, ..setup }.admits(target));
            }
        }
    }
}

#[test]
fn only_platform_verification_can_account_for_d9() {
    for (target, permissions) in [
        (Target::Windows, [true, true, false]),
        (Target::Mac, [true, false, false]),
        (Target::LinuxDesktop, [false; 3]),
        (Target::LinuxServer, [false; 3]),
    ] {
        let lookups = [Lookup::Certificate, Lookup::WindowsRoot, Lookup::Other];
        for (lookup, allowed) in lookups.into_iter().zip(permissions) {
            assert!(!Attempt { lookup, ..PIN }.admits(target));
            assert_eq!(Attempt { lookup, ..SYSTEM }.admits(target), allowed);
        }
    }
}
```
