# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
#
# `cargo xtask package rpm` replaces the names between @ signs (ADR-0037).

# The package compiles nothing. It ships the program of the other Linux packages, one tested,
# bit-identical program per architecture, which is not built with Fedora's %%build_rustflags.
# That program carries no symbols, so there is nothing for a debuginfo package.
%global debug_package %{nil}

# These scripts would change the program, which has to stay the same in every Linux package.
%global __brp_strip %{nil}
%global __brp_strip_comment_note %{nil}
%global __brp_strip_lto %{nil}
%global __brp_strip_static_archive %{nil}

Name:           spurwerk
Version:        @VERSION@
Release:        1%{?dist}
Summary:        Plan, simulate, build and operate a model railway
License:        @LICENCE@
URL:            https://spurwerk.org/
# The release workflow packs the source from the files that `cargo xtask package rpm` collects.
Source0:        %{name}-%{version}.tar.gz

ExclusiveArch:  x86_64 aarch64
BuildRequires:  desktop-file-utils
BuildRequires:  libappstream-glib
Requires:       hicolor-icon-theme
# The program without a window works without these.
@RECOMMENDED@

@BUNDLED@

%description
Spurwerk covers the whole life of a model railway layout in one application,
from the track plan to operation.

The package also holds spurwerk-headless, which runs on a computer without a
desktop. Such a computer does not need the recommended packages.

%prep
%autosetup

%build

%install
mkdir --parents %{buildroot}%{_prefix}/share
cp --archive usr/bin %{buildroot}%{_prefix}
cp --archive usr/share/applications usr/share/icons usr/share/man usr/share/metainfo \
  %{buildroot}%{_datadir}

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/org.spurwerk.spurwerk.desktop
appstream-util validate-relax --nonet \
  %{buildroot}%{_metainfodir}/org.spurwerk.spurwerk.metainfo.xml

%files
%license usr/share/doc/spurwerk/LICENSE.md
%license usr/share/doc/spurwerk/copyright
%license usr/share/doc/spurwerk/crates.txt.gz
%license usr/share/doc/spurwerk/noto-fonts.txt
%license usr/share/doc/spurwerk/tabler-icons.txt
%license usr/share/doc/spurwerk/rust-standard-library.html.gz
%doc usr/share/doc/spurwerk/changelog.gz
%doc usr/share/doc/spurwerk/guide
%{_bindir}/spurwerk
%{_bindir}/spurwerk-headless
%{_datadir}/applications/org.spurwerk.spurwerk.desktop
%{_datadir}/icons/hicolor/scalable/apps/org.spurwerk.spurwerk.svg
%{_metainfodir}/org.spurwerk.spurwerk.metainfo.xml
%{_mandir}/man1/spurwerk.1*
%{_mandir}/man1/spurwerk-headless.1*
