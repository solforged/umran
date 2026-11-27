//! Contact-aware language change simulator: communities, their sound
//! preferences, and their contacts drive sound change, borrowing, word
//! competition, splits, and language shift. See AGENTS.md for the model
//! and the design doc it links for plans and results.

#![deny(clippy::disallowed_methods)]

pub mod adapt;
pub mod causes;
pub mod change;
pub mod chronicle;
pub mod cities;
pub mod climate;
pub mod coinage;
pub mod compare;
pub mod concepts;
mod continental;
pub mod design;
pub mod diglossia;
pub mod doctrine;
pub mod ethos;
pub mod flavor;
pub mod fleets;
pub mod form;
pub mod gender;
pub mod geography;
pub mod grammar;
pub mod harmony;
pub mod ideas;
pub mod inflection;
pub mod inventory;
pub mod lake_names;
pub mod lakes;
pub mod laws;
pub mod lexicon;
pub mod livelihood;
mod math;
pub mod morphology;
pub mod names;
pub mod notation;
pub mod palettes;
pub mod phoneme;
pub mod phonotactics;
pub mod polity;
pub mod profile;
pub mod pronouns;
pub mod prosody;
pub mod provenance;
pub mod purism;
pub mod river_names;
mod rivers;
pub mod rng;
pub mod root;
pub mod sample;
pub mod schisms;
pub mod scripts;
pub mod seasons;
pub mod settlement;
mod spelling;
mod sphere;
pub mod tone;
pub mod typology;
pub mod variety;
pub mod wold;
pub mod world;

pub use causes::{Cause, Mechanism};
pub use change::{Env, Matcher, Rewrite, SoundChange, apply_all};
pub use chronicle::{
    Action, Chronicle, ENGINE_REVISION, FORMAT, HistoryPoint, LeftOut, ReadingRef, Recipe, Telling,
    TellingId,
};
pub use climate::{Climate, ClimateCause, ClimateChange, RegionClimate, ZoneClimate};
pub use concepts::{CONCEPTS, Class, Concept, FAMILIES, Field, Iconic, Relation, Tier};
pub use concepts::{ConceptId, ConceptTable, Derivation, Meaning, MeaningError};
pub use design::{Affix, AffixError, LanguageDesign, Root, RootError, Sound};
pub use diglossia::{Classical, Fixing, Vernacular};
pub use ethos::{Axis, Effect, Ethos, FoundingEthos, Pole, TemperCause};
pub use flavor::Flavor;
pub use fleets::{Fleet, Itinerary, Leg, TravelBy};
pub use form::{Form, Seg, Syllable};
pub use geography::{
    ClimateZone, GeographyVersion, Landmass, LandmassKind, Map, MapSize, Region, River, Terrain,
};
pub use grammar::{
    AdpositionOrder, Alignment, Category, Grammar, GrammarChoice, GrammarDesign, GrammarPrior,
    ModifierOrder, NominalForm,
};
pub use ideas::{Craft, Need, Religion, Revelation, SacredKind, SacredPlace};
pub use inventory::Inventory;
pub use laws::{Law, catalog};
pub use lexicon::{Entry, Event, Lexeme, LexemeId, Lexicon, Origin, Slot};
pub use livelihood::Livelihood;
pub use names::{ContinentName, GivenName, Name, NameStyle, Naming, PlaceName, PlaceOrigin};
pub use phoneme::{CATALOG, PhonemeId, Segment};
pub use phonotactics::Phonotactics;
pub use polity::{Challenge, Fall, Member, Rise, State};
pub use profile::{LongVowel, MorphologyKind, MorphologyPrior, SoundProfile, Spelling};
pub use prosody::{MinimalWord, StressRule};
pub use provenance::LoanCause;
pub use schisms::SchismCause;
pub use scripts::{
    ClauseKind, ClauseSpec, ClauseTense, Ductus, EncodedGlyph, Inscription, NounPhraseSpec, Script,
    ScriptDirection, ScriptKind,
};
pub use seasons::SeasonalHazard;
pub use variety::{Fork, Variety};
pub use world::{
    Community, Contact, ContactKind, Journey, Params, ShockKind, SimMode, World, WorldEvent,
};
pub mod meanings;
pub use meanings::WordBuild;
