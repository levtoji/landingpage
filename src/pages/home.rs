use crate::components::{Icon, SkillKind, SkillPill, SocialLink};
use crate::route::Route;
use yew::prelude::*;
use yew_router::prelude::*;

const SKILLS: &[(&str, SkillKind)] = &[
    ("Rust", SkillKind::Language),
    ("C# (Unity)", SkillKind::Language),
    ("Python", SkillKind::Language),
    ("Java (Android)", SkillKind::Language),
    ("C/C++", SkillKind::Language),
    ("PHP", SkillKind::Language),
    ("HTML", SkillKind::Web),
    ("CSS (Pure, Tailwind)", SkillKind::Web),
    ("XML/YAML", SkillKind::Web),
    ("Git", SkillKind::Web),
    ("Augmented Reality", SkillKind::Web),
    ("Virtual Reality", SkillKind::Web),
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
                <p>{"Welcome, I am a computer science student, currently working on my master thesis. For many years I worked in the university as a programmer, mostly using C# in the Unity Engine and Java for Android. Currently, I play around with Rust, which already is one of my favorites."}</p>
                <p>{"I worked for the institute for product management and technology at the technical university of Hamburg and have created teaching software in virtual and augmented reality. Through the years, we created tools for Microsoft HoloLens and the HTC VR Headsets and various tablets. The goal of the software was the creation of a teaching environment for workers in the industry as an alternative to traditional teaching methods."}</p>
                <p>{"I also worked on some private projects, which never were published as most time was spent on projects at work. My current favorite language is Rust, which I have created this site with, using Yew and Tailwind CSS."}</p>

                <nav class="flex justify-center gap-2" aria-label="Profiles">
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
