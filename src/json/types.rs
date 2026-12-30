use std::{borrow::Cow, collections::HashMap, path::Path};

pub trait RustdocCrate {
    fn root(&self) -> ItemId;
    fn index(&self) -> Box<dyn Iterator<Item = (ItemId, Item<'_>)> + '_>;
    fn paths(&self) -> Box<dyn Iterator<Item = (ItemId, ItemSummary<'_>)> + '_>;
    fn external_crates(&self) -> Box<dyn Iterator<Item = (CrateId, ExternalCrate<'_>)> + '_>;
    fn format_version(&self) -> u32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ItemId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CrateId(pub u32);

#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ItemKind {
    Module,
    ExternCrate,
    Use,
    Struct,
    StructField,
    Union,
    Enum,
    Variant,
    Function {
        is_method: Option<bool>,
        has_body: Option<bool>,
    },
    TypeAlias,
    Constant,
    Trait,
    TraitAlias,
    Impl,
    Static,
    ExternType,
    Macro,
    ProcAttribute,
    ProcDerive,
    AssocConst,
    AssocType,
    Primitive,
    Keyword,
    Attribute,
}

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item<'a> {
    pub id: ItemId,
    pub crate_id: CrateId,
    pub name: Option<Cow<'a, str>>,
    pub docs: Option<Cow<'a, str>>,
    pub links: HashMap<Cow<'a, str>, ItemId>,
    pub kind: ItemKind,
    pub items: Cow<'a, [ItemId]>,
}

impl Item<'_> {
    #[must_use]
    pub fn new(id: ItemId, crate_id: CrateId, kind: ItemKind) -> Self {
        Self {
            id,
            crate_id,
            name: None,
            docs: None,
            links: HashMap::new(),
            kind,
            items: Cow::Borrowed(&[]),
        }
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ItemSummary<'a> {
    pub crate_id: CrateId,
    pub path: Cow<'a, [String]>,
    pub kind: ItemKind,
}

impl<'a> ItemSummary<'a> {
    #[must_use]
    pub fn new(crate_id: CrateId, path: impl Into<Cow<'a, [String]>>, kind: ItemKind) -> Self {
        Self {
            crate_id,
            path: path.into(),
            kind,
        }
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExternalCrate<'a> {
    pub name: Cow<'a, str>,
    pub html_root_url: Option<Cow<'a, str>>,
    pub path: Cow<'a, Path>,
}

impl<'a> ExternalCrate<'a> {
    #[must_use]
    pub fn new(name: impl Into<Cow<'a, str>>, path: impl Into<Cow<'a, Path>>) -> Self {
        Self {
            name: name.into(),
            html_root_url: None,
            path: path.into(),
        }
    }
}
