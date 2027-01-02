# Registering the media types

> **Doc type:** Living reference — draft, not submitted. Last reviewed: 2026-12-25.

The two registrations of [ADR-0038](../adr/0038-media-types-and-file-type-identifiers-of-projects-and-packages.md)
rule 1. @greluc submits them; no installer registers `.spwk` before IANA has answered (rule 7).

## Sources

Read on 2026-12-25:

- IANA's [application form](https://www.iana.org/form/media-types), whose fields the drafts below
  follow in their order;
- [RFC 6838](https://www.rfc-editor.org/info/rfc6838) (BCP 13, updated by
  [RFC 9694](https://www.rfc-editor.org/info/rfc9694)) §3.2 on the vendor tree and §4.6 on the
  security considerations;
- [RFC 6839](https://www.rfc-editor.org/info/rfc6839) §3.6 on the suffix `+zip`, which IANA's
  registry of suffixes still names.

A type in the vendor tree needs neither a public specification nor a public review. IANA has an
expert review it.

## Steps

1. Check that the form still asks for these fields and that the Project specification on `main`
   still says what the draft says.
2. Choose the contact person and the change controller. Both become public with their addresses.
3. Submit both drafts together. The form confirms the address of the sender with a code.
4. If the expert asks for another name, stop: a new ADR records it before a release carries it.
5. Note the answer and its date in O-91 of the [register](../open-points.md) and in ADR-0038.

## The Project

| Field | Entry |
|---|---|
| Type name | application |
| Subtype name | vnd.spurwerk.project+zip |
| Required parameters | None |
| Optional parameters | None |
| Encoding considerations | binary |
| Security considerations | See below |
| Interoperability considerations | The first entry of the archive is `manifest.json`. A file whose container or part version is newer than the reader knows may be read as far as it matches the known schemas, but must not be written over. Until release 1.0 of Spurwerk the format may change without a new version. |
| Published specification | <https://github.com/Spurwerk-HQ/Spurwerk/tree/main/docs/spec/project/1> |
| Applications that use this media type | Spurwerk, a program to plan, simulate, build and operate model railways |
| Fragment identifier considerations | None are defined for this type. Those of `+zip` apply, which defines none either. |
| Restrictions on usage | None |
| Provisional registration | No |
| Deprecated alias names | None |
| Magic numbers | `50 4B 03 04` at byte 0, `manifest.json` at byte 30 and `{"format":"org.spurwerk.project"` at byte 43. A reader must not refuse a file whose manifest has its members in another order. |
| File extensions | .spwk |
| Macintosh file type codes | None. The uniform type identifier is `org.spurwerk.project`. |
| Object identifiers | None |
| Intended usage | COMMON |
| Contact person | Chosen by @greluc |
| Author | The Spurwerk contributors |
| Change controller | Chosen by @greluc |

Security considerations:

> The type is a ZIP archive of JSON documents, each but the first compressed with Zstandard. The
> security considerations of ZIP (application/zip), JSON (RFC 8259) and Zstandard (RFC 8878) apply.
>
> The format defines no active or executable content. Extensions of the program may store data of
> their own in the file, never code; a program must not execute what it finds there.
>
> A small file can expand to a large one. The specification therefore limits the size of the file,
> the number of its entries and the decompressed size of each part and of all parts together, and
> a reader must refuse a file beyond these limits. The names of entries are relative and must not
> lead out of the archive; a program that unpacks a file has to check them.
>
> A file can hold texts that its author wrote. They may be private and are not encrypted. The
> format has no signature and no protection of integrity beyond checksums against damage. A user
> who needs confidentiality or integrity has to protect the file by other means.
>
> The content can describe a layout that a program later operates. Opening a file must not by
> itself send commands to connected devices.

## The package

The package has no specification of its own before M8b ([ADR-0024](../adr/0024-packages-pinned-by-hash-in-a-signed-index.md)
rule 11). The draft rests on the envelope of ADR-0024 rule 1.

| Field | Entry |
|---|---|
| Type name | application |
| Subtype name | vnd.spurwerk.package+zip |
| Required parameters | None |
| Optional parameters | None |
| Encoding considerations | binary |
| Security considerations | See below |
| Interoperability considerations | A package is told apart from other ZIP archives by its extension or its media type only. Its manifest names the version of its schema. |
| Published specification | None yet. The envelope is described in <https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/adr/0024-packages-pinned-by-hash-in-a-signed-index.md>. |
| Applications that use this media type | Spurwerk, a program to plan, simulate, build and operate model railways |
| Fragment identifier considerations | None are defined for this type. Those of `+zip` apply, which defines none either. |
| Restrictions on usage | None |
| Provisional registration | No |
| Deprecated alias names | None |
| Magic numbers | None beyond those of a ZIP archive |
| File extensions | .spwkpkg |
| Macintosh file type codes | None. The uniform type identifier is `org.spurwerk.package`. |
| Object identifiers | None |
| Intended usage | COMMON |
| Contact person | Chosen by @greluc |
| Author | The Spurwerk contributors |
| Change controller | Chosen by @greluc |

Security considerations:

> The type is a ZIP archive with a JSON manifest. The security considerations of ZIP
> (application/zip) and JSON (RFC 8259) apply.
>
> A package can hold an extension, which is executable code. Opening a package must not run or
> install anything without the confirmation of the user. The program runs an extension in a
> sandbox, with only the capabilities that the user has granted. Other packages hold data only.
>
> Entries may be compressed with Deflate, so a small file can expand to a large one. A reader has
> to limit the number of entries and their decompressed sizes. Names are relative and must not lead
> out of the package; a program that unpacks one has to check them.
>
> A package carries no signature. A signed index names the size and the SHA-256 hash of the packages
> that it lists, and a program compares them. A package from elsewhere has no protection of its
> integrity or its origin. Packages are not encrypted and are not meant for confidential data.
