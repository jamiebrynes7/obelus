use std::borrow::Cow;

use gpui_kit::assets::{Assets, icon_assets};
use gpui_kit::{AssetSource, Result, SharedString};

icon_assets!(
    AppIcons,
    [
        ChevronsLeft,
        ChevronsRight,
        Eye,
        FolderTree,
        Hand,
        Image,
        MessageSquare,
        MessageSquareText,
        PanelLeftClose,
        PanelLeftOpen,
        Pencil,
        SquareDashed,
        Table,
        TableOfContents,
        Trash,
        ZoomIn
    ]
);

pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match AppIcons.load(path)? {
            Some(icon) => Ok(Some(icon)),
            None => Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = Assets.list(path)?;
        paths.extend(AppIcons.list(path)?);
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::assets::IconName;

    use super::*;

    #[test]
    fn every_icon_the_app_draws_loads() {
        for icon in [
            IconName::MessageSquare,
            IconName::MessageSquareText,
            IconName::ChevronDown,
            IconName::Close,
            IconName::Hand,
            IconName::Image,
            IconName::SquareDashed,
            IconName::ZoomIn,
            IconName::ChevronLeft,
            IconName::ChevronsLeft,
            IconName::ChevronsRight,
            IconName::File,
            IconName::Folder,
            IconName::FolderOpen,
            IconName::FolderTree,
            IconName::PanelLeftClose,
            IconName::PanelLeftOpen,
            IconName::Pencil,
            IconName::Plus,
            IconName::Table,
            IconName::TableOfContents,
            IconName::Trash,
        ] {
            let path = icon.path();
            assert!(
                AppAssets.load(&path).unwrap().is_some(),
                "{path} is not bundled"
            );
        }
    }
}
