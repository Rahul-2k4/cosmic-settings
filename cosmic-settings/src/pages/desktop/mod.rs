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

fn hide_compositor_pages(xdg_current_desktop: Option<&str>, sway_socket_present: bool) -> bool {
    sway_socket_present
        || xdg_current_desktop
            .into_iter()
            .flat_map(|desktop| desktop.split(':'))
            .any(|token| token.eq_ignore_ascii_case("sway"))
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
        let hide_compositor_pages = hide_compositor_pages(
            std::env::var("XDG_CURRENT_DESKTOP").ok().as_deref(),
            std::env::var_os("SWAYSOCK").is_some(),
        );

        page = page.sub_page::<wallpaper::Page>();
        page = page.sub_page::<appearance::Page>();

        if !hide_compositor_pages {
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
    use super::hide_compositor_pages;

    #[test]
    fn hides_pages_for_regolith_cosmic_on_sway() {
        assert!(hide_compositor_pages(
            Some("Regolith-Wayland:COSMIC:sway"),
            false,
        ));
    }

    #[test]
    fn keeps_pages_for_native_cosmic() {
        assert!(!hide_compositor_pages(Some("COSMIC"), false));
    }

    #[test]
    fn keeps_pages_when_environment_is_missing() {
        assert!(!hide_compositor_pages(None, false));
    }

    #[test]
    fn hides_pages_when_sway_socket_is_present() {
        assert!(hide_compositor_pages(Some("COSMIC"), true));
    }
}
