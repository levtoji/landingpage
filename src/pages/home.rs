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
                let _ = root.set_attribute("lang", "en");
            }
            doc.set_title("Lev Perschin");
        }
    });

    html! {
        <main class="grid place-items-center min-h-screen px-4 py-8 sm:p-6">
            <article class="w-full max-w-3xl p-6 sm:p-8 rounded-xl shadow-lg brand-gradient text-slate-100 space-y-4 drop-shadow-md">
                <h1 class="text-xl font-medium text-center">{"Lev Perschin"}</h1>
                <p>{"Hi, I'm Lev, a backend developer at LYNQTECH in Hamburg. LYNQTECH builds a cloud-based sales and billing platform for energy suppliers, and most of my day is spent with C# and .NET. I'm also an AWS Certified Developer – Associate."}</p>
                <p>{"Before that, I did my master's in computer science at the Hamburg University of Technology and spent several years as a student research assistant at its Institute of Production Management and Technology (IPMT). There I built teaching software in virtual and augmented reality for Microsoft HoloLens, HTC VR headsets and tablets, as an alternative to traditional training for industrial workers. In 2017, our team won first place at the DigiRace hosted by Volkswagen Commercial Vehicles in Hanover with an AR application we built there."}</p>
                <p>{"In my spare time I enjoy Rust – this site is written in it, using Yew and Tailwind CSS."}</p>

                <nav class="flex justify-center gap-2" aria-label="Profiles">
                    <SocialLink label="LinkedIn" href="https://www.linkedin.com/in/lev-perschin-96082629a" icon={Icon::LinkedIn} />
                    <SocialLink label="Xing" href="https://www.xing.com/profile/Lev_Perschin" icon={Icon::Xing} />
                    <SocialLink label="GitHub" href="https://github.com/levtoji" icon={Icon::GitHub} />
                </nav>

                <ul class="flex flex-wrap gap-1 text-sm" aria-label="Skills">
                    { for SKILLS.iter().map(|(name, kind)| html! {
                        <SkillPill kind={*kind}>{ *name }</SkillPill>
                    }) }
                </ul>

                <p class="text-center pt-2">
                    <Link<Route> to={Route::NeverHaveIEver} classes="text-sm text-slate-100/80 hover:text-white underline underline-offset-4">
                        {"🍻 Never have I ever"}
                    </Link<Route>>
                </p>
            </article>
        </main>
    }
}
