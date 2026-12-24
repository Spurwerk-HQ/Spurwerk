// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The XMP packet with the title, the language and the standards that the file claims.

use spwk_document::api::Date;

use crate::xml::escaped;

/// What the packet says.
#[derive(Clone, Copy, Debug)]
pub(super) struct Metadata<'a> {
    pub(super) title: &'a str,
    pub(super) language: &'a str,
    pub(super) date: Option<Date>,
    pub(super) profile: Profile,
}

/// The kind of PDF/A-4 that the file claims.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Profile {
    /// PDF/A-4, which holds no other file.
    Plain,
    /// PDF/A-4f, which holds at least one (ISO 19005-4 annex A).
    WithFiles,
}

impl Profile {
    const fn conformance(self) -> &'static str {
        match self {
            Self::Plain => "",
            Self::WithFiles => "\n   <pdfaid:conformance>F</pdfaid:conformance>",
        }
    }
}

/// The packet: PDF/A-4 (ISO 19005-4 §6.6.4), PDF/UA-2 (ISO 14289-2 §5) and the PDF Declarations
/// of both levels of WTPDF 1.0.
pub(super) fn packet(metadata: Metadata<'_>) -> String {
    let title = escaped(metadata.title);
    let language = escaped(metadata.language);
    let date = metadata.date.map_or_else(String::new, created);
    format!(
        r#"<?xpacket begin="{begin}" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about=""
    xmlns:dc="http://purl.org/dc/elements/1.1/"
    xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    xmlns:pdf="http://ns.adobe.com/pdf/1.3/"
    xmlns:pdfaid="http://www.aiim.org/pdfa/ns/id/"
    xmlns:pdfuaid="http://www.aiim.org/pdfua/ns/id/"
    xmlns:pdfd="http://pdfa.org/declarations/">
   <dc:format>application/pdf</dc:format>
   <dc:title><rdf:Alt><rdf:li xml:lang="x-default">{title}</rdf:li><rdf:li xml:lang="{language}">{title}</rdf:li></rdf:Alt></dc:title>
   <dc:language><rdf:Bag><rdf:li>{language}</rdf:li></rdf:Bag></dc:language>{date}
   <xmp:CreatorTool>Spurwerk</xmp:CreatorTool>
   <pdf:Producer>Spurwerk</pdf:Producer>
   <pdfaid:part>4</pdfaid:part>
   <pdfaid:rev>2020</pdfaid:rev>{conformance}
   <pdfuaid:part>2</pdfuaid:part>
   <pdfuaid:rev>2024</pdfuaid:rev>
   <pdfd:declarations>
    <rdf:Bag>
     <rdf:li rdf:parseType="Resource"><pdfd:conformsTo>http://pdfa.org/declarations/wtpdf#accessibility1.0</pdfd:conformsTo></rdf:li>
     <rdf:li rdf:parseType="Resource"><pdfd:conformsTo>http://pdfa.org/declarations/wtpdf#reuse1.0</pdfd:conformsTo></rdf:li>
    </rdf:Bag>
   </pdfd:declarations>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
<?xpacket end="r"?>"#,
        begin = '\u{feff}',
        conformance = metadata.profile.conformance(),
    )
}

fn created(date: Date) -> String {
    let Date { year, month, day } = date;
    let date = format!("{year:04}-{month:02}-{day:02}");
    format!(
        "\n   <xmp:CreateDate>{date}</xmp:CreateDate>\n   <xmp:ModifyDate>{date}</xmp:ModifyDate>"
    )
}
