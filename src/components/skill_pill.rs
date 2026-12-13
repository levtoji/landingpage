use yew::prelude::*;

/// Groups skills by colour on the landing page.
#[derive(Clone, Copy, PartialEq)]
pub enum SkillKind {
    Language,
    Web,
    Ai,
    Design,
}

impl SkillKind {
    fn classes(self) -> &'static str {
        // Full class names so Tailwind can find them when scanning the source.
        match self {
            SkillKind::Language => "skill-language",
            SkillKind::Web => "skill-web",
            SkillKind::Ai => "skill-ai",
            SkillKind::Design => "skill-design",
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
        <li class={classes!("skill-pill", props.kind.classes())}>
            { props.children.clone() }
        </li>
    }
}
