//! LaTeX (`.tex`) import and export via `craft-latex`.

use wordcraft_doc::{Document, SectionProps};

pub use craft_latex::{escape_text, latex_to_linear, linear_to_latex};

use crate::{from_shared, to_shared};

pub fn import(bytes: &[u8]) -> Result<Document, String> {
    from_shared(craft_latex::import(bytes))
}

pub fn import_on(bytes: &[u8], page: &SectionProps) -> Result<Document, String> {
    let mut d = import(bytes)?;
    d.last_section = page.clone();
    Ok(d)
}

pub fn parse(text: &str) -> craft_flow::Flow {
    craft_latex::parse(text)
}

pub fn export(doc: &Document) -> Result<String, String> {
    Ok(rebrand_header(craft_latex::export(&to_shared(doc)?)))
}

/// craft-latex's header comment names upstream's app; Atelier Scribe's export names Atelier Scribe
/// (docs/brand.md › Exports). Only that first comment line changes; the body is craft-latex's.
const UPSTREAM_HEADER: &str = "% Written by WordCraft (https://getartcraft.com/apps/wordcraft).\n";
const HEADER: &str = "% Written by Atelier Scribe (https://www.aetherionnnation.com/atelier/scribe).\n";

fn rebrand_header(tex: String) -> String {
    match tex.strip_prefix(UPSTREAM_HEADER) {
        Some(body) => format!("{HEADER}{body}"),
        None => tex,
    }
}
