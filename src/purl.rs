//! Package URLs: the ecosystems isomer resolves dependencies in, and the one
//! way it spells a coordinate.
//!
//! Every purl isomer builds goes through fletch's canonical encoder. Formatting
//! them by hand once spelled the same scoped npm package two ways — with `@`
//! and with `%40` — on the two sides of a registry comparison, so one package
//! read as two.

use anyhow::{Result, anyhow};
use fletch::purl::Purl;

/// A package ecosystem a manifest declares runtime dependencies in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Ecosystem {
    Npm,
    Pypi,
    Cargo,
    Gem,
    Composer,
}

impl Ecosystem {
    /// The ecosystem a manifest or lockfile declares dependencies in, by its
    /// file name. `None` for a file that declares no fetchable runtime
    /// dependencies.
    pub(crate) fn of_manifest(file_name: &str) -> Option<Self> {
        match file_name {
            "package.json" | "package-lock.json" => Some(Self::Npm),
            "pyproject.toml" | "requirements.txt" | "poetry.lock" | "Pipfile.lock" => {
                Some(Self::Pypi)
            }
            "Cargo.toml" | "Cargo.lock" => Some(Self::Cargo),
            "Gemfile.lock" => Some(Self::Gem),
            "composer.json" | "composer.lock" => Some(Self::Composer),
            _ => None,
        }
    }

    /// The purl `type` for this ecosystem.
    pub(crate) fn purl_type(self) -> &'static str {
        match self {
            Self::Npm => "npm",
            Self::Pypi => "pypi",
            Self::Cargo => "cargo",
            Self::Gem => "gem",
            Self::Composer => "composer",
        }
    }
}

/// The canonical purl for a package as a manifest names it — `@scope/name` or
/// `vendor/name`, whose leading segments are the purl namespace — at an exact
/// `version`, or versionless.
pub(crate) fn package(ecosystem: Ecosystem, name: &str, version: Option<&str>) -> Result<String> {
    let (namespace, leaf) = match name.rsplit_once('/') {
        Some((namespace, leaf)) => (Some(namespace), leaf),
        None => (None, name),
    };
    build(ecosystem.purl_type(), namespace, leaf, version, [])
}

/// Normalize an `oci` argument to a purl. A bare image reference
/// (`nginx:1.25`, `ghcr.io/owner/img:tag`) becomes `pkg:oci/<image>@<tag>`. Any
/// name with a path carries its whole repository, image included, as the
/// `repository_url` qualifier the purl spec defines; an argument already in
/// `pkg:` form is passed through unchanged.
pub(crate) fn oci(image: &str) -> Result<String> {
    let image = image.trim();
    if image.starts_with("pkg:") {
        return Ok(image.to_owned());
    }
    let bare = image.strip_prefix("docker://").unwrap_or(image);
    // The digest comes off first: its own `:` is no tag separator.
    let (name, digest) = match bare.split_once('@') {
        Some((name, digest)) => (name, Some(digest)),
        None => (bare, None),
    };
    // The tag opens only after the last `/` — a `:` before that is a registry
    // port (`localhost:5000/img`).
    let (path, tag) = match name.rsplit_once(':') {
        Some((path, tag)) if !tag.contains('/') => (path, Some(tag)),
        _ => (name, None),
    };
    // Hosts are case-insensitive and repositories are lowercase by definition.
    let path = path.to_ascii_lowercase();
    let leaf = path.rsplit('/').next().unwrap_or(&path);
    // As Docker reads it: the first segment is a registry only if it looks
    // like a host, and is otherwise an owner on Docker Hub. A name with no
    // path is an official image, which needs no qualifier.
    let repository = path.split_once('/').map(|(first, _)| {
        if first.contains(['.', ':']) || first == "localhost" {
            path.clone()
        } else {
            format!("docker.io/{path}")
        }
    });
    build(
        "oci",
        None,
        leaf,
        // A digest names the exact image, whatever tag is written beside it.
        Some(digest.or(tag).unwrap_or("latest")),
        repository.as_deref().map(|r| ("repository_url", r)),
    )
}

/// The canonical purl (its `Display` form) for decoded components.
fn build<'a>(
    typ: &str,
    namespace: Option<&str>,
    name: &str,
    version: Option<&str>,
    qualifiers: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Result<String> {
    Purl::build(typ, namespace, name, version, qualifiers, None)
        .map(|purl| purl.to_string())
        .map_err(|e| {
            anyhow!(
                "cannot form a package URL for {}: {e}",
                crate::printable(&format!("{typ}/{name}"))
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A digest pin is how CI names a base image, and its own `:` must not be
    /// mistaken for a tag separator — nor a registry port for one.
    #[test]
    fn oci_references_normalize_to_purls() {
        let p = |s| oci(s).unwrap();
        assert_eq!(p("nginx:1.25"), "pkg:oci/nginx@1.25");
        assert_eq!(p("nginx"), "pkg:oci/nginx@latest");
        assert_eq!(p("nginx@sha256:abc123"), "pkg:oci/nginx@sha256:abc123");
        assert_eq!(
            p("ghcr.io/owner/img:v2"),
            "pkg:oci/img@v2?repository_url=ghcr.io%2Fowner%2Fimg"
        );
        // The `:` here is a registry port, not a tag.
        assert_eq!(
            p("localhost:5000/img"),
            "pkg:oci/img@latest?repository_url=localhost:5000%2Fimg"
        );
        // A self-hosted registry, and a Docker Hub owner with no registry named.
        assert_eq!(
            p("git.example.org/shady/dozzle:v11.6.5"),
            "pkg:oci/dozzle@v11.6.5?repository_url=git.example.org%2Fshady%2Fdozzle"
        );
        assert_eq!(
            p("amir20/dozzle:v11.6.5"),
            "pkg:oci/dozzle@v11.6.5?repository_url=docker.io%2Famir20%2Fdozzle"
        );
        // A digest beside a tag is the version, and the tag is no part of the
        // name; Renovate pins images this way.
        assert_eq!(
            p("localhost:5000/Owner/Img:v2@sha256:abc123"),
            "pkg:oci/img@sha256:abc123?repository_url=localhost:5000%2Fowner%2Fimg"
        );
        // An argument already in purl form is passed through untouched.
        assert_eq!(p("pkg:oci/img@1.0"), "pkg:oci/img@1.0");
    }

    /// A scoped npm name is spelled one way whichever side built it.
    #[test]
    fn scoped_names_encode_their_namespace() {
        assert_eq!(
            package(Ecosystem::Npm, "@scope/pkg", Some("1.0.0")).unwrap(),
            "pkg:npm/%40scope/pkg@1.0.0"
        );
        assert_eq!(
            package(Ecosystem::Npm, "left-pad", None).unwrap(),
            "pkg:npm/left-pad"
        );
        assert_eq!(
            package(Ecosystem::Composer, "vendor/pkg", Some("1.0")).unwrap(),
            "pkg:composer/vendor/pkg@1.0"
        );
    }

    #[test]
    fn manifests_name_their_ecosystem() {
        assert_eq!(Ecosystem::of_manifest("package.json"), Some(Ecosystem::Npm));
        assert_eq!(Ecosystem::of_manifest("Cargo.lock"), Some(Ecosystem::Cargo));
        assert_eq!(Ecosystem::of_manifest("mypackage.json"), None);
    }
}
