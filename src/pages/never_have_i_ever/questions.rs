//! Statements for "Never have I ever". Each entry completes the sentence
//! "Never have I ever …" / "Ich hab noch nie …".

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Category {
    Classic,
    Party,
    Travel,
    Nerd,
    Spicy,
}

impl Category {
    pub const ALL: [Category; 5] = [
        Category::Classic,
        Category::Party,
        Category::Travel,
        Category::Nerd,
        Category::Spicy,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Category::Classic, Lang::De) => "Klassiker",
            (Category::Classic, Lang::En) => "Classic",
            (Category::Party, _) => "Party",
            (Category::Travel, Lang::De) => "Reisen",
            (Category::Travel, Lang::En) => "Travel",
            (Category::Nerd, _) => "Nerd",
            (Category::Spicy, Lang::De) => "Pikant 18+",
            (Category::Spicy, Lang::En) => "Spicy 18+",
        }
    }

    pub fn emoji(self) -> &'static str {
        match self {
            Category::Classic => "🎲",
            Category::Party => "🎉",
            Category::Travel => "✈️",
            Category::Nerd => "🤓",
            Category::Spicy => "🌶️",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    De,
    En,
}

pub struct Question {
    pub category: Category,
    pub de: &'static str,
    pub en: &'static str,
}

impl Question {
    pub fn text(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::De => self.de,
            Lang::En => self.en,
        }
    }
}

macro_rules! q {
    ($cat:ident, $de:literal, $en:literal) => {
        Question {
            category: Category::$cat,
            de: $de,
            en: $en,
        }
    };
}

pub static QUESTIONS: &[Question] = &[
    // Classic
    q!(
        Classic,
        "einen ganzen Tag im Schlafanzug verbracht.",
        "spent an entire day in my pajamas."
    ),
    q!(Classic, "beim Lügen erwischt worden.", "been caught lying."),
    q!(
        Classic,
        "so getan, als würde ich jemanden nicht kennen, um nicht reden zu müssen.",
        "pretended not to know someone to avoid talking to them."
    ),
    q!(
        Classic,
        "eine Nachricht an die falsche Person geschickt.",
        "sent a text to the wrong person."
    ),
    q!(
        Classic,
        "Essen vom Boden gegessen, nachdem es runtergefallen ist.",
        "eaten food off the floor after dropping it."
    ),
    q!(Classic, "im Kino geweint.", "cried at the movies."),
    q!(
        Classic,
        "ein Geschenk weiterverschenkt.",
        "re-gifted a present."
    ),
    q!(
        Classic,
        "in der Öffentlichkeit laut gesungen, ohne es zu merken.",
        "sung out loud in public without noticing."
    ),
    q!(
        Classic,
        "mich in einer Prüfung durchgemogelt.",
        "cheated on a test."
    ),
    q!(Classic, "einen Knochen gebrochen.", "broken a bone."),
    q!(
        Classic,
        "ein Haustier nach einem Essen benannt.",
        "named a pet after a food."
    ),
    q!(
        Classic,
        "eine Pflanze sterben lassen, die eigentlich unkaputtbar ist.",
        "killed a plant that was supposed to be unkillable."
    ),
    q!(
        Classic,
        "den Geburtstag eines guten Freundes vergessen.",
        "forgotten a close friend's birthday."
    ),
    q!(
        Classic,
        "mich selbst ausgesperrt.",
        "locked myself out of my home."
    ),
    q!(
        Classic,
        "einen ganzen Film gesehen, ohne ihn zu verstehen, und so getan, als hätte ich ihn verstanden.",
        "watched a whole movie without getting it and pretended I did."
    ),
    q!(
        Classic,
        "mir die Haare selbst geschnitten.",
        "cut my own hair."
    ),
    q!(
        Classic,
        "ein Buch nur wegen des Covers gekauft.",
        "bought a book just for its cover."
    ),
    q!(
        Classic,
        "beim Einschlafen in der Bahn meine Haltestelle verpasst.",
        "fallen asleep on the train and missed my stop."
    ),
    q!(
        Classic,
        "Frühstück zum Abendessen gegessen.",
        "had breakfast for dinner."
    ),
    q!(
        Classic,
        "jemandem zugewunken, der gar nicht mich gemeint hat.",
        "waved back at someone who wasn't waving at me."
    ),
    // Party
    q!(
        Party,
        "auf einer Party eingeschlafen.",
        "fallen asleep at a party."
    ),
    q!(Party, "Karaoke gesungen.", "sung karaoke."),
    q!(
        Party,
        "eine Party verlassen, ohne mich zu verabschieden.",
        "left a party without saying goodbye."
    ),
    q!(
        Party,
        "am nächsten Morgen meine Nachrichten von letzter Nacht bereut.",
        "regretted my texts from the night before."
    ),
    q!(Party, "auf einem Tisch getanzt.", "danced on a table."),
    q!(
        Party,
        "mich auf eine Party geschlichen, zu der ich nicht eingeladen war.",
        "crashed a party I wasn't invited to."
    ),
    q!(
        Party,
        "eine Nacht komplett durchgemacht.",
        "stayed up all night partying."
    ),
    q!(
        Party,
        "meinen Schlüssel, mein Handy oder meinen Geldbeutel auf einer Party verloren.",
        "lost my keys, phone or wallet at a party."
    ),
    q!(
        Party,
        "eine Party geschmissen, die völlig aus dem Ruder gelaufen ist.",
        "thrown a party that got completely out of hand."
    ),
    q!(
        Party,
        "den DJ um ein Lied gebeten und es dann nicht erkannt.",
        "requested a song from the DJ and then didn't recognise it."
    ),
    q!(
        Party,
        "am nächsten Tag Fotos von mir gesehen, an die ich mich nicht erinnere.",
        "seen photos of myself I don't remember being taken."
    ),
    q!(
        Party,
        "bei einem Trinkspiel geschummelt.",
        "cheated at a drinking game."
    ),
    q!(
        Party,
        "mit Fremden bis zum Sonnenaufgang geredet.",
        "talked to strangers until sunrise."
    ),
    q!(
        Party,
        "mich verkleidet, obwohl es keine Kostümparty war.",
        "shown up in costume when it wasn't a costume party."
    ),
    q!(
        Party,
        "auf einer Hochzeit eine Rede gehalten.",
        "given a speech at a wedding."
    ),
    // Travel
    q!(Travel, "einen Flug verpasst.", "missed a flight."),
    q!(Travel, "allein verreist.", "travelled alone."),
    q!(
        Travel,
        "im Ausland etwas gegessen, ohne zu wissen, was es ist.",
        "eaten something abroad without knowing what it was."
    ),
    q!(
        Travel,
        "unter freiem Himmel übernachtet.",
        "slept under the open sky."
    ),
    q!(
        Travel,
        "mich in einer fremden Stadt komplett verlaufen.",
        "gotten completely lost in a foreign city."
    ),
    q!(Travel, "per Anhalter gefahren.", "hitchhiked."),
    q!(
        Travel,
        "einen Kontinent außer Europa besucht.",
        "visited a continent other than Europe."
    ),
    q!(
        Travel,
        "einen Urlaub spontan am selben Tag gebucht.",
        "booked a trip on the same day I left."
    ),
    q!(
        Travel,
        "meinen Reisepass vergessen oder verloren.",
        "forgotten or lost my passport."
    ),
    q!(
        Travel,
        "einen Sonnenaufgang auf einem Berg gesehen.",
        "watched a sunrise from a mountain top."
    ),
    q!(
        Travel,
        "in einem Nachtzug geschlafen.",
        "slept on a night train."
    ),
    q!(
        Travel,
        "eine Sprache nur mit Händen und Füßen gesprochen.",
        "communicated using nothing but hand gestures."
    ),
    q!(
        Travel,
        "im Urlaub krank geworden.",
        "gotten sick on vacation."
    ),
    q!(
        Travel,
        "Souvenirs gekauft, die ich nie wieder angeschaut habe.",
        "bought souvenirs I never looked at again."
    ),
    q!(
        Travel,
        "ein Polarlicht gesehen.",
        "seen the northern lights."
    ),
    // Nerd
    q!(
        Nerd,
        "direkt in Produktion deployed.",
        "deployed straight to production."
    ),
    q!(
        Nerd,
        "freitagnachmittags deployed.",
        "deployed on a Friday afternoon."
    ),
    q!(
        Nerd,
        "„funktioniert auf meinem Rechner“ gesagt.",
        "said “works on my machine”."
    ),
    q!(
        Nerd,
        "einen Bug als Feature verkauft.",
        "sold a bug as a feature."
    ),
    q!(
        Nerd,
        "eine Nacht lang wegen eines fehlenden Semikolons debuggt.",
        "spent a night debugging a missing semicolon."
    ),
    q!(
        Nerd,
        "Vim nicht mehr verlassen können.",
        "been unable to exit Vim."
    ),
    q!(
        Nerd,
        "Code von Stack Overflow kopiert, ohne ihn zu verstehen.",
        "copied code from Stack Overflow without understanding it."
    ),
    q!(
        Nerd,
        "ein Passwort in ein Git-Repo committed.",
        "committed a password to a Git repo."
    ),
    q!(Nerd, "einen PC selbst zusammengebaut.", "built my own PC."),
    q!(
        Nerd,
        "ein Spiel bis 3 Uhr nachts gezockt, obwohl ich am nächsten Tag früh raus musste.",
        "gamed until 3 a.m. with an early start the next day."
    ),
    q!(
        Nerd,
        "mit dem Borrow-Checker gestritten – und verloren.",
        "fought the borrow checker – and lost."
    ),
    q!(
        Nerd,
        "„nur noch schnell“ eine Abhängigkeit aktualisiert und alles kaputt gemacht.",
        "“quickly” updated one dependency and broke everything."
    ),
    q!(
        Nerd,
        "ein Nebenprojekt angefangen und nie fertig gemacht.",
        "started a side project and never finished it."
    ),
    q!(
        Nerd,
        "mit einer Gummiente debuggt.",
        "debugged with a rubber duck."
    ),
    q!(
        Nerd,
        "eine KI meinen Code schreiben lassen und so getan, als wäre er von mir.",
        "let an AI write my code and passed it off as my own."
    ),
    q!(
        Nerd,
        "git push --force auf main gemacht.",
        "force-pushed to main."
    ),
    q!(
        Nerd,
        "eine VR-Brille aufgesetzt und gegen eine echte Wand gelaufen.",
        "walked into a real wall while wearing a VR headset."
    ),
    // Spicy (opt-in)
    q!(
        Spicy,
        "jemanden aus dieser Runde attraktiv gefunden.",
        "had a crush on someone in this room."
    ),
    q!(
        Spicy,
        "jemanden beim ersten Date geküsst.",
        "kissed someone on a first date."
    ),
    q!(
        Spicy,
        "eine Nachricht an meinen Ex geschrieben, die ich lieber nicht geschickt hätte.",
        "texted an ex and wished I hadn't."
    ),
    q!(Spicy, "ein Date geghostet.", "ghosted a date."),
    q!(
        Spicy,
        "auf einer Dating-App jemanden getroffen, den ich schon kannte.",
        "matched with someone I already knew on a dating app."
    ),
    q!(
        Spicy,
        "mit jemandem geflirtet, nur um etwas umsonst zu bekommen.",
        "flirted with someone just to get something for free."
    ),
    q!(
        Spicy,
        "jemanden heimlich im Internet gestalkt, bevor ich ihn getroffen habe.",
        "secretly looked someone up online before meeting them."
    ),
    q!(
        Spicy,
        "mich in den Partner oder die Partnerin eines Freundes verguckt.",
        "had a crush on a friend's partner."
    ),
    q!(
        Spicy,
        "zwei Dates am selben Tag gehabt.",
        "had two dates on the same day."
    ),
    q!(Spicy, "nackt baden gewesen.", "gone skinny dipping."),
    q!(
        Spicy,
        "eine Liebesnachricht an die falsche Person geschickt.",
        "sent a flirty text to the wrong person."
    ),
    q!(
        Spicy,
        "nach einem Date so getan, als wäre mein Akku leer.",
        "pretended my phone died to escape a date."
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_category_has_questions() {
        for cat in Category::ALL {
            assert!(QUESTIONS.iter().filter(|q| q.category == cat).count() >= 10);
        }
    }

    #[test]
    fn texts_are_complete_sentences() {
        for q in QUESTIONS {
            for t in [q.de, q.en] {
                assert!(!t.is_empty());
                assert!(t.ends_with('.') || t.ends_with('?'), "missing period: {t}");
            }
        }
    }
}
