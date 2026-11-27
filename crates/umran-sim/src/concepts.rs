use crate::grammar::Category;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::sync::Arc;

/// Semantic fields, following the World Loanword Database's chapters
/// (Haspelmath and Tadmor, 2009). Assignments below are approximate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Field {
    PhysicalWorld,
    Kinship,
    Animals,
    Body,
    FoodDrink,
    ClothingGrooming,
    House,
    Agriculture,
    BasicActions,
    Motion,
    Possession,
    Spatial,
    Quantity,
    Time,
    SensePerception,
    Emotions,
    Cognition,
    Speech,
    Social,
    Warfare,
    Law,
    Religion,
    Function,
}

impl Field {
    /// The WOLD chapter name.
    pub fn label(self) -> &'static str {
        use Field::*;
        match self {
            PhysicalWorld => "The physical world",
            Kinship => "Kinship",
            Animals => "Animals",
            Body => "The body",
            FoodDrink => "Food and drink",
            ClothingGrooming => "Clothing and grooming",
            House => "The house",
            Agriculture => "Agriculture and vegetation",
            BasicActions => "Basic actions and technology",
            Motion => "Motion",
            Possession => "Possession",
            Spatial => "Spatial relations",
            Quantity => "Quantity",
            Time => "Time",
            SensePerception => "Sense perception",
            Emotions => "Emotions and values",
            Cognition => "Cognition",
            Speech => "Speech and language",
            Social => "Social and political relations",
            Warfare => "Warfare and hunting",
            Law => "Law",
            Religion => "Religion and belief",
            Function => "Function words",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Class {
    Entity,
    Event,
    Property,
    /// Pronouns, deictics, interrogatives, negation, adpositions, adverbs.
    Function,
}

/// Grammatical contrasts a meaning can carry, independent of its broad
/// semantic class. A lexeme uses the union of its current senses' eligibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CategoryEligibility {
    pub plural: bool,
    pub object: bool,
    pub past: bool,
    pub genitive: bool,
}

impl CategoryEligibility {
    pub const fn for_class(class: Class, countable: bool) -> Self {
        Self {
            plural: matches!(class, Class::Entity) && countable,
            object: matches!(class, Class::Entity),
            past: matches!(class, Class::Event),
            genitive: matches!(class, Class::Entity) && countable,
        }
    }

    pub const fn allows(self, category: Category) -> bool {
        match category {
            Category::Plural => self.plural,
            Category::Genitive => self.genitive,
            Category::Object => self.object,
            Category::Past | Category::Future | Category::Progressive => self.past,
        }
    }
}

/// A weak cross-linguistic sound-meaning association. Blasi et al. (2016,
/// PNAS) report these across thousands of languages; cited from memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Iconic {
    /// "nose": /n/ and other nasals.
    Nasal,
    /// "tongue": /l/.
    Lateral,
    /// "small": /i/.
    CloseFront,
    /// "red": /r/.
    Rhotic,
    /// "sand": /s/.
    Sibilant,
    /// "breast": /m/.
    LabialNasal,
    /// "mother": the nursery pattern of nasal plus open vowel, often
    /// doubled (mama, nana), as Jakobson described for babbling.
    NurseryMother,
    /// "father": the nursery pattern of lip or tongue-tip stop plus open
    /// vowel, often doubled (papa, baba, tata, dada).
    NurseryFather,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Concept {
    pub id: Cow<'static, str>,
    pub gloss: Cow<'static, str>,
    pub field: Field,
    pub class: Class,
    /// Explicit per-meaning eligibility: count nouns, not mass or collective
    /// meanings, take plural; verb meanings can take tense and aspect.
    pub categories: CategoryEligibility,
    /// Rank on the Leipzig–Jakarta list (Tadmor 2009): 1 is the meaning
    /// least often borrowed. `None` for cultural vocabulary.
    pub stability: Option<u8>,
    /// How culture-bound a non-core concept is; `None` for the core list.
    pub tier: Option<Tier>,
    pub iconic: Option<Iconic>,
    /// Meanings that languages often express with reduplicated or
    /// repeated-consonant words: small things, insects and birds, sounds
    /// and cries, baby talk. Other meanings avoid those shapes.
    pub expressive: bool,
}

/// How culture-bound a concept outside the core list is. Judged per
/// concept by what kind of thing it names, never per semantic field, so
/// field-level borrowing patterns have to emerge rather than be assumed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tier {
    /// Universal experience: sun, mother, heart, to sing.
    Basic,
    /// Ordinary material and social life: bread, boat, to buy, village.
    Everyday,
    /// Institutions, trade goods, and specialist technology: market,
    /// priest, iron, law.
    Specialized,
}

impl Concept {
    /// Semantic cores for noun-class assignment, not biological claims about
    /// every referent. Body parts and products of animals are not animate.
    pub fn noun_semantics(&self) -> Option<crate::gender::NounSemantics> {
        use crate::gender::NounSemantics::*;
        if self.class != Class::Entity {
            return None;
        }
        Some(match self.id.as_ref() {
            "mother" => Female,
            "father" => Male,
            "child" | "person" | "people" | "chief" | "friend" | "stranger" | "priest"
            | "smith" | "prophet" | "sorcerer" => Human,
            "louse" | "fly" | "fish" | "ant" | "dog" | "wolf" | "bird" | "cattle" | "horse"
            | "herd" | "god" | "spirit" | "demon" => Animate,
            "root" | "bone" | "tongue" | "neck" | "tail" | "rope" | "tree" | "needle" | "spear"
            | "bow" | "path" | "river" => Long,
            "leaf" | "wing" | "cloth" | "skin" | "sail" | "shield" | "book" => Flat,
            "egg" | "eye" | "stone" | "sun" | "moon" | "seed" | "pot" => Round,
            _ if !self.categories.plural => Mass,
            _ => Other,
        })
    }

    /// How much longer than a language's typical root this concept's word
    /// tends to be: frequent, basic meanings get short words and specialist
    /// ones long (Zipf's law of abbreviation). Core rank stands in for
    /// frequency.
    pub fn length_bias(&self) -> f32 {
        match (self.stability, self.tier) {
            (Some(rank), _) => 0.6 + 0.6 * f32::from(rank - 1) / 99.0,
            (None, Some(Tier::Basic)) => 1.2,
            (None, Some(Tier::Everyday)) => 1.6,
            (None, Some(Tier::Specialized)) | (None, None) => 2.0,
        }
    }

    /// Relative ease of borrowing, from 0.02 for the most stable core
    /// meaning to 1.0 for specialized culture. Core meanings rise
    /// geometrically with Leipzig–Jakarta rank to 0.15 at rank 100; those
    /// ranks were derived from WOLD borrowing data at the meaning level.
    pub fn borrowability(&self) -> f32 {
        match (self.stability, self.tier) {
            (Some(rank), _) => 0.02 * crate::math::pow(7.5, f32::from(rank - 1) / 99.0),
            (None, Some(Tier::Basic)) => 0.25,
            (None, Some(Tier::Everyday)) => 0.6,
            (None, Some(Tier::Specialized)) | (None, None) => 1.0,
        }
    }
}

const fn core(
    rank: u8,
    id: &'static str,
    gloss: &'static str,
    field: Field,
    class: Class,
    categories: CategoryEligibility,
) -> Concept {
    Concept {
        id: Cow::Borrowed(id),
        gloss: Cow::Borrowed(gloss),
        field,
        class,
        categories,
        stability: Some(rank),
        tier: None,
        iconic: None,
        expressive: false,
    }
}

const fn culture(
    tier: Tier,
    id: &'static str,
    gloss: &'static str,
    field: Field,
    class: Class,
    categories: CategoryEligibility,
) -> Concept {
    Concept {
        id: Cow::Borrowed(id),
        gloss: Cow::Borrowed(gloss),
        field,
        class,
        categories,
        stability: None,
        tier: Some(tier),
        iconic: None,
        expressive: false,
    }
}

const fn iconic(mut concept: Concept, iconic: Iconic) -> Concept {
    concept.iconic = Some(iconic);
    concept
}

const fn expressive(mut concept: Concept) -> Concept {
    concept.expressive = true;
    concept
}

use Class::{Entity as E, Event as V, Function as F, Property as P};
use Field::*;
use Tier::*;

const COUNT: CategoryEligibility = CategoryEligibility {
    plural: true,
    object: true,
    past: false,
    genitive: true,
};
const VERB: CategoryEligibility = CategoryEligibility {
    plural: false,
    object: false,
    past: true,
    genitive: false,
};
const UNMARKED: CategoryEligibility = CategoryEligibility {
    plural: false,
    object: false,
    past: false,
    genitive: false,
};
const PRONOUN: CategoryEligibility = CategoryEligibility {
    plural: false,
    object: true,
    past: false,
    genitive: true,
};

pub static CONCEPTS: &[Concept] = &[
    // Leipzig–Jakarta list, rank order.
    core(1, "fire", "fire", PhysicalWorld, E, UNMARKED),
    iconic(core(2, "nose", "nose", Body, E, COUNT), Iconic::Nasal),
    core(3, "go", "to go", Motion, V, VERB),
    core(4, "water", "water", PhysicalWorld, E, UNMARKED),
    core(5, "mouth", "mouth", Body, E, COUNT),
    iconic(core(6, "tongue", "tongue", Body, E, COUNT), Iconic::Lateral),
    core(7, "blood", "blood", Body, E, UNMARKED),
    core(8, "bone", "bone", Body, E, COUNT),
    core(9, "2sg", "you (singular)", Function, F, PRONOUN),
    core(10, "root", "root", Agriculture, E, COUNT),
    core(11, "come", "to come", Motion, V, VERB),
    iconic(
        core(12, "breast", "breast", Body, E, COUNT),
        Iconic::LabialNasal,
    ),
    core(13, "rain", "rain", PhysicalWorld, E, UNMARKED),
    core(14, "1sg", "I, me", Function, F, PRONOUN),
    core(15, "name", "name", Speech, E, COUNT),
    expressive(core(16, "louse", "louse", Animals, E, COUNT)),
    core(17, "wing", "wing", Animals, E, COUNT),
    core(18, "flesh", "flesh, meat", Body, E, UNMARKED),
    core(19, "hand", "arm, hand", Body, E, COUNT),
    expressive(core(20, "fly", "fly (insect)", Animals, E, COUNT)),
    core(21, "night", "night", Time, E, COUNT),
    core(22, "ear", "ear", Body, E, COUNT),
    core(23, "neck", "neck", Body, E, COUNT),
    core(24, "far", "far", Spatial, P, UNMARKED),
    core(25, "do", "to do, make", BasicActions, V, VERB),
    core(26, "house", "house", House, E, COUNT),
    core(27, "stone", "stone, rock", PhysicalWorld, E, COUNT),
    core(28, "bitter", "bitter", SensePerception, P, UNMARKED),
    core(29, "say", "to say", Speech, V, VERB),
    core(30, "tooth", "tooth", Body, E, COUNT),
    core(31, "hair", "hair", Body, E, UNMARKED),
    core(32, "big", "big", Spatial, P, UNMARKED),
    core(33, "one", "one", Quantity, P, UNMARKED),
    core(34, "who", "who?", Function, F, UNMARKED),
    core(35, "3sg", "he, she, it", Function, F, PRONOUN),
    core(36, "hit", "to hit, beat", BasicActions, V, VERB),
    core(37, "foot", "leg, foot", Body, E, COUNT),
    core(38, "horn", "horn", Animals, E, COUNT),
    core(39, "this", "this", Function, F, UNMARKED),
    core(40, "fish", "fish", Animals, E, COUNT),
    core(41, "yesterday", "yesterday", Time, F, UNMARKED),
    core(42, "drink", "to drink", FoodDrink, V, VERB),
    core(43, "black", "black", SensePerception, P, UNMARKED),
    core(44, "navel", "navel", Body, E, COUNT),
    core(45, "stand", "to stand", Motion, V, VERB),
    core(46, "bite", "to bite", FoodDrink, V, VERB),
    core(47, "back", "back", Body, E, COUNT),
    core(48, "wind", "wind", PhysicalWorld, E, UNMARKED),
    core(49, "smoke", "smoke", PhysicalWorld, E, UNMARKED),
    core(50, "what", "what?", Function, F, UNMARKED),
    core(51, "child", "child (kin term)", Kinship, E, COUNT),
    core(52, "egg", "egg", Animals, E, COUNT),
    core(53, "give", "to give", Possession, V, VERB),
    core(54, "new", "new", Time, P, UNMARKED),
    core(55, "burn", "to burn (intransitive)", PhysicalWorld, V, VERB),
    core(56, "not", "not", Function, F, UNMARKED),
    core(57, "good", "good", Emotions, P, UNMARKED),
    core(58, "know", "to know", Cognition, V, VERB),
    core(59, "knee", "knee", Body, E, COUNT),
    iconic(
        core(60, "sand", "sand", PhysicalWorld, E, UNMARKED),
        Iconic::Sibilant,
    ),
    expressive(core(61, "laugh", "to laugh", Emotions, V, VERB)),
    core(62, "hear", "to hear", SensePerception, V, VERB),
    core(63, "soil", "soil", PhysicalWorld, E, UNMARKED),
    core(64, "leaf", "leaf", Agriculture, E, COUNT),
    iconic(
        core(65, "red", "red", SensePerception, P, UNMARKED),
        Iconic::Rhotic,
    ),
    core(66, "liver", "liver", Body, E, COUNT),
    core(67, "hide", "to hide", BasicActions, V, VERB),
    core(68, "skin", "skin, hide", Body, E, UNMARKED),
    core(69, "suck", "to suck", FoodDrink, V, VERB),
    core(70, "carry", "to carry", Motion, V, VERB),
    core(71, "ant", "ant", Animals, E, COUNT),
    core(72, "heavy", "heavy", SensePerception, P, UNMARKED),
    core(73, "take", "to take", Possession, V, VERB),
    core(74, "old", "old", Time, P, UNMARKED),
    core(75, "eat", "to eat", FoodDrink, V, VERB),
    core(76, "thigh", "thigh", Body, E, COUNT),
    core(77, "thick", "thick", Spatial, P, UNMARKED),
    core(78, "long", "long", Spatial, P, UNMARKED),
    expressive(core(79, "blow", "to blow", PhysicalWorld, V, VERB)),
    core(80, "wood", "wood", Agriculture, E, UNMARKED),
    core(81, "run", "to run", Motion, V, VERB),
    core(82, "fall", "to fall", Motion, V, VERB),
    core(83, "eye", "eye", Body, E, COUNT),
    core(84, "ash", "ash", PhysicalWorld, E, UNMARKED),
    core(85, "tail", "tail", Animals, E, COUNT),
    core(86, "dog", "dog", Animals, E, COUNT),
    expressive(core(87, "cry", "to cry, weep", Emotions, V, VERB)),
    core(88, "tie", "to tie", BasicActions, V, VERB),
    core(89, "see", "to see", SensePerception, V, VERB),
    core(90, "sweet", "sweet", SensePerception, P, UNMARKED),
    core(91, "rope", "rope", BasicActions, E, COUNT),
    core(92, "shadow", "shade, shadow", PhysicalWorld, E, COUNT),
    expressive(core(93, "bird", "bird", Animals, E, COUNT)),
    core(94, "salt", "salt", FoodDrink, E, UNMARKED),
    expressive(iconic(
        core(95, "small", "small", Spatial, P, UNMARKED),
        Iconic::CloseFront,
    )),
    core(96, "wide", "wide", Spatial, P, UNMARKED),
    core(97, "star", "star", PhysicalWorld, E, COUNT),
    core(98, "in", "in", Function, F, UNMARKED),
    core(99, "hard", "hard", SensePerception, P, UNMARKED),
    core(100, "grind", "to crush, grind", BasicActions, V, VERB),
    // Cultural vocabulary: more exposed to contact and to challenges.
    culture(Basic, "sun", "sun", PhysicalWorld, E, COUNT),
    culture(Basic, "moon", "moon", PhysicalWorld, E, COUNT),
    culture(Basic, "sky", "sky", PhysicalWorld, E, UNMARKED),
    culture(Basic, "sea", "sea", PhysicalWorld, E, COUNT),
    culture(Basic, "river", "river", PhysicalWorld, E, COUNT),
    culture(Basic, "mountain", "mountain", PhysicalWorld, E, COUNT),
    culture(Basic, "hill", "hill", PhysicalWorld, E, COUNT),
    culture(Basic, "island", "island", PhysicalWorld, E, COUNT),
    culture(Basic, "cloud", "cloud", PhysicalWorld, E, COUNT),
    culture(Basic, "light", "light", PhysicalWorld, E, UNMARKED),
    culture(Basic, "dark", "dark", PhysicalWorld, P, UNMARKED),
    culture(Specialized, "gold", "gold", PhysicalWorld, E, UNMARKED),
    culture(Specialized, "iron", "iron", PhysicalWorld, E, UNMARKED),
    culture(Basic, "day", "day", Time, E, COUNT),
    culture(Basic, "year", "year", Time, E, COUNT),
    expressive(iconic(
        culture(Basic, "mother", "mother", Kinship, E, COUNT),
        Iconic::NurseryMother,
    )),
    expressive(iconic(
        culture(Basic, "father", "father", Kinship, E, COUNT),
        Iconic::NurseryFather,
    )),
    culture(Basic, "person", "person", Social, E, COUNT),
    culture(Basic, "people", "people, folk", Social, E, UNMARKED),
    culture(Specialized, "chief", "chief, king", Social, E, COUNT),
    culture(Everyday, "friend", "friend", Social, E, COUNT),
    culture(Everyday, "stranger", "stranger, guest", Social, E, COUNT),
    culture(Everyday, "village", "village", Social, E, COUNT),
    culture(Basic, "heart", "heart", Body, E, COUNT),
    culture(Basic, "life", "life", Body, E, UNMARKED),
    culture(Basic, "die", "to die", Body, V, VERB),
    culture(Basic, "tree", "tree", Agriculture, E, COUNT),
    culture(Basic, "seed", "seed", Agriculture, E, COUNT),
    culture(Everyday, "field", "field", Agriculture, E, COUNT),
    culture(Everyday, "grain", "grain", Agriculture, E, UNMARKED),
    culture(Everyday, "cattle", "cattle", Animals, E, UNMARKED),
    culture(Everyday, "horse", "horse", Animals, E, COUNT),
    culture(Basic, "food", "food", FoodDrink, E, UNMARKED),
    culture(Everyday, "bread", "bread", FoodDrink, E, UNMARKED),
    culture(Specialized, "beer", "beer", FoodDrink, E, UNMARKED),
    culture(Everyday, "cook", "to cook", FoodDrink, V, VERB),
    culture(Everyday, "cloth", "cloth", ClothingGrooming, E, UNMARKED),
    culture(Everyday, "weave", "to weave", ClothingGrooming, V, VERB),
    culture(Everyday, "needle", "needle", ClothingGrooming, E, COUNT),
    culture(Everyday, "wall", "wall", House, E, COUNT),
    culture(Everyday, "door", "door", House, E, COUNT),
    culture(Everyday, "knife", "knife", BasicActions, E, COUNT),
    culture(Everyday, "pot", "pot", BasicActions, E, COUNT),
    culture(Basic, "path", "path, road", Motion, E, COUNT),
    culture(Everyday, "boat", "boat", Motion, E, COUNT),
    culture(Everyday, "sail", "sail", Motion, E, COUNT),
    culture(Basic, "swim", "to swim", Motion, V, VERB),
    culture(Everyday, "war", "war", Warfare, E, COUNT),
    culture(Everyday, "spear", "spear", Warfare, E, COUNT),
    culture(Everyday, "bow", "bow", Warfare, E, COUNT),
    culture(Everyday, "shield", "shield", Warfare, E, COUNT),
    culture(Everyday, "fight", "to fight", Warfare, V, VERB),
    culture(Everyday, "hunt", "to hunt", Warfare, V, VERB),
    culture(Everyday, "fishing", "to fish", Warfare, V, VERB),
    culture(Everyday, "net", "net", Warfare, E, COUNT),
    culture(Everyday, "buy", "to buy", Possession, V, VERB),
    culture(Everyday, "sell", "to sell", Possession, V, VERB),
    culture(Specialized, "market", "market", Possession, E, COUNT),
    culture(Specialized, "law", "law, custom", Law, E, COUNT),
    culture(Everyday, "oath", "oath", Law, E, COUNT),
    culture(Everyday, "judge", "to judge", Law, V, VERB),
    culture(Specialized, "god", "god", Religion, E, COUNT),
    culture(Everyday, "spirit", "spirit", Religion, E, COUNT),
    culture(Specialized, "priest", "priest", Religion, E, COUNT),
    culture(Specialized, "sacrifice", "to sacrifice", Religion, V, VERB),
    culture(Everyday, "pray", "to pray", Religion, V, VERB),
    culture(Basic, "voice", "voice", Speech, E, COUNT),
    culture(Basic, "word", "word", Speech, E, COUNT),
    culture(Basic, "sing", "to sing", Speech, V, VERB),
    culture(Basic, "love", "to love", Emotions, V, VERB),
    culture(Basic, "fear", "to fear", Emotions, V, VERB),
    culture(Basic, "think", "to think", Cognition, V, VERB),
    // Later additions, appended so earlier concepts keep their places. Two
    // meanings every people has, then meanings a people has words for only
    // once it holds a craft, a way of life, or a founded faith
    // (`ideas::NEEDS`).
    culture(Basic, "scratch", "to scratch", BasicActions, V, VERB),
    culture(Everyday, "wealth", "wealth", Possession, E, UNMARKED),
    culture(Specialized, "bronze", "bronze", PhysicalWorld, E, UNMARKED),
    culture(Specialized, "smith", "smith", BasicActions, E, COUNT),
    culture(Everyday, "ride", "to ride", Motion, V, VERB),
    culture(Specialized, "saddle", "saddle", Motion, E, COUNT),
    culture(Everyday, "ship", "ship", Motion, E, COUNT),
    culture(Specialized, "write", "to write", Speech, V, VERB),
    culture(Specialized, "book", "book", Speech, E, COUNT),
    culture(
        Specialized,
        "letter",
        "letter (of writing)",
        Speech,
        E,
        COUNT,
    ),
    culture(Everyday, "till", "to till", Agriculture, V, VERB),
    culture(Everyday, "herd", "herd, flock", Animals, E, UNMARKED),
    culture(Specialized, "holy", "holy", Religion, P, UNMARKED),
    culture(Specialized, "sin", "sin", Religion, E, COUNT),
    culture(Specialized, "temple", "temple", Religion, E, COUNT),
    culture(Specialized, "prophet", "prophet", Religion, E, COUNT),
    culture(Specialized, "heaven", "heaven", Religion, E, UNMARKED),
    culture(Specialized, "demon", "demon", Religion, E, COUNT),
    culture(Specialized, "sorcerer", "sorcerer", Religion, E, COUNT),
    // Ordinary source meanings for grammaticalization, appended to keep IDs stable.
    culture(Basic, "many", "many", Quantity, P, UNMARKED),
    culture(Basic, "all", "all", Quantity, P, UNMARKED),
    culture(Basic, "finish", "to finish", BasicActions, V, VERB),
    culture(Basic, "have", "to have", Possession, V, VERB),
    culture(Basic, "1pl", "we, us", Function, F, PRONOUN),
    culture(Basic, "2pl", "you (plural)", Function, F, PRONOUN),
    culture(Basic, "3pl", "they, them", Function, F, PRONOUN),
    culture(
        Basic,
        "2sg-polite",
        "you (respectful singular)",
        Function,
        F,
        PRONOUN,
    ),
    culture(
        Basic,
        "1pl-inclusive",
        "we (including you)",
        Function,
        F,
        PRONOUN,
    ),
    culture(
        Basic,
        "1pl-exclusive",
        "we (excluding you)",
        Function,
        F,
        PRONOUN,
    ),
    // Meanings an author's own roots asked for, appended in the same way.
    culture(Everyday, "wolf", "wolf", Animals, E, COUNT),
    culture(Basic, "song", "song", Speech, E, COUNT),
    culture(Everyday, "peace", "peace", Warfare, E, UNMARKED),
    culture(Basic, "death", "death", Body, E, UNMARKED),
    culture(Basic, "dream", "dream", Body, E, COUNT),
    culture(Basic, "head", "head", Body, E, COUNT),
    culture(Basic, "land", "land, country", PhysicalWorld, E, COUNT),
];

/// A built-in lookup. Runtime meanings must be resolved in their world's table.
pub fn by_id(id: &str) -> Option<ConceptId> {
    CONCEPTS
        .iter()
        .position(|c| c.id == id)
        .map(|i| ConceptId(i as u32))
}

/// Pairs of concepts where one word plausibly comes to cover the other:
/// attested polysemies and semantic shifts such as sun/day, see/know,
/// this/he, sky/god, and shadow/spirit. Hand-curated after cross-linguistic
/// colexification patterns (CLICS) from memory, not checked against the
/// database. Links are symmetric.
pub static RELATED: &[(&str, &str)] = &[
    // The physical world and time.
    ("sun", "day"),
    ("light", "day"),
    ("fire", "light"),
    ("dark", "night"),
    ("black", "dark"),
    ("night", "yesterday"),
    ("river", "water"),
    ("sea", "water"),
    ("smoke", "cloud"),
    ("soil", "sand"),
    ("soil", "field"),
    ("hill", "mountain"),
    ("stone", "mountain"),
    ("wall", "stone"),
    // Religion and the unseen.
    ("sky", "god"),
    ("spirit", "wind"),
    ("shadow", "spirit"),
    ("life", "spirit"),
    ("chief", "god"),
    ("sky", "heaven"),
    ("spirit", "demon"),
    ("house", "temple"),
    // People and places.
    ("person", "people"),
    ("person", "3sg"),
    ("this", "3sg"),
    ("who", "what"),
    ("house", "village"),
    ("door", "mouth"),
    // The body.
    ("tooth", "horn"),
    ("skin", "cloth"),
    ("flesh", "food"),
    ("liver", "heart"),
    ("red", "blood"),
    // Plants and animals.
    ("tree", "wood"),
    ("seed", "grain"),
    ("seed", "egg"),
    ("fly", "bird"),
    ("ant", "louse"),
    ("cattle", "horse"),
    ("bread", "food"),
    ("cattle", "herd"),
    // Things.
    ("spear", "knife"),
    ("bow", "spear"),
    ("shield", "wall"),
    ("net", "rope"),
    ("sail", "cloth"),
    ("boat", "ship"),
    // English write and Greek graphein first meant "to scratch"; Latin
    // liber, "book", was bark, and English book is the beech.
    ("scratch", "write"),
    ("tree", "book"),
    // Actions.
    ("see", "know"),
    ("hear", "know"),
    ("think", "know"),
    ("eat", "bite"),
    ("drink", "suck"),
    ("go", "run"),
    ("go", "ride"),
    ("go", "come"),
    ("carry", "take"),
    ("take", "buy"),
    ("give", "sell"),
    ("hit", "fight"),
    ("fight", "hunt"),
    ("hunt", "fishing"),
    ("burn", "cook"),
    ("fall", "die"),
    ("cry", "sing"),
    ("say", "pray"),
    ("tie", "weave"),
    // Properties and speech.
    ("big", "long"),
    ("far", "long"),
    ("thick", "wide"),
    ("heavy", "hard"),
    ("good", "sweet"),
    ("word", "name"),
    ("word", "voice"),
    ("law", "word"),
];

/// How a derived word's meaning relates to its base's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Relation {
    /// A group of the base: person > people.
    Collective,
    /// One who does the base: pray > priest.
    Agent,
    /// Where the base happens: buy > market.
    Place,
    /// What the base is done with: hunt > spear.
    Instrument,
    /// What the base produces: weave > cloth.
    Result,
    /// To act with or on the base: fish > to fish.
    Action,
    /// The base as a state or affair: fight > war.
    Abstract,
}

impl Relation {
    pub const ALL: [Relation; 7] = [
        Relation::Collective,
        Relation::Agent,
        Relation::Place,
        Relation::Instrument,
        Relation::Result,
        Relation::Action,
        Relation::Abstract,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Relation::Collective => "collective",
            Relation::Agent => "agent",
            Relation::Place => "place",
            Relation::Instrument => "instrument",
            Relation::Result => "result",
            Relation::Action => "action",
            Relation::Abstract => "abstract",
        }
    }
}

/// Word families: where a language may build the second concept's word from
/// the first's. Listed so that every base comes before what derives from
/// it. Hand-picked from common derivational patterns; each language uses
/// each link only some of the time.
pub static FAMILIES: &[(&str, &str, Relation)] = &[
    ("person", "people", Relation::Collective),
    ("fish", "fishing", Relation::Action),
    ("fishing", "net", Relation::Instrument),
    ("fire", "cook", Relation::Action),
    ("eat", "food", Relation::Result),
    ("grain", "bread", Relation::Result),
    ("say", "word", Relation::Result),
    ("fight", "war", Relation::Abstract),
    ("fight", "shield", Relation::Instrument),
    ("hunt", "spear", Relation::Instrument),
    ("weave", "cloth", Relation::Result),
    ("buy", "market", Relation::Place),
    ("judge", "law", Relation::Result),
    ("pray", "priest", Relation::Agent),
    ("seed", "field", Relation::Place),
    ("sing", "song", Relation::Result),
    ("die", "death", Relation::Abstract),
];

/// Concepts a word for `concept` could plausibly extend to, or come from.
pub fn related(concept: &Concept) -> impl Iterator<Item = ConceptId> + '_ {
    RELATED.iter().filter_map(move |&(a, b)| {
        let other = if a == concept.id {
            b
        } else if b == concept.id {
            a
        } else {
            return None;
        };
        by_id(other)
    })
}

/// An index in one world's append-only meaning table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ConceptId(pub u32);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Derivation {
    pub base: String,
    pub relation: Relation,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Meaning {
    pub id: String,
    pub gloss: String,
    pub field: Field,
    pub class: Class,
    pub countable: bool,
    pub tier: Tier,
    pub from: Option<Derivation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeaningError {
    BadId,
    Taken,
    BadGloss,
    BadClass,
    UnknownBase,
}

impl MeaningError {
    pub fn status(self) -> &'static str {
        match self {
            Self::BadId => "bad-id",
            Self::Taken => "taken",
            Self::BadGloss => "bad-gloss",
            Self::BadClass => "bad-class",
            Self::UnknownBase => "unknown-base",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CustomConcept {
    concept: Concept,
    from: Option<(ConceptId, Relation)>,
}

/// Built-ins are borrowed; custom definitions belong to this world's replay.
/// Lexicons share immutable snapshots so lexical readers need no global state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConceptTable {
    custom: Option<Arc<Vec<CustomConcept>>>,
}

impl ConceptTable {
    fn customs(&self) -> &[CustomConcept] {
        self.custom.as_deref().map_or(&[], Vec::as_slice)
    }

    pub fn len(&self) -> usize {
        CONCEPTS.len() + self.customs().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn ids(&self) -> impl Iterator<Item = ConceptId> + use<> {
        (0..self.len()).map(|i| ConceptId(i as u32))
    }

    pub fn iter(&self) -> impl Iterator<Item = (ConceptId, &Concept)> {
        self.ids().map(|id| (id, &self[id]))
    }

    pub fn by_id(&self, id: &str) -> Option<ConceptId> {
        by_id(id).or_else(|| {
            self.customs()
                .iter()
                .position(|c| c.concept.id == id)
                .map(|i| ConceptId((CONCEPTS.len() + i) as u32))
        })
    }

    pub fn is_custom(&self, id: ConceptId) -> bool {
        id.0 as usize >= CONCEPTS.len()
    }

    pub fn derivation(&self, id: ConceptId) -> Option<(ConceptId, Relation)> {
        (id.0 as usize)
            .checked_sub(CONCEPTS.len())
            .and_then(|i| self.customs().get(i))
            .and_then(|c| c.from)
    }

    pub fn check(&self, meaning: &Meaning) -> Result<(), MeaningError> {
        if meaning.id.is_empty()
            || meaning.id.len() > 32
            || !meaning
                .id
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        {
            return Err(MeaningError::BadId);
        }
        if self.by_id(&meaning.id).is_some() {
            return Err(MeaningError::Taken);
        }
        if !(1..=40).contains(&meaning.gloss.chars().count()) || meaning.gloss.trim().is_empty() {
            return Err(MeaningError::BadGloss);
        }
        if meaning.class == Class::Function {
            return Err(MeaningError::BadClass);
        }
        if let Some(from) = &meaning.from
            && self
                .by_id(&from.base)
                .is_none_or(crate::pronouns::is_pronoun)
        {
            return Err(MeaningError::UnknownBase);
        }
        Ok(())
    }

    pub fn append(&mut self, meaning: Meaning) -> Result<ConceptId, MeaningError> {
        self.check(&meaning)?;
        let id = ConceptId(self.len() as u32);
        let from = meaning
            .from
            .map(|from| (self.by_id(&from.base).expect("checked base"), from.relation));
        Arc::make_mut(self.custom.get_or_insert_with(|| Arc::new(Vec::new()))).push(
            CustomConcept {
                concept: Concept {
                    id: Cow::Owned(meaning.id),
                    gloss: Cow::Owned(meaning.gloss),
                    field: meaning.field,
                    class: meaning.class,
                    categories: CategoryEligibility::for_class(meaning.class, meaning.countable),
                    stability: None,
                    tier: Some(meaning.tier),
                    iconic: None,
                    expressive: false,
                },
                from,
            },
        );
        Ok(id)
    }
}

impl std::ops::Index<ConceptId> for ConceptTable {
    type Output = Concept;

    fn index(&self, id: ConceptId) -> &Concept {
        let i = id.0 as usize;
        if i < CONCEPTS.len() {
            &CONCEPTS[i]
        } else {
            &self.customs()[i - CONCEPTS.len()].concept
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ids_are_unique() {
        let ids: HashSet<_> = CONCEPTS.iter().map(|c| c.id.as_ref()).collect();
        assert_eq!(ids.len(), CONCEPTS.len());
    }

    #[test]
    fn related_pairs_name_known_concepts() {
        for (a, b) in RELATED {
            assert!(by_id(a).is_some() && by_id(b).is_some(), "{a}/{b}");
            assert_ne!(a, b);
        }
        let table = ConceptTable::default();
        let sun: Vec<_> = related(&table[by_id("sun").unwrap()])
            .map(|c| table[c].id.as_ref())
            .collect();
        assert_eq!(sun, ["day"]);
    }

    #[test]
    fn families_name_known_concepts_with_bases_first() {
        let mut derived: Vec<&str> = Vec::new();
        for (base, word, _) in FAMILIES {
            assert!(
                by_id(base).is_some() && by_id(word).is_some(),
                "{base}/{word}"
            );
            assert!(!derived.contains(word), "{word} is derived twice");
            derived.push(word);
        }
        for (i, (base, _, _)) in FAMILIES.iter().enumerate() {
            assert!(
                !FAMILIES[i..].iter().any(|(_, w, _)| w == base),
                "{base} must be derived before it is used as a base"
            );
        }
    }

    #[test]
    fn core_list_is_ranks_one_to_one_hundred() {
        let ranks: Vec<u8> = CONCEPTS.iter().filter_map(|c| c.stability).collect();
        assert_eq!(ranks, (1..=100).collect::<Vec<_>>());
    }

    #[test]
    fn curated_compounds_and_namings_reference_known_concepts() {
        for &(modifier, head, target) in crate::coinage::COMPOUNDS {
            for id in [modifier, head, target] {
                assert!(by_id(id).is_some(), "missing compound concept '{id}'");
            }
        }
        for &id in crate::names::PLACES
            .iter()
            .chain(&crate::names::EPITHETS)
            .chain(&crate::names::PLACE_QUALITIES)
            .chain(&crate::names::COAST_THINGS)
            .chain(&[
                "head", "land", "soil", "heart", "people", "person", "child", "say", "wide", "big",
                "far", "new",
            ])
        {
            assert!(by_id(id).is_some(), "missing naming/renewal concept '{id}'");
        }
    }
}
