// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: GPL-3.0-only

pub mod appearance;
#[cfg(feature = "wayland")]
pub mod dock;
#[cfg(feature = "wayland")]
pub mod panel;
pub mod wallpaper;
#[cfg(feature = "page-window-management")]
pub mod window_management;
#[cfg(feature = "page-workspaces")]
pub mod workspaces;

use cosmic_settings_page as page;

fn is_regolith_cosmic_sway(desktop: Option<&str>) -> bool {
    let Some(desktop) = desktop else {
        return false;
    };

    let mut regolith = false;
    let mut cosmic = false;
    let mut sway = false;
    for token in desktop.split(':') {
        match token {
            "Regolith-Wayland" => regolith = true,
            "COSMIC" => cosmic = true,
            "sway" => sway = true,
            _ => {}
        }
    }

    regolith && cosmic && sway
}

#[derive(Debug)]
#[allow(clippy::struct_excessive_bools)]
#[derive(Default)]
pub struct Page {
    entity: page::Entity,
}

impl page::Page<crate::pages::Message> for Page {
    fn set_id(&mut self, entity: page::Entity) {
        self.entity = entity;
    }

    fn info(&self) -> page::Info {
        page::Info::new("desktop", "video-display-symbolic").title(fl!("desktop"))
    }
}

impl page::AutoBind<crate::pages::Message> for Page {
    fn sub_pages(
        mut page: page::Insert<crate::pages::Message>,
    ) -> page::Insert<crate::pages::Message> {
        let regolith_cosmic_sway =
            is_regolith_cosmic_sway(std::env::var("XDG_CURRENT_DESKTOP").ok().as_deref());

        page = page.sub_page::<wallpaper::Page>();
        page = page.sub_page::<appearance::Page>();

        if !regolith_cosmic_sway {
            #[cfg(feature = "wayland")]
            {
                page = page.sub_page::<panel::Page>();
                page = page.sub_page::<dock::Page>();
            }

            #[cfg(feature = "page-window-management")]
            {
                page = page.sub_page::<window_management::Page>();
            }

            #[cfg(feature = "page-workspaces")]
            {
                page = page.sub_page::<workspaces::Page>();
            }
        }

        page
    }
}

#[derive(Copy, Clone, Debug)]
pub enum Message {}

impl Page {
    pub fn update(&mut self, _message: Message) {}
}

#[cfg(test)]
mod tests {
    use super::is_regolith_cosmic_sway;

    #[test]
    fn matches_regolith_cosmic_sway_tokens() {
        assert!(is_regolith_cosmic_sway(Some(
            "Regolith-Wayland:COSMIC:sway"
        )));
    }

    #[test]
    fn keeps_native_cosmic_visible() {
        assert!(!is_regolith_cosmic_sway(Some("COSMIC")));
    }

    #[test]
    fn rejects_non_cosmic_or_unknown_desktops() {
        assert!(!is_regolith_cosmic_sway(Some("Regolith-Wayland:sway")));
        assert!(!is_regolith_cosmic_sway(Some(
            "Regolith-Wayland:COSMIC:river"
        )));
        assert!(!is_regolith_cosmic_sway(Some(
            "regolith-wayland:COSMIC:sway"
        )));
        assert!(!is_regolith_cosmic_sway(None));
    }
}
