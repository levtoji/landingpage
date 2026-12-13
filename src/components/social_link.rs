use super::icons::{Icon, IconSvg};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SocialLinkProps {
    pub label: AttrValue,
    pub href: AttrValue,
    pub icon: Icon,
}

/// Square icon button linking to an external profile.
#[function_component]
pub fn SocialLink(props: &SocialLinkProps) -> Html {
    html! {
        <a
            href={&props.href}
            aria-label={&props.label}
            title={&props.label}
            rel="me noopener"
            class="profile-button inline-flex items-center justify-center py-2 px-4 rounded-lg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white"
        >
            <IconSvg icon={props.icon} />
        </a>
    }
}
