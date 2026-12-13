//! Statements for "Never have I ever". Each entry completes the sentence
//! "Never have I ever …" / "Ich hab noch nie …".

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Category {
    Classic,
    Party,
    Travel,
    Food,
    Work,
    Tech,
    Embarrassing,
    Spicy,
}

impl Category {
    pub const ALL: [Category; 8] = [
        Category::Classic,
        Category::Party,
        Category::Travel,
        Category::Food,
        Category::Work,
        Category::Tech,
        Category::Embarrassing,
        Category::Spicy,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Category::Classic, Lang::De) => "Klassiker",
            (Category::Classic, Lang::En) => "Classic",
            (Category::Party, _) => "Party",
            (Category::Travel, Lang::De) => "Reisen",
            (Category::Travel, Lang::En) => "Travel",
            (Category::Food, Lang::De) => "Essen",
            (Category::Food, Lang::En) => "Food",
            (Category::Work, Lang::De) => "Arbeit & Uni",
            (Category::Work, Lang::En) => "Work & Study",
            (Category::Tech, Lang::De) => "Technik & Gaming",
            (Category::Tech, Lang::En) => "Tech & Gaming",
            (Category::Embarrassing, Lang::De) => "Peinlich",
            (Category::Embarrassing, Lang::En) => "Embarrassing",
            (Category::Spicy, Lang::De) => "Pikant 18+",
            (Category::Spicy, Lang::En) => "Spicy 18+",
        }
    }

    pub fn emoji(self) -> &'static str {
        match self {
            Category::Classic => "🎲",
            Category::Party => "🎉",
            Category::Travel => "✈️",
            Category::Food => "🍕",
            Category::Work => "💼",
            Category::Tech => "🎮",
            Category::Embarrassing => "🙈",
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
        "etwas vom Boden gegessen, das mir runtergefallen ist.",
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
        "bei einer Prüfung geschummelt.",
        "cheated on a test."
    ),
    q!(Classic, "einen Knochen gebrochen.", "broken a bone."),
    q!(
        Classic,
        "ein Haustier nach etwas Essbarem benannt.",
        "named a pet after a food."
    ),
    q!(
        Classic,
        "eine Pflanze eingehen lassen, die angeblich unkaputtbar ist.",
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
        "einen Film nicht verstanden und hinterher so getan, als ob doch.",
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
        "in der Bahn geschlafen und meine Haltestelle verpasst.",
        "fallen asleep on the train and missed my stop."
    ),
    q!(
        Classic,
        "zum Abendessen gefrühstückt.",
        "had breakfast for dinner."
    ),
    q!(
        Classic,
        "jemandem zurückgewunken, der gar nicht mir zugewunken hat.",
        "waved back at someone who wasn't waving at me."
    ),
    q!(
        Classic,
        "eine ganze Serie an einem Wochenende durchgeschaut.",
        "binge-watched an entire series in one weekend."
    ),
    q!(
        Classic,
        "so oft auf Schlummern gedrückt, dass ich zu spät kam.",
        "hit snooze so often that I ended up late."
    ),
    q!(
        Classic,
        "mit Pflanzen oder Haustieren über meine Probleme geredet.",
        "talked to my plants or pets about my problems."
    ),
    q!(
        Classic,
        "ein Paket für den Nachbarn angenommen und vergessen, es abzugeben.",
        "accepted a parcel for a neighbour and forgot to hand it over."
    ),
    q!(
        Classic,
        "einen Kuchen gebacken, der komplett schiefging.",
        "baked a cake that went completely wrong."
    ),
    q!(
        Classic,
        "ein Videospiel aus Frust ausgeschaltet.",
        "rage-quit a video game."
    ),
    q!(
        Classic,
        "die Fernbedienung im Kühlschrank wiedergefunden.",
        "found the remote in the fridge."
    ),
    q!(
        Classic,
        "ein Instrument angefangen und wieder aufgegeben.",
        "started learning an instrument and gave up."
    ),
    q!(
        Classic,
        "bei einem Gewinnspiel etwas gewonnen.",
        "won something in a raffle or contest."
    ),
    q!(
        Classic,
        "meine eigene Telefonnummer vergessen.",
        "forgotten my own phone number."
    ),
    q!(
        Classic,
        "einen Promi in echt getroffen.",
        "met a celebrity in real life."
    ),
    q!(
        Classic,
        "im Supermarkt aus Versehen mit einem fremden Einkaufswagen weitergeschoben.",
        "walked off with someone else's shopping cart."
    ),
    q!(
        Classic,
        "mir fast ein Tattoo stechen lassen, das ich heute bereuen würde.",
        "almost got a tattoo I would regret today."
    ),
    q!(
        Classic,
        "Weihnachtsdeko bis in den Februar hängen lassen.",
        "left Christmas decorations up until February."
    ),
    q!(
        Classic,
        "eine Sprachnachricht verschickt, die länger als fünf Minuten war.",
        "sent a voice message longer than five minutes."
    ),
    q!(
        Classic,
        "mein Handy gesucht, während ich damit telefoniert habe.",
        "looked for my phone while talking on it."
    ),
    q!(
        Classic,
        "einen Tag ganz ohne Handy verbracht.",
        "spent a whole day without my phone."
    ),
    q!(
        Classic,
        "mir bei einem Horrorfilm die Augen zugehalten.",
        "covered my eyes during a horror movie."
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
        "mir beim DJ ein Lied gewünscht.",
        "requested a song from the DJ."
    ),
    q!(
        Party,
        "am nächsten Tag Fotos von mir gesehen, an die ich mich nicht erinnern konnte.",
        "seen photos of myself the next day that I couldn't remember being taken."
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
    q!(
        Party,
        "auf einer Party mehr Zeit mit dem Haustier des Gastgebers verbracht als mit Menschen.",
        "spent more time with the host's pet than with people at a party."
    ),
    q!(
        Party,
        "einen Kater gehabt, der zwei Tage angehalten hat.",
        "had a hangover that lasted two days."
    ),
    q!(
        Party,
        "auf einem Festival im Regen gezeltet.",
        "camped in the rain at a festival."
    ),
    q!(
        Party,
        "die letzte Bahn verpasst und bis zum Morgen gewartet.",
        "missed the last train home and waited until morning."
    ),
    q!(
        Party,
        "einen Shot getrunken, ohne zu wissen, was drin war.",
        "taken a shot without knowing what was in it."
    ),
    q!(
        Party,
        "Silvester verschlafen.",
        "slept through New Year's Eve."
    ),
    q!(
        Party,
        "auf einer Party den Kampf um die Musik verloren.",
        "lost the battle over the music at a party."
    ),
    q!(
        Party,
        "mich nach einer Party nicht mehr erinnert, wie ich nach Hause gekommen bin.",
        "not remembered how I got home after a party."
    ),
    q!(
        Party,
        "auf einer Party einen wildfremden Menschen zu meinem neuen besten Freund erklärt.",
        "declared a stranger at a party my new best friend."
    ),
    q!(Party, "Beer Pong gewonnen.", "won a game of beer pong."),
    q!(
        Party,
        "eine ganze Party in der Küche verbracht.",
        "spent the whole party in the kitchen."
    ),
    q!(
        Party,
        "nach einer Party bei völlig Fremden übernachtet.",
        "crashed at complete strangers' place after a party."
    ),
    q!(
        Party,
        "es nicht am Türsteher vorbei in einen Club geschafft.",
        "been turned away by a bouncer."
    ),
    q!(
        Party,
        "auf einer Party Musik aufgelegt, die alle gehasst haben.",
        "put on music at a party that everyone hated."
    ),
    q!(
        Party,
        "bis zum Ende geblieben und beim Aufräumen geholfen.",
        "stayed until the end and helped clean up."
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
        "einen anderen Kontinent als Europa besucht.",
        "visited a continent other than Europe."
    ),
    q!(
        Travel,
        "eine Reise erst am Tag der Abreise gebucht.",
        "booked a trip on the same day I left."
    ),
    q!(
        Travel,
        "meinen Reisepass vergessen oder verloren.",
        "forgotten or lost my passport."
    ),
    q!(
        Travel,
        "auf einem Berggipfel den Sonnenaufgang gesehen.",
        "watched a sunrise from a mountain top."
    ),
    q!(
        Travel,
        "in einem Nachtzug geschlafen.",
        "slept on a night train."
    ),
    q!(
        Travel,
        "mich im Ausland nur mit Händen und Füßen verständigt.",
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
    q!(Travel, "Polarlichter gesehen.", "seen the northern lights."),
    q!(
        Travel,
        "im falschen Zug gesessen.",
        "been on the wrong train."
    ),
    q!(
        Travel,
        "am Flughafen übernachtet.",
        "spent the night at an airport."
    ),
    q!(
        Travel,
        "einen Roadtrip ohne festen Plan gemacht.",
        "gone on a road trip without a plan."
    ),
    q!(
        Travel,
        "im Urlaub einen richtig schmerzhaften Sonnenbrand gehabt.",
        "had a painful sunburn on vacation."
    ),
    q!(
        Travel,
        "im Ausland mit der Polizei zu tun gehabt.",
        "dealt with the police abroad."
    ),
    q!(
        Travel,
        "erlebt, dass mein Koffer beim Fliegen verloren ging.",
        "had an airline lose my luggage."
    ),
    q!(Travel, "eine Kreuzfahrt gemacht.", "been on a cruise."),
    q!(
        Travel,
        "in einem Hostel-Schlafsaal übernachtet.",
        "slept in a hostel dorm."
    ),
    q!(
        Travel,
        "in einem Land gewesen, dessen Schrift ich nicht lesen konnte.",
        "been in a country whose alphabet I couldn't read."
    ),
    q!(
        Travel,
        "mich im Urlaub verliebt.",
        "fallen in love on vacation."
    ),
    q!(
        Travel,
        "eine Reise wegen schlechten Wetters abgebrochen.",
        "cut a trip short because of bad weather."
    ),
    q!(
        Travel,
        "Wildtiere in freier Natur gesehen, die man sonst nur aus dem Zoo kennt.",
        "seen animals in the wild that you usually only see at the zoo."
    ),
    q!(
        Travel,
        "eine mehrtägige Radtour gemacht.",
        "done a multi-day bike tour."
    ),
    q!(
        Travel,
        "im Urlaub ohne einen Cent Bargeld dagestanden.",
        "been stuck abroad without any cash."
    ),
    q!(
        Travel,
        "im Ausland ein Wort benutzt, das etwas völlig anderes bedeutet, als ich dachte.",
        "used a word abroad that meant something completely different from what I thought."
    ),
    // Food
    q!(
        Food,
        "etwas gegessen, das noch gelebt hat.",
        "eaten something that was still alive."
    ),
    q!(
        Food,
        "Ananas auf Pizza verteidigt.",
        "defended pineapple on pizza."
    ),
    q!(
        Food,
        "Essen bestellt, obwohl der Kühlschrank voll war.",
        "ordered takeout with a full fridge."
    ),
    q!(
        Food,
        "eine ganze Familienpackung Chips allein gegessen.",
        "eaten a whole family-size bag of chips on my own."
    ),
    q!(
        Food,
        "Essen aus dem Müll gefischt und gegessen.",
        "eaten food I fished out of the bin."
    ),
    q!(
        Food,
        "gekauftes Essen als selbstgemacht ausgegeben.",
        "passed off store-bought food as homemade."
    ),
    q!(Food, "Insekten gegessen.", "eaten insects."),
    q!(
        Food,
        "etwas so Scharfes gegessen, dass mir die Tränen kamen.",
        "eaten something so spicy it made me cry."
    ),
    q!(
        Food,
        "Nudeln mit Ketchup als vollwertiges Abendessen verkauft.",
        "considered pasta with ketchup a proper dinner."
    ),
    q!(
        Food,
        "etwas gegessen, nur weil es im Internet viral ging.",
        "tried a food just because it went viral online."
    ),
    q!(
        Food,
        "mich an einem All-you-can-eat-Buffet überfressen.",
        "overeaten at an all-you-can-eat buffet."
    ),
    q!(
        Food,
        "im Restaurant etwas zurückgehen lassen.",
        "sent food back at a restaurant."
    ),
    q!(
        Food,
        "mir die Zunge an heißer Pizza verbrannt – mehr als einmal.",
        "burned my tongue on hot pizza – more than once."
    ),
    q!(
        Food,
        "die Reste von jemand anderem aus dem Kühlschrank geklaut.",
        "stolen someone else's leftovers from the fridge."
    ),
    q!(
        Food,
        "eine Diät länger als eine Woche durchgehalten.",
        "stuck to a diet for more than a week."
    ),
    q!(
        Food,
        "Müsli mit Wasser statt Milch gegessen.",
        "eaten cereal with water instead of milk."
    ),
    q!(
        Food,
        "Schokolade versteckt, damit ich nicht teilen muss.",
        "hidden chocolate so I wouldn't have to share."
    ),
    q!(Food, "Sushi selbst gemacht.", "made sushi myself."),
    q!(
        Food,
        "mitten in der Nacht ein komplettes Essen gekocht.",
        "cooked a full meal in the middle of the night."
    ),
    q!(
        Food,
        "etwas gegessen, das weit über dem Mindesthaltbarkeitsdatum war.",
        "eaten something way past its best-before date."
    ),
    q!(
        Food,
        "beim Kochen den Rauchmelder ausgelöst.",
        "set off the smoke alarm while cooking."
    ),
    q!(
        Food,
        "Kaffee getrunken, der schon seit gestern in der Tasse stand.",
        "drunk coffee that had been sitting in the cup since yesterday."
    ),
    q!(
        Food,
        "alle warten lassen, weil ich erst mein Essen fotografieren musste.",
        "made everyone wait while I photographed my food."
    ),
    q!(
        Food,
        "ein ganzes Glas Nutella mit dem Löffel gegessen.",
        "eaten a whole jar of Nutella with a spoon."
    ),
    q!(
        Food,
        "Essen aus dem Urlaub nach Hause geschmuggelt.",
        "smuggled food home from abroad."
    ),
    // Work & study
    q!(
        Work,
        "mich krankgemeldet, obwohl ich nicht krank war.",
        "called in sick when I wasn't sick."
    ),
    q!(
        Work,
        "in einem Meeting eingeschlafen.",
        "fallen asleep in a meeting."
    ),
    q!(
        Work,
        "bei einer E-Mail auf „Allen antworten“ geklickt, obwohl sie nicht für alle gedacht war.",
        "hit reply-all on an email that wasn't meant for everyone."
    ),
    q!(
        Work,
        "bei einem Videocall vergessen, dass meine Kamera an war.",
        "forgotten my camera was on during a video call."
    ),
    q!(
        Work,
        "bei einem Videocall vergessen, mich stummzuschalten.",
        "forgotten to mute myself on a call."
    ),
    q!(
        Work,
        "eine Hausarbeit in der Nacht vor der Abgabe geschrieben.",
        "written an assignment the night before the deadline."
    ),
    q!(
        Work,
        "eine Vorlesung verschlafen und so getan, als wäre ich da gewesen.",
        "slept through a lecture and pretended I attended."
    ),
    q!(
        Work,
        "meinen Chef aus Versehen „Mama“ oder „Papa“ genannt.",
        "accidentally called my boss “mum” or “dad”."
    ),
    q!(
        Work,
        "einen Job nach weniger als einer Woche gekündigt.",
        "quit a job after less than a week."
    ),
    q!(
        Work,
        "im Lebenslauf ein bisschen übertrieben.",
        "exaggerated a little on my CV."
    ),
    q!(
        Work,
        "während der Arbeitszeit privat online geshoppt.",
        "shopped online during work hours."
    ),
    q!(
        Work,
        "neue Kolleginnen oder Kollegen gegoogelt, bevor ich sie getroffen habe.",
        "googled new colleagues before meeting them."
    ),
    q!(
        Work,
        "eine Klausur komplett verhauen.",
        "completely failed an exam."
    ),
    q!(
        Work,
        "mich vor einem Referat oder einer Präsentation gedrückt.",
        "dodged giving a presentation."
    ),
    q!(
        Work,
        "bei einem Gruppenprojekt nichts beigetragen.",
        "contributed nothing to a group project."
    ),
    q!(
        Work,
        "ein Online-Vorstellungsgespräch in Jogginghose geführt.",
        "done an online job interview in sweatpants."
    ),
    q!(
        Work,
        "im Büro etwas aus dem Kühlschrank gegessen, das nicht mir gehörte.",
        "eaten something from the office fridge that wasn't mine."
    ),
    q!(
        Work,
        "so getan, als wäre ich beschäftigt, als der Chef vorbeikam.",
        "pretended to be busy when the boss walked by."
    ),
    q!(
        Work,
        "eine Deadline komplett vergessen.",
        "completely forgotten a deadline."
    ),
    q!(
        Work,
        "auf der Weihnachtsfeier etwas getan, worüber noch lange geredet wurde.",
        "done something at the office Christmas party that people talked about for ages."
    ),
    q!(
        Work,
        "eine Prüfung bestanden, ohne dafür gelernt zu haben.",
        "passed an exam without studying."
    ),
    q!(
        Work,
        "ein Praktikum ohne Bezahlung gemacht.",
        "done an unpaid internship."
    ),
    q!(
        Work,
        "Kaffee über meine Tastatur gekippt.",
        "spilled coffee on my keyboard."
    ),
    q!(
        Work,
        "eine wichtige Datei gelöscht, von der es kein Backup gab.",
        "deleted an important file that had no backup."
    ),
    q!(
        Work,
        "während eines Meetings etwas ganz anderes gemacht.",
        "worked on something completely different during a meeting."
    ),
    // Tech & gaming
    q!(
        Tech,
        "ein Spiel gekauft und nie gespielt.",
        "bought a game and never played it."
    ),
    q!(
        Tech,
        "ein Passwort dreimal hintereinander zurücksetzen müssen, weil ich es immer wieder vergessen habe.",
        "had to reset the same password three times in a row because I kept forgetting it."
    ),
    q!(
        Tech,
        "für meine Familie den Router neu gestartet und dafür als Genie gefeiert worden.",
        "restarted the router for my family and been celebrated as a genius."
    ),
    q!(
        Tech,
        "mein Handydisplay zerbrochen.",
        "cracked my phone screen."
    ),
    q!(
        Tech,
        "über 100 Browser-Tabs gleichzeitig offen gehabt.",
        "had more than 100 browser tabs open at once."
    ),
    q!(
        Tech,
        "an einem Online-Gaming-Turnier teilgenommen.",
        "taken part in an online gaming tournament."
    ),
    q!(
        Tech,
        "einen Controller aus Wut geworfen.",
        "thrown a controller in anger."
    ),
    q!(
        Tech,
        "die Nacht durchgemacht, um auf den Release eines Spiels zu warten.",
        "stayed up all night waiting for a game to release."
    ),
    q!(
        Tech,
        "ein Handy länger als fünf Jahre benutzt.",
        "used the same phone for more than five years."
    ),
    q!(
        Tech,
        "mit einem Sprachassistenten gestritten.",
        "argued with a voice assistant."
    ),
    q!(
        Tech,
        "ein Gadget gekauft, das ich nach einer Woche nicht mehr benutzt habe.",
        "bought a gadget I stopped using after a week."
    ),
    q!(
        Tech,
        "ein Spiel zu 100 % durchgespielt.",
        "finished a game to 100 %."
    ),
    q!(Tech, "einen PC selbst zusammengebaut.", "built my own PC."),
    q!(
        Tech,
        "ein Spiel bis 3 Uhr nachts gezockt, obwohl ich am nächsten Tag früh raus musste.",
        "gamed until 3 a.m. with an early start the next day."
    ),
    q!(
        Tech,
        "ein Hobbyprojekt angefangen und nie fertig gemacht.",
        "started a hobby project and never finished it."
    ),
    q!(
        Tech,
        "eine VR-Brille aufgesetzt und gegen eine echte Wand gelaufen.",
        "walked into a real wall while wearing a VR headset."
    ),
    q!(
        Tech,
        "eine mechanische Tastatur nur wegen des Klackgeräuschs gekauft.",
        "bought a mechanical keyboard just for the clicky sound."
    ),
    q!(
        Tech,
        "ein Speedrun-Video bis zum Ende angeschaut.",
        "watched a speedrun video all the way through."
    ),
    q!(
        Tech,
        "eine Gruppe für ein Treffen erstellt, das nie stattgefunden hat.",
        "created a group chat for a meetup that never happened."
    ),
    // Embarrassing
    q!(
        Embarrassing,
        "vor vielen Leuten gestolpert oder hingefallen.",
        "tripped or fell in front of a lot of people."
    ),
    q!(
        Embarrassing,
        "jemanden mit dem falschen Namen angesprochen.",
        "called someone by the wrong name."
    ),
    q!(
        Embarrassing,
        "im absolut unpassendsten Moment lachen müssen.",
        "laughed at a completely inappropriate moment."
    ),
    q!(
        Embarrassing,
        "an einer Tür gezogen, auf der „Drücken“ stand.",
        "pulled a door that said “push”."
    ),
    q!(
        Embarrassing,
        "den ganzen Tag mit offenem Hosenstall herumgelaufen.",
        "walked around all day with my fly open."
    ),
    q!(
        Embarrassing,
        "ein ganzes Date oder Meeting mit Essensresten zwischen den Zähnen verbracht.",
        "gone through a date or meeting with food in my teeth."
    ),
    q!(
        Embarrassing,
        "einen Witz erzählt, über den niemand gelacht hat.",
        "told a joke that nobody laughed at."
    ),
    q!(
        Embarrassing,
        "in einem Gruppenchat über jemanden gelästert, der selbst in der Gruppe war.",
        "talked behind someone's back in a group chat they were in."
    ),
    q!(
        Embarrassing,
        "aus Versehen ein uraltes Foto von jemandem auf Instagram geliked.",
        "accidentally liked someone's ancient photo on Instagram."
    ),
    q!(
        Embarrassing,
        "in der Öffentlichkeit mit mir selbst geredet und dabei erwischt worden.",
        "been caught talking to myself in public."
    ),
    q!(
        Embarrassing,
        "auf „Antworten“ statt auf „Weiterleiten“ geklickt.",
        "hit “reply” instead of “forward”."
    ),
    q!(
        Embarrassing,
        "beim Selfie-Machen von Fremden beobachtet worden.",
        "been watched by strangers while taking a selfie."
    ),
    q!(
        Embarrassing,
        "jemanden zur Begrüßung umarmen wollen, der mir die Hand geben wollte.",
        "gone in for a hug when the other person wanted a handshake."
    ),
    q!(
        Embarrassing,
        "mir meinen Kaffee übers Shirt gekippt.",
        "spilled coffee all over myself."
    ),
    q!(
        Embarrassing,
        "einen Song lautstark mit völlig falschem Text mitgesungen.",
        "loudly sung the wrong lyrics to a song."
    ),
    q!(
        Embarrassing,
        "im Kino oder Theater mein Handy klingeln lassen.",
        "had my phone ring in a cinema or theatre."
    ),
    q!(Embarrassing, "mich selbst gegoogelt.", "googled myself."),
    q!(
        Embarrassing,
        "aus Versehen eine Sprachnachricht verschickt, die niemand hätte hören sollen.",
        "accidentally sent a voice message nobody was supposed to hear."
    ),
    q!(
        Embarrassing,
        "versucht, eine Rolltreppe in die falsche Richtung zu nehmen.",
        "walked onto an escalator going the wrong way."
    ),
    q!(
        Embarrassing,
        "mit voller Überzeugung etwas Falsches erklärt.",
        "confidently explained something that was completely wrong."
    ),
    q!(
        Embarrassing,
        "„Danke, gleichfalls!“ gesagt, als mir die Bedienung einen guten Appetit gewünscht hat.",
        "said “you too!” when a waiter said “enjoy your meal”."
    ),
    q!(
        Embarrassing,
        "im Bus oder Zug laut geschnarcht.",
        "snored loudly on a bus or train."
    ),
    q!(
        Embarrassing,
        "einen Screenshot vom Chat an genau die Person geschickt, um die es ging.",
        "sent a screenshot of a chat to the very person it was about."
    ),
    q!(
        Embarrassing,
        "mich beim Vorstellen bei meinem eigenen Namen versprochen.",
        "stumbled over my own name while introducing myself."
    ),
    q!(
        Embarrassing,
        "ein peinliches Foto von mir als Profilbild gehabt, ohne es zu merken.",
        "used an embarrassing profile picture without realising it."
    ),
    // Spicy (opt-in)
    q!(
        Spicy,
        "jemanden aus dieser Runde attraktiv gefunden.",
        "found someone in this room attractive."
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
        "auf einer Dating-App ein Match mit jemandem gehabt, den ich schon kannte.",
        "matched with someone I already knew on a dating app."
    ),
    q!(
        Spicy,
        "mit jemandem geflirtet, nur um etwas umsonst zu bekommen.",
        "flirted with someone just to get something for free."
    ),
    q!(
        Spicy,
        "ein Date vorher heimlich im Internet gestalkt.",
        "secretly stalked a date online before meeting them."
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
        "eine Flirtnachricht an die falsche Person geschickt.",
        "sent a flirty text to the wrong person."
    ),
    q!(
        Spicy,
        "so getan, als wäre mein Akku leer, um aus einem Date rauszukommen.",
        "pretended my phone died to escape a date."
    ),
    q!(
        Spicy,
        "jemanden geküsst, dessen Namen ich nicht wusste.",
        "kissed someone whose name I didn't know."
    ),
    q!(
        Spicy,
        "mich in einen Lehrer, Dozenten oder Chef verguckt.",
        "had a crush on a teacher, lecturer or boss."
    ),
    q!(
        Spicy,
        "eine Beziehung per Nachricht beendet.",
        "ended a relationship by text."
    ),
    q!(
        Spicy,
        "auf einer Hochzeit mit jemandem rumgeknutscht.",
        "made out with someone at a wedding."
    ),
    q!(
        Spicy,
        "einen Liebesbrief geschrieben.",
        "written a love letter."
    ),
    q!(
        Spicy,
        "auf ein Blind Date gegangen.",
        "been on a blind date."
    ),
    q!(
        Spicy,
        "versucht, jemanden eifersüchtig zu machen.",
        "tried to make someone jealous."
    ),
    q!(
        Spicy,
        "mit einem Ex wieder zusammengekommen.",
        "got back together with an ex."
    ),
    q!(
        Spicy,
        "ein Date nur wegen des Essens angenommen.",
        "gone on a date just for the free food."
    ),
    q!(
        Spicy,
        "mich in einen Freund oder eine Freundin verliebt und es nie gesagt.",
        "fallen for a friend and never told them."
    ),
    q!(
        Spicy,
        "ein Date mit jemandem gehabt, der mit jemandem aus dieser Runde befreundet ist.",
        "dated a friend of someone in this room."
    ),
    q!(
        Spicy,
        "ein Profil auf einer Dating-App erstellt und nie benutzt.",
        "made a dating profile and never used it."
    ),
    q!(Spicy, "einen Kuss bereut.", "regretted a kiss."),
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
    fn no_duplicate_questions() {
        let mut seen = std::collections::HashSet::new();
        for q in QUESTIONS {
            assert!(seen.insert(q.de), "duplicate: {}", q.de);
            assert!(seen.insert(q.en), "duplicate: {}", q.en);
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
