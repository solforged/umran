// Names and explanations the views share: terrain and contact names, the
// kinds of event with their icons, the colour of a family, how a people
// came by a sound change or a land by a name, and plain explanations of
// the linguist's terms.

import {
  AudioLines,
  Blend,
  Castle,
  CircleX,
  CloudRain,
  CloudSunRain,
  Anchor,
  Crown,
  Expand,
  Feather,
  Flag,
  Flame,
  Footprints,
  GitFork,
  Handshake,
  Languages,
  MapPinned,
  Route,
  Split,
  Landmark,
  Sprout,
  BookOpen,
  Hammer,
  PenLine,
  ScrollText,
  Sparkles,
  Ship,
  UserRoundMinus,
  Unlink,
  Users,
  Wind,
  Waves,
  WholeWord,
  type LucideIcon,
} from "lucide-react";
import type { AgreementKind, AgreementRole, AgreementView, Alignment, Annal, ClimateView, Community, ContactKind, Ductus, Ethos, EthosAxis, Law, LawPreview, Livelihood, MeaningRelation, MeaningTier, Mechanism, Overview, PlaceExonym, PlaceName, PronounCase, ReadEngine, ReligionView, Rendering, RuleStatus, SchismCause, ScriptKind, Seasons, ShockKind, SimMode, StateView, StressRule, Tenet, Terrain, TravelLeg, WorldMap } from "./model";
import { YEARS } from "./model";
import { findAnnal } from "./history";

export const EVENT_KIND: Record<Annal["kind"], { icon: LucideIcon; name: string }> = {
  settlement: { icon: MapPinned, name: "A choice of homeland" },
  found: { icon: Flag, name: "A people appears" },
  split: { icon: GitFork, name: "A people parts" },
  migration: { icon: Footprints, name: "A people moves" },
  shift: { icon: Languages, name: "A people changes tongue" },
  contact: { icon: Handshake, name: "Peoples meet" },
  parted: { icon: Unlink, name: "Peoples part" },
  neighbours: { icon: Users, name: "Neighbours come and go" },
  conquest: { icon: Crown, name: "A conquest" },
  law: { icon: AudioLines, name: "A sound change" },
  spread: { icon: Expand, name: "A people spreads" },
  displaced: { icon: Wind, name: "A people is driven out" },
  hardship: { icon: CloudRain, name: "Hard times" },
  climate: { icon: CloudSunRain, name: "The weather turns" },
  "river-flow": { icon: Waves, name: "A river rises or fails" },
  drought: { icon: CloudSunRain, name: "The rains fail" },
  "hard-winter": { icon: CloudSunRain, name: "A hard winter" },
  flood: { icon: Waves, name: "A river floods its fields" },
  "fleet-built": { icon: Ship, name: "A people takes to the sea" },
  "fleet-lost": { icon: Anchor, name: "A fleet is lost" },
  "sea-route-opened": { icon: Ship, name: "A sea road opens" },
  livelihood: { icon: Sprout, name: "A new way of life" },
  ended: { icon: UserRoundMinus, name: "A people ends" },
  rose: { icon: Landmark, name: "A state rises" },
  fell: { icon: CircleX, name: "A state falls" },
  standard: { icon: Languages, name: "A standard language" },
  classical: { icon: ScrollText, name: "A classical language" },
  vernacular: { icon: PenLine, name: "Speech is written" },
  craft: { icon: Hammer, name: "A new craft" },
  faith: { icon: Sparkles, name: "A faith is founded" },
  conversion: { icon: Sparkles, name: "A people changes faith" },
  meaning: { icon: WholeWord, name: "A meaning changes" },
  respelling: { icon: BookOpen, name: "A spelling changes" },
  schism: { icon: Split, name: "A faith divides" },
  pilgrimage: { icon: Route, name: "Pilgrims cross the sea" },
  "holy-land": { icon: MapPinned, name: "A holy land changes hands" },
  city: { icon: Castle, name: "A great city grows" },
  koine: { icon: Blend, name: "A city's speech forms" },
  temper: { icon: Flame, name: "A people's temper turns" },
  grammar: { icon: Languages, name: "Grammar changes" },
  "pronoun-renewed": { icon: Languages, name: "A pronoun is renewed" },
  "pronoun-polite": { icon: Languages, name: "Polite address at court" },
  "pronoun-generalised": { icon: Languages, name: "Polite address becomes ordinary" },
  "pronoun-borrowed": { icon: Languages, name: "A pronoun is borrowed" },
  "class-emerged": { icon: Languages, name: "Noun classes form" },
  "class-merged": { icon: Languages, name: "Two noun classes merge" },
  "class-lost": { icon: Languages, name: "Noun classes are lost" },
  "harmony-gained": { icon: Languages, name: "Vowels come to agree" },
  "harmony-lost": { icon: Languages, name: "Vowel harmony fades" },
  "tone-gained": { icon: Languages, name: "Words take on tone" },
  "tone-lost": { icon: Languages, name: "Tone is lost" },
  coinage: { icon: Languages, name: "A word is made" },
  calque: { icon: Languages, name: "A word is translated" },
  "purist-reform": { icon: Languages, name: "Borrowed words are struck out" },
  "purist-replacement": { icon: Languages, name: "A native word is written" },
  "tenet-adopted": { icon: Sparkles, name: "A faith holds a teaching" },
  "tenet-disputed": { icon: Split, name: "A faith parts over a teaching" },
  "taboo-replacement": { icon: Sparkles, name: "A word is forbidden" },
  "meaning-defined": { icon: Feather, name: "The author names a meaning" },
  "word-authored": { icon: Feather, name: "The author gives a word" },
};

/// How one leg of a journey was travelled.
export const LEG_BY: Record<TravelLeg["by"], string> = {
  land: "overland",
  sea: "by sea",
  river: "by river",
};

export const TERRAIN_NAME: Record<Terrain, string> = {
  plains: "Plains",
  forest: "Forest",
  steppe: "Steppe",
  hills: "Hills",
  mountains: "Mountains",
  desert: "Desert",
  sea: "Sea",
};

/// Shared names for how peoples feed themselves, in cards and choices.
export const LIVELIHOOD_NAME: Record<Livelihood, string> = {
  foraging: "Foragers",
  herding: "Herders",
  farming: "Farmers",
};

/// What a way of life does to a people over the years, in the order the
/// engine weighs it: growth, how readily they move, how long they hold
/// together before parting (`livelihood.rs`).
export const LIVELIHOOD_DRIVES: Record<Livelihood, string> = {
  farming: "They grow fastest, move least, and hold together longest.",
  herding: "They move twice as readily as farmers and part sooner.",
  foraging: "Few and wandering; their bands part early.",
};

/// Standing (`power`) and openness to foreign words, the two leanings a
/// people is founded with besides its temper: the authored values and
/// their words. Standing is the floor of a people's prestige.
export const STANDING: { value: number; name: string }[] = [
  { value: 0.25, name: "of little account" },
  { value: 0.5, name: "of middling standing" },
  { value: 0.8, name: "renowned" },
];
export const STANDING_DRIVES = "Their prestige before numbers and might are counted. Prestige decides who can conquer whom, and whose words neighbours borrow.";
export const OPENNESS: { value: number; name: string }[] = [
  { value: 0.25, name: "guarded" },
  { value: 0.5, name: "ordinary" },
  { value: 0.85, name: "open" },
];
export const OPENNESS_DRIVES = "How readily they take in a neighbour's words. Only the open borrow even pronouns.";

export const CONTACT_NAME: Record<ContactKind, string> = {
  neighbours: "Neighbours",
  trade: "Trade",
  rule: "Rule",
  religion: "Religious contact",
  intermarriage: "Intermarriage",
};

export const RISE_NAME: Record<StateView["rise"], string> = {
  conquest: "through conquest",
  proclaimed: "by proclamation",
  "hard-times": "in answer to hard times",
  crowded: "after being crowded off their land",
  neighbour: "in answer to a stronger neighbouring state",
  comfort: "in a time of comfort",
};

export const FALL_NAME: Record<NonNullable<StateView["fall"]>, string> = {
  "rulers-ended": "its ruling people ended",
  "capital-lost": "it lost its capital",
  conquered: "it was conquered",
  collapsed: "it collapsed",
};

export const FAITH_HOW: Record<ReligionView["how"], string> = {
  troubles: "in a time of troubles",
  quiet: "in a quiet time",
  proclaimed: "proclaimed",
};

/// Why a faith divided, completing "It broke from its parent …".
export const SCHISM_CAUSE: Record<SchismCause, string> = {
  distance: "when its faithful lived too far from the first to keep one teaching",
  rule: "when a realm would answer to no church beyond its own",
  reform: "when the faithful no longer understood its sacred speech",
  succession: "in a quarrel over who should follow the founder",
};

export const SIM_MODE: Record<SimMode, { name: string; summary: string; drives: string }> = {
  full: {
    name: "Full history",
    summary: "Living society and speech",
    drives: "Peoples grow, part, move, conquer, and trade on their own, and sound laws and loans arise as history unfolds.",
  },
  "own-laws": {
    name: "Author's sound laws",
    summary: "Living society, your sound changes",
    drives: "Peoples, states, faiths, and loans unfold on their own, while only the sound laws you write or choose apply.",
  },
  guided: {
    name: "Guided history",
    summary: "Still borders, living speech",
    drives: "Peoples, borders, states, and weather stay still unless you decide otherwise, while languages still borrow, coin, and change sound.",
  },
  studio: {
    name: "Language studio",
    summary: "Still world and speech",
    drives: "Neither society nor sound changes unbidden. Years advance only to date the laws, words, and historical turns you choose.",
  },
};

export const SHOCK_KIND: Record<ShockKind, { name: string; drives: string }> = {
  famine: {
    name: "Famine",
    drives: "Cuts the harvest on this land, so its dwellers suffer hardship and grow restless or devout.",
  },
  plague: {
    name: "Pestilence",
    drives: "Strikes every people holding this land, thinning their numbers and testing their states and cities.",
  },
  drought: {
    name: "Failed rains",
    drives: "Parches fields and pasture on this land and records a seasonal drought in the chronicle.",
  },
  "hard-winter": {
    name: "Hard winter",
    drives: "Freezes herds and stores on this land and records a hard winter in the chronicle.",
  },
  flood: {
    name: "Great flood",
    drives: "Sweeps river-fed fields on this land and records a flood in the chronicle.",
  },
};

/// Where a language puts the stress of a word.
export const STRESS_RULE: Record<StressRule, string> = {
  initial: "on the first syllable",
  penult: "on the next to last syllable",
  final: "on the last syllable",
  weight: "on a heavy next-to-last syllable, otherwise the syllable before it; on the first syllable in a two-syllable word",
  free: "on a syllable specified separately for each word",
};

/// The kinds of meaning an author can add, as the catalog sorts them.
export const MEANING_CLASS = {
  count: "Counted thing (hearth, oar)",
  mass: "Uncounted stuff (ash, dusk)",
  event: "Action (to forge, to vow)",
  property: "Quality (sacred, bitter)",
} as const;

/// How bound a meaning is to a way of life, and what that drives (`concepts.rs` borrowability).
export const MEANING_TIER: Record<MeaningTier, { name: string; drives: string }> = {
  basic: { name: "Everyone's experience", drives: "Borrowed about as seldom as sun or mother; every people keeps its own word." },
  everyday: { name: "Ordinary life", drives: "Borrowed now and then, like bread or boat, when peoples trade and mix." },
  specialized: { name: "A craft, trade, or institution", drives: "Borrowed readily with the thing itself, like market, iron, or law." },
};

/// How a built word relates to the word it is built from (`Relation`).
export const MEANING_RELATION: Record<MeaningRelation, string> = {
  collective: "group of (person → people)",
  agent: "one who does it (pray → priest)",
  place: "place of it (seed → field)",
  instrument: "tool for it (fishing → net)",
  result: "what it yields (sing → song)",
  action: "doing it (fire → to cook)",
  abstract: "the idea of it (die → death)",
};

/// Why a line of the author's sound law was refused.
export const RULE_TROUBLE: Record<Exclude<RuleStatus, "ok">, string> = {
  empty: "",
  "bad-segment": "not a catalog sound",
  "unknown-term": "not a class the engine knows",
  "bad-shape": "cannot be read as a rule",
  unsupported: "beyond what a law can do here",
  "duplicate-stress": "stress is set twice",
};

/// What a changed name in a law preview names.
export const NAME_KIND: Record<LawPreview["names"][number]["kind"], string> = {
  language: "the language",
  people: "a people",
  state: "a state",
  land: "a land",
  river: "a river",
  lake: "a lake",
  exonym: "their name for",
  "river-exonym": "their name for the river",
  "lake-exonym": "their name for the lake",
  person: "a person",
};

/// A people's six leanings, in the order a card lists them.
export const ETHOS_AXES: EthosAxis[] = ["martial", "open", "pious", "hierarchical", "roving", "seaward"];

/// Each leaning's two ends, as a word for the people: [low, high].
export const ETHOS_POLES: Record<EthosAxis, [string, string]> = {
  martial: ["peaceable", "warlike"],
  open: ["insular", "welcoming"],
  pious: ["worldly", "devout"],
  hierarchical: ["egalitarian", "hierarchical"],
  roving: ["rooted", "restless"],
  seaward: ["landbound", "seagoing"],
};

/// What each end of a leaning drives in the engine (`ethos.rs` effects), as
/// [low, high]. The middle drives nothing beyond the ordinary.
export const ETHOS_DRIVES: Record<EthosAxis, [string, string]> = {
  martial: ["They seldom conquer, even when they could.", "They conquer weaker neighbours more readily."],
  open: ["They trade less, borrow fewer words, and keep their speech pure.", "They trade more, borrow words freely, and care little for purity."],
  pious: ["They are slow to found or take up a faith.", "They found faiths, convert, quarrel over doctrine, and go on pilgrimage."],
  hierarchical: ["They are slow to found a state or fix a standard speech.", "They found states and fix a standard speech more readily."],
  roving: ["They stay put, spread slowly, and hold together.", "They migrate, spread, and part more readily."],
  seaward: ["They seldom take to the sea.", "They learn seafaring and settle across the sea."],
};

/// Below this a leaning goes unremarked; below `STRONG` it is "somewhat".
export const MILD = 0.2;
/// Where the engine records a people's temper turning.
export const STRONG = 0.5;

/// A people's temper in a few words, strongest leaning first.
export function temperament(ethos: Ethos, most = 3): string[] {
  return ETHOS_AXES.filter((axis) => Math.abs(ethos[axis]) >= MILD)
    .sort((a, b) => Math.abs(ethos[b]) - Math.abs(ethos[a]))
    .slice(0, most)
    .map((axis) => `${Math.abs(ethos[axis]) < STRONG ? "somewhat " : ""}${ETHOS_POLES[axis][ethos[axis] > 0 ? 1 : 0]}`);
}

/// How a language found a word for a craft or a faith.
export function renderingOrigin(rendering: Rendering): string {
  switch (rendering.how) {
    case "borrowed":
      return rendering.from === null ? "borrowed" : `borrowed from ${rendering.from}`;
    case "kept":
      return rendering.from === null ? "kept" : `kept from ${rendering.from}`;
    case "stretched":
      return rendering.from === null ? "meaning extended" : `stretched from “${rendering.from}”`;
    case "built":
      return rendering.from === null ? "built from another word" : `built on ${rendering.from}`;
    case "coined":
      return "new word";
    case "inherited":
      return "inherited";
  }
}

/// A colour for the `n`th family or root, far from its neighbours in hue.
/// OKLCH keeps every hue at the same perceived lightness (`--hue-light`),
/// so green and yellow names read as well as red ones, by day or lamplight.
export function hue(n: number): string {
  return `oklch(var(--hue-light) 0.13 ${Math.round((n * 137.508) % 360)})`;
}

/// When and how people `c` came to have sound change `law`: before their
/// speech parted from its parent's, from a neighbour, or of themselves.
export function howCame(law: Law, c: Community, overview: Overview): string {
  const year = `year ${law.generation * YEARS}`;
  const variety = overview.varieties[c.variety];
  if (variety.forkedAt !== null && variety.parent !== null && law.generation <= variety.forkedAt) {
    return `${year}, before their speech parted from ${overview.varieties[variety.parent].name}`;
  }
  if (law.from !== null) {
    const source = overview.communities.find((k) => k.variety === law.from);
    return `${year}, spreading from ${source ? `the ${source.name}` : overview.varieties[law.from].name}`;
  }
  return `${year}, arising among them`;
}

/// How a land came by one of its names, given the name before it.
export function howNamed(name: PlaceName, before: PlaceName | undefined, overview: Overview): string {
  const meaning = `“${name.meaning}”`;
  switch (name.origin) {
    case "coined": {
      const by = name.by === null ? null : overview.communities[name.by]?.name;
      return `${meaning}, named in ${name.language}${by ? ` by the ${by}` : ""}`;
    }
    case "borrowed":
      return `${meaning}, ${before ? `${before.spelled} ` : ""}as ${name.language} heard it`;
    case "inherited":
      return `came down into ${name.language}`;
    case "kept":
      return `kept when its people took up ${name.language}`;
  }
}

const SEASON_COLD = ["mild all year", "a marked cold season", "a long hard winter"] as const;
const SEASON_RAIN: Record<Seasons["wet"], string> = {
  none: "rain at any time",
  summer: "rain in summer",
  winter: "rain in winter",
  monsoon: "a monsoon",
};

export function seasonalPhrase(seasons: Seasons): string {
  const cold = SEASON_COLD[seasons.amplitude < 0.25 ? 0 : seasons.amplitude < 0.5 ? 1 : 2];
  return [cold, SEASON_RAIN[seasons.wet], ...(seasons.floods ? ["its river floods its fields"] : [])].join("; ");
}

/// The engine's departure from usual weather, without implying casualties.
export function weatherDeparture(zone: ClimateView["zones"][number]): string {
  const changes = [
    zone.wetness < -0.04 ? "drier" : zone.wetness > 0.04 ? "wetter" : "",
    zone.warmth < -0.04 ? "colder" : zone.warmth > 0.04 ? "warmer" : "",
  ].filter(Boolean);
  if (!changes.length) return "near usual";
  const degree = zone.severity >= 3 ? "much " : zone.severity === 0 ? "slightly " : "";
  return `${degree}${changes.join(" and ")} than usual`;
}

/// The linguist's terms the encyclopedia uses, each in a sentence or two.
export const TERMS = {
  state:
    "A realm organized around a ruling people and a capital city, fed by tribute from the peoples it rules. Over time, its court’s speech can become a standard language.",
  "standard language":
    "A form of speech treated as a shared model, here the language of a state’s court. Kindred dialects tend to take up its sounds and words, while the standard itself changes more slowly.",
  "dialect levelling":
    "Dialect differences become less marked as speakers in contact adopt shared forms. Here related dialects can converge on a court standard’s sounds and words.",
  purism:
    "Guarding a language against foreign words, favouring words made from its own resources instead. Here a purist court makes its standard less open to borrowing.",
  "own words":
    "Meanings expressed with a native word used for that meaning alone. Loans come from other languages; shared words are also the main word for another meaning.",
  "sound law":
    "A regular change in pronunciation affecting words with the same sounds in the same conditions. Here a change also respects the language’s minimum word size and never removes a word’s last vowel.",
  isogloss:
    "A line on a map marking where a feature of speech stops: one side says it one way, the other side another.",
  wave: "A sound change passing from one community to its neighbours, rather than being inherited. Waves are why dialects share changes their ancestor never had.",
  cognate: "Words in related languages that come down from the same word in their common ancestor.",
  "language shift":
    "A community giving up its own language for another, usually a more prestigious one. Traces of the old language often survive in the new one.",
  substrate:
    "Traces left in a language by the one its speakers spoke before a shift: an accent, a few words, sound habits.",
  exonym: "What outsiders call a people or place, as opposed to what they call themselves.",
  family: "Languages that descend from one ancestor language.",
  "way of life":
    "How a people gets its food: gathering and hunting, keeping herds, or farming. Farming feeds many more people on each land, helping farmers’ languages spread over those of foragers.",
  temper:
    "A people’s settled bent: how warlike, welcoming, devout, hierarchical, restless, and seagoing it is. Peoples inherit it, take on the leanings of those around them, and change in answer to hardship, comfort, and other events. It shapes how readily they fight, trade, borrow, convert, organize, wander, and take to the sea.",
  "sacred language":
    "A language kept for a religion’s teaching and worship. Here its words and sounds stay as they were at the founding, even as the followers’ speech changes.",
  pejoration:
    "A word’s meaning becoming worse. A new faith may use an older word for a god to mean a demon.",
  "learned word":
    "A word borrowed through study or formal tradition, often from a classical or sacred language. French fragile was borrowed from Latin beside frêle, which French inherited from the same Latin source.",
  schism:
    "A faith dividing into branches that each claim the true teaching, as Christianity did between Rome and Constantinople, and again at the Reformation.",
  pilgrimage:
    "A journey to a holy place. Pilgrims meet speakers of other tongues on the road and at the shrine, and carry words home.",
  stress:
    "The prominence of one syllable, heard through a combination of pitch, duration, loudness, and vowel quality. Its position can affect sound change.",
  geminate:
    "A long, or doubled, consonant, as the tt in Italian fatto “done”. Many arise when one consonant assimilates to the next, as Latin factum became fatto.",
  clusivity:
    "Whether “we” includes the person spoken to. Many languages, such as Tagalog and Malay, have one word for “we, including you” and another for “we, but not you”.",
  koiné:
    "The new speech that forms where speakers of related dialects or languages crowd together, keeping what most of them share and dropping what few do. Hellenistic Greek and early London English formed this way.",
  diglossia:
    "Different varieties used for different purposes: a high variety for formal settings and an everyday variety for ordinary life. Here the high variety is preserved while everyday speech changes.",
  "classical language":
    "A language preserved for learned or literary use after everyday speech has changed. Here a court standard is fixed by grammarians or when its state falls.",
  vernacular:
    "The everyday speech of a community. It can be written while a classical or sacred language remains in formal use. Here its speakers begin writing their own speech in place of the high language.",
  doublet:
    "Two words in one language that ultimately come from the same source by different routes. French frêle and fragile are a doublet: one inherited, the other learned from Latin.",
  "given name":
    "A personal name used to call someone, such as Wulfstan. Here names come from the language’s words and change with its sounds.",
  "dithematic name":
    "A given name made of two meaningful parts, like Wulf-stan, “wolf-stone”. The parts may later wear down until their meanings are hard to hear.",
  "spelling vs pronunciation":
    "Writing can keep an older form after speech changes. English knight still writes sounds that are no longer said; respelling brings writing closer to speech again.",
  "meaning extension by livelihood":
    "A familiar word taking on a meaning shaped by how people live. Herders may count wealth in cattle: Latin pecunia, “money”, comes from pecus, “cattle”.",
  "minimal word": "The lower size limit for sound change. Founding and borrowed words may already be shorter; sound change cannot shorten them further.",
  "heavy syllable": "A syllable with two units of weight, or moras: here a long vowel or a short vowel followed by a closing consonant.",
  affix: "A meaningful piece attached to a word: a prefix before the stem or a suffix after it.",
  "root and pattern": "Words built by fitting a consonant root into a pattern of vowels and, sometimes, other sounds.",
  paradigm: "The related grammatical forms of one word, such as its singular and plural.",
  particle: "A separate word with a grammatical job, such as marking past time.",
  productive: "Available for making new forms, rather than surviving only in particular old words.",
  "grammatical contrast": "An audible difference that distinguishes a grammatical category; it may be carried by a stem change, affix, or separate word.",
  grammaticalization: "A word or construction developing a grammatical role; here an ordinary lexical word also supplies a separate marker.",
  fusion: "A separate grammatical word becoming attached to its neighbour.",
  analogy: "A form changing to follow a pattern found in other forms.",
  ergative: "Grammatical alignment that treats the subject of an intransitive verb and the object of a transitive verb alike, while marking the transitive agent separately, as in Basque and Sumerian.",
  abjad: "A writing system whose main letters stand for consonants, leaving short vowels unwritten or marked with optional points, as in Phoenician and Aramaic.",
  abugida: "A writing system in which each consonant sign carries an inherent vowel, while other vowels or a bare consonant are shown by attached marks, as in Brahmi and Ge'ez.",
  syllabary: "A writing system whose unit signs stand for whole syllables rather than single consonants and vowels, as in Linear B and Japanese kana.",
  IPA: "International Phonetic Alphabet: symbols for speech sounds.",
} as const;

export type Term = keyof typeof TERMS;


export const MECHANISM_NAME: Record<Mechanism, string> = {
  hardship: "after hard times",
  crowding: "pressed for land",
  "stronger-neighbour": "under pressure from a stronger neighbour",
  climate: "as the weather turned",
  craft: "with a craft learned",
  conquest: "after a conquest",
  city: "as the city grew",
  court: "at court",
  "word-need": "for want of a word",
  contact: "after a meeting",
  pilgrimage: "along a pilgrim road",
  "unfaithful-holder": "against an unfaithful holder",
  "foreign-prestige": "against a prouder neighbour's tongue",
  "religious-revival": "in a revival of the faith",
  "purist-norm": "by the purists' rule",
  doctrine: "by its teaching",
};

/// A faith's teaching on each tenet, as [held, rejected].
export const TENET_TEACHING: Record<Tenet, [string, string]> = {
  "sacred-language": ["scripture read in the sacred tongue", "scripture taught in the people's speech"],
  images: ["images venerated", "images forbidden"],
  hierarchy: ["an order of priests", "no order of priests"],
  purity: ["strict rules of purity", "little care for purity"],
  pilgrimage: ["pilgrimage", "no pilgrimage"],
  monasticism: ["withdrawal from the world honoured", "withdrawal from the world frowned on"],
};

export function faithTeaching(religion: ReligionView): string | null {
  const teaching = religion.doctrine
    .filter((p) => Math.abs(p.stance) >= 0.15)
    .map((p) => TENET_TEACHING[p.tenet][p.stance > 0 ? 0 : 1]).join("; ");
  return teaching || null;
}

export const TENET_NOUN: Record<Tenet, string> = {
  "sacred-language": "the sacred tongue",
  images: "images",
  hierarchy: "the priesthood",
  purity: "purity",
  pilgrimage: "pilgrimage",
  monasticism: "withdrawal from the world",
};

export const WORD_ORDER_PHRASE = {
  SOV: { choice: "the verb last", prose: "The verb comes last", summary: "Verb last" },
  SVO: { choice: "the verb between", prose: "The verb comes between", summary: "Verb between" },
  VSO: { choice: "the verb first", prose: "The verb comes first", summary: "Verb first" },
} as const;

export const MARKING_PHRASE = {
  case: { choice: "mark the object", prose: "the object has a grammatical marker", summary: "object marked" },
  order: { choice: "let word order distinguish the roles", prose: "word order distinguishes subject and object", summary: "roles shown by word order" },
} as const;

export const POSSESSOR_PHRASE = {
  before: { choice: "the possessor first (“child — fish”)", prose: "the possessor comes before", summary: "possessor before" },
  after: { choice: "the possessor last (“fish — child”)", prose: "the possessor comes after", summary: "possessor after" },
} as const;

export const ALIGNMENT_PHRASE: Record<Alignment, { choice: string; prose: string; summary: string }> = {
  accusative: { choice: "nominative and accusative (mark the object)", prose: "nominative and accusative alignment groups subjects together", summary: "accusative alignment" },
  ergative: { choice: "ergative and absolutive (mark the transitive agent)", prose: "ergative alignment marks the transitive agent", summary: "ergative alignment" },
};

export const SCRIPT_KIND_INFO: Record<ScriptKind, { name: string; article: string; summary: string }> = {
  alphabet: { name: "Alphabet", article: "an alphabet", summary: "Separate signs for consonants and vowels." },
  abjad: { name: "Abjad", article: "an abjad", summary: "Consonant letters, with vowel carrier at word onset and long-vowel letters." },
  abugida: { name: "Abugida", article: "an abugida", summary: "Consonant signs carrying an inherent vowel, with diacritics for other vowels and bare codas." },
  syllabary: { name: "Syllabary", article: "a syllabary", summary: "Unit signs for consonant-vowel syllables alongside bare coda signs." },
};

export const DUCTUS_NAME: Record<Ductus, string> = {
  chiselled: "chiselled epigraphic strokes",
  reed: "slanted reed-pen strokes",
  barred: "letters hung beneath a head-bar",
  rounded: "curved bowls and arches",
};

/** What the pronouns do about the object, beside the nouns. */
export const PRONOUN_CASE_PHRASE: Record<PronounCase, string | null> = {
  none: null,
  "like-nouns": "The pronouns mark the object as the nouns do",
  ahead: "The object marker has fused onto pronouns. Nouns still use a separate word",
  relic: "The nouns have lost their object marking, but the pronouns keep theirs, as English keeps me and him",
};

/** What the pronouns do about possession, beside the nouns' genitive. */
export const POSSESSIVE_PHRASE: Record<PronounCase, string | null> = {
  none: null,
  "like-nouns": "A pronoun names its owner's possession as a noun does, with the same genitive",
  ahead: "Pronouns have their own possessive forms. Nouns still use a separate genitive word, as English my beside of",
  relic: "The nouns have lost their genitive, but the pronouns keep possessive forms, as English my and his",
};

/** What the verb says about who acts, or whom it is done to, by stage and pro-drop. */
export function agreementPhrase({ role, stage, proDrop }: AgreementView): string | null {
  if (stage === "none") return null;
  if (role === "subject") {
    if (stage === "clitic") return "The subject pronoun is said as a clitic leaning on the verb, shortened, and stands free only for emphasis, as French je";
    return proDrop
      ? "The verb carries a person affix that says who acts, so the pronoun is left out unless it is stressed, as in Spanish"
      : "The verb carries a person affix that says who acts, beside the pronoun, as German -e, -st, -t";
  }
  if (role === "object") {
    if (stage === "clitic") return "The object pronoun is said as a clitic on the verb, as Spanish lo in lo veo";
    return proDrop
      ? "The verb carries an affix for its object too, so the object pronoun is left out, as in Swahili"
      : "The verb carries an affix for its object too, beside the object pronoun";
  }
  if (stage === "clitic") return "A possessor pronoun is said as a clitic leaning on the thing possessed, as Persian -am in ketāb-am";
  return proDrop
    ? "The possessed noun carries a person affix that names its owner, so the pronoun is left out, as Turkish ev-im “my house”"
    : "The possessed noun carries a person affix that names its owner, beside the pronoun";
}

const SUBJECT_STEP: Record<AgreementKind, string> = {
  clitics: "the pronouns became clitics on the verb",
  affixes: "the clitics fused into person affixes",
  "pro-drop": "the pronoun fell silent before the verb",
  loss: "the affixes wore away and the pronoun returned",
};
const OBJECT_STEP: Record<AgreementKind, string> = {
  clitics: "the object pronouns became clitics on the verb",
  affixes: "the object clitics fused into affixes",
  "pro-drop": "the object pronoun fell silent beside the verb",
  loss: "the object affixes wore away and the pronoun returned",
};
const POSSESSOR_STEP: Record<AgreementKind, string> = {
  clitics: "the possessor pronouns became clitics on the thing possessed",
  affixes: "the possessor clitics fused into affixes on the noun",
  "pro-drop": "the possessor pronoun fell silent beside the noun",
  loss: "the possessive affixes wore away and the pronoun returned",
};
export function agreementStep(role: AgreementRole, kind: AgreementKind): string {
  return (role === "subject" ? SUBJECT_STEP : role === "object" ? OBJECT_STEP : POSSESSOR_STEP)[kind];
}

/// The chronicle's quiet apparatus shares its nouns with cards and the book.
export const CHRONICLE = {
  first: "The first peoples",
  rose: "A state rises",
  fell: "A state falls",
  conquest: "A conquest",
  faith: "A faith is founded",
  classical: "A classical language",
  also: "Also that year",
  alsoEra: "Also in these years",
  weather: "the weather turned",
  neighbours: ["pair of neighbours", "pairs of neighbours"],
  lands: ["land", "lands"],
  contact: ["meeting", "meetings"],
  parted: ["parting", "partings"],
  rivers: ["river changed", "rivers changed"],
  temper: ["temper turned", "tempers turned"],
  law: ["sound change", "sound changes"],
  grammar: ["grammar change", "grammar changes"],
  meaning: ["meaning changed", "meanings changed"],
  respelling: ["spelling changed", "spellings changed"],
  speech: "In speech",
  words: ["new word", "new words"],
} as const;

export function countWord(count: number): string {
  return ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"][count] ?? count.toLocaleString();
}

/// `text` with its first letter capitalized, to open a sentence.
export function capitalized(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

export const FAITH_NAME = { action: "Found a faith", kind: "A faith", plural: "Faiths" } as const;
export const PEOPLE_NAME = "People";

export function peoplePhrases(ended: Community["ended"]) {
  return ended === null
    ? { land: "Where they live", homeland: "Their heart is", livelihood: "How they live", speech: "What they speak", lastSpeech: "" }
    : { land: "Where they lived", homeland: "Their last homeland was", livelihood: "How they lived", speech: "What they spoke", lastSpeech: "Their last recorded speech was " };
}

export function unnamedName(kind: string, prose = false): string {
  const lower = kind.toLowerCase();
  const plural = lower === "plains" || lower === "hills" || lower === "mountains";
  return prose ? `${plural ? "" : "an "}unnamed ${lower}` : `Unnamed ${lower}`;
}

export function landLabel(overview: Overview, map: WorldMap, region: number, prose = false): string {
  return overview.places.find((p) => p.region === region)?.names.at(-1)?.spelled ??
    unnamedName(TERRAIN_NAME[map.regions[region].terrain], prose);
}

type NamedSite = { id: number; terrain: string; center: [number, number] };

/// Distinguish namesakes by terrain, then position among those on like terrain.
/// Longitude differences wrap at the date line. Ordinals resolve remaining ties,
/// and count only the tied namesakes, never the map's internal identifiers.
function geographicQualifier(sites: NamedSite[], id: number): string {
  const site = sites.find((other) => other.id === id)!;
  const alike = sites.filter((other) => other.terrain === site.terrain);
  if (alike.length === 1) return site.terrain;
  const directions = alike.map((other) => {
    let east = 0;
    let north = 0;
    for (const peer of alike) {
      east += ((other.center[0] - peer.center[0] + 540) % 360) - 180;
      north += other.center[1] - peer.center[1];
    }
    const direction = Math.abs(east) < 1e-9 && Math.abs(north) < 1e-9 ? "central"
      : Math.abs(north) >= Math.abs(east) ? (north > 0 ? "northern" : "southern")
      : east > 0 ? "eastern" : "western";
    return { id: other.id, direction };
  });
  const direction = directions.find((other) => other.id === id)!.direction;
  const tied = directions.filter((other) => other.direction === direction).sort((a, b) => a.id - b.id);
  return `${direction} ${site.terrain}${tied.length > 1 ? `, ${tied.findIndex((other) => other.id === id) + 1}` : ""}`;
}

type Nearest = { name: string; steps: number };
const NEAREST = new WeakMap<Overview, WeakMap<WorldMap, (Nearest | undefined)[]>>();

/// The nearest named land to every region, over land only, so an unnamed
/// place is found as a traveller would give directions to it. Computed
/// once per reading of the world, from every named land at once.
function nearestNamed(overview: Overview, map: WorldMap): (Nearest | undefined)[] {
  const cached = NEAREST.get(overview)?.get(map);
  if (cached) return cached;
  const nearest: (Nearest | undefined)[] = new Array(map.regions.length);
  let frontier: number[] = [];
  for (const place of overview.places) {
    const name = place.names.at(-1)?.spelled;
    if (name && map.regions[place.region]) { nearest[place.region] = { name, steps: 0 }; frontier.push(place.region); }
  }
  for (let steps = 1; frontier.length; steps++) {
    const next: number[] = [];
    for (const region of frontier) {
      for (const neighbour of map.regions[region].neighbours ?? []) {
        if (nearest[neighbour] || map.regions[neighbour]?.terrain === "sea") continue;
        nearest[neighbour] = { name: nearest[region]!.name, steps };
        next.push(neighbour);
      }
    }
    frontier = next;
  }
  const byMap = NEAREST.get(overview) ?? new WeakMap();
  byMap.set(map, nearest);
  NEAREST.set(overview, byMap);
  return nearest;
}

/// The named land nearest any of `regions`; on a tie, the earlier region.
function namedNear(nearest: (Nearest | undefined)[], regions: readonly number[]): Nearest | undefined {
  let best: Nearest | undefined;
  for (const region of regions) {
    const found = nearest[region];
    if (found && (!best || found.steps < best.steps)) best = found;
  }
  return best;
}

/// An unnamed place is placed by the named land nearest it ("Unnamed
/// river by Īnip", or "near Īnip" when other land lies between); position
/// tells apart only those placed by the same land.
function unnamedLabel(name: string, sites: (NamedSite & { near: Nearest | undefined })[], id: number): string {
  const near = sites.find((site) => site.id === id)!.near;
  const tied = sites.filter((site) => site.near?.name === near?.name);
  const label = near ? `${name} ${near.steps > 1 ? "near" : "by"} ${near.name}` : name;
  return tied.length > 1 ? `${label} (${geographicQualifier(tied, id)})` : label;
}

/// Reading labels identify subjects without changing their recorded names.
/// Compare the spellings this reading actually shows, not unrelated old names
/// or exonyms. A language's own list supplies its namesakes explicitly.
export function landCardLabel(overview: Overview, map: WorldMap, region: number, name = landLabel(overview, map, region), namesakes?: readonly number[]): string {
  if (namesakes === undefined && !overview.places.find((place) => place.region === region)?.names.length) {
    const nearest = nearestNamed(overview, map);
    const terrain = map.regions[region].terrain;
    const sites = map.regions.filter((other) => other.terrain === terrain && nearest[other.id]?.steps !== 0).map((other) => ({
      id: other.id, center: other.center, terrain: TERRAIN_NAME[terrain].toLowerCase(), near: namedNear(nearest, [other.id]),
    }));
    return unnamedLabel(name, sites, region);
  }
  const regions = new Set(namesakes ?? overview.places.filter((place) => place.names.at(-1)?.spelled === name).map((place) => place.region));
  regions.add(region);
  if (regions.size === 1) return name;
  const sites = [...regions].map((id) => ({ id, center: map.regions[id].center, terrain: TERRAIN_NAME[map.regions[id].terrain].toLowerCase() }));
  return `${name} (${geographicQualifier(sites, region)})`;
}

/// Namesake peoples are told apart by the land at their heart, as the
/// Visigoths of Aquitaine were; a number only when that land is unnamed or
/// shared too.
export function peopleLabel(overview: Overview, id: number): string {
  const people = overview.communities[id];
  if (!people) return "An unrecorded people";
  const namesakes = overview.communities.filter((other) => other.name === people.name);
  if (namesakes.length < 2) return people.name;
  const heart = (c: Community) => overview.places.find((place) => place.region === c.region)?.names.at(-1)?.spelled;
  const land = heart(people);
  return land && namesakes.filter((other) => heart(other) === land).length === 1
    ? `${people.name} of ${land}` : `${people.name} (people ${id + 1})`;
}

export function stateLabel(overview: Overview, id: number): string {
  const state = overview.states[id];
  if (!state) return "An unrecorded state";
  const related = overview.states.filter((other) => other.id !== id && (other.name === state.name || other.rulers === state.rulers));
  if (!related.length) return state.name;
  const qualifier = related.some((other) => other.rose === state.rose) ? `state ${id + 1}, founded ${state.rose * YEARS}` : `founded ${state.rose * YEARS}`;
  return `${state.name} (${qualifier})`;
}

export function continentLabel(overview: Overview, map: WorldMap, landmass: number): string {
  const mass = map.landmasses[landmass];
  const name = overview.continents.find((continent) => continent.landmass === landmass)?.name?.name ?? unnamedName(mass.kind);
  const sites = map.landmasses.filter((other) =>
    (overview.continents.find((continent) => continent.landmass === other.id)?.name?.name ?? unnamedName(other.kind)) === name)
    .map((other) => ({ id: other.id, terrain: other.kind, center: map.regions[other.anchor].center }));
  return sites.length > 1 ? `${name} (${geographicQualifier(sites, landmass)})` : name;
}

/// A weather zone has no name of its own; call it after its first named
/// land, as a traveller would, or else by where it lies on its continent.
export function weatherZoneLabel(id: number, overview: Overview, map: WorldMap): string {
  const regions = map.climateZones[id]?.regions ?? [];
  const named = regions.find((r) => overview.places.some((p) => p.region === r && p.names.length > 0));
  if (named !== undefined) return `The weather around ${landCardLabel(overview, map, named)}`;
  const first = map.regions[regions[0]];
  const mass = first?.landmass === null || first === undefined ? undefined : map.landmasses[first.landmass];
  if (!mass) return "The weather of unnamed lands";
  const [longitude, latitude] = map.regions[mass.anchor].center;
  const lon = longitude * Math.PI / 180, lat = latitude * Math.PI / 180;
  // An area-weighted spherical centroid does not jump across the chart seam.
  const centroid = regions.reduce(([x, y, z], regionId) => {
    const region = map.regions[regionId];
    const l = region.center[0] * Math.PI / 180, p = region.center[1] * Math.PI / 180;
    return [
      x + region.areaKm2 * Math.cos(p) * Math.cos(l),
      y + region.areaKm2 * Math.cos(p) * Math.sin(l),
      z + region.areaKm2 * Math.sin(p),
    ];
  }, [0, 0, 0]);
  const [x, y, z] = centroid;
  const east = -x * Math.sin(lon) + y * Math.cos(lon);
  const north = -x * Math.sin(lat) * Math.cos(lon) - y * Math.sin(lat) * Math.sin(lon) + z * Math.cos(lat);
  const toward = x * Math.cos(lat) * Math.cos(lon) + y * Math.cos(lat) * Math.sin(lon) + z * Math.sin(lat);
  const bearingLength = Math.hypot(east, north), centerLength = Math.hypot(x, y, z);
  const distanceKm = Math.atan2(bearingLength, toward) * map.radiusKm;
  // Balanced/antipodal districts and a polar anchor have no unique bearing.
  const side = centerLength < 1e-6 || Math.abs(latitude) > 89.999 || (toward < 0 && bearingLength < centerLength * 1e-9) ? "lands"
    : distanceKm < 100 ? "heart"
    : `${north > Math.abs(east) / 2 ? "north" : north < -Math.abs(east) / 2 ? "south" : ""}${Math.abs(east) > Math.abs(north) / 2 ? (east > 0 ? "-east" : "-west") : ""}`.replace(/^-/, "");
  const continent = overview.continents.find((c) => c.landmass === mass.id)?.name?.name;
  return continent ? `The weather of ${continent}’s ${side}`
    : side === "lands" ? "The weather of unnamed lands" : `The weather of the ${side} of an unnamed land`;
}

export function cityLabel(overview: Overview, map: WorldMap, city: Overview["cities"][number]): string {
  const regions = [...new Set(overview.cities.filter((other) => other.name.name === city.name.name).map((other) => other.region))];
  const sites = regions.map((id) => ({ id, center: map.regions[id].center, terrain: TERRAIN_NAME[map.regions[id].terrain].toLowerCase() }));
  return sites.length > 1 ? `${city.name.name} (${geographicQualifier(sites, city.region)})` : city.name.name;
}

/// A river's or lake's present name, told apart from namesakes by where it
/// lies. `names` holds every river's or every lake's names, in map order.
/// An unnamed river is placed by the named land nearest its mouth, a lake
/// by its shores.
export function waterLabel(overview: Overview, names: { names: { spelled: string }[] }[], map: WorldMap, kind: "river" | "lake", id: number): string {
  const named = (other: number) => names[other]?.names.at(-1)?.spelled;
  const name = named(id) ?? unnamedName(kind);
  const waters = kind === "river"
    ? map.rivers.map((river) => ({ id: river.id, region: river.course[0], lands: [...river.course].reverse() }))
    : map.lakes.map((lake) => ({ id: lake.id, region: lake.regions[0], lands: lake.regions }));
  const site = (water: (typeof waters)[number]) =>
    ({ id: water.id, center: map.regions[water.region].center, terrain: TERRAIN_NAME[map.regions[water.region].terrain].toLowerCase() });
  if (named(id) === undefined) {
    const nearest = nearestNamed(overview, map);
    return unnamedLabel(name, waters.filter((water) => named(water.id) === undefined)
      .map((water) => ({ ...site(water), near: namedNear(nearest, water.lands) })), id);
  }
  const sites = waters.filter((other) => named(other.id) === name).map(site);
  return sites.length > 1 ? `${name} (${kind === "river" ? "from " : ""}${geographicQualifier(sites, id)})` : name;
}

/// Languages' names for a land, grouped by how they spell it, those that
/// say it as its holders do last; within a group, the earliest hearing.
export function otherNames(exonyms: PlaceExonym[], own: string | undefined) {
  const groups = new Map<string, { spelled: string; ipa: string; heard: number; once: string | null; same: boolean; varieties: number[] }>();
  for (const x of exonyms) {
    const group = groups.get(x.spelled);
    if (!group) {
      groups.set(x.spelled, { spelled: x.spelled, ipa: x.ipa, heard: x.heard, once: x.once, same: x.spelled === own, varieties: [x.variety] });
    } else {
      if (!group.varieties.includes(x.variety)) group.varieties.push(x.variety);
      if (x.heard < group.heard) Object.assign(group, { heard: x.heard, once: x.once });
    }
  }
  return [...groups.values()].sort((a, b) => Number(a.same) - Number(b.same) || a.heard - b.heard);
}

/** The recorded trigger, including grouped individual entries, not a guessed cause. */
export function causePhrase(annal: Annal, overview: Overview): { trigger: Annal; text: string } | null {
  if (!annal.cause) return null;
  const trigger = findAnnal(overview.annals, `world:${annal.cause.event}`);
  if (!trigger) return null;
  const year = trigger.generation * YEARS;
  const place = trigger.lands.length ? overview.places.find((p) => p.region === trigger.lands[0])?.names.filter((n) => n.since <= trigger.generation).at(-1)?.spelled : undefined;
  const where = place ? ` in ${place}` : "";
  let text: string;
  switch (annal.cause.mechanism) {
    case "hardship": text = `after hard times${where} in ${year}`; break;
    case "stronger-neighbour": text = `under pressure from a stronger neighbour, after ${trigger.kind === "contact" || trigger.kind === "neighbours" ? "their meeting" : trigger.kind === "rose" ? "a state rose" : "the recorded event"} in ${year}`; break;
    case "city": text = `after the city grew in ${year}`; break;
    default: text = `${MECHANISM_NAME[annal.cause.mechanism]} in ${year}`;
  }
  return { trigger, text };
}
