//! Checks on everything a provider returns.

use rustoon_domain::{Chapter, Content, CoreError, PageRef, PageSource, Result, SourceId};
use rustoon_provider_api::ProviderManifest;

fn rejected(what: &str) -> CoreError {
    CoreError::ProviderUnavailable(format!("provider returned {what}"))
}

/// The host of an address, for an error message. The rest is not repeated.
fn host_of(source: &PageSource) -> &str {
    match source {
        PageSource::Https { url } => url
            .split_once("://")
            .and_then(|(_, rest)| rest.split(['/', '?', '#']).next())
            .unwrap_or("an unreadable address"),
        PageSource::Generated { .. } => "",
    }
}

fn source_ok(manifest: &ProviderManifest, source: &PageSource) -> bool {
    match source {
        PageSource::Generated { .. } => true,
        PageSource::Https { url } => manifest.allowed_hosts.iter().any(|host| {
            ["https://", "http://"].iter().any(|scheme| {
                url.strip_prefix(scheme)
                    .and_then(|rest| rest.strip_prefix(host.as_str()))
                    .is_some_and(|rest| rest.starts_with(['/', ':']))
            })
        }),
    }
}

pub(crate) fn content(manifest: &ProviderManifest, content: &Content) -> Result<()> {
    if content.key.provider_id != manifest.id {
        return Err(rejected("a title of another provider"));
    }
    if content.license.name.trim().is_empty() {
        return Err(rejected("a title without a license"));
    }
    if let Some(cover) = content.cover.as_ref().filter(|c| !source_ok(manifest, c)) {
        return Err(rejected(&format!(
            "a cover outside its hosts: {}",
            host_of(cover)
        )));
    }
    Ok(())
}

pub(crate) fn chapters(
    manifest: &ProviderManifest,
    content_id: &SourceId,
    list: &[Chapter],
) -> Result<()> {
    let belongs =
        |c: &Chapter| c.content.provider_id == manifest.id && &c.content.content_id == content_id;
    if list.iter().all(belongs) {
        Ok(())
    } else {
        Err(rejected("chapters of another title"))
    }
}

pub(crate) fn pages(manifest: &ProviderManifest, list: &[PageRef]) -> Result<()> {
    if list.len() > 2_000 {
        return Err(rejected("an implausibly long chapter"));
    }
    if list.iter().all(|p| source_ok(manifest, &p.source)) {
        Ok(())
    } else {
        Err(rejected("pages outside its hosts"))
    }
}
