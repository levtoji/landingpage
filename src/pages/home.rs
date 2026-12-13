use crate::components::{Icon, SkillKind, SkillPill, SocialLink};
use crate::route::Route;
use yew::prelude::*;
use yew_router::prelude::*;

const SKILLS: &[(&str, SkillKind)] = &[
    ("C# / .NET", SkillKind::Language),
    ("Rust", SkillKind::Language),
    ("Go", SkillKind::Language),
    ("Python", SkillKind::Language),
    ("Java (Android)", SkillKind::Language),
    ("C/C++", SkillKind::Language),
    ("PHP", SkillKind::Language),
    ("JavaScript", SkillKind::Language),
    ("AWS", SkillKind::Web),
    ("Docker", SkillKind::Web),
    ("Kubernetes", SkillKind::Web),
    ("HTML", SkillKind::Web),
    ("CSS (Tailwind)", SkillKind::Web),
    ("XML/YAML", SkillKind::Web),
    ("Git", SkillKind::Web),
    ("Homelab", SkillKind::Web),
    ("Claude (Opus)", SkillKind::Ai),
    ("GitHub Copilot", SkillKind::Ai),
    ("OpenCode", SkillKind::Ai),
    ("Unity", SkillKind::Design),
    ("Augmented Reality", SkillKind::Design),
    ("Virtual Reality", SkillKind::Design),
    ("Blender", SkillKind::Design),
    ("AutoCAD", SkillKind::Design),
    ("FreeCAD", SkillKind::Design),
];

#[function_component]
pub fn Home() -> Html {
    use_effect_with((), |_| {
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(root) = doc.document_element() {
                let _ = root.set_attribute("lang", "de");
            }
            doc.set_title("Lev Perschin");
        }
    });

    html! {
        <main class="grid place-items-center min-h-screen px-4 py-8 sm:p-6">
            <div class="relative w-full max-w-3xl">
            <article class="glass-panel p-6 sm:p-8 rounded-3xl space-y-4">
                <h1 class="text-xl font-medium text-center">{"Lev Perschin"}</h1>
                <p>{"Hi, ich bin Lev, Backend-Entwickler bei LYNQTECH. LYNQTECH baut eine cloudbasierte Vertriebs- und Abrechnungsplattform für Energieversorger, mein Alltag sind C# und .NET. Außerdem bin ich AWS Certified Developer – Associate."}</p>
                <p>{"Davor habe ich meinen Master in Informatik an der Technischen Universität Hamburg gemacht und dort mehrere Jahre als wissenschaftliche Hilfskraft am Institut für Produktionsmanagement und -technik (IPMT) gearbeitet. Am IPMT habe ich Lernsoftware in Virtual und Augmented Reality für Microsoft HoloLens, HTC-VR-Brillen und Tablets entwickelt, als Alternative zu klassischen Schulungen in der Industrie. 2017 haben wir als Team beim DigiRace von VW Nutzfahrzeuge in Hannover mit einer AR-Software den 1. Platz gewonnen."}</p>
                <p>{"KI ist ein großes Thema für mich: Ich habe mit OpenCode, Claude und GitHub Copilot gearbeitet und arbeite inzwischen vor allem mit Claude Opus. Damit schnell mal ein neues Projekt hochzuziehen, macht mir viel Spaß."}</p>
                <p>{"In meiner Freizeit kümmere ich mich viel um mein Homelab und programmiere am liebsten in Rust – auch diese Seite ist damit gebaut, mit Yew und Tailwind CSS."}</p>

                <nav class="flex justify-center gap-2" aria-label="Profile">
                    <SocialLink label="LinkedIn" href="https://www.linkedin.com/in/lev-perschin-96082629a" icon={Icon::LinkedIn} />
                    <SocialLink label="Xing" href="https://www.xing.com/profile/Lev_Perschin" icon={Icon::Xing} />
                    <SocialLink label="GitHub" href="https://github.com/levtoji" icon={Icon::GitHub} />
                </nav>

                <ul class="flex flex-wrap gap-2 text-sm" aria-label="Fähigkeiten">
                    { for SKILLS.iter().map(|(name, kind)| html! {
                        <SkillPill kind={*kind}>{ *name }</SkillPill>
                    }) }
                </ul>

                <p class="text-center pt-2">
                    <Link<Route> to={Route::NeverHaveIEver} classes="text-sm text-slate-100/80 hover:text-white underline underline-offset-4">
                        {"🍻 Ich hab noch nie …"}
                    </Link<Route>>
                </p>
            </article>
            </div>
        </main>
    }
}
