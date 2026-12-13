use yew::prelude::*;

/// Groups skills by colour on the landing page.
#[derive(Clone, Copy, PartialEq)]
pub enum SkillKind {
    Language,
    Web,
    Design,
}

impl SkillKind {
    fn classes(self) -> &'static str {
        // Full class names so Tailwind can find them when scanning the source.
        match self {
            SkillKind::Language => "bg-lime-500 hover:bg-lime-600",
            SkillKind::Web => "bg-red-500 hover:bg-red-600",
            SkillKind::Design => "bg-yellow-500 hover:bg-yellow-600",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct SkillPillProps {
    pub kind: SkillKind,
    pub children: Html,
}

#[function_component]
pub fn SkillPill(props: &SkillPillProps) -> Html {
    html! {
        <li class={classes!(props.kind.classes(), "text-white", "font-bold", "py-2", "px-3", "rounded-full", "transition-colors")}>
            { props.children.clone() }
        </li>
    }
}
