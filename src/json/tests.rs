use super::{ItemKind, from_slice};

#[test]
fn reads_crate_root_docs_and_intra_doc_link_targets() {
    let crate_ = from_slice(include_bytes!("../../tests/fixtures/v61/crate_root.json"))
        .expect("valid rustdoc JSON v61");
    let (_, root) = crate_
        .index()
        .find(|(id, _)| *id == crate_.root())
        .expect("crate root in index");

    assert_eq!(
        root.docs.as_deref(),
        Some(concat!(
            "Links to [`Example`], [`Example::declaration`], [`Example::definition`], and\n",
            "[`IoError`].",
        )),
    );

    let local_id = root.links["`Example`"];
    let (_, local) = crate_
        .index()
        .find(|(id, _)| *id == local_id)
        .expect("local link target in index");
    assert_eq!(local.name.as_deref(), Some("Example"));
    assert_eq!(local.kind, ItemKind::Trait);

    let external_id = root.links["`IoError`"];
    let (_, external) = crate_
        .paths()
        .find(|(id, _)| *id == external_id)
        .expect("external link target in paths");
    assert_eq!(external.path.as_ref(), ["core", "io", "error", "Error"]);
    assert_eq!(external.kind, ItemKind::Struct);

    let (_, dependency) = crate_
        .external_crates()
        .find(|(id, _)| *id == external.crate_id)
        .expect("crate that defines the external link target");
    assert_eq!(dependency.name, "core");
}
