use std::borrow::Cow;

pub(super) use rustdoc_types_v61::{self as rustdoc_types, Crate, FORMAT_VERSION};

use crate::json::{CrateId, ExternalCrate, Item, ItemId, ItemKind, ItemSummary, RustdocCrate};

impl RustdocCrate for Crate {
    fn root(&self) -> ItemId {
        self.root.into()
    }

    fn index(&self) -> Box<dyn Iterator<Item = (ItemId, Item<'_>)> + '_> {
        let it = self
            .index
            .iter()
            .map(|(id, item)| ((*id).into(), item.into()));
        Box::new(it)
    }

    fn paths(&self) -> Box<dyn Iterator<Item = (ItemId, ItemSummary<'_>)> + '_> {
        let it = self
            .paths
            .iter()
            .map(|(id, summary)| ((*id).into(), summary.into()));
        Box::new(it)
    }

    fn external_crates(&self) -> Box<dyn Iterator<Item = (CrateId, ExternalCrate<'_>)> + '_> {
        let it = self
            .external_crates
            .iter()
            .map(|(id, crate_)| (CrateId(*id), crate_.into()));
        Box::new(it)
    }

    fn format_version(&self) -> u32 {
        self.format_version
    }
}

impl From<rustdoc_types::Id> for ItemId {
    fn from(value: rustdoc_types::Id) -> Self {
        let rustdoc_types::Id(id) = value;
        ItemId(id)
    }
}

impl From<rustdoc_types::ItemKind> for ItemKind {
    fn from(value: rustdoc_types::ItemKind) -> Self {
        use rustdoc_types::ItemKind as IK;
        match value {
            IK::Module => Self::Module,
            IK::ExternCrate => Self::ExternCrate,
            IK::Use => Self::Use,
            IK::Struct => Self::Struct,
            IK::StructField => Self::StructField,
            IK::Union => Self::Union,
            IK::Enum => Self::Enum,
            IK::Variant => Self::Variant,
            IK::Function => Self::Function {
                is_method: None,
                has_body: None,
            },
            IK::TypeAlias => Self::TypeAlias,
            IK::Constant => Self::Constant,
            IK::Trait => Self::Trait,
            IK::TraitAlias => Self::TraitAlias,
            IK::Impl => Self::Impl,
            IK::Static => Self::Static,
            IK::ExternType => Self::ExternType,
            IK::Macro => Self::Macro,
            IK::ProcAttribute => Self::ProcAttribute,
            IK::ProcDerive => Self::ProcDerive,
            IK::AssocConst => Self::AssocConst,
            IK::AssocType => Self::AssocType,
            IK::Primitive => Self::Primitive,
            IK::Keyword => Self::Keyword,
            IK::Attribute => Self::Attribute,
        }
    }
}

#[derive(Debug)]
struct ItemEnum {
    kind: ItemKind,
    items: Vec<ItemId>,
}

impl ItemEnum {
    fn new(kind: ItemKind) -> Self {
        Self {
            kind,
            items: vec![],
        }
    }

    fn extend_items<'a>(&mut self, items: impl IntoIterator<Item = &'a rustdoc_types::Id>) {
        self.items
            .extend(items.into_iter().map(|id| ItemId::from(*id)));
    }
}

impl<'a> From<&'a rustdoc_types::ItemEnum> for ItemEnum {
    fn from(value: &'a rustdoc_types::ItemEnum) -> Self {
        use rustdoc_types::ItemEnum as IE;
        match value {
            IE::Module(module) => module.into(),
            IE::ExternCrate { name: _, rename: _ } => Self::new(ItemKind::ExternCrate),
            IE::Use(use_) => use_.into(),
            IE::Union(union_) => union_.into(),
            IE::Struct(struct_) => struct_.into(),
            IE::StructField(_ty) => Self::new(ItemKind::StructField),
            IE::Enum(enum_) => enum_.into(),
            IE::Variant(variant) => variant.into(),
            IE::Function(function) => function.into(),
            IE::Trait(trait_) => trait_.into(),
            IE::TraitAlias(trait_alias) => trait_alias.into(),
            IE::Impl(impl_) => impl_.into(),
            IE::TypeAlias(type_alias_) => type_alias_.into(),
            IE::Constant {
                type_: _,
                const_: _,
            } => Self::new(ItemKind::Constant),
            IE::Static(static_) => static_.into(),
            IE::ExternType => Self::new(ItemKind::ExternType),
            IE::Macro(_source) => Self::new(ItemKind::Macro),
            IE::ProcMacro(proc_macro) => proc_macro.into(),
            IE::Primitive(primitive) => primitive.into(),
            IE::AssocConst {
                type_: _,
                value: _,
                default_unstable: _,
            } => Self::new(ItemKind::AssocConst),
            IE::AssocType {
                generics: _,
                bounds: _,
                type_: _,
                default_unstable: _,
            } => Self::new(ItemKind::AssocType),
        }
    }
}

impl<'a> From<&'a rustdoc_types::Module> for ItemEnum {
    fn from(value: &'a rustdoc_types::Module) -> Self {
        let rustdoc_types::Module {
            is_crate: _,
            items,
            is_stripped: _,
        } = value;
        let mut item_enum = Self::new(ItemKind::Module);
        item_enum.extend_items(items);
        item_enum
    }
}

impl<'a> From<&'a rustdoc_types::Use> for ItemEnum {
    fn from(value: &'a rustdoc_types::Use) -> Self {
        let rustdoc_types::Use {
            source: _,
            name: _,
            id: _,
            is_glob: _,
        } = value;
        Self::new(ItemKind::Use)
    }
}

impl<'a> From<&'a rustdoc_types::Union> for ItemEnum {
    fn from(value: &'a rustdoc_types::Union) -> Self {
        let rustdoc_types::Union {
            generics: _,
            has_stripped_fields: _,
            fields,
            impls,
        } = value;
        let mut item_enum = Self::new(ItemKind::Union);
        item_enum.extend_items(fields);
        item_enum.extend_items(impls);
        item_enum
    }
}

impl<'a> From<&'a rustdoc_types::Struct> for ItemEnum {
    fn from(value: &'a rustdoc_types::Struct) -> Self {
        let rustdoc_types::Struct {
            kind,
            generics: _,
            impls,
        } = value;
        let mut item_enum = Self::new(ItemKind::Struct);
        match kind {
            rustdoc_types::StructKind::Unit => {}
            rustdoc_types::StructKind::Tuple(ids) => {
                item_enum.extend_items(ids.iter().flatten());
            }
            rustdoc_types::StructKind::Plain {
                fields,
                has_stripped_fields: _,
            } => {
                item_enum.extend_items(fields);
            }
        }
        item_enum.extend_items(impls);
        item_enum
    }
}

impl<'a> From<&'a rustdoc_types::Enum> for ItemEnum {
    fn from(value: &'a rustdoc_types::Enum) -> Self {
        let rustdoc_types::Enum {
            generics: _,
            has_stripped_variants: _,
            variants,
            impls,
        } = value;
        let mut item_enum = Self::new(ItemKind::Enum);
        item_enum.extend_items(variants);
        item_enum.extend_items(impls);
        item_enum
    }
}

impl<'a> From<&'a rustdoc_types::Variant> for ItemEnum {
    fn from(value: &'a rustdoc_types::Variant) -> Self {
        let rustdoc_types::Variant {
            kind,
            discriminant: _,
        } = value;
        let mut item_enum = Self::new(ItemKind::Variant);
        match kind {
            rustdoc_types::VariantKind::Struct { fields, .. } => {
                item_enum.extend_items(fields);
            }
            rustdoc_types::VariantKind::Tuple(ids) => {
                item_enum.extend_items(ids.iter().flatten());
            }
            rustdoc_types::VariantKind::Plain => {}
        }
        item_enum
    }
}

impl<'a> From<&'a rustdoc_types::Function> for ItemEnum {
    fn from(value: &'a rustdoc_types::Function) -> Self {
        let rustdoc_types::Function {
            sig,
            generics: _,
            header: _,
            has_body,
            default_unstable: _,
        } = value;
        let is_method = sig.inputs.first().is_some_and(|(name, _ty)| name == "self");
        Self::new(ItemKind::Function {
            is_method: Some(is_method),
            has_body: Some(*has_body),
        })
    }
}

impl<'a> From<&'a rustdoc_types::Trait> for ItemEnum {
    fn from(value: &'a rustdoc_types::Trait) -> Self {
        let rustdoc_types::Trait {
            is_auto: _,
            is_unsafe: _,
            is_dyn_compatible: _,
            items,
            generics: _,
            bounds: _,
            implementations,
        } = value;
        let mut item_enum = Self::new(ItemKind::Trait);
        item_enum.extend_items(items);
        item_enum.extend_items(implementations);
        item_enum
    }
}

impl<'a> From<&'a rustdoc_types::TraitAlias> for ItemEnum {
    fn from(value: &'a rustdoc_types::TraitAlias) -> Self {
        let rustdoc_types::TraitAlias {
            generics: _,
            params: _,
        } = value;
        Self::new(ItemKind::TraitAlias)
    }
}

impl<'a> From<&'a rustdoc_types::Impl> for ItemEnum {
    fn from(value: &'a rustdoc_types::Impl) -> Self {
        let rustdoc_types::Impl {
            is_unsafe: _,
            generics: _,
            provided_trait_methods: _,
            trait_: _,
            for_: _,
            items,
            is_negative: _,
            is_synthetic: _,
            blanket_impl: _,
        } = value;
        let mut item_enum = Self::new(ItemKind::Impl);
        item_enum.extend_items(items);
        item_enum
    }
}

impl<'a> From<&'a rustdoc_types::TypeAlias> for ItemEnum {
    fn from(value: &'a rustdoc_types::TypeAlias) -> Self {
        let rustdoc_types::TypeAlias {
            type_: _,
            generics: _,
        } = value;
        Self::new(ItemKind::TypeAlias)
    }
}

impl<'a> From<&'a rustdoc_types::Static> for ItemEnum {
    fn from(value: &'a rustdoc_types::Static) -> Self {
        let rustdoc_types::Static {
            type_: _,
            is_mutable: _,
            expr: _,
            is_unsafe: _,
        } = value;
        Self::new(ItemKind::Static)
    }
}

impl<'a> From<&'a rustdoc_types::ProcMacro> for ItemEnum {
    fn from(value: &'a rustdoc_types::ProcMacro) -> Self {
        let rustdoc_types::ProcMacro { kind, helpers: _ } = value;
        match kind {
            rustdoc_types::MacroKind::Bang => Self::new(ItemKind::Macro),
            rustdoc_types::MacroKind::Attr => Self::new(ItemKind::ProcAttribute),
            rustdoc_types::MacroKind::Derive => Self::new(ItemKind::ProcDerive),
        }
    }
}

impl<'a> From<&'a rustdoc_types::Primitive> for ItemEnum {
    fn from(value: &'a rustdoc_types::Primitive) -> Self {
        let rustdoc_types::Primitive { name: _, impls } = value;
        let mut item_enum = Self::new(ItemKind::Primitive);
        item_enum.extend_items(impls);
        item_enum
    }
}

impl<'a> From<&'a rustdoc_types::Item> for Item<'a> {
    fn from(value: &'a rustdoc_types::Item) -> Self {
        let rustdoc_types::Item {
            id,
            crate_id,
            name,
            span: _,
            visibility: _,
            docs,
            links,
            attrs: _,
            deprecation: _,
            stability: _,
            const_stability: _,
            inner,
        } = value;
        let ItemEnum { kind, items } = inner.into();
        Self {
            id: (*id).into(),
            crate_id: CrateId(*crate_id),
            name: name.as_deref().map(Cow::Borrowed),
            docs: docs.as_deref().map(Cow::Borrowed),
            links: links
                .iter()
                .map(|(k, v)| (Cow::Borrowed(k.as_str()), (*v).into()))
                .collect(),
            kind,
            items: Cow::Owned(items),
        }
    }
}

impl<'a> From<&'a rustdoc_types::ItemSummary> for ItemSummary<'a> {
    fn from(value: &'a rustdoc_types::ItemSummary) -> Self {
        let rustdoc_types::ItemSummary {
            crate_id,
            path,
            kind,
        } = value;
        Self {
            crate_id: CrateId(*crate_id),
            path: Cow::Borrowed(path),
            kind: (*kind).into(),
        }
    }
}

impl<'a> From<&'a rustdoc_types::ExternalCrate> for ExternalCrate<'a> {
    fn from(value: &'a rustdoc_types::ExternalCrate) -> Self {
        let rustdoc_types::ExternalCrate {
            name,
            html_root_url,
            path,
        } = value;
        Self {
            name: Cow::Borrowed(name),
            html_root_url: html_root_url.as_deref().map(Cow::Borrowed),
            path: Cow::Borrowed(path),
        }
    }
}
