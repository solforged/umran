//! Browser facade over `umran-sim`: the history lives here, and the
//! browser asks for presentation-ready views of any generation as JSON.

mod annals;
mod desk;
mod drift;
mod evidence;
mod extract;
mod frozen;
mod law_preview;
mod meanings;
mod notebook;
mod phrasebook;
mod provenance;
mod takeout;

use annals::{Annal, annals};
use notebook::{Document, Note, Subject};
use provenance::{LoanCauseView, cause_view, origin_cause};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::{cell::RefCell, rc::Rc};
use umran_sim::climate::ClimateCause;
use umran_sim::compare::intelligibility;
use umran_sim::concepts::{Concept, by_id, related};
use umran_sim::geography::{
    GeographyVersion, KM_PER_UNIT, LandmassKind, Map, RIVER_TRAVEL_FLOW, River, angular_distance,
    geographic,
};
use umran_sim::grammar::{
    Agreement, AgreementForm, AgreementKind, AgreementRole, AgreementStage, Category,
    GrammarChoice, GrammarEntry, GrammarEvent, Marker as GrammarMarker, MarkerKind, MarkerOrigin,
    PossessorOrder, Side, WordOrder,
};
use umran_sim::ideas::{NEEDS, Need, SacredKind};
use umran_sim::morphology::Slot;
use umran_sim::names::{Name, PlaceName, PlaceOrigin};
use umran_sim::phoneme::{Backness, Manner, Secondary};
use umran_sim::schisms::{BranchNaming, HolyLand, Pilgrimage, SchismCause};
use umran_sim::{
    Action, CATALOG, CONCEPTS, Challenge, Chronicle, Craft, ENGINE_REVISION, Event, Fall, Flavor,
    Form, HistoryPoint, Lexeme, LexemeId, Livelihood, MapSize, NameStyle, Origin, PhonemeId,
    ReadingRef, Revelation, Rise, StressRule, TellingId, Terrain, World, WorldEvent,
};
use umran_sim::{LanguageDesign, MorphologyKind, Naming, Segment, Variety};
use wasm_bindgen::prelude::*;

/// Years in a generation. `model.ts` mirrors it.
pub(crate) const YEARS: u32 = 25;

/// The browser-facing history; `Bench` holds the logic so it can be tested
/// natively, where `JsValue` is unavailable.
#[wasm_bindgen]
pub struct Workbench {
    bench: Bench,
}

#[wasm_bindgen]
impl Workbench {
    /// A new history whose map `size` ("small", "medium", "large", or "vast") is
    /// drawn from `seed`.
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32, size: &str) -> Result<Workbench, JsValue> {
        Ok(Workbench {
            bench: Bench::new(seed, size).map_err(fail)?,
        })
    }

    #[wasm_bindgen(js_name = withGeography)]
    pub fn with_geography(seed: u32, size: &str, geography: &str) -> Result<Workbench, JsValue> {
        Ok(Workbench {
            bench: Bench::with_geography(seed, size, geography).map_err(fail)?,
        })
    }

    #[wasm_bindgen(js_name = foundingDraft)]
    pub fn founding_draft(&self) -> Result<Workbench, JsValue> {
        Ok(Workbench {
            bench: self.bench.founding_draft().map_err(fail)?,
        })
    }

    pub fn load(json: &str) -> Result<Workbench, JsValue> {
        Ok(Workbench {
            bench: Bench::load(json).map_err(fail)?,
        })
    }

    pub fn save(&self) -> Result<String, JsValue> {
        self.bench.save().map_err(fail)
    }

    pub fn decisions(&self) -> Result<String, JsValue> {
        self.bench.decisions().map_err(fail)
    }

    pub fn title(&self) -> Option<String> {
        self.bench.title().map(str::to_owned)
    }

    pub fn author(&self) -> Option<String> {
        self.bench.author().map(str::to_owned)
    }

    #[wasm_bindgen(js_name = setTitle)]
    pub fn set_title(&mut self, title: &str) {
        self.bench.set_title(title);
    }

    #[wasm_bindgen(js_name = setAuthor)]
    pub fn set_author(&mut self, author: &str) {
        self.bench.set_author(author);
    }

    pub fn notebook(&self) -> Result<String, JsValue> {
        to_json(&self.bench.notebook).map_err(fail)
    }

    #[wasm_bindgen(js_name = saveNote)]
    pub fn save_note(&mut self, note: &str) -> Result<(), JsValue> {
        self.bench.save_note(note).map_err(fail)
    }

    #[wasm_bindgen(js_name = resolveNote)]
    pub fn resolve_note(&self, id: &str) -> Result<String, JsValue> {
        self.bench.resolve_note(id).map_err(fail)
    }

    #[wasm_bindgen(js_name = removeNote)]
    pub fn remove_note(&mut self, id: &str) {
        self.bench.remove_note(id);
    }

    pub fn catalog() -> Result<String, JsValue> {
        Bench::catalog().map_err(fail)
    }

    /// A preset resolved into an editable design.
    pub fn design(preset: &str, seed: u32) -> Result<String, JsValue> {
        Bench::design(preset, seed).map_err(fail)
    }

    #[wasm_bindgen(js_name = frequencyDesign)]
    pub fn frequency_design(seed: u32, consonants: u8, vowels: u8) -> Result<String, JsValue> {
        Bench::frequency_design(seed, consonants, vowels).map_err(fail)
    }

    /// The catalog of meanings a founding language has words for.
    pub fn concepts() -> Result<String, JsValue> {
        Bench::concepts().map_err(fail)
    }

    /// Reads an author's roots, one per line, against a design: each line's
    /// verdict and the design with the accepted roots merged in.
    #[wasm_bindgen(js_name = checkRoots)]
    pub fn check_roots(design: &str, text: &str, meanings: &str) -> Result<String, JsValue> {
        Bench::check_roots(design, text, meanings).map_err(fail)
    }

    /// Sample words from a design, and the names its people would take,
    /// without founding anything.
    pub fn preview(design: &str, seed: u32, naming: &str) -> Result<String, JsValue> {
        Bench::preview(design, seed, naming).map_err(fail)
    }

    #[wasm_bindgen(js_name = foundingPreview)]
    pub fn founding_preview(&self) -> Result<String, JsValue> {
        self.bench.founding_preview().map_err(fail)
    }

    #[wasm_bindgen(js_name = foundingTraits)]
    pub fn founding_traits(&self, community: f64) -> Result<String, JsValue> {
        self.bench
            .founding_traits(entity_id(community).map_err(fail)?)
            .map_err(fail)
    }

    #[wasm_bindgen(js_name = foundingSites)]
    pub fn founding_sites(&self, region: f64, count: f64) -> Result<String, JsValue> {
        if !region.is_finite()
            || region < 0.0
            || region.fract() != 0.0
            || region >= self.bench.chronicle.latest().map.regions.len() as f64
        {
            return Err(fail("Choose a valid homeland region.".into()));
        }
        if !count.is_finite() || count.fract() != 0.0 || !(1.0..=12.0).contains(&count) {
            return Err(fail("Choose between 1 and 12 founding sites.".into()));
        }
        self.bench
            .founding_sites(region as usize, count as usize)
            .map_err(fail)
    }

    pub fn act(&mut self, action: &str) -> Result<(), JsValue> {
        self.bench.act(action).map_err(fail)
    }

    #[wasm_bindgen(js_name = actAt)]
    pub fn act_at(&mut self, point: &str, mutation: u32, action: &str) -> Result<(), JsValue> {
        self.bench.act_at(point, mutation, action).map_err(fail)
    }

    pub fn retell(
        &mut self,
        telling: TellingId,
        mutation: u32,
        decision: usize,
        action: &str,
    ) -> Result<String, JsValue> {
        self.bench
            .retell(telling, mutation, decision, action)
            .map_err(fail)
    }

    pub fn previous(&self, reading: &str) -> Result<String, JsValue> {
        self.bench.previous(reading).map_err(fail)
    }

    pub fn read(&self, telling: u32, point: &str) -> Result<ReadView, JsValue> {
        Ok(ReadView {
            bench: self.bench.scope(telling, point).map_err(fail)?,
        })
    }

    pub fn rename(&mut self, telling: u32, name: &str) -> Result<(), JsValue> {
        self.bench.rename(telling, name).map_err(fail)
    }

    #[wasm_bindgen(js_name = putAway)]
    pub fn put_away(&mut self, telling: u32, away: bool) -> Result<(), JsValue> {
        self.bench.put_away(telling, away).map_err(fail)
    }

    #[wasm_bindgen(js_name = removeTelling)]
    pub fn remove_telling(&mut self, telling: u32) -> Result<(), JsValue> {
        self.bench.remove_telling(telling).map_err(fail)
    }

    #[wasm_bindgen(js_name = setOwnLaws)]
    pub fn set_own_laws(&mut self, own_laws: bool) -> Result<(), JsValue> {
        self.bench.set_own_laws(own_laws).map_err(fail)
    }

    pub fn compare(&self, left: u32, right: u32, generation: u32) -> Result<String, JsValue> {
        self.bench.compare(left, right, generation).map_err(fail)
    }

    #[wasm_bindgen(js_name = untilAt)]
    pub fn until_at(&mut self, reading: &str, mutation: u32, limit: u32) -> Result<u32, JsValue> {
        self.bench.until_at(reading, mutation, limit).map_err(fail)
    }

    #[wasm_bindgen(js_name = runUntilEvent)]
    pub fn run_until_event(&mut self, limit: u32) -> u32 {
        self.bench.run_until_event(limit)
    }

    pub fn branch(&mut self, generation: u32) {
        self.bench.branch(generation)
    }

    /// Takes up a telling set aside, setting the present one aside.
    pub fn restore(&mut self, index: TellingId) -> Result<(), JsValue> {
        self.bench.restore(index).map_err(fail)
    }

    pub fn latest(&self) -> u32 {
        self.bench.latest()
    }

    pub fn overview(&mut self, generation: u32) -> Result<String, JsValue> {
        self.bench.overview(generation).map_err(fail)
    }

    #[wasm_bindgen(js_name = overviewAt)]
    pub fn overview_at(&mut self, point: &str) -> Result<String, JsValue> {
        self.bench.overview_at(point).map_err(fail)
    }

    pub fn settlement(
        &self,
        point: &str,
        community: f64,
        intent: &str,
        share: f32,
        destination: i32,
    ) -> Result<String, JsValue> {
        self.bench
            .settlement(
                point,
                entity_id(community).map_err(fail)?,
                intent,
                share,
                destination,
            )
            .map_err(fail)
    }

    #[wasm_bindgen(js_name = contactReach)]
    pub fn contact_reach(
        &self,
        point: &str,
        a: f64,
        b: f64,
        contact: &str,
    ) -> Result<String, JsValue> {
        self.bench
            .contact_reach(
                point,
                entity_id(a).map_err(fail)?,
                entity_id(b).map_err(fail)?,
                contact,
            )
            .map_err(fail)
    }

    #[wasm_bindgen(js_name = lawChoices)]
    pub fn law_choices(&self, point: &str, variety: f64) -> Result<String, JsValue> {
        self.bench
            .law_choices(point, entity_id(variety).map_err(fail)?)
            .map_err(fail)
    }

    pub fn lexicon(&mut self, generation: u32, variety: f64) -> Result<String, JsValue> {
        self.bench
            .lexicon(generation, entity_id(variety).map_err(fail)?)
            .map_err(fail)
    }

    pub fn kin(&mut self, generation: u32, variety: f64) -> Result<String, JsValue> {
        self.bench
            .kin(generation, entity_id(variety).map_err(fail)?)
            .map_err(fail)
    }

    #[wasm_bindgen(js_name = soundChart)]
    pub fn sound_chart(&mut self, generation: u32, variety: f64) -> Result<String, JsValue> {
        self.bench
            .sound_chart(generation, entity_id(variety).map_err(fail)?)
            .map_err(fail)
    }

    pub fn word(
        &mut self,
        generation: u32,
        variety: f64,
        concept: &str,
    ) -> Result<String, JsValue> {
        self.bench
            .word(generation, entity_id(variety).map_err(fail)?, concept)
            .map_err(fail)
    }

    pub fn story(&mut self, generation: u32, subject: &str) -> Result<String, JsValue> {
        self.bench.story(generation, subject).map_err(fail)
    }

    /// The land: regions with their spherical boundaries and terrain.
    pub fn map(&self) -> Result<String, JsValue> {
        self.bench.map().map_err(fail)
    }

    /// The generator's initial supercontinent, ten drift steps, and drawn coasts.
    pub fn forming(&self) -> Result<String, JsValue> {
        self.bench.forming().map_err(fail)
    }

    /// The climate and feeding capacities at `generation`.
    pub fn climate(&mut self, generation: u32) -> Result<String, JsValue> {
        self.bench.climate(generation).map_err(fail)
    }

    /// A river's names and local forms at `generation`.
    pub fn river(&mut self, generation: u32, id: f64) -> Result<String, JsValue> {
        self.bench
            .river(generation, entity_id(id).map_err(fail)?)
            .map_err(fail)
    }

    /// A lake's names and local forms at `generation`.
    pub fn lake(&mut self, generation: u32, id: f64) -> Result<String, JsValue> {
        self.bench
            .lake(generation, entity_id(id).map_err(fail)?)
            .map_err(fail)
    }

    /// Every living people's word for `concept`, grouped by common root.
    #[wasm_bindgen(js_name = wordMap)]
    pub fn word_map(&mut self, generation: u32, concept: &str) -> Result<String, JsValue> {
        self.bench.word_map(generation, concept).map_err(fail)
    }
}

/// A scoped read capability. Every view resolves IDs within this telling and,
/// when supplied, at the same exact position within a year.
#[wasm_bindgen]
pub struct ReadView {
    bench: Rc<RefCell<Bench>>,
}
#[wasm_bindgen]
impl ReadView {
    pub fn latest(&self) -> u32 {
        self.bench.borrow().latest()
    }
    pub fn decisions(&self) -> Result<String, JsValue> {
        self.bench.borrow().decisions().map_err(fail)
    }
    pub fn overview(&mut self, generation: u32) -> Result<String, JsValue> {
        self.bench.borrow_mut().overview(generation).map_err(fail)
    }
    #[wasm_bindgen(js_name = overviewAt)]
    pub fn overview_at(&mut self, point: &str) -> Result<String, JsValue> {
        self.bench.borrow_mut().overview_at(point).map_err(fail)
    }
    pub fn settlement(
        &self,
        point: &str,
        community: f64,
        intent: &str,
        share: f32,
        destination: i32,
    ) -> Result<String, JsValue> {
        self.bench
            .borrow()
            .settlement(
                point,
                entity_id(community).map_err(fail)?,
                intent,
                share,
                destination,
            )
            .map_err(fail)
    }
    #[wasm_bindgen(js_name = contactReach)]
    pub fn contact_reach(
        &self,
        point: &str,
        a: f64,
        b: f64,
        contact: &str,
    ) -> Result<String, JsValue> {
        self.bench
            .borrow()
            .contact_reach(
                point,
                entity_id(a).map_err(fail)?,
                entity_id(b).map_err(fail)?,
                contact,
            )
            .map_err(fail)
    }
    #[wasm_bindgen(js_name = lawChoices)]
    pub fn law_choices(&self, point: &str, variety: f64) -> Result<String, JsValue> {
        self.bench
            .borrow()
            .law_choices(point, entity_id(variety).map_err(fail)?)
            .map_err(fail)
    }
    pub fn lexicon(&mut self, generation: u32, variety: f64) -> Result<String, JsValue> {
        self.bench
            .borrow_mut()
            .lexicon(generation, entity_id(variety).map_err(fail)?)
            .map_err(fail)
    }
    pub fn kin(&mut self, generation: u32, variety: f64) -> Result<String, JsValue> {
        self.bench
            .borrow_mut()
            .kin(generation, entity_id(variety).map_err(fail)?)
            .map_err(fail)
    }
    #[wasm_bindgen(js_name = soundChart)]
    pub fn sound_chart(&mut self, generation: u32, variety: f64) -> Result<String, JsValue> {
        self.bench
            .borrow_mut()
            .sound_chart(generation, entity_id(variety).map_err(fail)?)
            .map_err(fail)
    }
    pub fn word(
        &mut self,
        generation: u32,
        variety: f64,
        concept: &str,
    ) -> Result<String, JsValue> {
        self.bench
            .borrow_mut()
            .word(generation, entity_id(variety).map_err(fail)?, concept)
            .map_err(fail)
    }
    pub fn story(&mut self, generation: u32, subject: &str) -> Result<String, JsValue> {
        self.bench
            .borrow_mut()
            .story(generation, subject)
            .map_err(fail)
    }
    pub fn climate(&mut self, generation: u32) -> Result<String, JsValue> {
        self.bench.borrow_mut().climate(generation).map_err(fail)
    }
    pub fn river(&mut self, generation: u32, id: f64) -> Result<String, JsValue> {
        self.bench
            .borrow_mut()
            .river(generation, entity_id(id).map_err(fail)?)
            .map_err(fail)
    }
    pub fn lake(&mut self, generation: u32, id: f64) -> Result<String, JsValue> {
        self.bench
            .borrow_mut()
            .lake(generation, entity_id(id).map_err(fail)?)
            .map_err(fail)
    }
    pub fn map(&self) -> Result<String, JsValue> {
        self.bench.borrow().map().map_err(fail)
    }
    pub fn forming(&self) -> Result<String, JsValue> {
        self.bench.borrow().forming().map_err(fail)
    }
    #[wasm_bindgen(js_name = wordMap)]
    pub fn word_map(&mut self, generation: u32, concept: &str) -> Result<String, JsValue> {
        self.bench
            .borrow_mut()
            .word_map(generation, concept)
            .map_err(fail)
    }
}

struct CachedReading {
    telling: TellingId,
    point: String,
    mutation: u32,
    bench: Rc<RefCell<Bench>>,
}

/// One authored constraint, with links to its original (ungrouped) annals.
#[derive(Serialize)]
pub struct DecisionView {
    pub index: usize,
    pub generation: u32,
    pub kind: &'static str,
    pub text: String,
    pub people: Vec<usize>,
    /// The resulting language for founding, settlement, or shift.
    pub variety: Option<usize>,
    pub annals: Vec<String>,
    /// A law the author wrote, as written, for the law form to begin from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub law: Option<LawDraft>,
    /// A founding as it was decided, design and all, for the sound
    /// designer to begin from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub founding: Option<Action>,
}

/// A written law's title, rules, and language.
#[derive(Serialize)]
pub struct LawDraft {
    pub title: String,
    pub source: String,
    pub variety: usize,
}

/// A loaded save's stamp, the engine revisions that wrote its history
/// before that one, and its action logs as loaded. A recipe replays exactly
/// only on the revision that wrote it, so the stamp moves to this engine's
/// only once this engine has written history into it.
struct Provenance {
    revision: u32,
    earlier: Vec<u32>,
    logs: Vec<(TellingId, Vec<Action>)>,
}

pub struct Bench {
    chronicle: Chronicle,
    notebook: Vec<Note>,
    title: Option<String>,
    author: Option<String>,
    /// Invalidates previews even when two decisions happen in the same year.
    mutation: u32,
    /// The last world requested, so repeated views of one generation do not
    /// replay it again.
    cached: Option<World>,
    /// Where a loaded save came from. A new world has none.
    provenance: Option<Rc<Provenance>>,
    /// An exact, read-only view. All language and word queries share it.
    fixed: Option<(HistoryPoint, World)>,
    readings: RefCell<Vec<CachedReading>>,
}

impl Bench {
    pub fn new(seed: u32, size: &str) -> Result<Bench, String> {
        Self::new_with_geography(seed, size, GeographyVersion::CURRENT)
    }

    /// Generate the recipe's geography without replaying its authored history.
    pub fn with_geography(seed: u32, size: &str, geography: &str) -> Result<Bench, String> {
        let geography: GeographyVersion =
            serde_json::from_value(serde_json::Value::String(geography.into()))
                .map_err(|_| format!("Unknown geography version: {geography}."))?;
        Self::new_with_geography(seed, size, geography)
    }

    fn new_with_geography(
        seed: u32,
        size: &str,
        geography: GeographyVersion,
    ) -> Result<Bench, String> {
        let map: MapSize = serde_json::from_value(serde_json::Value::String(size.into()))
            .map_err(|_| format!("Unknown world size: {size}."))?;
        Ok(Bench {
            chronicle: Chronicle::with_geography(u64::from(seed), map, geography),
            notebook: Vec::new(),
            title: None,
            author: None,
            mutation: 0,
            cached: None,
            provenance: None,
            fixed: None,
            readings: RefCell::default(),
        })
    }

    /// Copy an unpeopled founding base, sharing its immutable generated map.
    pub fn founding_draft(&self) -> Result<Bench, String> {
        if self.chronicle.tellings().len() != 1 || !self.chronicle.actions().is_empty() {
            return Err("A founding draft needs an untouched world.".into());
        }
        Ok(Bench {
            chronicle: self.chronicle.clone(),
            notebook: Vec::new(),
            title: None,
            author: None,
            mutation: 0,
            cached: None,
            provenance: self.provenance.clone(),
            fixed: None,
            readings: RefCell::default(),
        })
    }

    /// Restores a saved recipe.
    pub fn load(json: &str) -> Result<Bench, String> {
        let document: Document = serde_json::from_str(json).map_err(|e| {
            // A newer engine's save may hold what this one cannot even parse.
            serde_json::from_str::<serde_json::Value>(json)
                .ok()
                .and_then(|save| u32::try_from(save["revision"].as_u64()?).ok())
                .and_then(umran_sim::Recipe::from_newer_engine)
                .unwrap_or_else(|| format!("Not an Umran save: {e}"))
        })?;
        let recipe = document.recipe;
        let chronicle = Chronicle::from_recipe(&recipe)?;
        let provenance = Provenance {
            revision: recipe.revision,
            earlier: document.earlier_revisions,
            logs: recipe
                .tellings
                .into_iter()
                .map(|telling| (telling.id, telling.actions))
                .collect(),
        };
        Ok(Bench {
            chronicle,
            notebook: document.notebook,
            title: document.title,
            author: document.author,
            mutation: 0,
            cached: None,
            provenance: Some(Rc::new(provenance)),
            fixed: None,
            readings: RefCell::default(),
        })
    }

    pub fn save(&self) -> Result<String, String> {
        serde_json::to_string_pretty(&self.document()).map_err(|e| e.to_string())
    }

    /// The save as a document: the recipe under its stamp, with the notes,
    /// the title, and the author.
    fn document(&self) -> Document {
        let mut recipe = self.chronicle.recipe();
        let (revision, earlier_revisions) = self.stamp();
        recipe.revision = revision;
        Document {
            recipe,
            notebook: self.notebook.clone(),
            title: self.title.clone(),
            author: self.author.clone(),
            earlier_revisions,
            frozen: None,
        }
    }

    /// The revision a save made now is stamped with, and the revisions that
    /// wrote its history before that one, oldest first. A save loaded from
    /// another revision keeps its stamp while its action logs stand as
    /// loaded: a title or a note changes nothing a replay reads. Once this
    /// engine has written history into it, the stamp is this engine's and
    /// the old one joins the earlier revisions.
    fn stamp(&self) -> (u32, Vec<u32>) {
        let Some(loaded) = &self.provenance else {
            return (ENGINE_REVISION, Vec::new());
        };
        let mut earlier = loaded.earlier.clone();
        if loaded.revision == ENGINE_REVISION {
            return (ENGINE_REVISION, earlier);
        }
        let tellings = self.chronicle.tellings();
        let unwritten = tellings.len() == loaded.logs.len()
            && tellings
                .iter()
                .zip(&loaded.logs)
                .all(|(now, (id, actions))| now.id == *id && now.actions == *actions);
        if unwritten {
            return (loaded.revision, earlier);
        }
        if earlier.last() != Some(&loaded.revision) {
            earlier.push(loaded.revision);
        }
        (ENGINE_REVISION, earlier)
    }

    /// The revision the loaded save was stamped with, if not this engine's.
    fn saved_revision(&self) -> Option<u32> {
        self.provenance
            .as_ref()
            .map(|loaded| loaded.revision)
            .filter(|revision| *revision != ENGINE_REVISION)
    }

    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    pub fn author(&self) -> Option<&str> {
        self.author.as_deref()
    }

    pub fn set_title(&mut self, title: &str) {
        self.title = (!title.is_empty()).then(|| title.to_owned());
        self.readings.get_mut().clear();
    }

    pub fn set_author(&mut self, author: &str) {
        self.author = (!author.is_empty()).then(|| author.to_owned());
        self.readings.get_mut().clear();
    }

    /// Authored decisions through this reading, including empty event ranges.
    pub fn decisions(&self) -> Result<String, String> {
        let world = self
            .fixed
            .as_ref()
            .map_or_else(|| self.chronicle.latest(), |(_, world)| world);
        to_json(&self.decision_views(world))
    }

    fn decision_views(&self, world: &World) -> Vec<DecisionView> {
        Self::decisions_of(self.chronicle.actions(), world)
    }

    /// The decisions among `actions`, as `world`, which they made, tells them.
    fn decisions_of(actions: &[Action], world: &World) -> Vec<DecisionView> {
        let mut generation = 0;
        let mut actions = actions.iter().enumerate();
        let mut views = Vec::with_capacity(world.decisions.len());
        for decision in &world.decisions {
            let (_, action) = actions
                .find(|(index, action)| {
                    if let Action::Run { generations } = action {
                        generation += generations;
                    }
                    *index == decision.action
                })
                .expect("a recorded decision has an action");
            let name = |c| world.community_name_at(c, generation);
            let spoken = |c: usize| {
                world.events[decision.events.end..]
                    .iter()
                    .find_map(|(_, event)| match event {
                        WorldEvent::Shift {
                            community, from, ..
                        } if *community == c => Some(*from),
                        _ => None,
                    })
                    .unwrap_or(world.communities[c].variety)
            };
            let speakers_of = |target: usize| -> Vec<usize> {
                world.events[..decision.events.start]
                    .iter()
                    .filter_map(|(_, event)| match event {
                        WorldEvent::Found { community } => Some(*community),
                        WorldEvent::Split { daughter, .. } => Some(*daughter),
                        _ => None,
                    })
                    .filter(|&c| {
                        spoken(c) == target
                            && !world.events[..decision.events.start].iter().any(
                                |(_, event)| matches!(event, WorldEvent::Ended { community, .. } if *community == c),
                            )
                    })
                    .collect()
            };
            let (kind, text, people, variety) = match action {
                Action::Found { .. } | Action::FoundRelated { .. } => {
                    let c = decision
                        .events
                        .clone()
                        .find_map(|position| match world.events[position].1 {
                            WorldEvent::Found { community } => Some(community),
                            _ => None,
                        })
                        .expect("founding records its people");
                    match action {
                        Action::FoundRelated { source, .. } => (
                            "found-related",
                            format!(
                                "The *{}* were founded with speech inherited from the *{}*.",
                                name(c),
                                name(*source)
                            ),
                            vec![*source, c],
                            Some(spoken(c)),
                        ),
                        _ => (
                            "found",
                            format!("The *{}* were founded.", name(c)),
                            vec![c],
                            Some(spoken(c)),
                        ),
                    }
                }
                Action::Settle { choice } => {
                    use umran_sim::settlement::SettlementIntent;
                    let destination = choice.destination + 1;
                    let text = match choice.intent {
                        SettlementIntent::Partition => format!(
                            "The *{}* divided their lands, assigning {:.0}% of their people to land {destination}.",
                            name(choice.community),
                            choice.share * 100.0
                        ),
                        SettlementIntent::Settlers => format!(
                            "{:.0}% of the *{}* were sent to settle land {destination}.",
                            choice.share * 100.0,
                            name(choice.community)
                        ),
                        SettlementIntent::Migration => format!(
                            "The *{}* were moved together to land {destination}.",
                            name(choice.community)
                        ),
                    };
                    let daughter = decision.events.clone().find_map(|position| {
                        match &world.events[position].1 {
                            WorldEvent::Settlement(record) => record.daughter,
                            _ => None,
                        }
                    });
                    let mut people = vec![choice.community];
                    people.extend(daughter);
                    (
                        "settle",
                        text,
                        people,
                        Some(spoken(daughter.unwrap_or(choice.community))),
                    )
                }
                Action::Connect { a, b, contact, .. } => {
                    use umran_sim::world::ContactKind;
                    let relation = match contact {
                        ContactKind::Neighbours => "neighbourhood",
                        ContactKind::Trade => "trade",
                        ContactKind::Rule => "rule",
                        ContactKind::Religion => "religious contact",
                        ContactKind::Intermarriage => "intermarriage",
                    };
                    (
                        "connect",
                        format!(
                            "The *{}* and the *{}* were joined by {relation}.",
                            name(*a),
                            name(*b)
                        ),
                        vec![*a, *b],
                        None,
                    )
                }
                Action::Shift { community, toward } => (
                    "shift",
                    format!(
                        "The *{}* took up the tongue of the *{}*.",
                        name(*community),
                        name(*toward)
                    ),
                    vec![*community, *toward],
                    Some(spoken(*community)),
                ),
                Action::State { community, .. } => (
                    "state",
                    format!("The *{}* were made a state.", name(*community)),
                    vec![*community],
                    None,
                ),
                Action::Religion { community } => (
                    "religion",
                    format!("A faith was founded among the *{}*.", name(*community)),
                    vec![*community],
                    None,
                ),
                Action::Craft { community, craft } => (
                    "craft",
                    format!("The *{}* were taught {}.", name(*community), craft.label()),
                    vec![*community],
                    None,
                ),
                Action::Law { variety, law } => {
                    let label = &world
                        .law_by_id(law)
                        .expect("applied catalog law exists")
                        .label;
                    (
                        "law",
                        format!(
                            "The author chose this sound change for *{}*: “{label}”.",
                            world.varieties[*variety]
                                .title(world.varieties[*variety].name.form_at(generation)),
                        ),
                        speakers_of(*variety),
                        Some(*variety),
                    )
                }
                Action::Authored { variety, law } => (
                    "authored",
                    format!(
                        "The author wrote a sound law for *{}* in their own hand: “{}”.",
                        world.varieties[*variety]
                            .title(world.varieties[*variety].name.form_at(generation)),
                        law.title
                    ),
                    speakers_of(*variety),
                    Some(*variety),
                ),
                Action::Temper {
                    community,
                    axis,
                    amount,
                } => (
                    "temper",
                    if *amount == 0.0 {
                        format!(
                            "The author left the *{}*’s temper unchanged.",
                            name(*community)
                        )
                    } else {
                        format!(
                            "The author turned the *{}* towards a more {} temper.",
                            name(*community),
                            annals::temper_word(
                                *axis,
                                if *amount < 0.0 {
                                    umran_sim::ethos::Pole::Low
                                } else {
                                    umran_sim::ethos::Pole::High
                                }
                            )
                        )
                    },
                    vec![*community],
                    None,
                ),
                Action::Meaning { meaning } => (
                    "meaning",
                    format!(
                        "The author set a new meaning before every people: “{}”.",
                        meaning.gloss
                    ),
                    Vec::new(),
                    None,
                ),
                Action::Word {
                    variety,
                    concept,
                    ipa,
                } => (
                    "word",
                    format!(
                        "The author gave *{}* a word of their own for “{concept}”: /{ipa}/.",
                        world.varieties[*variety]
                            .title(world.varieties[*variety].name.form_at(generation)),
                    ),
                    speakers_of(*variety),
                    Some(*variety),
                ),
                Action::Conquer { rulers, ruled, .. } => (
                    "conquer",
                    format!("The *{}* conquered the *{}*.", name(*rulers), name(*ruled)),
                    vec![*rulers, *ruled],
                    None,
                ),
                Action::Part { a, b } => (
                    "part",
                    format!(
                        "Dealings between the *{}* and the *{}* were ended.",
                        name(*a),
                        name(*b)
                    ),
                    vec![*a, *b],
                    None,
                ),
                Action::Collapse { rulers } => (
                    "collapse",
                    format!("The realm of the *{}* collapsed.", name(*rulers)),
                    vec![*rulers],
                    None,
                ),
                Action::Standard { rulers } => (
                    "standard",
                    format!(
                        "The realm of the *{}* took a standard language.",
                        name(*rulers)
                    ),
                    vec![*rulers],
                    Some(spoken(*rulers)),
                ),
                Action::Convert { community, from } => (
                    "convert",
                    format!(
                        "The *{}* took up the faith of the *{}*.",
                        name(*community),
                        name(*from)
                    ),
                    vec![*community, *from],
                    None,
                ),
                Action::Schism { community, .. } => (
                    "schism",
                    format!(
                        "A new branch of faith broke away among the *{}*.",
                        name(*community)
                    ),
                    vec![*community],
                    None,
                ),
                Action::Shock { region, shock } => (
                    "shock",
                    format!(
                        "Hard times ({}) struck land {}.",
                        format!("{shock:?}").to_lowercase(),
                        region + 1
                    ),
                    Vec::new(),
                    None,
                ),
                Action::Respell { variety } => (
                    "respell",
                    format!(
                        "The author reformed the spelling of *{}*.",
                        world.varieties[*variety]
                            .title(world.varieties[*variety].name.form_at(generation)),
                    ),
                    speakers_of(*variety),
                    Some(*variety),
                ),
                Action::Pace { mode } => (
                    "pace",
                    format!(
                        "The author set the world’s pace to {}.",
                        match mode {
                            umran_sim::SimMode::Full => "full simulation",
                            umran_sim::SimMode::OwnLaws => "the author’s sound laws",
                            umran_sim::SimMode::Guided => "guided history",
                            umran_sim::SimMode::Studio => "manual studio",
                        }
                    ),
                    Vec::new(),
                    None,
                ),
                Action::BuildWord {
                    variety, concept, ..
                } => (
                    "build-word",
                    format!(
                        "The author built a word for “{concept}” in *{}*.",
                        world.varieties[*variety]
                            .title(world.varieties[*variety].name.form_at(generation)),
                    ),
                    speakers_of(*variety),
                    Some(*variety),
                ),
                Action::Script {
                    variety,
                    script,
                    direction,
                } => (
                    "script",
                    format!(
                        "The author set *{}* to write in {} {} ({}).",
                        world.varieties[*variety]
                            .title(world.varieties[*variety].name.form_at(generation)),
                        match script {
                            umran_sim::ScriptKind::Alphabet
                            | umran_sim::ScriptKind::Abjad
                            | umran_sim::ScriptKind::Abugida => "an",
                            umran_sim::ScriptKind::Syllabary => "a",
                        },
                        script.label(),
                        match direction {
                            umran_sim::ScriptDirection::Ltr => "left to right",
                            umran_sim::ScriptDirection::Rtl => "right to left",
                        },
                    ),
                    speakers_of(*variety),
                    Some(*variety),
                ),
                Action::Inscribe { variety, title, .. } => (
                    "inscribe",
                    format!(
                        "The author inscribed “{title}” in *{}*.",
                        world.varieties[*variety]
                            .title(world.varieties[*variety].name.form_at(generation)),
                    ),
                    speakers_of(*variety),
                    Some(*variety),
                ),
                Action::Run { .. } => unreachable!("runs are not decisions"),
            };
            views.push(DecisionView {
                founding: matches!(action, Action::Found { .. }).then(|| action.clone()),
                law: match action {
                    Action::Authored { variety, law } => Some(LawDraft {
                        title: law.title.clone(),
                        source: law.source.clone(),
                        variety: *variety,
                    }),
                    _ => None,
                },
                index: decision.action,
                generation,
                kind,
                text,
                people,
                variety,
                annals: if let Action::Law { variety, .. } | Action::Authored { variety, .. } =
                    action
                {
                    vec![format!("sounds:{variety}:{generation}")]
                } else {
                    decision
                        .events
                        .clone()
                        .map(annals::world_event_id)
                        .collect()
                },
            });
        }
        views
    }

    pub fn save_note(&mut self, json: &str) -> Result<(), String> {
        let mut note: Note =
            serde_json::from_str(json).map_err(|e| format!("Unreadable note: {e}"))?;
        note.title = note.title.trim().into();
        if note.id.is_empty() || note.title.is_empty() {
            return Err("Give this note a title.".into());
        }
        // Editing an imported note must remain possible even if its original
        // reading cannot replay. Only a newly selected reference is validated.
        let previous = self.notebook.iter().position(|n| n.id == note.id);
        if previous.is_none_or(|i| {
            self.notebook[i].target != note.target || self.notebook[i].revision != note.revision
        }) {
            self.validate_note(&note)?;
        }
        if let Some(i) = previous {
            self.notebook[i] = note;
        } else {
            self.notebook.push(note);
        }
        Ok(())
    }

    fn validate_note(&self, note: &Note) -> Result<(), String> {
        let Some(target) = &note.target else {
            return Ok(());
        };
        if note.revision != ENGINE_REVISION {
            return Err("The original reference needs checking: this world now uses a different engine revision. The note is still kept.".into());
        }
        let scope = self.scope(target.reading.telling, &to_json(&target.reading.point)?)?;
        let scope = scope.borrow();
        let world = &scope
            .fixed
            .as_ref()
            .ok_or("This note is not linked to a recorded point in a telling.")?
            .1;
        let present = match &target.subject {
            Subject::World | Subject::History => true,
            Subject::People { id } => world.communities.get(*id).is_some(),
            Subject::State { id } => world.states.get(*id).is_some(),
            Subject::Religion { id } => world.religions.get(*id).is_some(),
            Subject::Craft { .. } => true,
            Subject::Language { variety } => world.varieties.get(*variety).is_some(),
            Subject::Word { variety, concept } => {
                world.varieties.get(*variety).is_some() && world.concepts.by_id(concept).is_some()
            }
            Subject::Land { region } => world.map.regions.get(*region).is_some(),
            Subject::Continent { landmass } => world.map.landmasses.get(*landmass).is_some(),
            Subject::River { id } => world.map.rivers.get(*id).is_some(),
            Subject::Lake { id } => world.map.lakes.get(*id).is_some(),
            Subject::Zone { id } => world.map.climate_zones.get(*id).is_some(),
            Subject::Law { id, .. } => world
                .varieties
                .iter()
                .any(|v| v.laws.iter().any(|(_, law)| law == id)),
            Subject::Event { id } => annals(world)
                .iter()
                .any(|a| a.id == *id || a.members.iter().any(|m| m.id == *id)),
        };
        if present {
            Ok(())
        } else {
            Err(
                "The original subject is unavailable at this point in the telling. The note is still kept."
                    .into(),
            )
        }
    }

    pub fn resolve_note(&self, id: &str) -> Result<String, String> {
        let note = self
            .notebook
            .iter()
            .find(|n| n.id == id)
            .ok_or("That note is not among this world’s notes.")?;
        self.validate_note(note)?;
        to_json(&note.target)
    }

    pub fn remove_note(&mut self, id: &str) {
        self.notebook.retain(|note| note.id != id);
    }

    /// Map sizes, sound profiles, flavors, and contact kinds to offer in forms.
    pub fn catalog() -> Result<String, String> {
        to_json(&CatalogView {
            revision: ENGINE_REVISION,
            map_sizes: [
                ("small", "small", "642 regions; radius 800 km, circumference about 5,030 km. A compact spherical world."),
                ("medium", "middling", "2,562 regions; radius 1,600 km, circumference about 10,050 km. The default spherical world."),
                ("large", "wide", "2,562 regions; radius 3,200 km, circumference about 20,110 km. A larger globe at coarser regional resolution."),
                ("vast", "vast", "10,242 regions; radius 6,371 km, circumference about 40,030 km. An Earth-sized globe at coarser regional resolution."),
            ]
            .into_iter()
            .map(|(id, name, description)| Choice {
                id: id.into(),
                name: name.into(),
                description: description.into(),
            })
            .collect(),
            sounds: CATALOG
                .segments
                .iter()
                .enumerate()
                .map(|(i, seg)| sound_view(PhonemeId(i as u16), *seg))
                .collect(),
            places: PLACES.to_vec(),
            manners: MANNERS.to_vec(),
            heights: HEIGHTS.to_vec(),
            presets: Flavor::examples()
                .into_iter()
                .map(|f| Choice {
                    id: f.id,
                    name: f.name,
                    description: f.brief,
                })
                .collect(),
            grammar_choices: [
                GrammarChoice::Suffix,
                GrammarChoice::Prefix,
                GrammarChoice::Particle,
                GrammarChoice::None,
            ]
            .into_iter()
            .map(grammar_choice)
            .collect(),
            contacts: [
                (
                    "neighbours",
                    "Neighbours",
                    "Plain proximity; every field equally exposed.",
                ),
                ("trade", "Trade", "Goods, tools, food, and seafaring."),
                (
                    "rule",
                    "Rule",
                    "Government, law, and war; can lead to language shift.",
                ),
                (
                    "religion",
                    "Religion",
                    "Belief, ritual, and the vocabulary of thought.",
                ),
                (
                    "intermarriage",
                    "Intermarriage",
                    "Households, kin, and food; can lead to shift.",
                ),
            ]
            .into_iter()
            .map(|(id, name, description)| Choice {
                id: id.into(),
                name: name.into(),
                description: description.into(),
            })
            .collect(),
            name_places: umran_sim::names::PLACES.to_vec(),
            name_epithets: umran_sim::names::EPITHETS.to_vec(),
            crafts: Craft::ALL
                .iter()
                .map(|&craft| Choice {
                    id: craft.label().into(),
                    name: craft_name(craft).into(),
                    description: craft_description(craft).into(),
                })
                .collect(),
            meanings: CONCEPTS.len(),
        })
    }

    pub fn design(preset: &str, seed: u32) -> Result<String, String> {
        let design = LanguageDesign::preset(preset, u64::from(seed))
            .ok_or_else(|| format!("unknown preset '{preset}'"))?;
        to_json(&design)
    }

    pub fn frequency_design(seed: u32, consonants: u8, vowels: u8) -> Result<String, String> {
        to_json(&LanguageDesign::by_frequency(
            u64::from(seed),
            consonants,
            vowels,
        ))
    }

    /// Founds a throwaway language from `design` and returns a sample of its
    /// words, its word families, and a few numbers.
    pub fn preview(design: &str, seed: u32, naming: &str) -> Result<String, String> {
        let design: LanguageDesign =
            serde_json::from_str(design).map_err(|e| format!("Malformed design: {e}"))?;
        design.validate(&umran_sim::ConceptTable::default())?;
        let naming: Naming =
            serde_json::from_str(naming).map_err(|e| format!("Malformed naming: {e}"))?;
        naming.validate()?;
        let variety = Variety::found(
            &umran_sim::ConceptTable::default(),
            u64::from(seed),
            &design.profile(),
            Livelihood::Farming,
            Default::default(),
        );
        let people = naming.coin(&variety, None, 0)?;
        let spelled = variety.title(&people.form);
        let language = umran_sim::names::language_name(&variety, &people, &spelled, 0);
        let lexicon = &variety.lexicon;
        let row = |concept: umran_sim::ConceptId| {
            let word = lexicon.word_for(concept)?;
            let from = match word.origin {
                Origin::Derived { base, relation } => Some(format!(
                    "{} ({})",
                    lexicon.concepts[lexicon.get(base).first_sense].gloss,
                    relation.label()
                )),
                _ => None,
            };
            Some(PreviewWord {
                gloss: &lexicon.concepts[concept].gloss,
                spelled: variety.spell(&word.form),
                ipa: word.form.ipa_stressed(variety.stress()),
                from,
                authored: word.authored,
            })
        };
        // The usual sample, then the author's own roots not already in it.
        let words = PREVIEW
            .iter()
            .filter_map(|id| by_id(id))
            .chain(
                design
                    .roots
                    .iter()
                    .filter(|root| !PREVIEW.contains(&root.concept.as_str()))
                    .filter_map(|root| by_id(&root.concept)),
            )
            .filter_map(row)
            .collect();
        let families = umran_sim::FAMILIES
            .iter()
            .filter_map(|(_, word, _)| umran_sim::concepts::by_id(word))
            .filter_map(row)
            .filter(|w| w.from.is_some())
            .collect();
        let forms: Vec<&Form> = lexicon
            .slots
            .iter()
            .filter_map(|s| Some(&lexicon.word_for(s.concept)?.form))
            .collect();
        let homophones = forms.len() - forms.iter().collect::<std::collections::HashSet<_>>().len();
        let syllables = forms.iter().map(|f| f.syllables().len()).sum::<usize>() as f32
            / forms.len().max(1) as f32;
        to_json(&Preview {
            people: NameView {
                name: spelled,
                ipa: people.form.ipa_stressed(variety.stress()),
                meaning: people.meaning,
            },
            language: NameView {
                name: variety.title(&language.form),
                ipa: language.form.ipa_stressed(variety.stress()),
                meaning: language.meaning,
            },
            words,
            families,
            homophones,
            syllables,
        })
    }

    /// Every catalog meaning, for pickers and quarries: `foundable` marks
    /// the ones a founding language has a word for (not the pronoun cells
    /// a language may lack, nor meanings that wait for a craft, a way of
    /// life, or a faith); `core` and `specimen` name the desk's sets.
    pub fn concepts() -> Result<String, String> {
        let table = umran_sim::ConceptTable::default();
        let views: Vec<ConceptView<'_>> = table
            .iter()
            .map(|(id, c)| concept_view(id, c, false))
            .collect();
        to_json(&views)
    }

    /// Reads an author's roots from `text`, one per line, against `design`:
    /// a verdict for each line, and the design with the accepted roots
    /// merged in (replacing its earlier root for the same meaning).
    pub fn check_roots(design: &str, text: &str, meanings: &str) -> Result<String, String> {
        let mut design: LanguageDesign =
            serde_json::from_str(design).map_err(|e| format!("Malformed design: {e}"))?;
        let concepts = meanings::table(meanings)?;
        let mut roots: Vec<RootCheck<'_>> = Vec::new();
        let mut accepted: Vec<(&str, usize)> = Vec::new();
        for (i, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (meaning, ipa) = split_root_line(line);
            if let Some(check) = affix_line(&mut design, i + 1, meaning, ipa, &roots) {
                roots.push(check);
                continue;
            }
            let mut check = RootCheck {
                line: i + 1,
                meaning: meaning.to_string(),
                ipa: ipa.to_string(),
                affix: None,
                concept: None,
                gloss: None,
                spelled: None,
                status: "unknown-meaning",
                detail: None,
                suggestions: Vec::new(),
                warnings: Vec::new(),
            };
            let concept = match resolve_meaning(&concepts, meaning) {
                Resolved::One(concept) => concept,
                Resolved::Many(ids) => {
                    check.detail = Some(ids.join("|"));
                    check.suggestions = ids;
                    roots.push(check);
                    continue;
                }
                Resolved::None(suggestions) => {
                    check.suggestions = suggestions;
                    roots.push(check);
                    continue;
                }
            };
            check.concept = Some(&concept.id);
            check.gloss = Some(&concept.gloss);
            let root = umran_sim::Root {
                concept: concept.id.to_string(),
                ipa: ipa.to_string(),
            };
            match design.check_root(&root, &concepts) {
                Err(umran_sim::RootError::UnknownConcept | umran_sim::RootError::Duplicate) => {
                    check.concept = None;
                    check.gloss = None;
                }
                Err(umran_sim::RootError::BadIpa(at)) => {
                    check.status = "bad-ipa";
                    check.detail = at;
                }
                Err(umran_sim::RootError::NoVowel) => {
                    check.status = "bad-ipa";
                    check.detail = Some("no-vowel".into());
                }
                Err(umran_sim::RootError::OutsideInventory(ipa)) => {
                    check.status = "outside-inventory";
                    check.detail = Some(ipa);
                }
                Ok((_, form)) => {
                    if let Some((_, earlier)) = accepted.iter().find(|(id, _)| *id == concept.id) {
                        check.status = "duplicate";
                        check.detail = Some(earlier.to_string());
                    } else {
                        check.warnings = root_warnings(&design, &form);
                        check.status = if check.warnings.is_empty() {
                            "ok"
                        } else {
                            "warned"
                        };
                        check.spelled = Some(design.spelling.write(&form));
                        accepted.push((&concept.id, i + 1));
                        let canonical = umran_sim::Root {
                            concept: concept.id.to_string(),
                            ipa: form.ipa(),
                        };
                        match design.roots.iter_mut().find(|r| r.concept == concept.id) {
                            Some(existing) => *existing = canonical,
                            None => design.roots.push(canonical),
                        }
                    }
                }
            }
            roots.push(check);
        }
        to_json(&RootsReport { roots, design })
    }

    /// Applies an action (JSON, as `umran_sim::Action`) at the latest
    /// generation. Rejected actions change nothing.
    pub fn act(&mut self, action: &str) -> Result<(), String> {
        let action: Action =
            serde_json::from_str(action).map_err(|e| format!("Malformed action: {e}"))?;
        self.chronicle.act(action)?;
        self.mutation = self.mutation.wrapping_add(1);
        self.cached = None;
        Ok(())
    }

    pub fn act_at(&mut self, point: &str, mutation: u32, action: &str) -> Result<(), String> {
        if mutation != self.mutation {
            return Err(
                "This telling has changed since the preview. Open the decision again before making it.".into(),
            );
        }
        let reading: ReadingRef = serde_json::from_str(point).map_err(|e| e.to_string())?;
        let action: Action =
            serde_json::from_str(action).map_err(|e| format!("Malformed action: {e}"))?;
        if reading.telling == self.chronicle.active() {
            self.chronicle.act_at(reading.point, action)?;
        } else {
            let mut candidate = self.chronicle.reading(reading.telling)?;
            candidate.act_at(reading.point, action)?;
            self.chronicle = candidate;
        }
        self.mutation = self.mutation.wrapping_add(1);
        self.cached = None;
        Ok(())
    }

    /// Tells `telling` again as a new telling with one decision changed
    /// (`action`, JSON) or left out (`null`). `decision` is its number in
    /// that telling, as `decisions` lists it. The answer names the new
    /// telling and each later decision that could not be made again, in
    /// the words of the telling it came from, with the reason.
    pub fn retell(
        &mut self,
        telling: TellingId,
        mutation: u32,
        decision: usize,
        action: &str,
    ) -> Result<String, String> {
        if mutation != self.mutation {
            return Err(
                "This telling has changed since you opened the decision. Open it again before changing it.".into(),
            );
        }
        let replacement: Option<Action> =
            serde_json::from_str(action).map_err(|e| format!("Malformed action: {e}"))?;
        let mut candidate = if telling == self.chronicle.active() {
            self.chronicle.clone()
        } else {
            self.chronicle.reading(telling)?
        };
        let told = Self::decisions_of(candidate.actions(), candidate.latest());
        let left = candidate.retell(decision, replacement)?;
        self.chronicle = candidate;
        self.mutation = self.mutation.wrapping_add(1);
        self.cached = None;
        let left_out: Vec<serde_json::Value> = left
            .iter()
            .map(|left| {
                let view = told.iter().find(|view| view.index == left.action);
                serde_json::json!({
                    "generation": view.map(|view| view.generation),
                    "kind": view.map(|view| view.kind),
                    "text": view.map(|view| view.text.as_str()),
                    "reason": left.reason,
                })
            })
            .collect();
        to_json(&serde_json::json!({
            "telling": self.chronicle.active(),
            "leftOut": left_out,
        }))
    }

    pub fn previous(&self, reading: &str) -> Result<String, String> {
        let mut reading: ReadingRef = serde_json::from_str(reading).map_err(|e| e.to_string())?;
        let history = self.chronicle.reading(reading.telling)?;
        reading.point = history.previous(reading.point)?;
        to_json(&reading)
    }

    fn scope(&self, telling: TellingId, point: &str) -> Result<Rc<RefCell<Bench>>, String> {
        {
            let mut cache = self.readings.borrow_mut();
            cache.retain(|r| r.mutation == self.mutation);
            if let Some(index) = cache
                .iter()
                .position(|r| r.telling == telling && r.point == point)
            {
                let reading = cache.remove(index);
                let handle = Rc::clone(&reading.bench);
                cache.push(reading);
                return Ok(handle);
            }
        }
        let bench = Rc::new(RefCell::new(self.read(telling, point)?));
        let mut cache = self.readings.borrow_mut();
        if cache.len() >= 4 {
            cache.remove(0);
        }
        cache.push(CachedReading {
            telling,
            point: point.into(),
            mutation: self.mutation,
            bench: Rc::clone(&bench),
        });
        Ok(bench)
    }

    pub fn read(&self, telling: TellingId, point: &str) -> Result<Bench, String> {
        let chronicle = self.chronicle.reading(telling)?;
        let fixed = if point.is_empty() {
            None
        } else {
            let point: HistoryPoint = serde_json::from_str(point).map_err(|e| e.to_string())?;
            Some((point, chronicle.world_at_point(point)?))
        };
        Ok(Bench {
            chronicle,
            notebook: self.notebook.clone(),
            title: self.title.clone(),
            author: self.author.clone(),
            mutation: self.mutation,
            cached: None,
            provenance: self.provenance.clone(),
            fixed,
            readings: RefCell::default(),
        })
    }

    pub fn rename(&mut self, telling: TellingId, name: &str) -> Result<(), String> {
        self.chronicle.rename(telling, name)?;
        self.mutation = self.mutation.wrapping_add(1);
        Ok(())
    }

    /// Puts a telling out of the way or brings it back. It stays saved.
    pub fn put_away(&mut self, telling: TellingId, away: bool) -> Result<(), String> {
        self.chronicle.put_away(telling, away)?;
        self.mutation = self.mutation.wrapping_add(1);
        Ok(())
    }

    /// Removes for good a telling that was put away.
    pub fn remove_telling(&mut self, telling: TellingId) -> Result<(), String> {
        self.chronicle.remove(telling)?;
        self.mutation = self.mutation.wrapping_add(1);
        self.readings.get_mut().clear();
        Ok(())
    }

    /// Settles, before the first year passes, whether the author alone
    /// writes this world's sound laws.
    pub fn set_own_laws(&mut self, own_laws: bool) -> Result<(), String> {
        self.chronicle.set_own_laws(own_laws)?;
        self.mutation = self.mutation.wrapping_add(1);
        self.cached = None;
        self.readings.get_mut().clear();
        Ok(())
    }

    pub fn until_at(&mut self, reading: &str, mutation: u32, limit: u32) -> Result<u32, String> {
        if limit == 0 {
            return Ok(0);
        }
        self.act_at(reading, mutation, r#"{"kind":"run","generations":1}"#)?;
        // Stop if that first generation already produced an event.
        let generation = self.latest();
        if self
            .chronicle
            .latest()
            .events
            .iter()
            .any(|(g, _)| *g == generation)
        {
            return Ok(1);
        }
        Ok(1 + self.run_until_event(limit - 1))
    }

    pub fn compare(
        &self,
        left: TellingId,
        right: TellingId,
        generation: u32,
    ) -> Result<String, String> {
        let a = self.scope(left, "")?;
        let b = self.scope(right, "")?;
        if generation > a.borrow().latest().min(b.borrow().latest()) {
            return Err("Choose a year already recorded in both tellings.".into());
        }
        let common = self.chronicle.common_reading(left, right)?;
        let shared = self.scope(
            common.telling,
            &serde_json::to_string(&common.point).map_err(|e| e.to_string())?,
        )?;
        let (diverged, people_count, language_count) = {
            let mut shared = shared.borrow_mut();
            let world = shared.world(generation);
            (
                world.generation,
                world.communities.len(),
                world.varieties.len(),
            )
        };
        let a: serde_json::Value = serde_json::from_str(&a.borrow_mut().overview(generation)?)
            .map_err(|e| e.to_string())?;
        let b: serde_json::Value = serde_json::from_str(&b.borrow_mut().overview(generation)?)
            .map_err(|e| e.to_string())?;
        let people_count = if generation < diverged {
            a["communities"].as_array().unwrap().len()
        } else {
            people_count
        };
        let language_count = if generation < diverged {
            a["varieties"].as_array().unwrap().len()
        } else {
            language_count
        };
        to_json(
            &serde_json::json!({ "generation": generation, "common": common, "diverged": diverged,
            "sharedPeoples": (0..people_count).collect::<Vec<_>>(),
            "sharedLanguages": (0..language_count).collect::<Vec<_>>(),
            "left": a, "right": b }),
        )
    }

    pub fn run_until_event(&mut self, limit: u32) -> u32 {
        self.mutation = self.mutation.wrapping_add(1);
        self.cached = None;
        self.chronicle.run_until_event(limit)
    }

    /// Sets everything after `generation` aside as another telling.
    pub fn branch(&mut self, generation: u32) {
        self.mutation = self.mutation.wrapping_add(1);
        self.cached = None;
        self.chronicle.branch_at(generation);
    }

    pub fn restore(&mut self, index: TellingId) -> Result<(), String> {
        self.chronicle.restore(index)?;
        self.mutation = self.mutation.wrapping_add(1);
        self.cached = None;
        Ok(())
    }

    /// Metadata never depends on matching annal prose or successful replay.
    fn tellings(&self) -> Vec<TellingView> {
        self.chronicle
            .tellings()
            .iter()
            .map(|t| {
                let latest = t
                    .actions
                    .iter()
                    .filter_map(|a| {
                        if let Action::Run { generations } = a {
                            Some(*generations)
                        } else {
                            None
                        }
                    })
                    .sum();
                let tip = match t.actions.last() {
                    Some(Action::Run { generations }) => HistoryPoint {
                        action: t.actions.len() - 1,
                        offset: *generations,
                    },
                    _ => HistoryPoint {
                        action: t.actions.len(),
                        offset: 0,
                    },
                };
                let from = t.parent.map(|p| {
                    self.chronicle
                        .telling(p.telling)
                        .expect("validated parent")
                        .actions[..p.point.action]
                        .iter()
                        .filter_map(|a| {
                            if let Action::Run { generations } = a {
                                Some(*generations)
                            } else {
                                None
                            }
                        })
                        .sum::<u32>()
                        + p.point.offset
                });
                // Read from the action log alone, never a replay.
                let decision = self.chronicle.opening_decision(t.id).map(decision_kind);
                TellingView {
                    id: t.id,
                    name: t.name.clone(),
                    parent: t.parent,
                    from,
                    latest,
                    tip,
                    actions: t.actions.len(),
                    decision,
                    put_away: t.put_away,
                }
            })
            .collect()
    }

    pub fn latest(&self) -> u32 {
        self.chronicle.latest().generation
    }

    /// The unauthored temper and homeland capacities of a year-zero people.
    pub fn founding_traits(&self, community: usize) -> Result<String, String> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Traits {
            drawn: umran_sim::Ethos,
            suggested: Livelihood,
            feeds: FeedingView,
        }
        let world = self.chronicle.latest();
        if world.generation != 0 {
            return Err("Founding traits belong to year zero.".into());
        }
        let people = world
            .communities
            .get(community)
            .ok_or_else(|| format!("There is no community {community}."))?;
        if !people.living() {
            return Err("That people has ended.".into());
        }
        let home = people.home();
        to_json(&Traits {
            drawn: world.founding_ethos(community, home, people.livelihood, None),
            suggested: world.default_livelihood(home),
            feeds: FeedingView {
                farming: world.feeds(home, Livelihood::Farming),
                herding: world.feeds(home, Livelihood::Herding),
                foraging: world.feeds(home, Livelihood::Foraging),
            },
        })
    }

    /// Possible first encounters, using the same nearness and merchant reach
    /// as contact formation. This is a query on the authored year-zero world.
    pub fn founding_preview(&self) -> Result<String, String> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Pair {
            a: usize,
            b: usize,
            walk: Option<f32>,
            voyage: Option<f32>,
            reach: &'static str,
            same_landmass: bool,
        }
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct People {
            community: usize,
            coastal: bool,
            landmass: usize,
            nearest_other: Option<usize>,
        }
        #[derive(Serialize)]
        struct Preview {
            pairs: Vec<Pair>,
            peoples: Vec<People>,
        }
        let world = self.chronicle.latest();
        if world.generation != 0 {
            return Err("The founding preview belongs to year zero.".into());
        }
        let finite = |distance: f32| distance.is_finite().then_some(distance);
        let mut pairs = Vec::new();
        for a in world.living() {
            for b in world.living().filter(|&b| b > a) {
                let mut walk = f32::INFINITY;
                let mut voyage = f32::INFINITY;
                for &source in &world.communities[a].lands {
                    for &destination in &world.communities[b].lands {
                        walk = walk.min(world.map.distance(source, destination));
                        voyage = voyage.min(world.map.voyage(source, destination));
                    }
                }
                let reach = if world.nearness(a, b) > 0.0 {
                    "neighbours"
                } else if walk <= world.params.trade_reach {
                    "walking"
                } else if voyage <= world.params.trade_reach {
                    "sea"
                } else {
                    "apart"
                };
                pairs.push(Pair {
                    a,
                    b,
                    walk: finite(walk),
                    voyage: finite(voyage),
                    reach,
                    same_landmass: world.map.regions[world.communities[a].home()].landmass
                        == world.map.regions[world.communities[b].home()].landmass,
                });
            }
        }
        let peoples = world
            .living()
            .map(|community| People {
                community,
                coastal: world.communities[community]
                    .lands
                    .iter()
                    .any(|&r| world.map.coastal(r)),
                landmass: world.map.regions[world.communities[community].home()]
                    .landmass
                    .expect("founders inhabit land"),
                nearest_other: pairs
                    .iter()
                    .filter(|pair| pair.a == community || pair.b == community)
                    .filter_map(|pair| {
                        let other = if pair.a == community { pair.b } else { pair.a };
                        let effort = pair
                            .walk
                            .unwrap_or(f32::INFINITY)
                            .min(pair.voyage.unwrap_or(f32::INFINITY));
                        effort.is_finite().then_some((other, effort))
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
                    .map(|(other, _)| other),
            })
            .collect();
        to_json(&Preview { pairs, peoples })
    }

    /// Nearby year-zero homelands, the chosen land first when it is free.
    /// Sites are taken in order of land-only walking effort, preferring
    /// lands with two lands between them and every chosen or settled
    /// homeland, then one, then none, so a group's peoples start as
    /// neighbours with room between them. All sites are unoccupied and fed.
    pub fn founding_sites(&self, region: usize, count: usize) -> Result<String, String> {
        let world = self.chronicle.latest();
        if world.generation != 0 {
            return Err("Founding sites belong to year zero.".into());
        }
        if !(1..=12).contains(&count) {
            return Err("Choose between 1 and 12 founding sites.".into());
        }
        let anchor = world
            .map
            .regions
            .get(region)
            .ok_or("Choose a valid homeland region.")?;
        if !anchor.terrain.is_land() {
            return Err("A homeland must be on land.".into());
        }
        let occupied: HashSet<usize> = world
            .living()
            .flat_map(|c| world.communities[c].lands.iter().copied())
            .collect();
        let feeds = |r| Livelihood::ALL.iter().any(|&way| world.feeds(r, way) > 0.0);
        let mut nearby: Vec<(usize, f32)> = world
            .map
            .walking_row(region, world.params.settle_apart)
            .iter()
            .map(|&(r, effort)| (r as usize, effort))
            .filter(|&(r, effort)| effort.is_finite() && !occupied.contains(&r) && feeds(r))
            .collect();
        nearby.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        // Steps from each land to the nearest chosen or settled homeland,
        // counted to SPREAD. A site is taken while two lands lie between it
        // and every other homeland, then one, then none.
        const SPREAD: u8 = 2;
        let mut steps = vec![u8::MAX; world.map.regions.len()];
        let mark = |steps: &mut [u8], from: usize| {
            steps[from] = 0;
            let mut frontier = vec![from];
            for step in 1..=SPREAD {
                let mut next = Vec::new();
                for &r in &frontier {
                    for &n in &world.map.regions[r].neighbours {
                        if steps[n] > step {
                            steps[n] = step;
                            next.push(n);
                        }
                    }
                }
                frontier = next;
            }
        };
        for &r in &occupied {
            mark(&mut steps, r);
        }
        let mut sites: Vec<usize> = Vec::with_capacity(count);
        for gap in (0..=SPREAD).rev() {
            for &(r, _) in &nearby {
                if sites.len() == count {
                    break;
                }
                if steps[r] > gap || (r == region && sites.is_empty()) {
                    sites.push(r);
                    mark(&mut steps, r);
                }
            }
        }
        to_json(&sites)
    }

    pub fn settlement(
        &self,
        point: &str,
        community: usize,
        intent: &str,
        share: f32,
        destination: i32,
    ) -> Result<String, String> {
        use umran_sim::settlement::{
            SettlementChoice, SettlementIntent, SettlementOption, SettlementPlan,
        };
        #[derive(Serialize)]
        struct Preview {
            telling: TellingId,
            point: HistoryPoint,
            mutation: u32,
            options: Vec<SettlementOption>,
            plan: Option<SettlementPlan>,
            reason: Option<String>,
        }
        let point: HistoryPoint = serde_json::from_str(point).map_err(|e| e.to_string())?;
        let intent: SettlementIntent =
            serde_json::from_value(serde_json::Value::String(intent.into()))
                .map_err(|e| e.to_string())?;
        let world = self.chronicle.world_at_point(point)?;
        let options = world.settlement_options(community, intent, share)?;
        let (plan, reason) = if destination < 0 {
            (None, None)
        } else {
            match world.plan_settlement(&SettlementChoice {
                community,
                intent,
                destination: destination as usize,
                share,
                naming: None,
                intensity: 0.5,
            }) {
                Ok(plan) => (Some(plan), None),
                Err(reason) => (None, Some(reason)),
            }
        };
        to_json(&Preview {
            telling: self.chronicle.active(),
            point,
            mutation: self.mutation,
            options,
            plan,
            reason,
        })
    }

    /// Whether two peoples can sustain the chosen contact at this reading.
    pub fn contact_reach(
        &self,
        point: &str,
        a: usize,
        b: usize,
        contact: &str,
    ) -> Result<String, String> {
        use umran_sim::world::ContactKind;
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct ContactReach {
            ok: bool,
            reason: Option<String>,
        }
        let point: HistoryPoint = serde_json::from_str(point).map_err(|e| e.to_string())?;
        let world = self.chronicle.world_at_point(point)?;
        let reason = if contact == "conquest" {
            world.can_conquer(a, b).err()
        } else {
            let contact: ContactKind =
                serde_json::from_value(serde_json::Value::String(contact.into()))
                    .map_err(|e| e.to_string())?;
            world.contact_reach(a, b, contact).err()
        };
        to_json(&ContactReach {
            ok: reason.is_none(),
            reason,
        })
    }

    /// Eligible catalog laws at an exact reading, without changing the world.
    /// Specimen `was`/`wasIpa` compare immediately before this choice, unlike
    /// a sound-change annal's comparison with the previous generation.
    pub fn law_choices(&self, point: &str, variety: usize) -> Result<String, String> {
        let point: HistoryPoint = serde_json::from_str(point).map_err(|e| e.to_string())?;
        let world = self.chronicle.world_at_point(point)?;
        if !world
            .communities
            .iter()
            .any(|c| c.living() && c.variety == variety)
        {
            return Err(format!("language {variety} has no living speakers"));
        }
        let speech = &world.varieties[variety];
        let stress = speech.stress();
        let mut choices: Vec<LawChoice> = world
            .law_catalog()
            .iter()
            .filter(|law| law.id != "koine-levelling")
            .filter_map(|law| {
                law.assess_weighted(
                    speech.spoken_forms(),
                    &speech.profile.inventory,
                    speech.minimal,
                    stress,
                )?;
                let words = speech
                    .lexicon
                    .living()
                    .filter(|word| {
                        let after = law.apply(&word.form, speech.minimal, stress);
                        law.changes(&word.form, &after, stress)
                    })
                    .count();
                let mut names = 0;
                world.visit_law_names(variety, |_, _, name| {
                    let after = law.apply(&name.form, speech.minimal, stress);
                    names += usize::from(law.changes(&name.form, &after, stress));
                });
                Some(LawChoice {
                    id: law.id.clone(),
                    label: law.label.clone(),
                    words,
                    names,
                    specimen: law_specimen(speech, law),
                    recent: speech.laws.iter().rev().any(|(generation, id)| {
                        *id == law.id
                            && world.generation.saturating_sub(*generation)
                                < umran_sim::world::LAW_RECURRENCE
                    }),
                })
            })
            .collect();
        // Stable sorting preserves catalog order when coverage is tied.
        choices.sort_by_key(|choice| std::cmp::Reverse(choice.words + choice.names));
        to_json(&choices)
    }

    /// Communities, varieties, contacts, and the timeline at `generation`.
    pub fn overview(&mut self, generation: u32) -> Result<String, String> {
        self.overview_reading(generation, self.fixed.clone())
    }

    pub fn overview_at(&mut self, point: &str) -> Result<String, String> {
        let point: HistoryPoint = serde_json::from_str(point).map_err(|e| e.to_string())?;
        let world = self.chronicle.world_at_point(point)?;
        self.overview_reading(world.generation, Some((point, world)))
    }

    fn overview_reading(
        &mut self,
        generation: u32,
        exact: Option<(HistoryPoint, World)>,
    ) -> Result<String, String> {
        let latest = self.latest();
        let point = exact
            .as_ref()
            .map_or_else(|| self.chronicle.point_at(generation), |(p, _)| *p);
        let mutation = self.mutation;
        let timeline = self.timeline();
        let seed = self.chronicle.seed;
        let saved_revision = self.saved_revision();
        let first_revision = {
            let (stamp, earlier) = self.stamp();
            earlier
                .first()
                .copied()
                .or((stamp != ENGINE_REVISION).then_some(stamp))
        };
        let tellings = self.tellings();
        let telling = self.chronicle.active();
        let at_tip = self.chronicle.end() == point;
        let own_laws = self.chronicle.own_laws();
        let world = match &exact {
            Some((_, world)) => world,
            None => self.world(generation),
        };
        let sim_mode = umran_sim::SimMode::of(&world.params);
        to_json(&Overview {
            telling,
            own_laws,
            sim_mode,
            at_tip,
            seed,
            point,
            mutation,
            generation: world.generation,
            latest,
            revision: ENGINE_REVISION,
            saved_revision,
            first_revision,
            timeline,
            tellings,
            world: world_view(world),
        })
    }

    /// Chance-corrected sound similarity of current same-meaning core words
    /// with each other spoken language, closest first. One language's
    /// row rather than the whole table, which grows with the square of the
    /// languages and would slow every year of a long history.
    pub fn kin(&mut self, generation: u32, variety: usize) -> Result<String, String> {
        let world = self.world(generation);
        let own = &world
            .varieties
            .get(variety)
            .ok_or("No such language variety.")?
            .lexicon;
        let spoken = world.spoken();
        let mut rows: Vec<KinView> = (0..world.varieties.len())
            .filter(|&v| v != variety && spoken[v])
            .map(|other| KinView {
                other,
                score: intelligibility(own, &world.varieties[other].lexicon),
            })
            .collect();
        rows.sort_by(|a, b| b.score.total_cmp(&a.score));
        to_json(&rows)
    }

    /// Every concept's current word in `variety` at `generation`.
    pub fn lexicon(&mut self, generation: u32, variety: usize) -> Result<String, String> {
        to_json(&lexicon_rows(self.world(generation), variety)?)
    }

    /// Every sound of `variety` at `generation` with how many current
    /// dominant words use it and the most basic word among them, beside the
    /// sounds it had when it arose and has since lost. The baseline is the
    /// language's own inventory in the generation it arose, which for a
    /// daughter is its parent's at the parting.
    pub fn sound_chart(&mut self, generation: u32, variety: usize) -> Result<String, String> {
        let born = {
            let world = self.world(generation);
            let v = world
                .varieties
                .get(variety)
                .ok_or("No such language variety.")?;
            v.parent.map_or(0, |f| f.generation).min(generation)
        };
        let at_birth = {
            let world = self.world(born);
            world.varieties.get(variety).map(|v| sound_uses(world, v))
        };
        let world = self.world(generation);
        let v = &world.varieties[variety];
        let now = sound_uses(world, v);
        let segments: Vec<SoundUseView> = now
            .iter()
            .map(|(id, (words, example))| SoundUseView {
                ipa: CATALOG.get(umran_sim::PhonemeId(*id)).ipa(),
                vowel: CATALOG.get(umran_sim::PhonemeId(*id)).is_vowel(),
                words: *words,
                example: example.clone(),
                new: at_birth
                    .as_ref()
                    .is_some_and(|birth| !birth.contains_key(id)),
            })
            .collect();
        let lost: Vec<SoundUseView> = at_birth
            .iter()
            .flatten()
            .filter(|(id, _)| !now.contains_key(id))
            .map(|(id, (words, example))| SoundUseView {
                ipa: CATALOG.get(umran_sim::PhonemeId(*id)).ipa(),
                vowel: CATALOG.get(umran_sim::PhonemeId(*id)).is_vowel(),
                words: *words,
                example: example.clone(),
                new: false,
            })
            .collect();
        to_json(&SoundChartView {
            words: v
                .lexicon
                .slots
                .iter()
                .filter(|s| s.dominant().is_some())
                .count(),
            since: born,
            segments,
            lost,
        })
    }

    /// The words competing for `concept` in `variety`, their histories, and
    /// cognates in related languages.
    pub fn word(
        &mut self,
        generation: u32,
        variety: usize,
        concept: &str,
    ) -> Result<String, String> {
        let world = self.world(generation);
        let concept = world.concepts.by_id(concept).ok_or("Unknown concept.")?;
        let v = world
            .varieties
            .get(variety)
            .ok_or("No such language variety.")?;
        let slot = v.lexicon.slot(concept);
        let script = phrasebook::active_script(world, variety);
        let mut variants: Vec<VariantView> = slot
            .variants
            .iter()
            .map(|var| {
                let word = v.lexicon.get(var.lexeme);
                let (spelled, said) = written_and_said(v, word);
                VariantView {
                    spelled,
                    said,
                    ipa: word.form.ipa_stressed(v.stress()),
                    script: script.map(|s| phrasebook::encode_glyphs(s, &word.form)),
                    script_direction: script.map(|s| s.direction),
                    share: var.weight,
                    class: v.gender.class_of(word.id),
                    origin: origin_view(world, variety, word),
                    coined: coined_view(v, word),
                    senses: v
                        .lexicon
                        .senses(word.id)
                        .map(|c| world.concepts[c].gloss.as_ref())
                        .collect(),
                    history: history(world, variety, word),
                    paradigms: paradigm_views(world, variety, word),
                    paradigm_table: paradigm_table_view(world, variety, concept, word),
                }
            })
            .collect();
        variants.sort_by(|a, b| b.share.total_cmp(&a.share));
        let cognates = (0..world.varieties.len())
            .filter(|&other| other != variety && world.spoken()[other])
            .filter(|&other| world.cognate(variety, other, concept))
            .filter_map(|other| {
                let o = &world.varieties[other];
                let word = o.lexicon.word_for(concept)?;
                Some(Cognate {
                    variety: other,
                    name: world.language_title(other),
                    spelled: o.spell(&word.form),
                    ipa: word.form.ipa_stressed(o.stress()),
                })
            })
            .collect();
        to_json(&WordView {
            concept: &world.concepts[concept].id,
            gloss: &world.concepts[concept].gloss,
            field: world.concepts[concept].field.label(),
            rank: world.concepts[concept].stability,
            related: related(&world.concepts[concept])
                .map(|c| world.concepts[c].gloss.as_ref())
                .collect(),
            variants,
            cognates,
        })
    }

    /// Generation-only V6 plate history, valid at every historical generation.
    pub fn forming(&self) -> Result<String, String> {
        let world = self.chronicle.latest();
        to_json(&world.map.forming(world.seed)?)
    }

    /// The land the history plays out on. It never changes, so the
    /// browser asks once per book.
    pub fn map(&self) -> Result<String, String> {
        let map = &self.chronicle.latest().map;
        to_json(&MapView {
            size: map.size,
            geography: map.geography,
            radius_km: map.radius_km,
            width: map.width,
            height: map.height,
            km_per_unit: KM_PER_UNIT,
            regions: map
                .regions
                .iter()
                .enumerate()
                .map(|(id, r)| RegionView {
                    id,
                    terrain: r.terrain,
                    area_km2: r.area_km2,
                    elevation: r.elevation,
                    moisture: r.moisture,
                    warmth: r.warmth,
                    climate_zone: r.climate_zone,
                    landmass: r.landmass,
                    center: geographic(r.position),
                    boundary: r.boundary.iter().copied().map(geographic).collect(),
                    site: r.site,
                    coastal: map.coastal(id),
                    island: map.island(id),
                    neighbours: r.neighbours.clone(),
                })
                .collect(),
            landmasses: map
                .landmasses
                .iter()
                .enumerate()
                .map(|(id, landmass)| LandmassView {
                    id,
                    kind: landmass.kind,
                    regions: landmass.regions.clone(),
                    anchor: landmass.anchor,
                })
                .collect(),
            rivers: map
                .rivers
                .iter()
                .enumerate()
                .map(|(id, river)| river_view(map, id, river))
                .collect::<Result<Vec<_>, _>>()?,
            lakes: map
                .lakes
                .iter()
                .enumerate()
                .map(|(id, lake)| LakeView {
                    id,
                    regions: &lake.regions,
                    outlet: lake.outlet,
                })
                .collect(),
            climate_zones: map
                .climate_zones
                .iter()
                .enumerate()
                .map(|(id, zone)| ClimateZoneView {
                    id,
                    regions: &zone.regions,
                })
                .collect(),
        })
    }

    /// Climate and literal feeding capacities from the requested world's
    /// replay, not from the present day's conditions.
    pub fn climate(&mut self, generation: u32) -> Result<String, String> {
        let world = self.world(generation);
        to_json(&ClimateView {
            generation: world.generation,
            zones: world
                .climate
                .zones
                .iter()
                .enumerate()
                .map(|(id, zone)| ZoneClimateView {
                    id,
                    epoch: zone.epoch,
                    remaining: zone.remaining,
                    wetness: zone.wetness,
                    warmth: zone.warmth,
                    target_wetness: zone.target_wetness,
                    target_warmth: zone.target_warmth,
                    cause: zone.cause,
                    severity: zone.severity,
                })
                .collect(),
            regions: world
                .climate
                .regions
                .iter()
                .enumerate()
                .map(|(id, region)| RegionClimateView {
                    id,
                    zone: world.map.regions[id].climate_zone,
                    wetness: region.wetness,
                    warmth: region.warmth,
                    vegetation: region.vegetation,
                    river_flow: region.river_flow,
                    feeding: FeedingView {
                        foraging: world.feeds(id, Livelihood::Foraging),
                        herding: world.feeds(id, Livelihood::Herding),
                        farming: world.feeds(id, Livelihood::Farming),
                    },
                    severe: region.severe,
                    seasons: world.climate.seasons.profiles[id],
                })
                .collect(),
            rivers: world
                .map
                .rivers
                .iter()
                .enumerate()
                .map(|(id, river)| {
                    let flow = river
                        .course
                        .last()
                        .map_or(0.0, |&region| world.climate.regions[region].river_flow);
                    RiverFlowView {
                        id,
                        flow,
                        flowing: flow >= RIVER_TRAVEL_FLOW,
                    }
                })
                .collect(),
        })
    }

    /// All names and living local forms of a static river identity as
    /// they stood at `generation`.
    pub fn river(&mut self, generation: u32, id: usize) -> Result<String, String> {
        let world = self.world(generation);
        if id >= world.map.rivers.len() {
            return Err("No such river.".into());
        }
        to_json(&river_names(world, id))
    }

    /// All names and living local forms of a static lake identity as
    /// they stood at `generation`.
    pub fn lake(&mut self, generation: u32, id: usize) -> Result<String, String> {
        let world = self.world(generation);
        if id >= world.map.lakes.len() {
            return Err("No such lake.".into());
        }
        to_json(&lake_names(world, id))
    }

    /// What each living people says for `concept` at `generation`, as a
    /// dialect atlas shows it: words descended from one root share a
    /// group, numbered in order of first appearance.
    pub fn word_map(&mut self, generation: u32, concept: &str) -> Result<String, String> {
        let world = self.world(generation);
        let concept = world.concepts.by_id(concept).ok_or("Unknown concept.")?;
        let mut roots = Vec::new();
        let words = world
            .communities
            .iter()
            .enumerate()
            .filter_map(|(community, c)| {
                let v = &world.varieties[c.variety];
                let id = v.lexicon.slot(concept).dominant()?;
                let word = v.lexicon.get(id);
                let root = world.root_of(c.variety, id);
                let group = roots.iter().position(|r| *r == root).unwrap_or_else(|| {
                    roots.push(root);
                    roots.len() - 1
                });
                Some(MapWord {
                    community,
                    spelled: v.spell(&word.form),
                    ipa: word.form.ipa_stressed(v.stress()),
                    group,
                    origin: origin_view(world, c.variety, word),
                })
            })
            .collect();
        to_json(&WordMapView {
            concept: &world.concepts[concept].id,
            gloss: &world.concepts[concept].gloss,
            words,
        })
    }
}

impl Bench {
    fn world(&mut self, generation: u32) -> &World {
        if let Some((_, world)) = &self.fixed {
            return world;
        }
        let target = generation.min(self.latest());
        // The present is always at hand; only the past is replayed.
        if target == self.latest() {
            return self.chronicle.latest();
        }
        if self.cached.as_ref().is_none_or(|w| w.generation != target) {
            self.cached = Some(self.chronicle.world_at(target));
        }
        self.cached.as_ref().expect("just cached")
    }

    /// Actions and world events, in order, with readable labels.
    fn timeline(&self) -> Vec<Marker> {
        let latest = self.chronicle.latest();
        let name = |c: usize| {
            if c < latest.communities.len() {
                latest.community_name(c)
            } else {
                "?".into()
            }
        };
        let mut out: Vec<Marker> = Vec::new();
        for (generation, action) in self.chronicle.timeline() {
            let label = match action {
                Action::Run { generations } => format!("Ran {generations} generations"),
                // Everything else appears as world events below.
                Action::Found { .. }
                | Action::FoundRelated { .. }
                | Action::Settle { .. }
                | Action::Connect { .. }
                | Action::Shift { .. }
                | Action::State { .. }
                | Action::Religion { .. }
                | Action::Temper { .. }
                | Action::Law { .. }
                | Action::Authored { .. }
                | Action::Meaning { .. }
                | Action::Word { .. }
                | Action::Conquer { .. }
                | Action::Part { .. }
                | Action::Collapse { .. }
                | Action::Standard { .. }
                | Action::Convert { .. }
                | Action::Schism { .. }
                | Action::Shock { .. }
                | Action::Respell { .. }
                | Action::Pace { .. }
                | Action::BuildWord { .. }
                | Action::Script { .. }
                | Action::Inscribe { .. }
                | Action::Craft { .. } => continue,
            };
            let kind = match action {
                Action::Run { .. } => "run",
                _ => "action",
            };
            out.push(Marker {
                generation,
                kind,
                label,
            });
        }
        for (generation, event) in &latest.events {
            let label = match event {
                WorldEvent::Settlement(record) => format!(
                    "{}: {}",
                    name(record.plan.choice.community),
                    match record.plan.choice.intent {
                        umran_sim::settlement::SettlementIntent::Partition => "lands divided",
                        umran_sim::settlement::SettlementIntent::Settlers => "settlers departed",
                        umran_sim::settlement::SettlementIntent::Migration => "people relocated",
                    }
                ),
                WorldEvent::Found { community } => {
                    out.push(Marker {
                        generation: *generation,
                        kind: "action",
                        label: format!("{} founded", name(*community)),
                    });
                    continue;
                }
                WorldEvent::Split {
                    community,
                    daughter,
                    ..
                } => {
                    format!("{} split from {}", name(*daughter), name(*community))
                }
                WorldEvent::Migrated { community, to, .. } => {
                    let place = latest.place_at(*to, *generation);
                    format!(
                        "{} moved to {}",
                        name(*community),
                        place.as_deref().unwrap_or("new land")
                    )
                }
                WorldEvent::Shift {
                    community, toward, ..
                } => {
                    format!(
                        "{} shifted to {}'s language",
                        name(*community),
                        name(*toward)
                    )
                }
                WorldEvent::Met { a, b, kind } => format!(
                    "{} and {} in {} contact",
                    name(*a),
                    name(*b),
                    kebab(&format!("{kind:?}"))
                ),
                WorldEvent::Parted { a, b, kind } => format!(
                    "{} and {} ended their {} contact",
                    name(*a),
                    name(*b),
                    kebab(&format!("{kind:?}"))
                ),
                WorldEvent::Conquered { ruler, ruled } => {
                    format!("{} conquered {}", name(*ruler), name(*ruled))
                }
                WorldEvent::HardTimes { region, kind, .. } => {
                    let place = latest.place_at(*region, *generation);
                    format!(
                        "{} in {}",
                        kebab(&format!("{kind:?}")),
                        place.as_deref().unwrap_or("a land without a name")
                    )
                }
                WorldEvent::SeasonalHazard { region, hazard, .. } => format!(
                    "{} in {}",
                    hazard.id(),
                    latest
                        .place_at(*region, *generation)
                        .as_deref()
                        .unwrap_or("a land without a name")
                ),
                WorldEvent::Climate { zone, change, .. } => {
                    format!("Climate {} in zone {zone}", kebab(&format!("{change:?}")))
                }
                WorldEvent::RiverFlow { river, flowing, .. } => {
                    format!(
                        "River {river} {}",
                        if *flowing {
                            "flow returned"
                        } else {
                            "flow fell"
                        }
                    )
                }
                WorldEvent::Adopted {
                    community,
                    livelihood,
                    ..
                } => format!(
                    "{} took to {}",
                    name(*community),
                    livelihood_noun(*livelihood)
                ),
                WorldEvent::Ended { community, into } => match into {
                    Some(into) => format!("{} merged into {}", name(*community), name(*into)),
                    None => format!("{} died out", name(*community)),
                },
                WorldEvent::Rose { state } => {
                    format!("{} arose", latest.states[*state].name.meaning)
                }
                WorldEvent::Fell { state } => {
                    format!("{} fell", latest.states[*state].name.meaning)
                }
                WorldEvent::Standard { state } => {
                    format!("{} took a standard", latest.states[*state].name.meaning)
                }
                WorldEvent::City { city } => {
                    format!("A city grew on land {}", latest.cities[*city].region)
                }
                WorldEvent::Koine { community, .. } => {
                    format!("{} formed their own speech", name(*community))
                }
                WorldEvent::Learnt {
                    community,
                    craft,
                    from: None,
                } => format!("{} came upon {}", name(*community), craft.label()),
                WorldEvent::Revealed { religion } => {
                    let r = &latest.religions[*religion];
                    format!(
                        "{} taught {}",
                        latest.varieties[r.sacred].title(&r.founder.form),
                        r.name.meaning
                    )
                }
                WorldEvent::Schism {
                    religion, parent, ..
                } => {
                    format!(
                        "{} broke from {}",
                        latest.faith_name(*religion),
                        latest.faith_name(*parent)
                    )
                }
                WorldEvent::Fixed { state } => {
                    format!("{} fixed in writing", latest.states[*state].name.meaning)
                }
                WorldEvent::MeaningDefined { concept } => {
                    format!("Meaning defined: {}", latest.concepts[*concept].gloss)
                }
                WorldEvent::WordAuthored { concept, .. } => {
                    format!("Word authored: {}", latest.concepts[*concept].gloss)
                }
                // Too frequent to mark: told in the annals instead.
                WorldEvent::Spread { .. }
                | WorldEvent::Displaced { .. }
                | WorldEvent::Learnt { .. }
                | WorldEvent::Converted { .. }
                | WorldEvent::Pejorated { .. }
                | WorldEvent::Coined { .. }
                | WorldEvent::Respelled { .. }
                | WorldEvent::Pilgrimage { .. }
                | WorldEvent::HolyLand { .. }
                | WorldEvent::Temper { .. }
                | WorldEvent::Tone { .. }
                | WorldEvent::PuristReform { .. }
                | WorldEvent::PuristReplacement { .. }
                | WorldEvent::TenetAdopted { .. }
                | WorldEvent::TenetDisputed { .. }
                | WorldEvent::TabooReplaced { .. }
                | WorldEvent::FleetBuilt { .. }
                | WorldEvent::FleetLost { .. }
                | WorldEvent::SeaRouteOpened { .. }
                | WorldEvent::Vernacular { .. } => continue,
            };
            out.push(Marker {
                generation: *generation,
                kind: "event",
                label,
            });
        }
        out.sort_by_key(|m| m.generation);
        out
    }
}

/// Every concept's current word in `variety`, with the forms competing
/// with it.
pub(crate) fn lexicon_rows(world: &World, variety: usize) -> Result<Vec<LexiconRow<'_>>, String> {
    let v = world
        .varieties
        .get(variety)
        .ok_or("No such language variety.")?;
    Ok(v.lexicon
        .slots
        .iter()
        .filter_map(|slot| {
            let dominant = slot.dominant()?;
            let word = v.lexicon.get(dominant);
            Some(LexiconRow {
                concept: &world.concepts[slot.concept].id,
                gloss: &world.concepts[slot.concept].gloss,
                field: world.concepts[slot.concept].field.label(),
                field_order: world.concepts[slot.concept].field as u8,
                rank: world.concepts[slot.concept].stability,
                class: v.gender.class_of(word.id),
                form: lexicon_form(world, variety, word),
                competing_forms: slot
                    .variants
                    .iter()
                    .filter(|variant| variant.lexeme != dominant)
                    .map(|variant| lexicon_form(world, variety, v.lexicon.get(variant.lexeme)))
                    .collect(),
                competitors: slot.variants.len() - 1,
            })
        })
        .collect())
}

/// All names and living local forms of a river as they stand in `world`.
pub(crate) fn river_names(world: &World, id: usize) -> RiverNamesView {
    let names = &world.river_names[id];
    let spoken = world.spoken();
    RiverNamesView {
        river: id,
        names: names
            .iter()
            .map(|name| place_name_view(world, name))
            .collect(),
        exonyms: world
            .varieties
            .iter()
            .enumerate()
            .filter(|(v, _)| spoken[*v] && names.last().is_some_and(|p| p.variety != *v))
            .filter_map(|(v, speech)| {
                let (_, name) = speech
                    .river_exonyms
                    .iter()
                    .find(|(river, _)| *river == id)?;
                Some(place_exonym_view(world, v, name))
            })
            .collect(),
    }
}

/// All names and living local forms of a lake as they stand in `world`.
pub(crate) fn lake_names(world: &World, id: usize) -> LakeNamesView {
    let names = &world.lake_names[id];
    let spoken = world.spoken();
    LakeNamesView {
        lake: id,
        names: names
            .iter()
            .map(|name| place_name_view(world, name))
            .collect(),
        exonyms: world
            .varieties
            .iter()
            .enumerate()
            .filter(|(v, _)| spoken[*v] && names.last().is_some_and(|p| p.variety != *v))
            .filter_map(|(v, speech)| {
                let (_, name) = speech.lake_exonyms.iter().find(|(lake, _)| *lake == id)?;
                Some(place_exonym_view(world, v, name))
            })
            .collect(),
    }
}

/// When a language no longer spoken fell silent: when its last speakers
/// took up another language or came to an end.
pub(crate) fn silent_since(world: &World, variety: usize) -> Option<u32> {
    world.events.iter().rev().find_map(|(g, e)| match e {
        WorldEvent::Shift { from, .. } if *from == variety => Some(*g),
        WorldEvent::Ended { community, .. } if world.communities[*community].variety == variety => {
            Some(*g)
        }
        _ => None,
    })
}

/// The world as it stands in `world`'s generation, apart from the session
/// reading it: every people, language, state, faith, craft, and named place,
/// and the chronicle so far.
fn world_view(world: &World) -> WorldView<'_> {
    let mut annals = annals(world);
    // Authored decisions happen after the year's simulation. Keep their
    // exact order so the chronicle's latest moment is the choice just made.
    annals.sort_by_key(|a| (a.generation, a.before.map(|p| p.action)));
    let spoken = world.spoken();
    // When each language arose: a daughter when it parted, a founding
    // language when its people was founded. A people's first language
    // is the one its first shift left, or the one it speaks if none.
    let mut born: Vec<u32> = world
        .varieties
        .iter()
        .map(|v| v.parent.map_or(0, |f| f.generation))
        .collect();
    for (g, event) in &world.events {
        if let WorldEvent::Found { community } = event {
            let first = world
                .events
                .iter()
                .find_map(|(_, e)| match e {
                    WorldEvent::Shift {
                        community: c, from, ..
                    } if c == community => Some(*from),
                    _ => None,
                })
                .unwrap_or(world.communities[*community].variety);
            born[first] = *g;
        }
    }
    let law_label = |id: &str| {
        world
            .law_by_id(id)
            .map_or_else(|| substrate_label(id), |l| l.label.to_string())
    };
    // Every language that hears another people's name, built once:
    // building an ear reads its whole lexicon.
    let mut ears: Vec<Option<umran_sim::adapt::Adapter>> = vec![None; world.varieties.len()];
    for k in &world.contacts {
        for c in [k.a, k.b] {
            let v = world.communities[c].variety;
            if ears[v].is_none() {
                ears[v] = Some(world.ear(v));
            }
        }
    }
    // Which state, if any, each language is the standard of.
    let standards = world.standards();
    WorldView {
        communities: world
            .communities
            .iter()
            .enumerate()
            .map(|(id, c)| CommunityView {
                id,
                parents: c.parents.clone(),
                name: world.community_name(id),
                meaning: c.name.meaning.clone(),
                ipa: c.name.form.ipa_stressed(
                    world
                        .variety_of(id)
                        .stress_at(c.ended.unwrap_or(world.generation)),
                ),
                coined: c.name.coined,
                faith: c.faith,
                crafts: c.crafts.clone(),
                fleet: c.fleet.clone(),
                // Only when it was written differently, not just said so.
                once: c
                    .name
                    .log
                    .first()
                    .and_then(|e| match &e.event {
                        Event::SoundLaw { before, .. } => Some(world.variety_of(id).title(before)),
                        _ => None,
                    })
                    .filter(|once| *once != world.community_name(id)),
                exonyms: world
                    .contacts
                    .iter()
                    .filter_map(|k| match (k.a == id, k.b == id) {
                        (true, _) => Some(k.b),
                        (_, true) => Some(k.a),
                        _ => None,
                    })
                    .map(|by| Exonym {
                        by,
                        name: world.exonym_heard(
                            ears[world.communities[by].variety]
                                .as_ref()
                                .expect("every contact's languages have ears"),
                            id,
                            by,
                        ),
                    })
                    // A neighbour that says the name as they do adds nothing.
                    .filter(|e| e.name != world.community_name(id))
                    .collect(),
                variety: c.variety,
                size: c.size,
                prestige: c.prestige,
                power: c.power,
                openness: c.openness,
                ethos: c.ethos_at(world.generation),
                region: c.home(),
                lands: c.lands.clone(),
                livelihood: c.livelihood,
                ended: c.ended,
                ended_into: world.events.iter().find_map(|(_, e)| match *e {
                    WorldEvent::Ended { community, into } if community == id => into,
                    _ => None,
                }),
            })
            .collect(),
        varieties: world
            .varieties
            .iter()
            .enumerate()
            .map(|(id, v)| {
                let (consonants, vowels) = v.inventory();
                VarietyView {
                    id,
                    name: language_label(world, id),
                    meaning: v.name.meaning.clone(),
                    parent: v.parent.map(|f| f.variety),
                    forked_at: v.parent.map(|f| f.generation),
                    koine_of: (!v.koine_of.is_empty()).then(|| makeup_views(&v.koine_of)),
                    family: world.family(id),
                    spoken: spoken[id],
                    born: born[id],
                    // When its last speakers took up another language
                    // or came to an end.
                    silent_since: (!spoken[id]).then(|| silent_since(world, id)).flatten(),
                    consonants: ipas(&consonants),
                    vowels: ipas(&vowels),
                    laws: v
                        .laws
                        .iter()
                        .map(|(generation, law)| LawView {
                            generation: *generation,
                            id: law.clone(),
                            label: law_label(law),
                            from: v
                                .waves
                                .iter()
                                .find(|(g, w, _)| (*g, w) == (*generation, law))
                                .map(|&(_, _, f)| f),
                            decision: world
                                .authored_laws
                                .get(&(id, *generation, law.clone()))
                                .copied(),
                        })
                        .collect(),
                    words: v.lexicon.living().count(),
                    word_building: word_building(v),
                    builders: builders(v),
                    minimal_word: v.minimal.label(),
                    stress: v.stress().id(),
                    tones: v.tones(),
                    tonal: v.tonal,
                    geminates: v.lexicon.living().any(|w| {
                        w.form
                            .segs
                            .iter()
                            .any(|s| s.long && !CATALOG.get(s.phone).is_vowel())
                    }),
                    specimen: specimen(v, world.generation),
                    how_synthetic: v.grammar.summary.how_synthetic,
                    contrast_retention: v.grammar.summary.contrast_retention,
                    grammar: grammar_view(world, id),
                    pronouns: pronoun_view(v),
                    harmony: v.harmony.as_ref().map(|h| HarmonyView {
                        feature: h.feature,
                        since: h.since,
                        lost: h.lost,
                    }),
                    standard_of: standards[id],
                    own_words: own_words(world, id),
                    names: v
                        .given
                        .iter()
                        .map(|g| GivenView {
                            name: v.title(&g.name.form),
                            ipa: g.name.form.ipa_stressed(v.stress()),
                            meaning: g.name.meaning.clone(),
                            from: g.from,
                        })
                        .collect(),
                    name_style: v.style,
                    written: v.written,
                    script: variety_script_view(world, id),
                    sacred_of: world.religions.iter().position(|r| r.sacred == id),
                    classical_of: world.classical_of(id),
                    purism: v
                        .purism
                        .iter()
                        .map(|episode| PurismView {
                            since: episode.since,
                            cause: Some(episode.cause),
                            replaced: episode
                                .replaced
                                .iter()
                                .map(|word| PuristWordView {
                                    concept: &world.concepts[word.concept].id,
                                    loan: word.loan_form.clone(),
                                    native: word.native_form.clone(),
                                })
                                .collect(),
                        })
                        .collect(),
                    high: v.high,
                    vernacular: v.vernacular,
                    // How much of the core its written form still
                    // shares with its speech, while it is spoken.
                    kept_from_high: v.high.filter(|_| spoken[id]).map(|h| {
                        umran_sim::compare::intelligibility(&world.varieties[h].lexicon, &v.lexicon)
                    }),
                    known_lands: world
                        .known_lands(id)
                        .into_iter()
                        .filter_map(|region| {
                            let name = world.known_place(id, region)?;
                            Some(KnownLandView {
                                region,
                                spelled: v.title(&name.form),
                                ipa: name.form.ipa_stressed(v.stress()),
                            })
                        })
                        .collect(),
                }
            })
            .collect(),
        states: state_views(world),
        cities: world
            .cities
            .iter()
            .enumerate()
            .map(|(id, city)| CityView {
                id,
                state: city.state,
                region: city.region,
                name: NameView::new(
                    &world.varieties[world.standard_variety(city.state)],
                    &world.city_name(id),
                ),
                size: world.city_size(id),
                since: city.since,
                townsfolk: city.townsfolk,
                makeup: makeup_views(&city.makeup),
            })
            .collect(),
        religions: religion_views(world),
        crafts: craft_views(world),
        continents: continent_views(world),
        contacts: world
            .contacts
            .iter()
            .map(|c| ContactView {
                a: c.a,
                b: c.b,
                intensity: c.intensity,
                kind: kebab(&format!("{:?}", c.kind)),
            })
            .collect(),
        places: place_views(world),
        moves: move_views(world),
        annals,
    }
}

fn word_building(v: &Variety) -> String {
    match v.morphology.kind {
        MorphologyKind::RootPattern => "vowel patterns over consonant roots".into(),
        MorphologyKind::Concatenative => {
            let suffixes = v
                .morphology
                .affixes
                .iter()
                .filter(|(_, a)| a.suffix)
                .count();
            match (suffixes, v.morphology.affixes.len() - suffixes) {
                (_, 0) => "suffixes".into(),
                (0, _) => "prefixes".into(),
                (s, p) if s >= p => "suffixes and some prefixes".into(),
                _ => "prefixes and some suffixes".into(),
            }
        }
    }
}

/// A few basic meanings shown wherever a language appears, so each one can
/// be recognized at a glance and families compared side by side, as in a
/// linguist's comparative word list.
const SPECIMEN: [&str; 6] = ["water", "fire", "stone", "eye", "hand", "night"];

#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpecimenWord {
    concept: &'static str,
    gloss: &'static str,
    spelled: String,
    ipa: String,
    /// How it was spelled before `generation`'s sound changes, if they
    /// changed it.
    was: Option<String>,
    stress: Option<usize>,
    was_ipa: Option<String>,
}

/// `variety`'s specimen as it stood after `generation`'s sound changes,
/// through the words it uses now. Words it took up only later are left
/// out.
pub(crate) fn specimen(variety: &Variety, generation: u32) -> Vec<SpecimenWord> {
    SPECIMEN
        .iter()
        .filter_map(|id| {
            let concept = by_id(id).expect("specimen meanings are concepts");
            let word = variety
                .lexicon
                .word_for(concept)
                .filter(|w| w.born <= generation)?;
            let form = word.form_at(generation);
            let spelled = variety.spell(form);
            let before = word.form_at(generation.saturating_sub(1));
            let was = variety.spell(before);
            let stress = variety.stress_at(generation);
            let ipa = form.ipa_stressed(stress);
            let was_ipa = before.ipa_stressed(variety.stress_at(generation.saturating_sub(1)));
            Some(SpecimenWord {
                concept: CONCEPTS[concept.0 as usize].id.as_ref(),
                gloss: CONCEPTS[concept.0 as usize].gloss.as_ref(),
                was: (was != spelled).then_some(was),
                was_ipa: (was_ipa != ipa).then_some(was_ipa),
                ipa,
                stress: (form.vowel_count() > 1)
                    .then(|| form.stressed_syllable(stress))
                    .flatten(),
                spelled,
            })
        })
        .collect()
}

/// Preview only this law, including a same-year choice after earlier changes.
fn law_specimen(variety: &Variety, law: &umran_sim::laws::Law) -> Vec<SpecimenWord> {
    let stress = variety.stress();
    let next_stress = law.stress.unwrap_or(stress);
    SPECIMEN
        .iter()
        .filter_map(|id| {
            let concept = by_id(id).expect("specimen meanings are concepts");
            let word = variety.lexicon.word_for(concept)?;
            let after = law.apply(&word.form, variety.minimal, stress);
            let spelled = variety.spell(&after);
            let ipa = after.ipa_stressed(next_stress);
            let was = variety.spell(&word.form);
            let was_ipa = word.form.ipa_stressed(stress);
            Some(SpecimenWord {
                concept: CONCEPTS[concept.0 as usize].id.as_ref(),
                gloss: CONCEPTS[concept.0 as usize].gloss.as_ref(),
                was: (was != spelled).then_some(was),
                was_ipa: (was_ipa != ipa).then_some(was_ipa),
                spelled,
                ipa,
                stress: (after.vowel_count() > 1)
                    .then(|| after.stressed_syllable(next_stress))
                    .flatten(),
            })
        })
        .collect()
}

/// Affixes as "-ka" or "ma-"; patterns with C1 C2 C3 for root consonants.
/// Each relation's affix or pattern, then the renewing affix.
fn builders(v: &Variety) -> Vec<Builder> {
    let affix = |a: &umran_sim::morphology::Affix| {
        let written = v.spell(&a.form);
        if a.suffix {
            format!("-{written}")
        } else {
            format!("{written}-")
        }
    };
    let mut out: Vec<Builder> = match v.morphology.kind {
        MorphologyKind::Concatenative => v
            .morphology
            .affixes
            .iter()
            .map(|(r, a)| Builder {
                relation: r.label(),
                shape: affix(a),
            })
            .collect(),
        MorphologyKind::RootPattern => v
            .morphology
            .patterns
            .iter()
            .map(|(r, p)| Builder {
                relation: r.label(),
                shape: p
                    .0
                    .iter()
                    .map(|slot| match slot {
                        Slot::Root(i) => format!("C{}", i + 1),
                        Slot::Fixed(id) => CATALOG.get(*id).ipa().to_string(),
                    })
                    .collect::<Vec<_>>()
                    .join(""),
            })
            .collect(),
    };
    out.push(Builder {
        relation: "renewing",
        shape: affix(&v.morphology.renewing),
    });
    out
}

fn continent_views(world: &World) -> Vec<ContinentView> {
    world
        .map
        .landmasses
        .iter()
        .enumerate()
        .filter(|(_, landmass)| landmass.kind == LandmassKind::Continent)
        .map(|(landmass, _)| ContinentView {
            landmass,
            name: world.continent_names[landmass]
                .as_ref()
                .map(|name| ContinentNameView {
                    name: NameView {
                        name: name.spelled.clone(),
                        ipa: name.ipa.clone(),
                        meaning: name.meaning.clone(),
                    },
                    variety: name.variety,
                    people: name.people,
                    witness: name.witness,
                    since: name.since,
                }),
            peoples: world
                .living()
                .filter(|&c| {
                    world.communities[c]
                        .lands
                        .iter()
                        .any(|&r| world.map.regions[r].landmass == Some(landmass))
                })
                .collect(),
            religions: world
                .religions
                .iter()
                .enumerate()
                .filter(|(_, r)| world.map.regions[r.shrine.region].landmass == Some(landmass))
                .map(|(id, _)| id)
                .collect(),
        })
        .collect()
}

/// Every land that has been held, with all its names.
fn place_views(world: &World) -> Vec<PlaceView> {
    let spoken = world.spoken();
    world
        .places
        .iter()
        .enumerate()
        .filter(|(_, names)| !names.is_empty())
        .map(|(region, names)| PlaceView {
            region,
            seasons: world.climate.seasons.profiles[region],
            exonyms: (0..world.varieties.len())
                .filter(|&v| spoken[v] && names.last().is_some_and(|p| p.variety != v))
                .filter_map(|v| {
                    let speech = &world.varieties[v];
                    let (_, name) = speech.exonyms.iter().find(|(r, _)| *r == region)?;
                    Some(place_exonym_view(world, v, name))
                })
                .collect(),
            names: names.iter().map(|p| place_name_view(world, p)).collect(),
        })
        .collect()
}

fn place_exonym_view(world: &World, variety: usize, name: &Name) -> PlaceExonymView {
    let speech = &world.varieties[variety];
    let spelled = speech.title(&name.form);
    PlaceExonymView {
        variety,
        language: language_label(world, variety),
        ipa: name.form.ipa_stressed(speech.stress()),
        heard: name.coined,
        once: Some(speech.title(name.form_at(name.coined))).filter(|once| *once != spelled),
        spelled,
    }
}

fn place_name_view(world: &World, place: &PlaceName) -> PlaceNameView {
    let speech = &world.varieties[place.variety];
    let spelled = speech.title(&place.name.form);
    let until = place
        .name
        .log
        .last()
        .map_or(place.since, |entry| entry.generation.max(place.since));
    PlaceNameView {
        since: place.since,
        variety: place.variety,
        language: world.language_title_at(place.variety, place.since),
        ipa: place.name.form.ipa_stressed(speech.stress_at(until)),
        meaning: place.name.meaning.clone(),
        origin: match place.origin {
            PlaceOrigin::Coined { .. } => "coined",
            PlaceOrigin::Inherited => "inherited",
            PlaceOrigin::Kept => "kept",
            PlaceOrigin::Borrowed => "borrowed",
        },
        by: match place.origin {
            PlaceOrigin::Coined { community } => Some(community),
            _ => None,
        },
        once: Some(speech.title(place.name.form_at(place.since))).filter(|once| *once != spelled),
        spelled,
    }
}

/// Every people's going to new land, in order.
fn move_views(world: &World) -> Vec<MoveView> {
    world
        .events
        .iter()
        .flat_map(|&(generation, ref event)| {
            if let WorldEvent::Settlement(record) = event {
                return record
                    .plan
                    .routes
                    .iter()
                    .filter(|r| r.from != r.to)
                    .map(|r| MoveView {
                        generation,
                        community: record.daughter.unwrap_or(record.plan.choice.community),
                        from: r.from,
                        to: r.to,
                        kind: if record.daughter.is_some() {
                            "split"
                        } else {
                            "migration"
                        },
                        by_sea: r.by_sea,
                        path: r.path.clone(),
                        legs: r.legs.clone(),
                    })
                    .collect::<Vec<_>>();
            }
            let (community, from, to, kind, by_sea, itinerary) = match event {
                WorldEvent::Migrated {
                    community,
                    from,
                    to,
                    by_sea,
                    itinerary,
                } => (
                    *community,
                    *from,
                    *to,
                    "migration",
                    *by_sea,
                    Some(itinerary),
                ),
                WorldEvent::Split {
                    daughter,
                    from,
                    to,
                    by_sea,
                    travelled: true,
                    itinerary,
                    ..
                } if from != to => (*daughter, *from, *to, "split", *by_sea, itinerary.as_ref()),
                _ => return Vec::new(),
            };
            vec![MoveView {
                generation,
                community,
                from,
                to,
                kind,
                by_sea,
                path: itinerary.map_or_else(Vec::new, |i| i.path.clone()),
                legs: itinerary.map_or_else(Vec::new, |i| i.legs.clone()),
            }]
        })
        .collect()
}

/// Whether the borrowing record explicitly names substrate retention.
fn kept_through_shift(word: &Lexeme) -> bool {
    matches!(
        word.origin,
        Origin::Borrowed {
            cause: umran_sim::LoanCause::Shift { .. },
            ..
        }
    )
}

#[derive(Serialize)]
struct CoinedPartView<'a> {
    concept: &'a str,
    gloss: &'a str,
    spelled: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CoinedView<'a> {
    parts: Vec<CoinedPartView<'a>>,
    kind: umran_sim::coinage::CoinageKind,
    generation: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<usize>,
    opaque_since: Option<u32>,
}

fn coined_view<'a>(variety: &'a Variety, word: &Lexeme) -> Option<CoinedView<'a>> {
    let coined = word.coined.as_ref()?;
    Some(CoinedView {
        parts: coined
            .parts
            .iter()
            .map(|part| CoinedPartView {
                concept: &variety.lexicon.concepts[part.concept].id,
                gloss: &variety.lexicon.concepts[part.concept].gloss,
                spelled: variety.spell(&part.form),
            })
            .collect(),
        kind: coined.kind,
        generation: coined.generation,
        from: coined.from,
        opaque_since: coined.opaque_since,
    })
}

fn origin_view(world: &World, variety: usize, word: &Lexeme) -> OriginView {
    if kept_through_shift(word) {
        let Origin::Borrowed { from, .. } = word.origin else {
            unreachable!()
        };
        return OriginView {
            kind: "kept",
            from: Some(language_label(world, from)),
            generation: word.born,
            from_variety: Some(from),
            cause: origin_cause(world, word),
            authored: false,
        };
    }
    match word.origin {
        Origin::Authored => OriginView {
            kind: "authored",
            from: None,
            generation: word.born,
            from_variety: None,
            cause: None,
            authored: true,
        },
        Origin::Founding => OriginView {
            kind: "inherited",
            from: None,
            generation: word.born,
            from_variety: None,
            cause: None,
            authored: word.authored,
        },
        Origin::Expressive => OriginView {
            kind: "coined",
            from: None,
            generation: word.born,
            from_variety: None,
            cause: None,
            authored: false,
        },
        Origin::Compound { .. } => OriginView {
            kind: "coined",
            from: None,
            generation: word.born,
            from_variety: word.coined.as_ref().and_then(|c| c.from),
            cause: None,
            authored: false,
        },
        Origin::Derived { base, relation } => OriginView {
            kind: "derived",
            from: Some(format!(
                "{} ({})",
                world.concepts[world.varieties[variety].lexicon.get(base).first_sense].gloss,
                relation.label()
            )),
            generation: word.born,
            from_variety: None,
            cause: None,
            authored: false,
        },
        Origin::Renewed { base, with } => {
            let gloss =
                |id| &world.concepts[world.varieties[variety].lexicon.get(id).first_sense].gloss;
            OriginView {
                kind: "derived",
                from: Some(match with {
                    Some(with) => format!("{} + {}", gloss(with), gloss(base)),
                    None => format!("{} (renewed)", gloss(base)),
                }),
                generation: word.born,
                from_variety: None,
                cause: None,
                authored: false,
            }
        }
        Origin::Borrowed { from, .. } => OriginView {
            kind: "borrowed",
            from: Some(language_label(world, from)),
            generation: word.born,
            from_variety: Some(from),
            cause: origin_cause(world, word),
            authored: false,
        },
    }
}

/// The form a word had just after log entry `i`.
fn form_after(word: &Lexeme, i: usize) -> &Form {
    word.log[i + 1..]
        .iter()
        .find_map(|e| match &e.event {
            Event::SoundLaw { before, .. } => Some(before),
            _ => None,
        })
        .unwrap_or(&word.form)
}

fn history(world: &World, variety: usize, word: &Lexeme) -> Vec<HistoryLine> {
    let mut out = vec![HistoryLine {
        generation: word.born,
        cause: origin_cause(world, word),
        text: match word.origin {
            Origin::Authored => format!(
                "Given by the author in year {}, in their own hand",
                word.born * YEARS
            ),
            Origin::Founding => format!(
                "A root of the founding language, for “{}”",
                world.concepts[word.first_sense].gloss
            ),
            Origin::Expressive => {
                format!("Coined for “{}”", world.concepts[word.first_sense].gloss)
            }
            Origin::Compound { modifier, head } => {
                let v = &world.varieties[variety];
                format!(
                    "From {} + {}, for “{}”",
                    v.spell(v.lexicon.get(modifier).form_at(word.born)),
                    v.spell(v.lexicon.get(head).form_at(word.born)),
                    world.concepts[word.first_sense].gloss
                )
            }
            Origin::Derived { base, relation } => {
                let v = &world.varieties[variety];
                let base = v.lexicon.get(base);
                let how = match v.morphology.kind {
                    MorphologyKind::RootPattern => format!("its {} pattern", relation.label()),
                    MorphologyKind::Concatenative => v
                        .morphology
                        .affixes
                        .iter()
                        .find(|(r, _)| *r == relation)
                        .map_or_else(
                            || format!("its {} ending", relation.label()),
                            |(_, a)| {
                                let written = v.spell(&a.form);
                                if a.suffix {
                                    format!("the {} suffix -{written}", relation.label())
                                } else {
                                    format!("the {} prefix {written}-", relation.label())
                                }
                            },
                        ),
                };
                format!(
                    "Built from “{}” with {how}, for “{}”",
                    world.concepts[base.first_sense].gloss, world.concepts[word.first_sense].gloss
                )
            }
            Origin::Renewed { base, with } => {
                let v = &world.varieties[variety];
                let old = v.lexicon.get(base);
                let worn = v.spell(old.form_at(word.born));
                match with {
                    Some(with) => format!(
                        "Compounded from “{}” and the old word {worn}, for “{}”",
                        world.concepts[v.lexicon.get(with).first_sense].gloss,
                        world.concepts[word.first_sense].gloss
                    ),
                    None => {
                        let affix = &v.morphology.renewing;
                        let written = v.spell(&affix.form);
                        let affix = if affix.suffix {
                            format!("-{written}")
                        } else {
                            format!("{written}-")
                        };
                        format!(
                            "The old word {worn} made fuller with {affix}, for “{}”",
                            world.concepts[word.first_sense].gloss
                        )
                    }
                }
            }
            Origin::Borrowed { from, .. } if kept_through_shift(word) => format!(
                "Kept from {} when its speakers changed language, for “{}”",
                world.language_title(from),
                world.concepts[word.first_sense].gloss
            ),
            Origin::Borrowed { from, .. } => format!(
                "Borrowed from {} for “{}”",
                world.language_title(from),
                world.concepts[word.first_sense].gloss
            ),
        },
    }];
    if let Some(generation) = word.coined.as_ref().and_then(|c| c.opaque_since) {
        out.push(HistoryLine {
            generation,
            text: "The parts were no longer recognizable.".into(),
            cause: None,
        });
    }
    let kept = kept_through_shift(word);
    let (passing, folded) = passing_senses(word);
    for (i, entry) in word.log.iter().enumerate() {
        if folded.contains(&i) {
            if let Some(&(concept, times)) = passing.get(&i) {
                out.push(HistoryLine {
                    generation: entry.generation,
                    cause: None,
                    text: if times == 1 {
                        format!(
                            "For a few generations also used for “{}”",
                            world.concepts[concept].gloss
                        )
                    } else {
                        format!(
                            "Now and then used for “{}” too, never for long ({times} times)",
                            world.concepts[concept].gloss
                        )
                    },
                });
            }
            continue;
        }
        let text = match &entry.event {
            // A kept word was never heard as foreign.
            Event::Borrowed { .. } if kept => continue,
            Event::Borrowed { source, from, .. } => format!(
                "Heard as /{}/, adapted to /{}/",
                source.ipa_stressed(world.varieties[*from].stress_at(entry.generation)),
                form_after(word, i)
                    .ipa_stressed(world.varieties[variety].stress_at(entry.generation))
            ),
            Event::SoundLaw { law, before } => {
                let label = world
                    .law_by_id(law)
                    .map_or_else(|| substrate_label(law), |l| l.label.to_string());
                format!(
                    "{label}: /{}/ → /{}/",
                    before.ipa_stressed(
                        world.varieties[variety].stress_at(entry.generation.saturating_sub(1))
                    ),
                    form_after(word, i)
                        .ipa_stressed(world.varieties[variety].stress_at(entry.generation))
                )
            }
            Event::Extended { to } => format!("Also came to mean “{}”", world.concepts[*to].gloss),
            Event::Lost { sense } => {
                format!("No longer used for “{}”", world.concepts[*sense].gloss)
            }
            Event::Obsolete => "Fell out of use".into(),
        };
        out.push(HistoryLine {
            generation: entry.generation,
            text,
            cause: match entry.event {
                Event::Borrowed { cause, .. } => Some(cause_view(world, cause, entry.generation)),
                _ => None,
            },
        });
    }
    if word
        .coined
        .as_ref()
        .is_some_and(|c| c.opaque_since.is_some())
    {
        out.sort_by_key(|line| line.generation);
    }
    out
}

/// Longest a word can hold a sense, in generations, for taking it up and
/// dropping it again to be told as a passing use rather than a change of
/// meaning, as a dictionary records only the senses that took hold.
const PASSING_SENSE: u32 = 10;

/// Senses `word` took up and dropped again within `PASSING_SENSE`
/// generations: per concept, how many times, keyed by the log index of its
/// first such use; and every log index those uses span, to fold away.
fn passing_senses(
    word: &Lexeme,
) -> (
    BTreeMap<usize, (umran_sim::ConceptId, usize)>,
    HashSet<usize>,
) {
    let mut first: HashMap<umran_sim::ConceptId, usize> = HashMap::new();
    let mut passing = BTreeMap::new();
    let mut folded = HashSet::new();
    for (i, entry) in word.log.iter().enumerate() {
        let Event::Extended { to } = entry.event else {
            continue;
        };
        let lost = word.log[i + 1..]
            .iter()
            .position(|e| matches!(e.event, Event::Lost { sense } if sense == to))
            .map(|k| i + 1 + k);
        let Some(j) = lost else { continue };
        if word.log[j].generation - entry.generation > PASSING_SENSE {
            continue;
        }
        folded.extend([i, j]);
        let head = *first.entry(to).or_insert(i);
        passing.entry(head).or_insert((to, 0)).1 += 1;
    }
    (passing, folded)
}

/// A way of life as the annalist names it: "farming", "herding", or
/// "foraging".
pub(crate) fn livelihood_noun(livelihood: Livelihood) -> &'static str {
    match livelihood {
        Livelihood::Farming => "farming",
        Livelihood::Herding => "herding",
        Livelihood::Foraging => "foraging",
    }
}

pub(crate) fn substrate_label(id: &str) -> String {
    if id == "substrate" {
        "Speakers' old accent merged a sound".into()
    } else {
        id.into()
    }
}

fn ipas(ids: &[PhonemeId]) -> Vec<&'static str> {
    ids.iter().map(|id| CATALOG.get(*id).ipa()).collect()
}

fn kebab(debug: &str) -> String {
    let mut out = String::new();
    for (i, ch) in debug.chars().enumerate() {
        if ch.is_uppercase() && i > 0 {
            out.push('-');
        }
        out.extend(ch.to_lowercase());
    }
    out
}

/// Preserve the original JS number until it has been checked against the same
/// entity-ID domain on native and wasm32 targets. Bench checks existence.
fn entity_id(value: f64) -> Result<usize, String> {
    if !value.is_finite() || value < 0.0 || value.fract() != 0.0 || value > u32::MAX as f64 {
        return Err("Choose a valid entity ID.".into());
    }
    Ok(value as usize)
}

fn fail(message: String) -> JsValue {
    JsValue::from_str(&message)
}

fn to_json<T: Serialize + ?Sized>(value: &T) -> Result<String, String> {
    serde_json::to_string(value).map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct Choice {
    id: String,
    name: String,
    description: String,
}

fn grammar_choice(choice: GrammarChoice) -> Choice {
    let (name, description) = match choice {
        GrammarChoice::Suffix => (
            "Suffix",
            "A grammatical ending follows the word: one word marks plural, past, or the object.",
        ),
        GrammarChoice::Prefix => (
            "Prefix",
            "A grammatical beginning precedes the word: one word marks plural, past, or the object.",
        ),
        GrammarChoice::Particle => (
            "Separate word",
            "A separate grammatical word marks plural, past, or the object.",
        ),
        GrammarChoice::None => (
            "No marker",
            "The category has no overt marker at founding; marking may develop later.",
        ),
    };
    Choice {
        id: choice.id().into(),
        name: name.into(),
        description: description.into(),
    }
}

#[derive(Serialize)]
struct NameView {
    name: String,
    ipa: String,
    /// What it meant when coined.
    meaning: String,
}

impl NameView {
    fn new(variety: &Variety, name: &Name) -> Self {
        Self {
            name: variety.title(&name.form),
            ipa: name.form.ipa_stressed(
                variety.stress_at(name.log.last().map_or(name.coined, |e| e.generation)),
            ),
            meaning: name.meaning.clone(),
        }
    }
}

#[derive(Serialize)]
struct Exonym {
    /// The community that uses it.
    by: usize,
    name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CatalogView {
    map_sizes: Vec<Choice>,
    sounds: Vec<SoundView>,
    /// Chart columns and rows, in display order.
    places: Vec<&'static str>,
    manners: Vec<&'static str>,
    heights: Vec<&'static str>,
    presets: Vec<Choice>,
    grammar_choices: Vec<Choice>,
    contacts: Vec<Choice>,
    /// What a people can be named for, and the epithets it can take.
    name_places: Vec<&'static str>,
    name_epithets: Vec<&'static str>,
    /// The crafts a people can be taught.
    crafts: Vec<Choice>,
    /// How many meanings the engine knows: the most any language has words for.
    meanings: usize,
    /// The engine revision, for the colophon.
    revision: u32,
}

/// One catalog segment, placed for the sound chart.
/// Concepts shown in a design preview: basics, nursery words, nature, and
/// a few actions and qualities.
const PREVIEW: &[&str] = &[
    "mother", "father", "child", "person", "1sg", "2sg", "fire", "water", "sun", "moon", "star",
    "night", "stone", "tree", "river", "mountain", "eye", "hand", "heart", "blood", "bird", "dog",
    "fish", "go", "see", "eat", "die", "say", "big", "small", "red", "good",
];

#[derive(Serialize)]
struct PreviewWord<'a> {
    gloss: &'a str,
    spelled: String,
    ipa: String,
    from: Option<String>,
    /// The author's own root, kept verbatim.
    authored: bool,
}

/// One catalog meaning, for pickers.
#[derive(Serialize)]
struct ConceptView<'a> {
    id: &'a str,
    gloss: &'a str,
    /// The field's meaning-set id (`desk.rs`), e.g. "physical-world".
    field: &'static str,
    /// "count" or "mass" for things, "verb", "property", or "function".
    class: &'static str,
    pronoun: bool,
    foundable: bool,
    /// On the Leipzig–Jakarta core list, the desk's "core" set.
    core: bool,
    /// One of the specimen words every language view carries.
    specimen: bool,
    custom: bool,
    tier: Option<umran_sim::Tier>,
}

fn concept_view(id: umran_sim::ConceptId, concept: &Concept, custom: bool) -> ConceptView<'_> {
    use umran_sim::Class;
    ConceptView {
        id: &concept.id,
        gloss: &concept.gloss,
        field: desk::field_id(concept.field),
        class: match concept.class {
            Class::Entity if concept.categories.plural => "count",
            Class::Entity => "mass",
            Class::Event => "verb",
            Class::Property => "property",
            Class::Function => "function",
        },
        pronoun: umran_sim::pronouns::is_pronoun(id),
        foundable: umran_sim::design::foundable(concept),
        core: concept.stability.is_some(),
        specimen: SPECIMEN.contains(&concept.id.as_ref()),
        custom,
        tier: concept.tier,
    }
}

/// One line of an author's root list, read against a design.
#[derive(Serialize)]
struct RootCheck<'a> {
    /// 1-based line in the text.
    line: usize,
    /// The meaning as typed.
    meaning: String,
    /// The form as typed, without its `/…/` or `[…]`.
    ipa: String,
    /// The grammatical category an affix line marks; `None` on a root's.
    affix: Option<&'static str>,
    concept: Option<&'a str>,
    gloss: Option<&'a str>,
    /// The design's spelling of an accepted form.
    spelled: Option<String>,
    /// "ok", "warned", "unknown-meaning", "bad-ipa", "outside-inventory",
    /// or "duplicate"; an affix line may also be "unknown-category" or
    /// "no-side".
    status: &'static str,
    /// A fragment for the UI, never a sentence: the sound the catalog or
    /// the design lacks, "no-vowel", the ambiguous meanings joined by "|",
    /// or the earlier line a duplicate repeats.
    detail: Option<String>,
    /// Meanings whose id or gloss contains the text, up to six.
    suggestions: Vec<&'a str>,
    /// "cluster", "length", or "final": shapes the design's knobs never
    /// draw, accepted all the same.
    warnings: Vec<&'static str>,
}

#[derive(Serialize)]
struct RootsReport<'a> {
    roots: Vec<RootCheck<'a>>,
    design: LanguageDesign,
}

/// The categories an affix line may name: each one's id, and the names a
/// grammar would more often give two of them.
fn affix_category(text: &str) -> Option<Category> {
    let wanted = text.trim().to_lowercase();
    Category::ALL
        .into_iter()
        .find(|category| category.id() == wanted)
        .or(match wanted.as_str() {
            "accusative" => Some(Category::Object),
            "possessive" | "possessor" => Some(Category::Genitive),
            _ => None,
        })
}

/// A line that gives an affix, read against the design: `plural -s`, with
/// the hyphen on the side that joins the word. Returns `None` for a line
/// that gives a root. An accepted affix goes into `design`.
fn affix_line<'a>(
    design: &mut LanguageDesign,
    line: usize,
    meaning: &str,
    ipa: &str,
    earlier: &[RootCheck<'a>],
) -> Option<RootCheck<'a>> {
    let category = affix_category(meaning);
    let (suffix, prefix) = (ipa.strip_prefix('-'), ipa.strip_suffix('-'));
    if category.is_none() && suffix.is_none() && prefix.is_none() {
        return None;
    }
    let mut check = RootCheck {
        line,
        meaning: meaning.to_string(),
        ipa: ipa.to_string(),
        affix: category.map(Category::id),
        concept: None,
        gloss: None,
        spelled: None,
        status: "unknown-category",
        detail: None,
        suggestions: Vec::new(),
        warnings: Vec::new(),
    };
    let Some(category) = category else {
        check.suggestions = Category::ALL.into_iter().map(Category::id).collect();
        return Some(check);
    };
    let (side, bare) = match (suffix, prefix) {
        (Some(bare), None) => (Side::Suffix, bare),
        (None, Some(bare)) => (Side::Prefix, bare),
        // No hyphen, or one at each end: which side it joins is not said.
        _ => {
            check.status = "no-side";
            return Some(check);
        }
    };
    let affix = umran_sim::Affix {
        category,
        side,
        ipa: bare.trim().to_string(),
    };
    match design.check_affix(&affix) {
        Err(umran_sim::AffixError::BadIpa(at)) => {
            check.status = "bad-ipa";
            check.detail = at;
        }
        Err(umran_sim::AffixError::OutsideInventory(ipa)) => {
            check.status = "outside-inventory";
            check.detail = Some(ipa);
        }
        Err(umran_sim::AffixError::Duplicate) => check.status = "duplicate",
        Ok(form) => {
            if let Some(first) = earlier
                .iter()
                .find(|other| other.affix == check.affix && other.spelled.is_some())
            {
                check.status = "duplicate";
                check.detail = Some(first.line.to_string());
            } else {
                check.status = "ok";
                let canonical = umran_sim::Affix {
                    ipa: form.ipa(),
                    ..affix
                };
                let spelled = design.spelling.write(&form);
                check.spelled = Some(match side {
                    Side::Suffix => format!("-{spelled}"),
                    Side::Prefix => format!("{spelled}-"),
                });
                design.affixes.retain(|other| other.category != category);
                design.affixes.push(canonical);
            }
        }
    }
    Some(check)
}

/// A root line's meaning and form: split at the first `:`, `=`, or tab;
/// else before a trailing `/…/` or `[…]`; else at the last space.
fn split_root_line(line: &str) -> (&str, &str) {
    let (meaning, form) = if let Some(i) = line.find([':', '=', '\t']) {
        (&line[..i], &line[i + 1..])
    } else if line.ends_with('/')
        && let Some(i) = line[..line.len() - 1].rfind('/')
    {
        (&line[..i], &line[i..])
    } else if line.ends_with(']')
        && let Some(i) = line.rfind('[')
    {
        (&line[..i], &line[i..])
    } else if let Some(i) = line.rfind(char::is_whitespace) {
        (&line[..i], &line[i..])
    } else {
        (line, "")
    };
    let form = form.trim();
    let form = form
        .strip_prefix('/')
        .and_then(|f| f.strip_suffix('/'))
        .or_else(|| form.strip_prefix('[').and_then(|f| f.strip_suffix(']')))
        .unwrap_or(form);
    (meaning.trim(), form.trim())
}

enum Resolved<'a> {
    One(&'a Concept),
    /// Two or more meanings claim the text.
    Many(Vec<&'a str>),
    /// Nothing does; meanings whose id or gloss contains it, up to six.
    None(Vec<&'a str>),
}

/// A typed meaning against the foundable catalog: an exact id, then an
/// exact gloss, then one alternative of a gloss that lists several
/// ("chief, king"), case-insensitively.
fn resolve_meaning<'a>(concepts: &'a umran_sim::ConceptTable, text: &str) -> Resolved<'a> {
    let wanted = text.trim().to_lowercase();
    if wanted.is_empty() {
        return Resolved::None(Vec::new());
    }
    let pool = || {
        concepts
            .iter()
            .map(|(_, c)| c)
            .filter(|c| umran_sim::design::foundable(c))
    };
    let levels: [&dyn Fn(&Concept) -> bool; 3] = [
        &|c| c.id == wanted,
        &|c| c.gloss.to_lowercase() == wanted,
        &|c| c.gloss.split(", ").any(|alt| alt.to_lowercase() == wanted),
    ];
    for level in levels {
        let hits: Vec<&Concept> = pool().filter(|c| level(c)).collect();
        match hits.as_slice() {
            [] => continue,
            [one] => return Resolved::One(one),
            _ => return Resolved::Many(hits.iter().map(|c| c.id.as_ref()).collect()),
        }
    }
    Resolved::None(
        pool()
            .filter(|c| c.id.contains(&wanted) || c.gloss.to_lowercase().contains(&wanted))
            .map(|c| c.id.as_ref())
            .take(6)
            .collect(),
    )
}

/// Shapes a design's root draw never produces: clusters (an onset or coda
/// of two, or consonants meeting inside a word when inner clusters are
/// off), length (more than three syllables, or long segments the design
/// never draws), and a final consonant when the design closes no words.
fn root_warnings(design: &LanguageDesign, form: &Form) -> Vec<&'static str> {
    let syllables = form.syllables();
    let mut out = Vec::new();
    let cluster = syllables.iter().enumerate().any(|(i, s)| {
        let last = i + 1 == syllables.len();
        let shared = s.coda.len() == 1
            && form.segs[s.coda.start].long
            && syllables
                .get(i + 1)
                .is_some_and(|n| n.onset.start == s.coda.start);
        // A cluster the design lists may begin a syllable.
        let listed = || {
            let onset: Vec<_> = form.segs[s.onset.clone()]
                .iter()
                .map(|seg| seg.phone)
                .collect();
            design
                .clusters
                .iter()
                .any(|cluster| CATALOG.parse_ipa(cluster).as_ref() == Some(&onset))
        };
        (s.onset.len() > 1 && !listed())
            || s.coda.len() > 1
            || (!last && !design.inner_clusters && !s.coda.is_empty() && !shared)
    });
    if cluster {
        out.push("cluster");
    }
    let long = |vowel: bool| {
        form.segs
            .iter()
            .any(|seg| seg.long && CATALOG.get(seg.phone).is_vowel() == vowel)
    };
    if syllables.len() > 3
        || (design.long_vowels == 0.0 && long(true))
        || (design.geminates == 0.0 && long(false))
    {
        out.push("length");
    }
    if design.final_consonants == 0.0
        && form
            .segs
            .last()
            .is_some_and(|seg| !CATALOG.get(seg.phone).is_vowel())
    {
        out.push("final");
    }
    out
}

#[derive(Serialize)]
struct Preview<'a> {
    people: NameView,
    language: NameView,
    words: Vec<PreviewWord<'a>>,
    families: Vec<PreviewWord<'a>>,
    /// Concepts sharing a form with another concept.
    homophones: usize,
    /// Mean syllables per word.
    syllables: f32,
}

#[derive(Serialize)]
struct SoundView {
    ipa: &'static str,
    roman: &'static str,
    vowel: bool,
    /// Consonants: place and manner; vowels: backness and height.
    column: &'static str,
    row: &'static str,
    voiced: bool,
    /// "plain", "aspirated", "breathy", "labialized", or "rounded" for
    /// rounded vowels.
    secondary: &'static str,
    /// Share of the world's languages that have it.
    share: f32,
}

const PLACES: [&str; 11] = [
    "bilabial",
    "labiodental",
    "dental",
    "alveolar",
    "postalveolar",
    "retroflex",
    "palatal",
    "velar",
    "uvular",
    "pharyngeal",
    "glottal",
];
const MANNERS: [&str; 12] = [
    "stop",
    "affricate",
    "fricative",
    "nasal",
    "trill",
    "tap",
    "lateral",
    "lateral-fricative",
    "lateral-affricate",
    "approximant",
    "ejective",
    "implosive",
];
const HEIGHTS: [&str; 7] = [
    "close",
    "near-close",
    "close-mid",
    "mid",
    "open-mid",
    "near-open",
    "open",
];

fn sound_view(id: PhonemeId, seg: Segment) -> SoundView {
    let share = umran_sim::typology::share(id);
    match seg {
        Segment::Consonant(c) => SoundView {
            ipa: c.ipa,
            roman: c.roman,
            vowel: false,
            column: PLACES[c.place as usize],
            row: match c.manner {
                Manner::Stop => "stop",
                Manner::Affricate => "affricate",
                Manner::Fricative => "fricative",
                Manner::Nasal => "nasal",
                Manner::Trill => "trill",
                Manner::Tap => "tap",
                Manner::Lateral => "lateral",
                Manner::LateralFricative => "lateral-fricative",
                Manner::LateralAffricate => "lateral-affricate",
                Manner::Approximant => "approximant",
                Manner::Ejective => "ejective",
                Manner::Implosive => "implosive",
            },
            voiced: c.voiced,
            secondary: match c.secondary {
                Secondary::Plain => "plain",
                Secondary::Aspirated => "aspirated",
                Secondary::Breathy => "breathy",
                Secondary::Labialized => "labialized",
            },
            share,
        },
        Segment::Vowel(v) => SoundView {
            ipa: v.ipa,
            roman: v.roman,
            vowel: true,
            column: match v.backness {
                Backness::Front => "front",
                Backness::Central => "central",
                Backness::Back => "back",
            },
            row: HEIGHTS[v.height as usize],
            voiced: true,
            secondary: if v.rounded { "rounded" } else { "plain" },
            share,
        },
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Overview<'a> {
    telling: TellingId,
    /// The author alone writes this world's sound laws.
    own_laws: bool,
    sim_mode: umran_sim::SimMode,
    at_tip: bool,
    seed: u64,
    point: HistoryPoint,
    mutation: u32,
    generation: u32,
    latest: u32,
    revision: u32,
    /// The stamp of the save as loaded, when another revision wrote it.
    saved_revision: Option<u32>,
    /// The earliest engine revision known to have written this history,
    /// when it is not this one. It outlasts the session that first reread it.
    first_revision: Option<u32>,
    timeline: Vec<Marker>,
    /// Tellings set aside, with what they told that this one does not.
    tellings: Vec<TellingView>,
    #[serde(flatten)]
    world: WorldView<'a>,
}

/// What a reading shows of the world itself. A frozen record keeps the same.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorldView<'a> {
    pub(crate) communities: Vec<CommunityView>,
    pub(crate) varieties: Vec<VarietyView<'a>>,
    pub(crate) contacts: Vec<ContactView>,
    /// Every state that has stood, in the order they arose.
    pub(crate) states: Vec<StateView>,
    pub(crate) cities: Vec<CityView>,
    /// Every religion founded, in order.
    pub(crate) religions: Vec<ReligionView>,
    /// Each continent, as it was known in this generation.
    pub(crate) continents: Vec<ContinentView>,
    /// The crafts, where each began, and who holds it now.
    pub(crate) crafts: Vec<CraftView>,
    /// What each land that has been held is called, through history.
    pub(crate) places: Vec<PlaceView>,
    /// Peoples going to new land: migrations, and split-offs settling
    /// away from home.
    pub(crate) moves: Vec<MoveView>,
    /// What happened, in order, told as a chronicle.
    pub(crate) annals: Vec<Annal>,
}

#[derive(Serialize)]
struct CityView {
    id: usize,
    state: usize,
    region: usize,
    name: NameView,
    size: f32,
    since: u32,
    townsfolk: Option<usize>,
    makeup: Vec<MakeupView>,
}

#[derive(Serialize)]
struct MakeupView {
    variety: usize,
    share: f32,
}

fn makeup_views(makeup: &[(usize, f32)]) -> Vec<MakeupView> {
    makeup
        .iter()
        .map(|&(variety, share)| MakeupView { variety, share })
        .collect()
}

#[derive(Serialize)]
struct ContinentView {
    landmass: usize,
    name: Option<ContinentNameView>,
    peoples: Vec<usize>,
    religions: Vec<usize>,
}

#[derive(Serialize)]
struct ContinentNameView {
    #[serde(flatten)]
    name: NameView,
    variety: usize,
    people: usize,
    witness: usize,
    since: u32,
}

#[derive(Serialize)]
struct TellingView {
    id: TellingId,
    name: String,
    parent: Option<ReadingRef>,
    from: Option<u32>,
    latest: u32,
    tip: HistoryPoint,
    actions: usize,
    /// The kind of decision this telling opened with, if it made one.
    decision: Option<String>,
    /// Kept out of the way: still saved and read, off the main list.
    #[serde(rename = "putAway")]
    put_away: bool,
}

/// A decision named by its kind, from the action alone: the names of the
/// peoples it touched need the world replayed.
fn decision_kind(action: &Action) -> String {
    match action {
        Action::Settle { .. } => "a people settled".into(),
        Action::Found { .. } | Action::FoundRelated { .. } => "a people founded".into(),
        Action::Connect { .. } => "two peoples met".into(),
        Action::Shift { .. } => "a people took up another language".into(),
        Action::State { .. } => "a state founded".into(),
        Action::Religion { .. } => "a faith founded".into(),
        Action::Craft { craft, .. } => {
            format!("a craft taught: {}", format!("{craft:?}").to_lowercase())
        }
        Action::Temper { .. } => "a people's temper turned".into(),
        Action::Law { .. } => "a sound change from the catalog".into(),
        Action::Authored { law, .. } => format!("a sound change: {}", law.title),
        Action::Meaning { meaning } => format!("a meaning of the author's: “{}”", meaning.gloss),
        Action::Word { concept, ipa, .. } => {
            format!("a word of the author's: /{ipa}/ for “{concept}”")
        }
        Action::Conquer { .. } => "a conquest".into(),
        Action::Part { .. } => "dealings ended".into(),
        Action::Collapse { .. } => "a state collapsed".into(),
        Action::Standard { .. } => "a standard language chosen".into(),
        Action::Convert { .. } => "a people converted".into(),
        Action::Schism { .. } => "a schism opened".into(),
        Action::Shock { .. } => "hard times struck".into(),
        Action::Respell { .. } => "a spelling reformed".into(),
        Action::Pace { .. } => "the simulation pace changed".into(),
        Action::BuildWord { concept, .. } => format!("a word built for “{concept}”"),
        Action::Script { script, .. } => format!("a {} script founded", script.label()),
        Action::Inscribe { title, .. } => format!("an inscription: “{title}”"),
        Action::Run { .. } => "the years ran".into(),
    }
}

#[derive(Serialize)]
struct PlaceView {
    region: usize,
    seasons: umran_sim::seasons::SeasonalProfile,
    /// Its names, oldest first; the last is its name now.
    names: Vec<PlaceNameView>,
    /// What speakers of other living languages call it now, each heard
    /// from its holders once and changed since by its own sound laws.
    exonyms: Vec<PlaceExonymView>,
}

#[derive(Serialize)]
struct RiverNamesView {
    river: usize,
    names: Vec<PlaceNameView>,
    exonyms: Vec<PlaceExonymView>,
}

#[derive(Serialize)]
struct LakeNamesView {
    lake: usize,
    names: Vec<PlaceNameView>,
    exonyms: Vec<PlaceExonymView>,
}

#[derive(Serialize)]
struct PlaceExonymView {
    variety: usize,
    language: String,
    spelled: String,
    ipa: String,
    /// The generation its speakers first heard of the land.
    heard: u32,
    /// How it was spelled when they heard it, if it has changed.
    once: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlaceNameView {
    /// The generation its speakers came to hold the land.
    since: u32,
    variety: usize,
    /// The language it is a name in, as that language was called then.
    language: String,
    spelled: String,
    ipa: String,
    meaning: String,
    /// "coined", "inherited", "kept", or "borrowed".
    origin: &'static str,
    /// Who coined it, for a coined name.
    by: Option<usize>,
    /// How it was spelled when its speakers took it up, if it has changed.
    once: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MoveView {
    path: Vec<usize>,
    legs: Vec<umran_sim::Leg>,
    generation: u32,
    community: usize,
    from: usize,
    to: usize,
    /// "migration" or "split".
    kind: &'static str,
    /// Whether they crossed the sea.
    by_sea: bool,
}

#[derive(Serialize)]
struct Marker {
    generation: u32,
    kind: &'static str,
    label: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CommunityView {
    parents: Vec<usize>,
    id: usize,
    /// What it calls itself, spelled in its language.
    name: String,
    meaning: String,
    ipa: String,
    /// Generation the name was coined.
    coined: u32,
    /// How the name was spelled when coined, if sound change has since
    /// altered it.
    once: Option<String>,
    /// What its contacts call it.
    exonyms: Vec<Exonym>,
    variety: usize,
    size: f32,
    prestige: f32,
    power: f32,
    openness: f32,
    ethos: umran_sim::Ethos,
    /// Its heart land, where its name is written on the map.
    region: usize,
    /// Every land it holds, its heart first; for a people that has ended,
    /// the lands it last held.
    lands: Vec<usize>,
    /// How it gets its food: "foraging", "herding", or "farming".
    livelihood: Livelihood,
    /// The generation it ended, if it has.
    ended: Option<u32>,
    /// The people it merged into, if it ended so.
    ended_into: Option<usize>,
    /// The founded religion it holds, if any; else its own folk religion.
    faith: Option<usize>,
    /// The crafts it holds.
    crafts: Vec<Craft>,
    fleet: Option<umran_sim::Fleet>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VarietyView<'a> {
    id: usize,
    /// What its speakers call it.
    name: String,
    meaning: String,
    parent: Option<usize>,
    forked_at: Option<u32>,
    koine_of: Option<Vec<MakeupView>>,
    family: usize,
    spoken: bool,
    /// The generation it arose: founded, parted from its parent, or taken
    /// up in a shift.
    born: u32,
    /// When its last speakers took up another language, if they have.
    silent_since: Option<u32>,
    consonants: Vec<&'static str>,
    vowels: Vec<&'static str>,
    laws: Vec<LawView>,
    words: usize,
    /// How it builds words: "suffixes", "prefixes", mixes, or "vowel
    /// patterns over consonant roots".
    word_building: String,
    /// Each relation's affix or pattern, as written.
    builders: Vec<Builder>,
    /// The smallest word sound change leaves: "two syllables".
    minimal_word: &'static str,
    stress: &'static str,
    geminates: bool,
    tones: usize,
    tonal: Option<umran_sim::tone::Tonal>,
    /// A few basic words, to know the language by.
    specimen: Vec<SpecimenWord>,
    /// Grammar expressed within one audible word, across eligible uses.
    how_synthetic: f32,
    /// Eligible uses whose plural, past, or object form differs from the base.
    contrast_retention: f32,
    grammar: GrammarView,
    pronouns: Vec<PronounView>,
    harmony: Option<HarmonyView>,
    /// The standing state whose standard it is, if any.
    standard_of: Option<usize>,
    /// How many of its meanings it says with words of its own.
    own_words: OwnWords,
    /// The given names in fashion, as said now.
    names: Vec<GivenView>,
    /// "single" or "double": one word, or two joined (Wulf-stan).
    name_style: NameStyle,
    /// The generation it was first written, or last respelled.
    written: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    script: Option<VarietyScriptView>,
    /// The religion whose sacred language it is, if it is one.
    sacred_of: Option<usize>,
    /// The state whose classical form it is, if it is one.
    classical_of: Option<usize>,
    purism: Vec<PurismView<'a>>,
    /// The high written register (sacred, classical, or court standard) its
    /// speakers write, or wrote before writing their own speech.
    high: Option<usize>,
    /// When its speakers began to write their own speech in place of
    /// `high`.
    vernacular: Option<u32>,
    /// 0–1: how much of the core vocabulary its speech still shares with
    /// `high`, while it is spoken.
    kept_from_high: Option<f32>,
    /// Named lands remembered by this language, ordered by region.
    known_lands: Vec<KnownLandView>,
}

#[derive(Serialize)]
struct PronounView {
    cell: &'static str,
    clusivity: Option<&'static str>,
    person: u8,
    number: &'static str,
    polite: bool,
    spelled: String,
    ipa: String,
    since: u32,
    origin: &'static str,
    source: Option<String>,
    object: Option<PronounObjectView>,
    possessive: Option<PronounPossessiveView>,
}

#[derive(Serialize)]
struct PronounObjectView {
    spelled: String,
    ipa: String,
    kind: &'static str,
    since: u32,
}

#[derive(Serialize)]
struct PronounPossessiveView {
    form: String,
    spelled: String,
    marking: umran_sim::grammar::PronounCase,
}

fn pronoun_view(variety: &Variety) -> Vec<PronounView> {
    variety
        .pronouns
        .cells()
        .filter_map(|(person, number, cell)| {
            let word = variety
                .lexicon
                .word_for(umran_sim::concepts::by_id(cell)?)?;
            let (origin, source) = match word.origin {
                Origin::Borrowed { from, source, .. } => (
                    "borrowed",
                    Some(format!("variety:{from}:word:{}", source.0)),
                ),
                Origin::Renewed { base, .. } => (
                    "renewed",
                    Some(
                        variety.lexicon.concepts[variety.lexicon.get(base).first_sense]
                            .id
                            .to_string(),
                    ),
                ),
                _ => ("founding", None),
            };
            Some(PronounView {
                cell,
                clusivity: match cell {
                    "1pl-inclusive" => Some("inclusive"),
                    "1pl-exclusive" => Some("exclusive"),
                    _ => None,
                },
                person,
                number,
                polite: cell == "2sg-polite",
                spelled: variety.written_word(word),
                ipa: word.form.ipa_stressed(variety.stress()),
                since: if cell == "2sg-polite" {
                    variety
                        .pronouns
                        .polite_since
                        .unwrap_or(word.born)
                        .max(word.born)
                } else {
                    word.born
                },
                origin,
                source,
                object: variety
                    .grammar
                    .pronoun_object(word, variety.stress())
                    .map(|r| {
                        let forms = variety.grammar.surface(&word.form, r);
                        PronounObjectView {
                            spelled: forms
                                .iter()
                                .map(|f| variety.spell(f))
                                .collect::<Vec<_>>()
                                .join(" "),
                            ipa: forms
                                .iter()
                                .map(|f| f.ipa_stressed(variety.stress()))
                                .collect::<Vec<_>>()
                                .join(" "),
                            kind: variety.grammar.marker(r.marker).kind.id(),
                            since: r.born,
                        }
                    }),
                possessive: variety
                    .grammar
                    .pronoun_possessive(word, variety.stress())
                    .map(|r| {
                        let forms = variety.grammar.surface(&word.form, r);
                        PronounPossessiveView {
                            form: ipa_surface(&forms, variety.stress()),
                            spelled: spell_surface(variety, &forms),
                            marking: variety.grammar.summary.possessive,
                        }
                    }),
            })
        })
        .collect()
}

#[derive(Serialize)]
struct HarmonyView {
    feature: umran_sim::harmony::Feature,
    since: u32,
    lost: Option<u32>,
}

#[derive(Serialize)]
struct HarmonyAlternant {
    spelled: String,
    ipa: String,
}

#[derive(Serialize)]
struct PurismView<'a> {
    since: u32,
    cause: Option<umran_sim::Cause>,
    replaced: Vec<PuristWordView<'a>>,
}

#[derive(Serialize)]
struct PuristWordView<'a> {
    concept: &'a str,
    loan: String,
    native: String,
}

#[derive(Serialize)]
struct KnownLandView {
    region: usize,
    spelled: String,
    ipa: String,
}

#[derive(Serialize)]
struct Builder {
    relation: &'static str,
    shape: String,
}

#[derive(Serialize)]
struct LawView {
    generation: u32,
    id: std::borrow::Cow<'static, str>,
    label: String,
    /// The variety it spread from, if it came as a wave from a neighbour
    /// rather than arising here.
    from: Option<usize>,
    /// The authored action that applied this law, if any.
    decision: Option<usize>,
}

#[derive(Serialize)]
struct LawChoice {
    id: std::borrow::Cow<'static, str>,
    label: std::borrow::Cow<'static, str>,
    words: usize,
    names: usize,
    specimen: Vec<SpecimenWord>,
    recent: bool,
}

#[derive(Serialize)]
struct ContactView {
    a: usize,
    b: usize,
    intensity: f32,
    kind: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StateView {
    id: usize,
    /// Its name, spelled in its rulers' language.
    name: String,
    meaning: String,
    ipa: String,
    /// How the name was spelled when coined, if sound change has altered it.
    once: Option<String>,
    /// Its first ruler, as his name was said then.
    founder: NameView,
    rulers: usize,
    /// Every people it has ruled, in the order they came under it.
    members: Vec<MemberView>,
    capital: usize,
    rose: u32,
    /// "conquest", "proclaimed", or the challenge it answered:
    /// "hard-times", "crowded", "neighbour", or "comfort".
    rise: &'static str,
    fell: Option<u32>,
    /// "rulers-ended", "capital-lost", "conquered", or "collapsed".
    fall: Option<&'static str>,
    /// Who conquered it, if it fell so.
    fallen_to: Option<usize>,
    /// When its court speech became its standard.
    standard: Option<u32>,
    /// 0–1: how closely its standard is guarded against foreign words.
    purism: f32,
    /// Its standard frozen as a classical form, once fixed.
    classical: Option<ClassicalView>,
    /// How many live in its city, the rulers its tribute feeds.
    city: f32,
    /// Every land it holds: its rulers' and its subjects'. Empty once it
    /// has fallen.
    lands: Vec<usize>,
}

#[derive(Serialize)]
struct ClassicalView {
    variety: usize,
    fixed: u32,
    /// "age" when grammarians fixed it, "fall" when its state fell.
    how: umran_sim::Fixing,
}

#[derive(Serialize)]
struct MemberView {
    community: usize,
    joined: u32,
    left: Option<u32>,
}

/// A given name in fashion.
#[derive(Serialize)]
struct GivenView {
    name: String,
    ipa: String,
    /// What its parts meant: "spear-friend".
    meaning: String,
    /// The sacred language it came from with a faith, if it did.
    from: Option<usize>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReligionView {
    id: usize,
    /// Its fixed name, in the speech of its founders or schismatics.
    name: String,
    meaning: String,
    ipa: String,
    founder: NameView,
    /// The people its founder came from, and their heart land then.
    people: usize,
    land: usize,
    founded: u32,
    /// "troubles", "quiet", or "proclaimed".
    how: &'static str,
    /// The variety holding its founder's speech, frozen.
    sacred: usize,
    converts: bool,
    translates: bool,
    doctrine: Vec<umran_sim::doctrine::Position>,
    disputed: Option<umran_sim::doctrine::Tenet>,
    scripture: bool,
    /// The living peoples that hold it.
    followers: Vec<usize>,
    /// Its meanings, and how the sacred language and each followers'
    /// language says them.
    words: Vec<RenderingRow>,
    shrine: ShrineView,
    parent: Option<usize>,
    split: Option<u32>,
    cause: Option<SchismCause>,
    named: Option<BranchNaming>,
    branches: Vec<usize>,
    shrines: Vec<ShrineView>,
    holy_land: Vec<HolyLand>,
    pilgrims: Vec<Pilgrimage>,
}

#[derive(Serialize)]
struct ShrineView {
    region: usize,
    kind: SacredKind,
    name: NameView,
}

#[derive(Serialize)]
struct CraftView {
    id: Craft,
    name: &'static str,
    /// The generation some people first held it.
    first: Option<u32>,
    /// The peoples that came upon it themselves.
    inventors: Vec<usize>,
    /// The living peoples that hold it.
    holders: Vec<usize>,
    /// Its meanings, and how each holders' language says them.
    words: Vec<RenderingRow>,
}

/// One meaning an idea brought, as several languages say it.
#[derive(Serialize)]
struct RenderingRow {
    concept: &'static str,
    gloss: &'static str,
    renderings: Vec<Rendering>,
}

#[derive(Serialize)]
struct Rendering {
    variety: usize,
    spelled: String,
    ipa: String,
    /// "borrowed", "kept", "stretched", "built", "coined", or "inherited".
    how: &'static str,
    /// The language it was borrowed from, the meaning it was stretched
    /// from, or the word it was built on.
    from: Option<String>,
}

/// How a language says its meanings: with words of its own, with loans,
/// or with one word stretched over several meanings.
#[derive(Serialize)]
struct OwnWords {
    /// Meanings it has a word for.
    meanings: usize,
    /// Said with a native word used for that meaning alone.
    own: usize,
    /// Said with a word borrowed from another people's language.
    loans: usize,
    /// Said with a word that is also the main word for another meaning.
    shared: usize,
}

fn state_views(world: &World) -> Vec<StateView> {
    world
        .states
        .iter()
        .enumerate()
        .map(|(id, s)| {
            let variety = &world.varieties[world.communities[s.rulers].variety];
            let name = variety.title(&s.name.form);
            let lands: Vec<usize> = if s.standing() {
                let mut lands: Vec<usize> = std::iter::once(s.rulers)
                    .chain(s.subjects())
                    .flat_map(|c| world.communities[c].lands.iter().copied())
                    .collect();
                lands.sort_unstable();
                lands.dedup();
                lands
            } else {
                Vec::new()
            };
            StateView {
                id,
                once: s
                    .name
                    .log
                    .first()
                    .and_then(|e| match &e.event {
                        Event::SoundLaw { before, .. } => Some(variety.title(before)),
                        _ => None,
                    })
                    .filter(|once| *once != name),
                name,
                meaning: s.name.meaning.clone(),
                ipa: s.name.form.ipa_stressed(
                    variety.stress_at(s.name.log.last().map_or(s.name.coined, |e| e.generation)),
                ),
                rulers: s.rulers,
                members: s
                    .members
                    .iter()
                    .map(|m| MemberView {
                        community: m.community,
                        joined: m.joined,
                        left: m.left,
                    })
                    .collect(),
                capital: s.capital,
                rose: s.rose,
                rise: match s.how {
                    Rise::Conquest => "conquest",
                    Rise::Proclaimed => "proclaimed",
                    Rise::Challenge(Challenge::HardTimes) => "hard-times",
                    Rise::Challenge(Challenge::Crowded) => "crowded",
                    Rise::Challenge(Challenge::Neighbour) => "neighbour",
                    Rise::Challenge(Challenge::Comfort) => "comfort",
                },
                fell: s.fell.map(|(g, _)| g),
                fall: s.fell.map(|(_, how)| match how {
                    Fall::RulersEnded => "rulers-ended",
                    Fall::CapitalLost => "capital-lost",
                    Fall::Conquered { .. } => "conquered",
                    Fall::Collapsed => "collapsed",
                }),
                founder: NameView::new(variety, &s.founder),
                fallen_to: match s.fell {
                    Some((_, Fall::Conquered { by })) => Some(by),
                    _ => None,
                },
                standard: s.standard,
                purism: s.purism,
                classical: s.classical.map(|k| ClassicalView {
                    variety: k.variety,
                    fixed: k.fixed,
                    how: k.how,
                }),
                city: world.city(id),
                lands,
            }
        })
        .collect()
}

/// How a craft is called in the workbench.
fn craft_name(craft: Craft) -> &'static str {
    match craft {
        Craft::Metalworking => "Metalworking",
        Craft::Riding => "Riding",
        Craft::Seafaring => "Seafaring",
        Craft::Writing => "Writing",
    }
}

fn craft_description(craft: Craft) -> &'static str {
    match craft {
        Craft::Metalworking => "Bronze and iron: stronger in war.",
        Craft::Riding => "Horses: herders range far and conquer.",
        Craft::Seafaring => "Ships: settle and trade across the sea.",
        Craft::Writing => "Spellings fixed; standards change slower.",
    }
}

/// A language's name for display: a faith's sacred language is the
/// founder's speech as it stood, and a classical form a standard as it
/// stood when fixed, so each is marked as such.
pub(crate) fn language_label(world: &World, variety: usize) -> String {
    let title = world.language_title(variety);
    if world.religions.iter().any(|r| r.sacred == variety) {
        format!("Sacred {title}")
    } else if world.classical_of(variety).is_some() {
        format!("Classical {title}")
    } else {
        title
    }
}

fn grammar_view(world: &World, variety: usize) -> GrammarView {
    let v = &world.varieties[variety];
    GrammarView {
        order: v.grammar.order,
        possessor: v.grammar.possessor,
        alignment: v.grammar.alignment,
        adposition: v.grammar.adposition,
        modifier: v.grammar.modifier,
        marking: if v.grammar.has_object_marking() {
            "case"
        } else {
            "order"
        },
        pronoun_case: v.grammar.pronoun_case(),
        agreement: agreement_view(v, v.grammar.agreement(), world.generation),
        object_agreement: agreement_view(v, v.grammar.object_agreement(), world.generation),
        possessive: v.grammar.summary.possessive,
        possessor_agreement: agreement_view(v, v.grammar.possessor_agreement(), world.generation),
        sample: grammar_sample(v, world.generation),
        classes: v
            .gender
            .classes
            .iter()
            .map(|class| NounClassView {
                id: class.id,
                basis: class.basis,
                marker: (!class.marker.segs.is_empty()).then(|| ClassMarkerView {
                    spelled: v.spell(&class.marker),
                    ipa: class.marker.ipa(),
                }),
                members: class.members,
                born: class.born,
                merged_into: class.merged_into,
            })
            .collect(),
        markers: v
            .grammar
            .markers
            .iter()
            .map(|marker| {
                let form = v.spell(&marker.form);
                let spelled = v.written.map_or_else(
                    || form.clone(),
                    |g| {
                        let g = marker.retired.map_or(g, |retired| g.min(retired));
                        v.spell(grammar_form_at(
                            &marker.form,
                            &marker.history,
                            g.max(marker.born),
                        ))
                    },
                );
                let said = (spelled != form).then(|| form.clone());
                GrammarMarkerView {
                    id: marker.id,
                    category: marker.category.id(),
                    kind: marker.kind.id(),
                    scope: marker.scope,
                    template: marker.template.as_ref().map(|t| t.notation()),
                    side: marker.side.id(),
                    form,
                    spelled,
                    said,
                    ipa: marker
                        .form
                        .ipa_stressed(marker.retired.map_or(v.stress(), |g| v.stress_at(g))),
                    share: v.grammar.marker_share(marker.id),
                    origin: grammar_origin_view(world, variety, marker),
                    born: marker.born,
                    retired: marker.retired,
                    productive: marker.productive,
                    alternants: v
                        .grammar
                        .harmony
                        .filter(|_| {
                            marker.kind == MarkerKind::Bound
                                && marker.retired.is_none()
                                && marker.productive
                        })
                        .map(|feature| {
                            feature
                                .alternants(&marker.form)
                                .iter()
                                .map(|form| HarmonyAlternant {
                                    spelled: v.spell(form),
                                    ipa: form.ipa(),
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                    history: grammar_history(
                        world,
                        variety,
                        &marker.history,
                        Some(&marker.form),
                        "marker",
                    ),
                }
            })
            .collect(),
        categories: Category::ALL
            .into_iter()
            .enumerate()
            .map(|(index, category)| {
                let summary = &v.grammar.summary.categories[index];
                GrammarCategoryView {
                    category: category.id(),
                    label: if category == Category::Object
                        && v.grammar.alignment == umran_sim::Alignment::Ergative
                    {
                        "the ergative"
                    } else {
                        category.label()
                    },
                    description: match category {
                        Category::Plural => "Plural marks more than one countable thing.",
                        Category::Past => "Past marks an event before the present.",
                        Category::Object => if v.grammar.alignment == umran_sim::Alignment::Ergative {
                            "Ergative marking distinguishes the agent of a transitive verb from intransitive subjects and objects."
                        } else {
                            "Object marking distinguishes the object of a verb. It applies to count nouns and personal pronouns."
                        },
                        Category::Future => "Future marks an event after the present.",
                        Category::Progressive => "Progressive marks an event in progress.",
                        Category::Genitive => "Genitive marks a countable possessor.",
                    },
                    eligible: summary.eligible,
                    how_synthetic: summary.how_synthetic,
                    contrast_retention: summary.contrast_retention,
                }
            })
            .collect(),
    }
}

fn agreement_view(v: &Variety, agreement: &Agreement, generation: u32) -> AgreementView {
    let stress = v.stress();
    AgreementView {
        role: agreement.role.id(),
        stage: agreement.stage,
        pro_drop: agreement.pro_drop,
        side: agreement.side.id(),
        since: agreement.since,
        cells: agreement
            .living()
            .filter(|cell| cell.born <= generation)
            .map(|cell| {
                let (person, number, _) = umran_sim::pronouns::CELLS
                    .into_iter()
                    .find(|(_, _, id)| *id == cell.cell)
                    .expect("agreement cells are pronoun cells");
                let form = cell.form_at(generation);
                let source = cell
                    .source_form
                    .as_ref()
                    .unwrap_or_else(|| v.lexicon.get(cell.source).form_at(cell.born));
                AgreementCellView {
                    cell: cell.cell,
                    person,
                    number,
                    spelled: v.spell(form),
                    ipa: form.ipa_stressed(stress),
                    source: AgreementSourceView {
                        spelled: v.spell(source),
                        ipa: source.ipa_stressed(v.stress_at(cell.born)),
                    },
                    distinct: agreement.distinct(cell, stress),
                }
            })
            .collect(),
        history: agreement
            .events
            .iter()
            .map(|notice| AgreementHistoryView {
                generation: notice.generation,
                kind: notice.kind,
            })
            .collect(),
    }
}

/// The Leipzig person gloss of a pronoun cell's agreement.
fn agreement_gloss(cell: &str) -> &'static str {
    match cell {
        "1sg" => "1SG",
        "1pl" => "1PL",
        "1pl-inclusive" => "1PL.INCL",
        "1pl-exclusive" => "1PL.EXCL",
        "2sg" => "2SG",
        "2sg-polite" => "2SG.POL",
        "2pl" => "2PL",
        "3sg" => "3SG",
        _ => "3PL",
    }
}

/// Clitics stand for pronouns; only affixes double nouns.
fn agreement_cell<'a>(
    agreement: &'a Agreement,
    cell: &str,
    pronoun: bool,
) -> Option<&'a AgreementForm> {
    match agreement.stage {
        AgreementStage::None => None,
        AgreementStage::Clitic if !pronoun => None,
        _ => agreement.cell(cell),
    }
}

fn omitted_pronoun(agreement: &Agreement, cell: Option<&AgreementForm>) -> bool {
    cell.is_some()
        && match agreement.stage {
            AgreementStage::Clitic => true,
            AgreementStage::Affix => agreement.pro_drop,
            AgreementStage::None => false,
        }
}

fn grammar_sample(variety: &Variety, generation: u32) -> Option<GrammarSample> {
    Some(GrammarSample {
        sentence: phrasebook::render_id(variety, generation, "see-past")?.rendering,
        possession: phrasebook::render_id(variety, generation, "child-of-fish")?.rendering,
        future: phrasebook::render_id(variety, generation, "see-future")?.rendering,
        pronoun: grammar_pronoun_sample(variety, generation),
        possessive: phrasebook::render_id(variety, generation, "my-house").map(|p| p.rendering),
    })
}

fn grammar_pronoun_sample(variety: &Variety, generation: u32) -> Option<PronounSample> {
    Some(PronounSample {
        first: phrasebook::render_id(variety, generation, "see-past")?.rendering,
        second: phrasebook::render_id(variety, generation, "i-you")?.rendering,
    })
}

/// One spoken word of a sample: its text, IPA, and gloss.
struct SampleToken {
    text: String,
    ipa: String,
    gloss: String,
}

/// Affixes sit inside clitics. Within the word and between clitics the marks
/// keep the order the free words stood in: S-O-V, S-V-O, V-S-O.
fn agree_token(
    variety: &Variety,
    verb: &Form,
    gloss: &str,
    subject: Option<(&str, &Form)>,
    object: Option<(&str, &Form)>,
) -> SampleToken {
    let grammar = &variety.grammar;
    let stress = variety.stress();
    let subject_state = grammar.agreement();
    let object_state = grammar.object_agreement();
    let subject_affix = subject
        .filter(|_| subject_state.stage == AgreementStage::Affix)
        .map(|(_, f)| f);
    let object_affix = object
        .filter(|_| object_state.stage == AgreementStage::Affix)
        .map(|(_, f)| f);
    let joined = if subject_affix.is_some() || object_affix.is_some() {
        std::borrow::Cow::Owned(grammar.affix_agreement(
            verb,
            subject_affix,
            object_affix,
            &variety.morphology,
            stress,
        ))
    } else {
        std::borrow::Cow::Borrowed(verb)
    };
    let mut token = SampleToken {
        text: variety.spell(&joined),
        ipa: joined.ipa_stressed(stress),
        gloss: gloss.into(),
    };
    let label = |role, cell| match role {
        AgreementRole::Subject => agreement_gloss(cell).to_owned(),
        AgreementRole::Object => format!("{}.OBJ", agreement_gloss(cell)),
        AgreementRole::Possessor => format!("{}.POSS", agreement_gloss(cell)),
    };
    // Prefixes join object then subject; suffixes join subject then object.
    for side in [Side::Prefix, Side::Suffix] {
        let pieces = match side {
            Side::Prefix => [(object_state, object), (subject_state, subject)],
            Side::Suffix => [(subject_state, subject), (object_state, object)],
        };
        for (state, piece) in pieces {
            if let Some((cell, _)) =
                piece.filter(|_| state.stage == AgreementStage::Affix && state.side == side)
            {
                let label = label(state.role, cell);
                token.gloss = match side {
                    Side::Prefix => format!("{label}-{}", token.gloss),
                    Side::Suffix => format!("{}-{label}", token.gloss),
                };
            }
        }
    }
    // Clitics the same way, outside the word.
    for side in [Side::Prefix, Side::Suffix] {
        let pieces = match side {
            Side::Prefix => [(object_state, object), (subject_state, subject)],
            Side::Suffix => [(subject_state, subject), (object_state, object)],
        };
        for (state, piece) in pieces {
            if let Some((cell, form)) =
                piece.filter(|_| state.stage == AgreementStage::Clitic && state.side == side)
            {
                let text = variety.spell(form);
                let ipa = form.ipa_stressed(stress);
                let label = label(state.role, cell);
                match side {
                    Side::Prefix => {
                        token.text = format!("{text}={}", token.text);
                        token.ipa = format!("{ipa}={}", token.ipa);
                        token.gloss = format!("{label}={}", token.gloss);
                    }
                    Side::Suffix => {
                        token.text = format!("{}={text}", token.text);
                        token.ipa = format!("{}={ipa}", token.ipa);
                        token.gloss = format!("{}={label}", token.gloss);
                    }
                }
            }
        }
    }
    token
}

fn sample_word(
    variety: &Variety,
    concept: &'static str,
    category: Option<Category>,
    generation: u32,
    rendering: &mut GrammarRendering,
    agreement: [Option<&AgreementForm>; 3],
) -> Option<()> {
    let meaning = umran_sim::concepts::by_id(concept)?;
    let word = variety.lexicon.word_for(meaning)?;
    let gloss_base = if umran_sim::pronouns::is_pronoun(meaning) {
        agreement_gloss(concept)
    } else {
        concept
    };
    let realization = category.and_then(|category| {
        word.paradigms
            .iter()
            .find(|p| p.category == category)?
            .realizations
            .iter()
            .filter(|r| r.born <= generation && r.retired.is_none() && r.share > 0.0)
            .max_by(|a, b| a.share.total_cmp(&b.share))
    });
    // Bare possessors at the start of the cycle are legitimate; other
    // requested eligible categories must have a recorded realization.
    if category.is_some_and(|c| {
        variety.lexicon.concepts[meaning].categories.allows(c)
            && !(c == Category::Genitive
                && umran_sim::pronouns::is_pronoun(meaning)
                && variety.grammar.summary.possessive == umran_sim::grammar::PronounCase::None)
    }) && realization.is_none()
    {
        return None;
    }
    let stress = variety.stress();
    // The word's pieces, and which of them is the word itself rather than
    // a particle: that one hosts the verb's person mark.
    let mut pieces: Vec<(Form, String)> = Vec::with_capacity(2);
    let mut host = 0;
    if let Some(realization) = realization {
        let marker = variety.grammar.marker(realization.marker);
        let forms = variety
            .grammar
            .surface_at(&word.form, realization, generation);
        if forms.iter().any(|form| form.segs.is_empty()) {
            return None;
        }
        let label = match category? {
            Category::Past => "PAST",
            Category::Object => "OBJ",
            Category::Plural => "PL",
            Category::Future => "FUT",
            Category::Progressive => "PROG",
            Category::Genitive => "GEN",
        };
        for (index, form) in forms.iter().enumerate() {
            let particle = marker.kind == MarkerKind::Particle
                && ((marker.side == Side::Prefix && index == 0)
                    || (marker.side == Side::Suffix && index == 1));
            let gloss = match marker.kind {
                // A bound mark that sound change has worn to nothing is no
                // longer audible; the sample says so by glossing it bare.
                MarkerKind::Bound | MarkerKind::Pattern
                    if !variety.grammar.audible(&word.form, realization, stress) =>
                {
                    gloss_base.into()
                }
                MarkerKind::Bound | MarkerKind::Pattern
                    if umran_sim::pronouns::is_pronoun(meaning) =>
                {
                    format!("{gloss_base}.{label}")
                }
                MarkerKind::Bound | MarkerKind::Pattern => format!("{gloss_base}-{label}"),
                MarkerKind::Particle if particle => label.into(),
                _ => gloss_base.into(),
            };
            if !particle {
                host = index;
            }
            pieces.push((form.clone(), gloss));
        }
    } else {
        if word.form.segs.is_empty() {
            return None;
        }
        pieces.push((word.form.clone(), gloss_base.into()));
    }
    let mut tokens: Vec<SampleToken> = pieces
        .iter()
        .map(|(form, gloss)| SampleToken {
            text: variety.spell(form),
            ipa: form.ipa_stressed(stress),
            gloss: gloss.clone(),
        })
        .collect();
    let [subject, object, possessor] = agreement.map(|cell| {
        let cell = cell?;
        let form = cell.form_at(generation);
        // Worn marks are unsaid and unglossed, independently for each role.
        (!form.segs.is_empty()).then_some((cell.cell, form))
    });
    if subject.is_some() || object.is_some() {
        let (verb, gloss) = &pieces[host];
        tokens[host] = agree_token(variety, verb, gloss, subject, object);
    }
    if let Some((cell, form)) = possessor {
        let (noun, gloss) = &pieces[host];
        tokens[host] = phrasebook::possessive_token(variety, noun, gloss, cell, form);
    }
    for token in tokens {
        if !rendering.gloss.is_empty() {
            rendering.text.push(' ');
            rendering.ipa.push(' ');
        }
        rendering.text.push_str(&token.text);
        rendering.ipa.push_str(&token.ipa);
        rendering.gloss.push(token.gloss);
    }
    Some(())
}

fn grammar_origin_view(world: &World, variety: usize, marker: &GrammarMarker) -> GrammarOriginView {
    let v = &world.varieties[variety];
    match &marker.origin {
        MarkerOrigin::Founding => GrammarOriginView::Founding,
        MarkerOrigin::Authored => GrammarOriginView::Authored,
        MarkerOrigin::Grammaticalized {
            source,
            concept,
            source_form,
        } => GrammarOriginView::Grammaticalized {
            source: source.0,
            concept: world.concepts[*concept].id.to_string(),
            gloss: world.concepts[*concept].gloss.to_string(),
            source_form: grammar_form_view(v, source_form, marker.born),
        },
        MarkerOrigin::Fused { particle } => GrammarOriginView::Fused {
            particle: *particle,
        },
        MarkerOrigin::Imported {
            from,
            marker: donor_marker,
            source,
        } => GrammarOriginView::Imported {
            from: *from,
            language: language_label(world, *from),
            marker: *donor_marker,
            source: grammar_form_view(&world.varieties[*from], source, marker.born),
        },
    }
}

fn paradigm_views(world: &World, variety: usize, word: &Lexeme) -> Vec<ParadigmView> {
    let v = &world.varieties[variety];
    word.paradigms
        .iter()
        .map(|paradigm| ParadigmView {
            category: paradigm.category.id(),
            label: if paradigm.category == Category::Object
                && v.grammar.alignment == umran_sim::Alignment::Ergative
            {
                "the ergative"
            } else {
                paradigm.category.label()
            },
            realizations: paradigm
                .realizations
                .iter()
                .map(|realization| {
                    let marker = v.grammar.marker(realization.marker);
                    let current = match realization.retired {
                        Some(generation) => {
                            v.grammar
                                .surface_at(word.form_at(generation), realization, generation)
                        }
                        None => v.grammar.surface(&word.form, realization),
                    };
                    let form = spell_surface(v, &current);
                    let spelled = v.written.map_or_else(
                        || form.clone(),
                        |g| {
                            let generation = g.max(word.born).max(realization.born);
                            let generation = realization
                                .retired
                                .map_or(generation, |retired| generation.min(retired));
                            let at = v.grammar.surface_at(
                                word.form_at(generation),
                                realization,
                                generation,
                            );
                            spell_surface(v, &at)
                        },
                    );
                    let said = (spelled != form).then(|| form.clone());
                    RealizationView {
                        marker: marker.id,
                        kind: marker.kind.id(),
                        side: marker.side.id(),
                        form,
                        spelled,
                        said,
                        ipa: ipa_surface(
                            &current,
                            realization.retired.map_or(v.stress(), |g| v.stress_at(g)),
                        ),
                        share: realization.share,
                        born: realization.born,
                        retired: realization.retired,
                        history: grammar_history(
                            world,
                            variety,
                            &realization.history,
                            realization.form.as_ref(),
                            "form",
                        ),
                        marker_history: grammar_history(
                            world,
                            variety,
                            &marker.history,
                            Some(&marker.form),
                            "marker",
                        ),
                    }
                })
                .collect(),
        })
        .collect()
}

fn spell_surface(variety: &Variety, forms: &[Form]) -> String {
    let mut out = String::new();
    for (index, form) in forms.iter().enumerate() {
        if index > 0 {
            out.push(' ');
        }
        out.push_str(&variety.spell(form));
    }
    out
}

fn ipa_surface(forms: &[Form], stress: StressRule) -> String {
    let mut out = String::new();
    for (index, form) in forms.iter().enumerate() {
        if index > 0 {
            out.push(' ');
        }
        out.push_str(&form.ipa_stressed(stress));
    }
    out
}

pub(crate) fn grammar_form_view(
    variety: &Variety,
    form: &Form,
    generation: u32,
) -> GrammarFormView {
    GrammarFormView {
        form: variety.spell(form),
        ipa: form.ipa_stressed(variety.stress_at(generation)),
    }
}

/// A stored grammatical form after a generation, before later changes.
pub(crate) fn grammar_form_at<'a>(
    current: &'a Form,
    entries: &'a [GrammarEntry],
    generation: u32,
) -> &'a Form {
    entries
        .iter()
        .filter(|entry| entry.generation > generation)
        .find_map(|entry| match &entry.event {
            GrammarEvent::SoundLaw { before, .. } | GrammarEvent::Analogy { before } => {
                Some(before)
            }
            _ => None,
        })
        .unwrap_or(current)
}

fn grammar_history(
    world: &World,
    variety: usize,
    entries: &[GrammarEntry],
    current: Option<&Form>,
    subject: &str,
) -> Vec<HistoryLine> {
    let v = &world.varieties[variety];
    let mut out = Vec::with_capacity(entries.len());
    let mut after = current;
    for entry in entries.iter().rev() {
        let stress = v.stress_at(entry.generation);
        let text = match &entry.event {
            GrammarEvent::Created => match after {
                Some(form) => format!(
                    "Introduced this grammatical {subject} as /{}/",
                    form.ipa_stressed(stress)
                ),
                None => format!("Introduced this grammatical {subject}"),
            },
            GrammarEvent::SoundLaw { law, before } => {
                let initial = v.stress_at(entry.generation.saturating_sub(1));
                let mut prior = initial;
                // Several laws can move stress during one generation.
                // Each row needs the rules immediately before and after its law.
                let transition = v
                    .laws
                    .iter()
                    .filter(|(generation, _)| *generation == entry.generation)
                    .find_map(|(_, id)| {
                        let before = prior;
                        prior = world
                            .law_by_id(id)
                            .and_then(|law| law.stress)
                            .unwrap_or(prior);
                        (*id == *law).then_some((before, prior))
                    });
                let (before_stress, after_stress) = transition.unwrap_or((initial, stress));
                let before = before.ipa_stressed(before_stress);
                let label = world
                    .law_by_id(law)
                    .map_or_else(|| substrate_label(law), |law| law.label.to_string());
                match after {
                    Some(form) => format!(
                        "{label}: /{before}/ → /{}/",
                        form.ipa_stressed(after_stress)
                    ),
                    None => format!("{label}: changed /{before}/"),
                }
            }
            GrammarEvent::Analogy { before } => match after {
                Some(form) => format!(
                    "Reshaped to match the pattern used for new words: /{}/ → /{}/",
                    before.ipa_stressed(stress),
                    form.ipa_stressed(stress)
                ),
                None => format!(
                    "Reshaped /{}/ to match the pattern used for new words",
                    before.ipa_stressed(stress)
                ),
            },
            GrammarEvent::Imported { from, source } => {
                let language = world.language_title_at(*from, entry.generation);
                let source =
                    source.ipa_stressed(world.varieties[*from].stress_at(entry.generation));
                match after {
                    Some(form) => format!(
                        "Imported from {language}, heard as /{source}/ and adapted to /{}/",
                        form.ipa_stressed(stress)
                    ),
                    None => format!("Imported from {language}, heard as /{source}/"),
                }
            }
            GrammarEvent::Retired => format!("This grammatical {subject} fell out of use"),
        };
        out.push(HistoryLine {
            generation: entry.generation,
            text,
            cause: None,
        });
        match &entry.event {
            GrammarEvent::SoundLaw { before, .. } | GrammarEvent::Analogy { before } => {
                after = Some(before);
            }
            _ => {}
        }
    }
    out.reverse();
    out
}

/// How many dominant words of `v` use each of its sounds, with the most
/// basic word among them: the lowest stability rank, then the catalog's
/// order, so the example stays the same word across years. Sounds heard
/// only in a competing word, an inflected form, or a particle count no
/// word but keep their place in the inventory with that form as example.
fn sound_uses(world: &World, v: &Variety) -> BTreeMap<u16, (usize, SoundExampleView)> {
    let mut slots: Vec<&umran_sim::lexicon::Slot> = v
        .lexicon
        .slots
        .iter()
        .filter(|slot| slot.dominant().is_some())
        .collect();
    slots.sort_by_key(|slot| {
        let rank = world.concepts[slot.concept].stability;
        (rank.is_none(), rank, slot.concept)
    });
    let stress = v.stress();
    let example =
        |concept: Option<umran_sim::ConceptId>, word: Option<&Lexeme>, form: &Form, gloss: &str| {
            let spelled = match word {
                Some(word) => {
                    let (spelled, said) = written_and_said(v, word);
                    said.unwrap_or(spelled)
                }
                None => v.spell(form),
            };
            SoundExampleView {
                concept: concept.map(|c| world.concepts[c].id.to_string()),
                gloss: gloss.to_string(),
                spelled,
                ipa: form.ipa_stressed(stress),
            }
        };
    // The first form to use a sound is its example.
    let mut uses: BTreeMap<u16, (usize, SoundExampleView)> = BTreeMap::new();
    let mut note = |form: &Form, counts: bool, make: &dyn Fn() -> SoundExampleView| {
        let mut seen = BTreeSet::new();
        for phone in form.phones().map(|p| p.0) {
            if seen.insert(phone) {
                let entry = uses.entry(phone).or_insert_with(|| (0, make()));
                if counts {
                    entry.0 += 1;
                }
            }
        }
    };
    for slot in &slots {
        let word = v.lexicon.get(slot.dominant().expect("filtered"));
        let gloss = &world.concepts[slot.concept].gloss;
        note(&word.form, true, &|| {
            example(Some(slot.concept), Some(word), &word.form, gloss)
        });
    }
    for slot in &slots {
        let gloss = &world.concepts[slot.concept].gloss;
        for variant in &slot.variants {
            let word = v.lexicon.get(variant.lexeme);
            let dominant = slot.dominant() == Some(variant.lexeme);
            if !dominant {
                note(&word.form, false, &|| {
                    example(Some(slot.concept), Some(word), &word.form, gloss)
                });
            }
            for form in word
                .paradigms
                .iter()
                .flat_map(|p| p.realizations.iter())
                .filter(|r| r.retired.is_none())
                .filter_map(|r| r.form.as_ref())
            {
                note(form, false, &|| {
                    example(Some(slot.concept), None, form, gloss)
                });
            }
        }
    }
    for marker in v.grammar.markers.iter().filter(|m| {
        m.kind == umran_sim::grammar::MarkerKind::Particle
            && m.retired.is_none()
            && v.grammar.marker_share(m.id) > 0.0
    }) {
        let gloss = format!("the {} particle", marker.category.label());
        note(&marker.form, false, &|| {
            example(None, None, &marker.form, &gloss)
        });
    }
    uses
}

#[derive(Serialize)]
struct SoundChartView {
    /// Current dominant words, the chart's whole.
    words: usize,
    /// The generation the baseline inventory is taken from.
    since: u32,
    segments: Vec<SoundUseView>,
    /// Sounds the language had at `since` and no current word keeps.
    lost: Vec<SoundUseView>,
}

#[derive(Serialize)]
struct SoundUseView {
    ipa: &'static str,
    vowel: bool,
    words: usize,
    example: SoundExampleView,
    /// Not in the inventory at `since`.
    new: bool,
}

#[derive(Serialize, Clone)]
struct SoundExampleView {
    /// The meaning whose word this is; a particle has none.
    concept: Option<String>,
    gloss: String,
    spelled: String,
    ipa: String,
}

/// A word as written and, when writing has fallen behind speech, as said.
fn written_and_said(variety: &Variety, word: &Lexeme) -> (String, Option<String>) {
    let written = variety.written_word(word);
    let said = variety.spell(&word.form);
    let differs = said != written;
    (written, differs.then_some(said))
}

fn lexicon_form<'a>(world: &'a World, variety: usize, word: &Lexeme) -> LexiconForm<'a> {
    let v = &world.varieties[variety];
    let (spelled, said) = written_and_said(v, word);
    LexiconForm {
        spelled,
        said,
        ipa: word.form.ipa_stressed(v.stress()),
        origin: origin_view(world, variety, word),
        coined: coined_view(v, word),
        changes: word
            .log
            .iter()
            .filter(|entry| matches!(entry.event, Event::SoundLaw { .. }))
            .count(),
    }
}

/// How `variety` came by its word for `concept`: borrowed, stretched from
/// another meaning, built from a word it had, coined, or inherited.
fn rendering(world: &World, variety: usize, concept: umran_sim::ConceptId) -> Option<Rendering> {
    let v = &world.varieties[variety];
    let word = v.lexicon.word_for(concept)?;
    let (how, from) = if word.first_sense != concept {
        (
            "stretched",
            Some(world.concepts[word.first_sense].gloss.to_string()),
        )
    } else {
        let origin = origin_view(world, variety, word);
        let how = match origin.kind {
            "derived" => "built",
            kind => kind,
        };
        (how, origin.from)
    };
    let (spelled, _) = written_and_said(v, word);
    Some(Rendering {
        variety,
        spelled,
        ipa: word.form.ipa_stressed(v.stress()),
        how,
        from,
    })
}

/// For each meaning that waits for `need`, how each of `varieties` says it.
fn renderings(world: &World, need: Need, varieties: &[usize]) -> Vec<RenderingRow> {
    NEEDS
        .iter()
        .filter(|(_, n)| *n == need)
        .filter_map(|(id, _)| by_id(id))
        .map(|concept| RenderingRow {
            concept: CONCEPTS[concept.0 as usize].id.as_ref(),
            gloss: CONCEPTS[concept.0 as usize].gloss.as_ref(),
            renderings: varieties
                .iter()
                .filter_map(|&v| rendering(world, v, concept))
                .collect(),
        })
        .collect()
}

fn religion_views(world: &World) -> Vec<ReligionView> {
    let spoken = world.spoken();
    world
        .religions
        .iter()
        .enumerate()
        .map(|(id, r)| {
            let sacred = &world.varieties[r.sacred];
            let followers: Vec<usize> = world
                .living()
                .filter(|&c| world.communities[c].faith == Some(id))
                .collect();
            // The sacred language first, then each followers' language once.
            let mut varieties = vec![r.sacred];
            for &c in &followers {
                let v = world.communities[c].variety;
                if spoken[v] && !varieties.contains(&v) {
                    varieties.push(v);
                }
            }
            ReligionView {
                id,
                name: world.faith_name(id),
                meaning: r.name.meaning.clone(),
                ipa: NameView::new(&world.varieties[r.name_variety], &r.name).ipa,
                founder: NameView::new(sacred, &r.founder),
                people: r.people,
                land: r.land,
                founded: r.founded,
                how: match r.how {
                    Revelation::Troubles => "troubles",
                    Revelation::Quiet => "quiet",
                    Revelation::Proclaimed => "proclaimed",
                },
                sacred: r.sacred,
                converts: r.converts,
                translates: r.translates,
                doctrine: r.doctrine.positions().collect(),
                disputed: r.disputed,
                scripture: r.scripture,
                followers,
                words: renderings(world, Need::Faith, &varieties),
                shrine: ShrineView {
                    region: r.shrine.region,
                    kind: r.shrine.kind,
                    name: NameView::new(&world.varieties[r.shrine.variety], &r.shrine.name),
                },
                parent: r.parent,
                split: r.split,
                cause: r.cause,
                named: r.named,
                branches: world
                    .religions
                    .iter()
                    .enumerate()
                    .filter_map(|(child, f)| (f.parent == Some(id)).then_some(child))
                    .collect(),
                shrines: r
                    .shrines()
                    .map(|s| ShrineView {
                        region: s.region,
                        kind: s.kind,
                        name: NameView::new(&world.varieties[s.variety], &s.name),
                    })
                    .collect(),
                holy_land: world.holy_lands(id),
                pilgrims: r.pilgrims.clone(),
            }
        })
        .collect()
}

fn craft_views(world: &World) -> Vec<CraftView> {
    let spoken = world.spoken();
    Craft::ALL
        .iter()
        .map(|&craft| {
            let learnt = world.events.iter().filter_map(|(g, e)| match *e {
                WorldEvent::Learnt {
                    community,
                    craft: c,
                    from,
                } if c == craft => Some((*g, community, from)),
                _ => None,
            });
            let first = learnt.clone().map(|(g, _, _)| g).next();
            let inventors = learnt
                .filter(|(_, _, from)| from.is_none())
                .map(|(_, c, _)| c)
                .collect();
            let holders: Vec<usize> = world
                .living()
                .filter(|&c| world.communities[c].crafts.contains(&craft))
                .collect();
            let mut varieties: Vec<usize> = Vec::new();
            for &c in &holders {
                let v = world.communities[c].variety;
                if spoken[v] && !varieties.contains(&v) {
                    varieties.push(v);
                }
            }
            CraftView {
                id: craft,
                name: craft_name(craft),
                first,
                inventors,
                holders,
                words: renderings(world, Need::Craft(craft), &varieties),
            }
        })
        .collect()
}

/// How `variety` says each meaning it has a word for. Words its speakers
/// kept from an older language when they shifted are their own.
fn own_words(world: &World, variety: usize) -> OwnWords {
    let lexicon = &world.varieties[variety].lexicon;
    let dominant: Vec<LexemeId> = lexicon.slots.iter().filter_map(|s| s.dominant()).collect();
    let mut uses: HashMap<LexemeId, usize> = HashMap::new();
    for &id in &dominant {
        *uses.entry(id).or_default() += 1;
    }
    let mut out = OwnWords {
        meanings: dominant.len(),
        own: 0,
        loans: 0,
        shared: 0,
    };
    for &id in &dominant {
        let word = lexicon.get(id);
        if matches!(word.origin, Origin::Borrowed { .. }) && !kept_through_shift(word) {
            out.loans += 1;
        } else if uses[&id] > 1 {
            out.shared += 1;
        } else {
            out.own += 1;
        }
    }
    out
}

/// Another language and its chance-corrected sound similarity for current
/// same-meaning core words, not a count of shared roots.
#[derive(Serialize)]
struct KinView {
    other: usize,
    score: f32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OriginView {
    kind: &'static str,
    from: Option<String>,
    generation: u32,
    from_variety: Option<usize>,
    cause: Option<LoanCauseView>,
    /// An inherited word the author gave at founding, kept verbatim.
    authored: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LexiconRow<'a> {
    concept: &'a str,
    gloss: &'a str,
    field: &'static str,
    /// The field's place in the catalog's order of fields.
    field_order: u8,
    rank: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    class: Option<u32>,
    #[serde(flatten)]
    form: LexiconForm<'a>,
    /// Current competing forms other than the dominant word above.
    competing_forms: Vec<LexiconForm<'a>>,
    competitors: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LexiconForm<'a> {
    /// As written: as it sounded when the language was first written.
    spelled: String,
    /// As said now, spelled the same way, if writing has fallen behind.
    said: Option<String>,
    ipa: String,
    origin: OriginView,
    #[serde(skip_serializing_if = "Option::is_none")]
    coined: Option<CoinedView<'a>>,
    changes: usize,
}

#[derive(Serialize)]
struct HistoryLine {
    generation: u32,
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    cause: Option<LoanCauseView>,
}

#[derive(Serialize)]
struct GrammarView {
    order: WordOrder,
    possessor: PossessorOrder,
    alignment: umran_sim::Alignment,
    adposition: umran_sim::AdpositionOrder,
    modifier: umran_sim::ModifierOrder,
    marking: &'static str,
    #[serde(rename = "pronounCase")]
    pronoun_case: umran_sim::grammar::PronounCase,
    agreement: AgreementView,
    #[serde(rename = "objectAgreement")]
    object_agreement: AgreementView,
    #[serde(skip_serializing_if = "Option::is_none")]
    sample: Option<GrammarSample>,
    markers: Vec<GrammarMarkerView>,
    classes: Vec<NounClassView>,
    categories: Vec<GrammarCategoryView>,
    possessive: umran_sim::grammar::PronounCase,
    #[serde(rename = "possessorAgreement")]
    possessor_agreement: AgreementView,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AgreementView {
    role: &'static str,
    stage: AgreementStage,
    pro_drop: bool,
    side: &'static str,
    /// Generation of the current stage; after a loss, the loss itself.
    since: Option<u32>,
    cells: Vec<AgreementCellView>,
    history: Vec<AgreementHistoryView>,
}

#[derive(Serialize)]
struct AgreementCellView {
    cell: &'static str,
    person: u8,
    number: &'static str,
    spelled: String,
    ipa: String,
    /// The pronoun as it was said when the cell took its form from it.
    source: AgreementSourceView,
    /// Audible and unlike every other living cell.
    distinct: bool,
}

#[derive(Serialize)]
struct AgreementSourceView {
    spelled: String,
    ipa: String,
}

#[derive(Serialize)]
struct AgreementHistoryView {
    generation: u32,
    kind: AgreementKind,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NounClassView {
    id: u32,
    basis: umran_sim::gender::Basis,
    marker: Option<ClassMarkerView>,
    members: usize,
    born: u32,
    merged_into: Option<u32>,
}

#[derive(Serialize)]
struct ClassMarkerView {
    spelled: String,
    ipa: String,
}

#[derive(Serialize)]
struct GrammarSample {
    sentence: GrammarRendering,
    possession: GrammarRendering,
    future: GrammarRendering,
    pronoun: Option<PronounSample>,
    possessive: Option<GrammarRendering>,
}

#[derive(Serialize)]
struct PronounSample {
    first: GrammarRendering,
    second: GrammarRendering,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct GrammarRendering {
    text: String,
    ipa: String,
    gloss: Vec<String>,
    translation: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GrammarCategoryView {
    category: &'static str,
    label: &'static str,
    description: &'static str,
    eligible: usize,
    how_synthetic: f32,
    contrast_retention: f32,
}

#[derive(Serialize)]
struct GrammarMarkerView {
    id: u32,
    category: &'static str,
    kind: &'static str,
    scope: umran_sim::grammar::MarkerScope,
    #[serde(skip_serializing_if = "Option::is_none")]
    template: Option<String>,
    side: &'static str,
    /// Current spoken form, rendered in the language's spelling.
    form: String,
    /// Spelling frozen when the marker was first written or last respelled.
    spelled: String,
    said: Option<String>,
    ipa: String,
    share: f32,
    origin: GrammarOriginView,
    born: u32,
    retired: Option<u32>,
    productive: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    alternants: Vec<HarmonyAlternant>,
    history: Vec<HistoryLine>,
}

#[derive(Serialize)]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
enum GrammarOriginView {
    Founding,
    /// An affix the author gave at founding.
    Authored,
    Grammaticalized {
        source: u32,
        concept: String,
        gloss: String,
        source_form: GrammarFormView,
    },
    Fused {
        particle: u32,
    },
    Imported {
        from: usize,
        language: String,
        marker: u32,
        source: GrammarFormView,
    },
}

#[derive(Clone, PartialEq, Serialize)]
pub(crate) struct GrammarFormView {
    form: String,
    ipa: String,
}

#[derive(Serialize)]
struct ParadigmView {
    category: &'static str,
    label: &'static str,
    realizations: Vec<RealizationView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RealizationView {
    marker: u32,
    kind: &'static str,
    side: &'static str,
    /// Current complete form, with spaces separating a particle from its word.
    form: String,
    /// Complete form frozen at writing or the realization's later birth.
    spelled: String,
    said: Option<String>,
    ipa: String,
    share: f32,
    born: u32,
    retired: Option<u32>,
    history: Vec<HistoryLine>,
    /// The shared marker's own history, especially for separate particles.
    marker_history: Vec<HistoryLine>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VariantView<'a> {
    spelled: String,
    said: Option<String>,
    ipa: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    script: Option<Vec<GlyphView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    script_direction: Option<umran_sim::ScriptDirection>,
    share: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    class: Option<u32>,
    origin: OriginView,
    #[serde(skip_serializing_if = "Option::is_none")]
    coined: Option<CoinedView<'a>>,
    senses: Vec<&'a str>,
    history: Vec<HistoryLine>,
    paradigms: Vec<ParadigmView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    paradigm_table: Option<ParadigmTableView>,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GlyphView {
    pub(crate) base: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) mark: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) coda: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) length: Option<&'static str>,
}

impl From<umran_sim::EncodedGlyph> for GlyphView {
    fn from(g: umran_sim::EncodedGlyph) -> Self {
        Self {
            base: g.base_path(),
            mark: g.mark_path(),
            coda: g.virama.then_some(umran_sim::scripts::VIRAMA_PATH),
            length: g.long.then_some(umran_sim::scripts::GEMINATE_PATH),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VarietyScriptView {
    id: usize,
    family: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    parent_variety: Option<usize>,
    daughters: Vec<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inventor: Option<usize>,
    born: u32,
    kind: umran_sim::ScriptKind,
    direction: umran_sim::ScriptDirection,
    ductus: umran_sim::Ductus,
    #[serde(skip_serializing_if = "Option::is_none")]
    inherent_vowel: Option<&'static str>,
    specimen: Vec<Vec<GlyphView>>,
    graphemes: Vec<GraphemeView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GraphemeView {
    ipa: &'static str,
    spelled: String,
    vowel: bool,
    glyphs: Vec<GlyphView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ParadigmTableView {
    kind: &'static str,
    columns: Vec<&'static str>,
    rows: Vec<ParadigmRowView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ParadigmRowView {
    label: String,
    cells: Vec<ParadigmCellView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ParadigmCellView {
    spelled: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    said: Option<String>,
    ipa: String,
}

fn variety_script_view(world: &World, variety: usize) -> Option<VarietyScriptView> {
    let v = &world.varieties[variety];
    let sid = v.script?;
    let script = world.scripts.get(sid)?;
    let parent_variety = script
        .parent
        .and_then(|p| world.scripts.get(p))
        .map(|ps| ps.variety)
        .filter(|&pv| pv != variety);
    let mut daughters: Vec<usize> = world
        .scripts
        .iter()
        .filter(|s| s.parent == Some(sid) && s.variety != variety)
        .map(|s| s.variety)
        .collect();
    daughters.sort_unstable();
    daughters.dedup();

    let (consonants, vowels) = v.inventory();
    let mut graphemes = Vec::with_capacity(consonants.len() + vowels.len());
    for &c in &consonants {
        let single = Form {
            segs: vec![umran_sim::Seg {
                phone: c,
                long: false,
                tone: None,
            }],
            boundaries: Vec::new(),
            stress: None,
        };
        let chart_form = if let (umran_sim::ScriptKind::Abugida, Some(iv)) =
            (script.kind, script.inherent_vowel)
        {
            Form {
                segs: vec![
                    umran_sim::Seg {
                        phone: c,
                        long: false,
                        tone: None,
                    },
                    umran_sim::Seg {
                        phone: iv,
                        long: false,
                        tone: None,
                    },
                ],
                boundaries: Vec::new(),
                stress: None,
            }
        } else {
            single.clone()
        };
        graphemes.push(GraphemeView {
            ipa: CATALOG.get(c).ipa(),
            spelled: v.spell(&chart_form),
            vowel: false,
            glyphs: phrasebook::encode_glyphs(script, &chart_form),
        });
    }
    for &vw in &vowels {
        let single = Form {
            segs: vec![umran_sim::Seg {
                phone: vw,
                long: false,
                tone: None,
            }],
            boundaries: Vec::new(),
            stress: None,
        };
        graphemes.push(GraphemeView {
            ipa: CATALOG.get(vw).ipa(),
            spelled: v.spell(&single),
            vowel: true,
            glyphs: phrasebook::encode_glyphs(script, &single),
        });
    }

    let specimen = SPECIMEN
        .iter()
        .filter_map(|&id| {
            let cid = world.concepts.by_id(id)?;
            let word = v.lexicon.word_for(cid)?;
            let frozen_gen = v.written.unwrap_or(world.generation).max(word.born);
            Some(phrasebook::encode_glyphs(script, word.form_at(frozen_gen)))
        })
        .collect();

    Some(VarietyScriptView {
        id: sid,
        family: script.family,
        parent_variety,
        daughters,
        inventor: script.inventor,
        born: script.born,
        kind: script.kind,
        direction: script.direction,
        ductus: script.ductus,
        inherent_vowel: script.inherent_vowel.map(|p| CATALOG.get(p).ipa()),
        specimen,
        graphemes,
    })
}

fn paradigm_table_view(
    world: &World,
    variety: usize,
    concept: umran_sim::ConceptId,
    word: &Lexeme,
) -> Option<ParadigmTableView> {
    let v = &world.varieties[variety];
    let meta = &world.concepts[concept];
    let stress = v.stress();
    let has_cat = |cat: Category| {
        word.paradigms.iter().any(|p| {
            p.category == cat
                && p.realizations
                    .iter()
                    .any(|r| r.born <= world.generation && r.retired.is_none() && r.share > 0.0)
        })
    };

    if meta.class == umran_sim::concepts::Class::Entity
        && !umran_sim::pronouns::is_pronoun(concept)
        && meta.categories.allows(Category::Plural)
    {
        let has_pl = has_cat(Category::Plural);
        let mut cases: Vec<(&str, Option<Category>)> = vec![(
            if v.grammar.alignment == umran_sim::Alignment::Ergative {
                "Absolutive"
            } else {
                "Direct"
            },
            None,
        )];
        if has_cat(Category::Object) {
            cases.push((
                if v.grammar.alignment == umran_sim::Alignment::Ergative {
                    "Ergative"
                } else {
                    "Object"
                },
                Some(Category::Object),
            ));
        }
        if has_cat(Category::Genitive) {
            cases.push(("Genitive", Some(Category::Genitive)));
        }
        if !has_pl && cases.len() < 2 {
            return None;
        }
        let columns = if has_pl {
            vec!["Singular", "Plural"]
        } else {
            vec!["Singular"]
        };
        let mut rows = Vec::with_capacity(cases.len());
        for (label, case_cat) in cases {
            let mut cells = Vec::with_capacity(columns.len());
            for &pl in if has_pl {
                &[false, true][..]
            } else {
                &[false][..]
            } {
                let nom = v.grammar.inflect_nominal(
                    word,
                    pl,
                    case_cat,
                    &v.morphology,
                    stress,
                    world.generation,
                )?;
                let forms: Vec<Form> = nom.pieces.into_iter().map(|(f, _)| f).collect();
                let current_spelled = spell_surface(v, &forms);
                let frozen_spelled = v.written.and_then(|wg| {
                    let g = wg.max(word.born);
                    let mut frozen_word = word.clone();
                    frozen_word.form = word.form_at(g).clone();
                    let fnm = v.grammar.inflect_nominal(
                        &frozen_word,
                        pl,
                        case_cat,
                        &v.morphology,
                        v.stress_at(g),
                        g,
                    )?;
                    let fforms: Vec<Form> = fnm.pieces.into_iter().map(|(f, _)| f).collect();
                    Some(spell_surface(v, &fforms))
                });
                let spelled = frozen_spelled.unwrap_or_else(|| current_spelled.clone());
                let said = (spelled != current_spelled).then_some(current_spelled);
                cells.push(ParadigmCellView {
                    spelled,
                    said,
                    ipa: ipa_surface(&forms, stress),
                });
            }
            rows.push(ParadigmRowView {
                label: label.to_string(),
                cells,
            });
        }
        return Some(ParadigmTableView {
            kind: "nominal",
            columns,
            rows,
        });
    }

    if meta.class == umran_sim::concepts::Class::Event {
        let mut tam_cols: Vec<(&'static str, Option<Category>)> = vec![("Present", None)];
        if has_cat(Category::Past) {
            tam_cols.push(("Past", Some(Category::Past)));
        }
        if has_cat(Category::Future) {
            tam_cols.push(("Future", Some(Category::Future)));
        }
        if has_cat(Category::Progressive) {
            tam_cols.push(("Progressive", Some(Category::Progressive)));
        }
        let ag = v.grammar.agreement();
        let ag_cells: Vec<&AgreementForm> = if ag.stage != AgreementStage::None {
            ag.living()
                .filter(|c| {
                    c.born <= world.generation && !c.form_at(world.generation).segs.is_empty()
                })
                .collect()
        } else {
            Vec::new()
        };
        if ag_cells.is_empty() && tam_cols.len() < 2 {
            return None;
        }
        let columns: Vec<&'static str> = tam_cols.iter().map(|(lbl, _)| *lbl).collect();
        let mut rows = Vec::new();
        if !ag_cells.is_empty() {
            for cell in ag_cells {
                let mut cells = Vec::with_capacity(tam_cols.len());
                for &(_, tam) in &tam_cols {
                    let (forms, host) = verb_tam_pieces(v, word, tam, world.generation)?;
                    let tok = agree_token(
                        v,
                        &forms[host],
                        "",
                        Some((cell.cell, cell.form_at(world.generation))),
                        None,
                    );
                    let mut spelled_parts = Vec::with_capacity(forms.len());
                    let mut ipa_parts = Vec::with_capacity(forms.len());
                    for (idx, f) in forms.iter().enumerate() {
                        if idx == host {
                            spelled_parts.push(tok.text.clone());
                            ipa_parts.push(tok.ipa.clone());
                        } else {
                            spelled_parts.push(v.spell(f));
                            ipa_parts.push(f.ipa_stressed(stress));
                        }
                    }
                    cells.push(ParadigmCellView {
                        spelled: spelled_parts.join(" "),
                        said: None,
                        ipa: ipa_parts.join(" "),
                    });
                }
                rows.push(ParadigmRowView {
                    label: agreement_gloss(cell.cell).to_string(),
                    cells,
                });
            }
        } else {
            for pid in ["1sg", "2sg", "3sg", "1pl", "2pl", "3pl"] {
                let Some(pcid) = world.concepts.by_id(pid) else {
                    continue;
                };
                let Some(pword) = v.lexicon.word_for(pcid) else {
                    continue;
                };
                if pword.form.segs.is_empty() {
                    continue;
                }
                let mut cells = Vec::with_capacity(tam_cols.len());
                for &(_, tam) in &tam_cols {
                    let (mut forms, _) = verb_tam_pieces(v, word, tam, world.generation)?;
                    if v.grammar.order == WordOrder::VSO {
                        forms.push(pword.form.clone());
                    } else {
                        forms.insert(0, pword.form.clone());
                    }
                    cells.push(ParadigmCellView {
                        spelled: spell_surface(v, &forms),
                        said: None,
                        ipa: ipa_surface(&forms, stress),
                    });
                }
                rows.push(ParadigmRowView {
                    label: agreement_gloss(pid).to_string(),
                    cells,
                });
            }
        }
        if rows.is_empty() {
            return None;
        }
        return Some(ParadigmTableView {
            kind: "verbal",
            columns,
            rows,
        });
    }

    None
}

fn verb_tam_pieces(
    v: &Variety,
    word: &Lexeme,
    tam: Option<Category>,
    generation: u32,
) -> Option<(Vec<Form>, usize)> {
    let Some(cat) = tam else {
        return Some((vec![word.form.clone()], 0));
    };
    let rel = word
        .paradigms
        .iter()
        .find(|p| p.category == cat)?
        .realizations
        .iter()
        .filter(|r| r.born <= generation && r.retired.is_none() && r.share > 0.0)
        .max_by(|a, b| a.share.total_cmp(&b.share))?;
    let marker = v.grammar.marker(rel.marker);
    let surface = v.grammar.surface_at(&word.form, rel, generation);
    let mut host = 0;
    for idx in 0..surface.len() {
        let particle = marker.kind == MarkerKind::Particle
            && ((marker.side == Side::Prefix && idx == 0)
                || (marker.side == Side::Suffix && idx == 1));
        if !particle {
            host = idx;
        }
    }
    Some((surface, host))
}

#[derive(Serialize)]
struct Cognate {
    variety: usize,
    name: String,
    spelled: String,
    ipa: String,
}

#[derive(Serialize)]
struct WordView<'a> {
    concept: &'a str,
    gloss: &'a str,
    field: &'static str,
    rank: Option<u8>,
    related: Vec<&'a str>,
    variants: Vec<VariantView<'a>>,
    cognates: Vec<Cognate>,
}

/// Measure the fixed canonical course, including its actual outlet. Drawing
/// coordinates cannot supply a distance on a sphere, especially at a chart seam.
fn river_view<'a>(map: &Map, id: usize, river: &'a River) -> Result<RiverView<'a>, String> {
    let last = *river
        .course
        .last()
        .ok_or_else(|| format!("River {id} has no course."))?;
    let join_at = match river.joins {
        Some(_) => Some(
            map.drainage[last]
                .ok_or_else(|| format!("River {id} has no downstream confluence."))?,
        ),
        None => None,
    };
    let length_km = if map.geography.has_lakes() {
        f64::from(map.radius_km)
            * river
                .channel
                .windows(2)
                .map(|pair| angular_distance(pair[0], pair[1]))
                .sum::<f64>()
    } else {
        let endpoint = if let Some(region) = join_at {
            map.regions[region].position
        } else {
            map.shared_midpoint(last, river.mouth)
                .ok_or_else(|| format!("River {id} has no shared coastal boundary."))?
        };
        let course_radians: f64 = river
            .course
            .windows(2)
            .map(|pair| {
                angular_distance(map.regions[pair[0]].position, map.regions[pair[1]].position)
            })
            .sum();
        f64::from(map.radius_km)
            * (course_radians + angular_distance(map.regions[last].position, endpoint))
    };
    Ok(RiverView {
        id,
        course: &river.course,
        channel: &river.channel,
        mouth: river.mouth,
        catchment: &river.catchment,
        joins: river.joins,
        join_at,
        length_km,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MapView<'a> {
    size: MapSize,
    geography: GeographyVersion,
    radius_km: f32,
    width: f32,
    height: f32,
    /// Equirectangular equatorial drawing scale, not a physical metric elsewhere.
    km_per_unit: f32,
    regions: Vec<RegionView>,
    landmasses: Vec<LandmassView>,
    rivers: Vec<RiverView<'a>>,
    lakes: Vec<LakeView<'a>>,
    climate_zones: Vec<ClimateZoneView<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RegionView {
    id: usize,
    terrain: Terrain,
    area_km2: f32,
    elevation: f32,
    moisture: f32,
    warmth: f32,
    climate_zone: Option<usize>,
    /// Index into the map's landmasses; `None` for sea.
    landmass: Option<usize>,
    /// Longitude east and latitude north, in degrees.
    center: [f64; 2],
    /// Canonical clockwise, unclosed small-polygon ring in geographic degrees.
    boundary: Vec<[f64; 2]>,
    /// Derived equirectangular drawing coordinates, never physical distances.
    site: [f32; 2],
    coastal: bool,
    /// Land on an island rather than a continent.
    island: bool,
    /// Regions sharing a border with it.
    neighbours: Vec<usize>,
}

#[derive(Serialize)]
struct LandmassView {
    id: usize,
    kind: LandmassKind,
    regions: Vec<usize>,
    anchor: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RiverView<'a> {
    id: usize,
    course: &'a [usize],
    channel: &'a [[f64; 3]],
    mouth: usize,
    catchment: &'a [usize],
    joins: Option<usize>,
    join_at: Option<usize>,
    length_km: f64,
}

#[derive(Serialize)]
struct LakeView<'a> {
    id: usize,
    regions: &'a [usize],
    outlet: Option<usize>,
}

#[derive(Serialize)]
struct ClimateZoneView<'a> {
    id: usize,
    regions: &'a [usize],
}

#[derive(Serialize)]
struct ClimateView {
    generation: u32,
    zones: Vec<ZoneClimateView>,
    regions: Vec<RegionClimateView>,
    rivers: Vec<RiverFlowView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ZoneClimateView {
    id: usize,
    epoch: u32,
    remaining: u32,
    wetness: f32,
    warmth: f32,
    target_wetness: f32,
    target_warmth: f32,
    cause: ClimateCause,
    severity: u8,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RegionClimateView {
    id: usize,
    zone: Option<usize>,
    wetness: f32,
    warmth: f32,
    vegetation: Terrain,
    river_flow: f32,
    feeding: FeedingView,
    severe: bool,
    seasons: umran_sim::seasons::SeasonalProfile,
}

#[derive(Serialize)]
struct FeedingView {
    foraging: f32,
    herding: f32,
    farming: f32,
}

#[derive(Serialize)]
struct RiverFlowView {
    id: usize,
    flow: f32,
    flowing: bool,
}

#[derive(Serialize)]
struct WordMapView<'a> {
    concept: &'a str,
    gloss: &'a str,
    words: Vec<MapWord>,
}

#[derive(Serialize)]
struct MapWord {
    community: usize,
    spelled: String,
    ipa: String,
    /// Words with the same group descend from one root.
    group: usize,
    origin: OriginView,
}

#[cfg(test)]
mod tests {
    use super::*;
    use umran_sim::chronicle::SPHERICAL_GEOGRAPHY_REVISION;
    use umran_sim::{CONCEPTS, catalog};

    #[test]
    fn pronoun_view_exposes_both_sides_of_clusivity() {
        let mut observed = false;
        for seed in 0..40 {
            let world = World::solo(
                seed,
                &umran_sim::SoundProfile::base(),
                umran_sim::Params::static_society(),
            );
            let v = &world.varieties[0];
            let view = pronoun_view(v);
            assert_eq!(
                view.len(),
                if v.pronouns.inclusive_exclusive { 7 } else { 6 }
            );
            if !v.pronouns.inclusive_exclusive {
                assert!(view.iter().all(|cell| cell.clusivity.is_none()));
                continue;
            }
            observed = true;
            assert!(!view.iter().any(|cell| cell.cell == "1pl"));
            for (id, clusivity) in [
                ("1pl-inclusive", "inclusive"),
                ("1pl-exclusive", "exclusive"),
            ] {
                let cell = view.iter().find(|cell| cell.cell == id).unwrap();
                assert_eq!(cell.clusivity, Some(clusivity));
                assert_eq!((cell.person, cell.number), (1, "pl"));
                assert!(!cell.ipa.is_empty());
            }
        }
        assert!(observed);
    }

    #[test]
    fn entity_ids_preserve_integers_and_reject_js_coercions() {
        for (value, expected) in [(0.0, 0), (42.0, 42), (u32::MAX as f64, u32::MAX as usize)] {
            assert_eq!(entity_id(value).unwrap(), expected);
        }
        for value in [
            -1.0,
            0.5,
            u32::MAX as f64 + 0.5,
            u32::MAX as f64 + 1.0,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ] {
            assert!(entity_id(value).is_err(), "invalid entity ID: {value}");
        }
    }

    const PEOPLE: &str = r#"{"kind":"people"}"#;
    const RIVER: &str = r#"{"kind":"place","place":"river"}"#;

    fn found(name: &str, preset: &str) -> String {
        let design = LanguageDesign::preset(preset, 1).unwrap();
        serde_json::json!({
            "kind": "found", "naming": {"kind": "people"}, "design": design, "seed": name.len(), "power": 0.5, "openness": 0.5
        })
        .to_string()
    }

    #[test]
    fn tellings_are_put_away_and_a_world_keeps_to_the_authors_laws() {
        let mut bench = Bench::new(7, "small").unwrap();
        bench.act(&found("Test", "familiar")).unwrap();
        let read = |bench: &mut Bench| -> serde_json::Value {
            let at = bench.latest();
            serde_json::from_str(&bench.overview(at).unwrap()).unwrap()
        };
        assert_eq!(read(&mut bench)["ownLaws"], false);
        bench.set_own_laws(true).unwrap();
        bench.act(r#"{"kind":"run","generations":30}"#).unwrap();
        let overview = read(&mut bench);
        assert_eq!(overview["ownLaws"], true);
        assert_eq!(overview["varieties"][0]["laws"], serde_json::json!([]));
        assert!(bench.set_own_laws(false).is_err());
        // The save says what it needs, and reads back the same world.
        let saved: serde_json::Value = serde_json::from_str(&bench.save().unwrap()).unwrap();
        assert_eq!(saved["needs"], serde_json::json!(["own-laws"]));
        let mut reloaded = Bench::load(&bench.save().unwrap()).unwrap();
        assert_eq!(read(&mut reloaded)["ownLaws"], true);
        assert_eq!(
            reloaded.chronicle.latest().varieties[0].lexicon,
            bench.chronicle.latest().varieties[0].lexicon
        );
        // A second telling; the first is put away, brought back, and then
        // removed for good only once it is put away.
        let mutation = overview["mutation"].as_u64().unwrap() as u32;
        bench
            .retell(0, mutation, 0, &found("Test", "polynesian"))
            .unwrap();
        assert!(bench.put_away(1, true).is_err());
        assert!(bench.remove_telling(0).is_err());
        bench.put_away(0, true).unwrap();
        let tellings = read(&mut bench)["tellings"].clone();
        assert_eq!(tellings[0]["putAway"], true);
        assert_eq!(tellings[1]["putAway"], false);
        let kept = Bench::load(&bench.save().unwrap()).unwrap();
        assert!(kept.chronicle.tellings()[0].put_away);
        bench.put_away(0, false).unwrap();
        bench.put_away(0, true).unwrap();
        bench.remove_telling(0).unwrap();
        let tellings = read(&mut bench)["tellings"].clone();
        assert_eq!(tellings.as_array().unwrap().len(), 1);
        assert_eq!(tellings[0]["parent"], serde_json::Value::Null);
        let reloaded = Bench::load(&bench.save().unwrap()).unwrap();
        assert_eq!(reloaded.chronicle.tellings().len(), 1);
        assert_eq!(reloaded.chronicle.recipe().last_telling, 0);
    }

    #[test]
    fn a_decision_is_changed_or_dropped_in_a_new_telling() {
        let mut bench = Bench::new(7, "small").unwrap();
        bench.act(&found("Test", "familiar")).unwrap();
        let law = |source: &str| {
            let law = umran_sim::notation::parse("Soft endings", source)
                .law
                .unwrap();
            serde_json::json!({"kind": "authored", "variety": 0, "law": law}).to_string()
        };
        bench.act(&law("∅ > e / C _ #")).unwrap();
        bench.act(r#"{"kind":"run","generations":4}"#).unwrap();
        bench
            .act(r#"{"kind":"temper","community":0,"axis":"pious","amount":0.2}"#)
            .unwrap();
        let overview: serde_json::Value =
            serde_json::from_str(&bench.overview(4).unwrap()).unwrap();
        let mutation = overview["mutation"].as_u64().unwrap() as u32;
        let saved = bench.save().unwrap();
        // A stale preview, a refused change, and a run change nothing.
        assert!(
            bench
                .retell(0, mutation.wrapping_add(1), 1, "null")
                .is_err()
        );
        assert!(
            bench
                .retell(
                    0,
                    mutation,
                    1,
                    &law("∅ > e / C _ #").replace("\"variety\":0", "\"variety\":9")
                )
                .is_err()
        );
        assert!(bench.retell(0, mutation, 2, "null").is_err());
        assert_eq!(bench.save().unwrap(), saved);
        // The law rewritten: a new telling, with the later nudge repeated.
        let answer: serde_json::Value =
            serde_json::from_str(&bench.retell(0, mutation, 1, &law("∅ > a / C _ #")).unwrap())
                .unwrap();
        assert_eq!(answer["telling"], 1);
        assert_eq!(answer["leftOut"], serde_json::json!([]));
        let decisions: serde_json::Value =
            serde_json::from_str(&bench.decisions().unwrap()).unwrap();
        assert_eq!(
            decisions
                .as_array()
                .unwrap()
                .iter()
                .map(|d| d["kind"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["found", "authored", "temper"]
        );
        // Each decision carries what its form begins from.
        assert_eq!(
            decisions[1]["law"],
            serde_json::json!({"title": "Soft endings", "source": "∅ > a / C _ #", "variety": 0})
        );
        assert_eq!(decisions[0]["founding"]["kind"], "found");
        assert!(decisions[0]["founding"]["design"]["sounds"].is_array());
        assert!(decisions[2].get("founding").is_none() && decisions[2].get("law").is_none());
        // A founding reshaped keeps every later decision.
        let mut founding = decisions[0]["founding"].clone();
        founding["design"]["geminates"] = 0.4.into();
        let mut reshaped = Bench::load(&bench.save().unwrap()).unwrap();
        let answer: serde_json::Value =
            serde_json::from_str(&reshaped.retell(1, 0, 0, &founding.to_string()).unwrap())
                .unwrap();
        assert_eq!(answer["leftOut"], serde_json::json!([]));
        assert_eq!(
            reshaped.chronicle.actions().len(),
            bench.chronicle.actions().len()
        );
        let speech = &bench.chronicle.latest().varieties[0];
        assert_eq!(bench.chronicle.latest().generation, 4);
        assert!(
            speech
                .lexicon
                .living()
                .all(|w| w.form.is_vowel(w.form.segs.len() - 1))
        );
        // The first telling still holds its own law, and both are saved.
        let reloaded = Bench::load(&bench.save().unwrap()).unwrap();
        assert_eq!(reloaded.chronicle.tellings().len(), 2);
        assert_eq!(reloaded.chronicle.active(), 1);
        let Action::Authored { law: first, .. } = &reloaded.chronicle.tellings()[0].actions[1]
        else {
            panic!("the first telling keeps its law");
        };
        assert_eq!(first.source, "∅ > e / C _ #");
        // The law dropped from the first telling, read while the second is open.
        let mutation = serde_json::from_str::<serde_json::Value>(&bench.overview(4).unwrap())
            .unwrap()["mutation"]
            .as_u64()
            .unwrap() as u32;
        let answer: serde_json::Value =
            serde_json::from_str(&bench.retell(0, mutation, 1, "null").unwrap()).unwrap();
        assert_eq!(answer["telling"], 2);
        let decisions: serde_json::Value =
            serde_json::from_str(&bench.decisions().unwrap()).unwrap();
        assert_eq!(decisions.as_array().unwrap().len(), 2);
        assert_eq!(bench.chronicle.tellings()[2].parent.unwrap().telling, 0);
    }

    #[test]
    fn a_law_that_adds_sounds_previews_applies_and_replays() {
        let mut bench = Bench::new(7, "small").unwrap();
        bench.act(&found("Test", "familiar")).unwrap();
        let law = umran_sim::notation::parse("Open endings", "∅ > e / C _ #\nt > d / !s _")
            .law
            .unwrap();
        let point = to_json(&bench.chronicle.end()).unwrap();
        let view: serde_json::Value = serde_json::from_str(
            &bench
                .law_preview(&point, 0, &serde_json::json!({"authored": law}).to_string())
                .unwrap(),
        )
        .unwrap();
        let rows = view["words"].as_array().unwrap();
        assert!(!rows.is_empty());
        assert_eq!(view["rules"][0]["source"], "∅ > e / C _ #");
        assert!(view["rules"][0]["changed"].as_u64().unwrap() > 0);
        let before = bench.chronicle.latest().varieties[0].lexicon.clone();
        assert!(
            before
                .living()
                .any(|w| !w.form.is_vowel(w.form.segs.len() - 1))
        );
        bench
            .act(&serde_json::json!({"kind": "authored", "variety": 0, "law": law}).to_string())
            .unwrap();
        let speech = &bench.chronicle.latest().varieties[0];
        for row in rows {
            let concept = by_id(row["concept"].as_str().unwrap()).unwrap();
            let word = speech.lexicon.word_for(concept).unwrap();
            assert_eq!(row["after"], word.form.ipa_stressed(speech.stress()));
        }
        // Every word now ends in a vowel, and none lost a sound to get there.
        for word in speech.lexicon.living() {
            assert!(
                word.form.is_vowel(word.form.segs.len() - 1),
                "{}",
                word.form.ipa()
            );
            assert!(word.form.segs.len() >= before.get(word.id).form.segs.len());
        }
        // The save holds the compiled rules, and they replay to the same words.
        let reloaded = Bench::load(&bench.save().unwrap()).unwrap();
        assert_eq!(
            reloaded.chronicle.latest().varieties[0].lexicon,
            speech.lexicon
        );
    }

    #[test]
    fn authored_preview_matches_full_application_and_preserves_save() {
        let mut bench = Bench::new(7, "small").unwrap();
        bench.act(&found("Test", "familiar")).unwrap();
        let law = umran_sim::notation::parse("A full preview", "V > [long]\nstress > final")
            .law
            .unwrap();
        let point = to_json(&bench.chronicle.end()).unwrap();
        let saved = bench.save().unwrap();
        let before = bench.chronicle.latest().clone();
        let view: serde_json::Value = serde_json::from_str(
            &bench
                .law_preview(&point, 0, &serde_json::json!({"authored": law}).to_string())
                .unwrap(),
        )
        .unwrap();
        assert_eq!(bench.save().unwrap(), saved);
        assert!(!view["words"].as_array().unwrap().is_empty());
        assert!(!view["names"].as_array().unwrap().is_empty());
        bench
            .act(&serde_json::json!({"kind": "authored", "variety": 0, "law": law}).to_string())
            .unwrap();
        let after = bench.chronicle.latest();
        let speech = &after.varieties[0];
        for row in view["words"].as_array().unwrap() {
            let concept = by_id(row["concept"].as_str().unwrap()).unwrap();
            let word = speech.lexicon.word_for(concept).unwrap();
            assert_eq!(row["after"], word.form.ipa_stressed(speech.stress()));
            assert_eq!(row["spelledAfter"], speech.spell(&word.form));
        }
        for slot in &before.varieties[0].lexicon.slots {
            for variant in &slot.variants {
                let old = before.varieties[0].lexicon.get(variant.lexeme);
                let new = speech.lexicon.get(variant.lexeme);
                let changed = old.form != new.form
                    || old.form.stressed_syllable(before.varieties[0].stress())
                        != new.form.stressed_syllable(speech.stress());
                assert_eq!(
                    view["words"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|r| r["concept"]
                            == *before.varieties[0].lexicon.concepts[slot.concept].id),
                    changed
                );
            }
        }
        let mut before_names = Vec::new();
        before.visit_law_names(0, |kind, subject, name| {
            before_names.push((kind, subject, name))
        });
        let mut i = 0;
        after.visit_law_names(0, |kind, subject, name| {
            let old = before_names[i].2;
            i += 1;
            if old.form != name.form {
                assert!(
                    view["names"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|r| r["kind"] == kind
                            && r["subject"] == serde_json::json!(subject)
                            && r["before"] == old.form.ipa_stressed(before.varieties[0].stress())
                            && r["after"] == name.form.ipa_stressed(speech.stress()))
                );
            }
        });
        let id = after.authored[0].id.clone();
        let expected_lexicon = speech.lexicon.clone();
        let annal = annals(after)
            .into_iter()
            .find(|a| a.laws.contains(&id))
            .unwrap();
        assert_eq!(annal.decision, Some(1));
        assert!(annal.notes.iter().any(|n| n == "A full preview"));
        let occurrences: serde_json::Value =
            serde_json::from_str(&bench.law_occurrences(0, 0, &id).unwrap()).unwrap();
        assert_eq!(occurrences[0]["label"], "A full preview");
        assert_eq!(occurrences[0]["rules"][0], "V > [long]");
        let restored = Bench::load(&bench.save().unwrap()).unwrap();
        assert_eq!(
            restored.chronicle.latest().varieties[0].lexicon,
            expected_lexicon
        );
    }

    #[test]
    fn authored_preview_counts_unrealisable_features() {
        let mut world = World::solo(
            0,
            &umran_sim::SoundProfile::base(),
            umran_sim::Params::static_society(),
        );
        let id = world.varieties[0].lexicon.living().next().unwrap().id;
        world.varieties[0].lexicon.get_mut(id).form = Form::from_ipa("pa").unwrap();
        let law = umran_sim::notation::parse("Unavailable", "p > [pharyngeal stop]")
            .law
            .unwrap()
            .law(0);
        assert_eq!(
            law.rules[0].unrealisable(&Form::from_ipa("pa").unwrap(), StressRule::Initial),
            1
        );
        assert_eq!(
            law.apply(
                &Form::from_ipa("pa").unwrap(),
                umran_sim::MinimalWord::Syllable,
                StressRule::Initial
            )
            .ipa(),
            "pa"
        );
    }

    fn found_at(name: &str, preset: &str, region: usize) -> String {
        let mut action: serde_json::Value = serde_json::from_str(&found(name, preset)).unwrap();
        action["region"] = region.into();
        action.to_string()
    }

    #[test]
    fn authored_law_choices_match_application_without_mutating_the_reading() {
        let mut bench = Bench::new(5, "medium").unwrap();
        bench.act(&found("Hill", "familiar")).unwrap();
        let point = to_json(&bench.chronicle.end()).unwrap();
        let saved = bench.save().unwrap();
        let before = bench.chronicle.latest().varieties[0].clone();
        let choices: Vec<serde_json::Value> =
            serde_json::from_str(&bench.law_choices(&point, 0).unwrap()).unwrap();
        assert_eq!(bench.save().unwrap(), saved);
        assert!(bench.law_choices(&point, usize::MAX).is_err());
        assert!(
            bench
                .law_choices(r#"{"action":999,"offset":0}"#, 0)
                .is_err()
        );
        assert!(choices.iter().all(|c| c["id"] != "koine-levelling"));
        let catalog = catalog();
        let order = |c: &serde_json::Value| {
            catalog
                .iter()
                .position(|law| law.id == c["id"].as_str().unwrap())
                .unwrap()
        };
        let coverage =
            |c: &serde_json::Value| c["words"].as_u64().unwrap() + c["names"].as_u64().unwrap();
        assert!(choices.windows(2).all(|pair| {
            coverage(&pair[0]) > coverage(&pair[1])
                || (coverage(&pair[0]) == coverage(&pair[1]) && order(&pair[0]) < order(&pair[1]))
        }));
        assert!(choices.iter().any(|c| c["id"] == "spirantization"));
        for choice in &choices {
            let mut applied = Bench::load(&saved).unwrap();
            applied
                .act(
                    &serde_json::json!({
                        "kind": "law", "variety": 0, "law": choice["id"]
                    })
                    .to_string(),
                )
                .unwrap();
            let world = applied.chronicle.latest();
            let after = &world.varieties[0];
            let changed = before
                .lexicon
                .living()
                .filter(|word| {
                    let now = after.lexicon.get(word.id);
                    word.form != now.form
                        || word.form.stressed_syllable(before.stress())
                            != now.form.stressed_syllable(after.stress())
                })
                .count();
            assert_eq!(choice["words"], changed, "{}", choice["id"]);
            let actual = serde_json::to_value(specimen(after, 0)).unwrap();
            for (preview, current) in choice["specimen"]
                .as_array()
                .unwrap()
                .iter()
                .zip(actual.as_array().unwrap())
            {
                for field in ["concept", "gloss", "spelled", "ipa", "stress"] {
                    assert_eq!(preview[field], current[field], "{} {field}", choice["id"]);
                }
                let original = before
                    .lexicon
                    .word_for(by_id(preview["concept"].as_str().unwrap()).unwrap())
                    .unwrap();
                let spelling = before.spell(&original.form);
                let ipa = original.form.ipa_stressed(before.stress());
                assert_eq!(
                    preview["was"],
                    if preview["spelled"] != spelling {
                        serde_json::json!(spelling)
                    } else {
                        serde_json::Value::Null
                    }
                );
                assert_eq!(
                    preview["wasIpa"],
                    if preview["ipa"] != ipa {
                        serde_json::json!(ipa)
                    } else {
                        serde_json::Value::Null
                    }
                );
            }
            assert_eq!(world.decisions.last().unwrap().action, 1);
            let overview: serde_json::Value =
                serde_json::from_str(&applied.overview(0).unwrap()).unwrap();
            assert_eq!(overview["varieties"][0]["laws"][0]["decision"], 1);
            let annal = overview["annals"]
                .as_array()
                .unwrap()
                .iter()
                .find(|a| a["kind"] == "law")
                .unwrap();
            assert_eq!(annal["decision"], 1);
            assert_eq!(annal["before"], serde_json::json!({"action":1,"offset":0}));
            let decisions: serde_json::Value =
                serde_json::from_str(&applied.decisions().unwrap()).unwrap();
            assert_eq!(decisions[1]["annals"][0], annal["id"]);
            assert_eq!(decisions[1]["people"], serde_json::json!([0]));
            assert_eq!(
                decisions[1]["text"],
                format!(
                    "The author chose this sound change for *{}*: “{}”.",
                    applied.chronicle.latest().language_title_at(0, 0),
                    choice["label"].as_str().unwrap()
                )
            );
            let reloaded = Bench::load(&applied.save().unwrap()).unwrap();
            assert_eq!(
                reloaded.chronicle.latest().authored_laws,
                applied.chronicle.latest().authored_laws
            );
        }
    }

    #[test]
    fn authored_law_choices_allow_recent_stress_laws_and_resolve_exact_readings() {
        let mut bench = Bench::new(5, "medium").unwrap();
        let mut action: serde_json::Value =
            serde_json::from_str(&found("Hill", "familiar")).unwrap();
        action["design"]["stress"] = "final".into();
        bench.act(&action.to_string()).unwrap();
        let start = to_json(&bench.chronicle.end()).unwrap();
        let original = bench.law_choices(&start, 0).unwrap();
        for law in ["initial-stress", "penult-stress"] {
            bench
                .act(&serde_json::json!({"kind":"law","variety":0,"law":law}).to_string())
                .unwrap();
        }
        let point = to_json(&bench.chronicle.end()).unwrap();
        let choices: Vec<serde_json::Value> =
            serde_json::from_str(&bench.law_choices(&point, 0).unwrap()).unwrap();
        let initial = choices
            .iter()
            .find(|c| c["id"] == "initial-stress")
            .unwrap();
        assert_eq!(initial["recent"], true);
        bench
            .act(r#"{"kind":"law","variety":0,"law":"initial-stress"}"#)
            .unwrap();
        assert_eq!(bench.law_choices(&start, 0).unwrap(), original);
        assert_eq!(
            bench.chronicle.latest().authored_laws[&(0, 0, "initial-stress".into())],
            3
        );
        let overview: serde_json::Value =
            serde_json::from_str(&bench.overview(0).unwrap()).unwrap();
        let annal = overview["annals"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["kind"] == "law")
            .unwrap();
        assert_eq!(annal["decision"], 3);
        let before = serde_json::to_string(&serde_json::json!({"action":3,"offset":0})).unwrap();
        let earlier: serde_json::Value =
            serde_json::from_str(&bench.overview_at(&before).unwrap()).unwrap();
        assert_eq!(earlier["varieties"][0]["laws"][0]["decision"], 1);
    }

    #[test]
    fn authored_law_specimens_preserve_minimal_words_and_show_stress_only_changes() {
        let mut profile = umran_sim::SoundProfile::base();
        profile.stress = Some(StressRule::Final);
        let mut variety = Variety::found(
            &umran_sim::ConceptTable::default(),
            7,
            &profile,
            Livelihood::Farming,
            Default::default(),
        );
        let water = variety
            .lexicon
            .word_for(by_id("water").unwrap())
            .unwrap()
            .id;
        variety.lexicon.get_mut(water).form = Form::from_ipa("katata").unwrap();
        let laws = catalog();
        let stress = laws.iter().find(|l| l.id == "initial-stress").unwrap();
        let rows = law_specimen(&variety, stress);
        let preview = rows.iter().find(|w| w.concept == "water").unwrap();
        assert_eq!(preview.ipa, "ˈkatata");
        assert_eq!(preview.was_ipa.as_deref(), Some("kataˈta"));
        assert_eq!(preview.was, None);
        assert_eq!(preview.stress, Some(0));
        assert_eq!(variety.stress(), StressRule::Final);

        let apocope = laws.iter().find(|l| l.id == "apocope").unwrap();
        variety.minimal = umran_sim::prosody::MinimalWord::TwoSyllables;
        variety.lexicon.get_mut(water).form = Form::from_ipa("kata").unwrap();
        let rows = law_specimen(&variety, apocope);
        let preview = rows.iter().find(|w| w.concept == "water").unwrap();
        assert_eq!(preview.spelled, "kata");
        assert_eq!(preview.was, None);
        assert_eq!(preview.was_ipa, None);
        variety.minimal = umran_sim::prosody::MinimalWord::Syllable;
        let rows = law_specimen(&variety, apocope);
        let preview = rows.iter().find(|w| w.concept == "water").unwrap();
        assert_eq!(preview.spelled, "kat");
        assert_eq!(preview.was.as_deref(), Some("kata"));
        variety.lexicon.get_mut(water).form = Form::from_ipa("ta").unwrap();
        let rows = law_specimen(&variety, apocope);
        let preview = rows.iter().find(|w| w.concept == "water").unwrap();
        assert_eq!(preview.spelled, "ta");
        assert_eq!(preview.was, None);
    }

    fn bench() -> Bench {
        let mut w = Bench::new(5, "medium").unwrap();
        w.act(&found("Hill", "familiar")).unwrap();
        let home = w.chronicle.latest().communities[0].home();
        w.act(&found_at("Coast", "polynesian", home)).unwrap();
        w.act(r#"{"kind":"connect","a":0,"b":1,"intensity":0.6,"contact":"trade"}"#)
            .unwrap();
        w.act(r#"{"kind":"run","generations":12}"#).unwrap();
        settle(&mut w, 0.3);
        w.act(r#"{"kind":"run","generations":10}"#).unwrap();
        w
    }

    fn settle(w: &mut Bench, intensity: f32) {
        use umran_sim::settlement::{SettlementChoice, SettlementIntent};
        for intent in [SettlementIntent::Partition, SettlementIntent::Settlers] {
            let options = w
                .chronicle
                .latest()
                .settlement_options(0, intent, 0.5)
                .unwrap();
            if let Some(option) = options.into_iter().find(|o| o.reason.is_none()) {
                w.act(
                    &serde_json::to_string(&Action::Settle {
                        choice: SettlementChoice {
                            community: 0,
                            destination: option.region,
                            intent,
                            share: 0.5,
                            naming: None,
                            intensity,
                        },
                    })
                    .unwrap(),
                )
                .unwrap();
                return;
            }
        }
        panic!("this fixture needs somewhere to settle");
    }

    #[test]
    fn decisions_link_exact_actions_without_claiming_tick_annals() {
        let mut w = Bench::new(5, "medium").unwrap();
        w.act(&found("Hill", "familiar")).unwrap();
        let home = w.chronicle.latest().communities[0].home();
        w.act(&found_at("Coast", "polynesian", home)).unwrap();
        w.act(r#"{"kind":"connect","a":0,"b":1,"intensity":0.6,"contact":"trade"}"#)
            .unwrap();
        let tick_start = w.chronicle.latest().events.len();
        w.act(r#"{"kind":"run","generations":40}"#).unwrap();
        let tick_end = w.chronicle.latest().events.len();
        let before_shift = w.chronicle.end();
        w.act(r#"{"kind":"shift","community":1,"toward":0}"#)
            .unwrap();
        let world = w.chronicle.latest();
        let entries = annals(world);
        let leaves: Vec<_> = entries
            .iter()
            .flat_map(|a| {
                if a.members.is_empty() {
                    std::slice::from_ref(a)
                } else {
                    a.members.as_slice()
                }
            })
            .collect();
        for a in &leaves {
            let expected =
                a.id.strip_prefix("world:")
                    .map(|p| p.parse::<usize>().unwrap())
                    .and_then(|p| world.decisions.iter().find(|d| d.events.contains(&p)))
                    .map(|d| d.action);
            assert_eq!(a.decision, expected, "{}", a.id);
            assert_eq!(
                a.before,
                expected.map(|action| HistoryPoint { action, offset: 0 })
            );
        }
        for position in tick_start..tick_end {
            let a = leaves
                .iter()
                .find(|a| a.id == annals::world_event_id(position))
                .unwrap();
            assert_eq!(a.decision, None);
        }
        assert_eq!(
            leaves
                .iter()
                .filter(|a| a.kind == "found")
                .map(|a| a.decision)
                .collect::<Vec<_>>(),
            vec![Some(0), Some(1)]
        );
        let decisions: serde_json::Value = serde_json::from_str(&w.decisions().unwrap()).unwrap();
        let decisions = decisions.as_array().unwrap();
        assert_eq!(
            decisions
                .iter()
                .map(|d| (
                    d["index"].as_u64().unwrap(),
                    d["generation"].as_u64().unwrap(),
                    d["kind"].as_str().unwrap()
                ))
                .collect::<Vec<_>>(),
            vec![
                (0, 0, "found"),
                (1, 0, "found"),
                (2, 0, "connect"),
                (4, 40, "shift")
            ]
        );
        for (view, decision) in decisions.iter().zip(&world.decisions) {
            let expected: Vec<_> = decision
                .events
                .clone()
                .map(annals::world_event_id)
                .collect();
            assert_eq!(view["annals"], serde_json::json!(expected));
        }
        assert_eq!(decisions[0]["people"], serde_json::json!([0]));
        assert_eq!(decisions[1]["variety"], 1);
        assert_eq!(decisions[2]["people"], serde_json::json!([0, 1]));
        assert_eq!(decisions[3]["variety"], world.communities[1].variety);
        let point = to_json(&before_shift).unwrap();
        let reading = w.read(0, &point).unwrap();
        let past: serde_json::Value = serde_json::from_str(&reading.decisions().unwrap()).unwrap();
        assert_eq!(past, serde_json::json!(&decisions[..3]));
        let overview: serde_json::Value =
            serde_json::from_str(&w.overview_at(&point).unwrap()).unwrap();
        assert!(
            overview["annals"]
                .as_array()
                .unwrap()
                .iter()
                .all(|a| a["decision"] != 4)
        );
        let live: serde_json::Value =
            serde_json::from_str(&w.overview(w.latest()).unwrap()).unwrap();
        assert_eq!(
            live["annals"].as_array().unwrap().last().unwrap()["before"],
            serde_json::json!({"action":4,"offset":0})
        );
    }

    #[test]
    fn temper_decisions_name_the_direction_without_claiming_a_pole_was_reached() {
        let mut w = Bench::new(5, "medium").unwrap();
        w.act(&found("Hill", "familiar")).unwrap();
        let people = w.chronicle.latest().community_name_at(0, 0);
        for (axis, low, high) in [
            ("martial", "peaceable", "warlike"),
            ("open", "insular", "welcoming"),
            ("pious", "worldly", "devout"),
            ("hierarchical", "egalitarian", "hierarchical"),
            ("roving", "rooted", "restless"),
            ("seaward", "landbound", "seagoing"),
        ] {
            for (amount, pole) in [(-0.01, low), (0.01, high)] {
                w.act(
                    &serde_json::json!({
                        "kind": "temper", "community": 0, "axis": axis, "amount": amount
                    })
                    .to_string(),
                )
                .unwrap();
                let decisions: serde_json::Value =
                    serde_json::from_str(&w.decisions().unwrap()).unwrap();
                assert_eq!(
                    decisions.as_array().unwrap().last().unwrap()["text"],
                    format!("The author turned the *{people}* towards a more {pole} temper.")
                );
            }
        }
        w.act(r#"{"kind":"temper","community":0,"axis":"martial","amount":0}"#)
            .unwrap();
        let decisions: serde_json::Value = serde_json::from_str(&w.decisions().unwrap()).unwrap();
        assert_eq!(
            decisions.as_array().unwrap().last().unwrap()["text"],
            format!("The author left the *{people}*’s temper unchanged.")
        );
    }

    #[test]
    fn empty_decisions_and_grouped_members_keep_their_own_authorship() {
        let mut w = Bench::new(5, "medium").unwrap();
        let mut founder: serde_json::Value =
            serde_json::from_str(&found("Hill", "familiar")).unwrap();
        founder["ethos"] = serde_json::json!({"martial":0.0});
        w.act(&founder.to_string()).unwrap();
        w.act(r#"{"kind":"temper","community":0,"axis":"martial","amount":0.01}"#)
            .unwrap();
        let home = w.chronicle.latest().communities[0].home();
        w.act(&found_at("Coast", "polynesian", home)).unwrap();
        w.act(r#"{"kind":"connect","a":0,"b":1,"intensity":0.6,"contact":"neighbours"}"#)
            .unwrap();
        w.act(r#"{"kind":"connect","a":0,"b":1,"intensity":0.7,"contact":"neighbours"}"#)
            .unwrap();
        let world = w.chronicle.latest();
        assert!(world.decisions[1].events.is_empty());
        let entries = annals(world);
        let group = entries.iter().find(|a| a.kind == "neighbours").unwrap();
        assert_eq!(group.decision, group.members[0].decision);
        assert_eq!(group.before, group.members[0].before);
        for member in &group.members {
            let position = member
                .id
                .strip_prefix("world:")
                .unwrap()
                .parse::<usize>()
                .unwrap();
            let decision = world
                .decisions
                .iter()
                .find(|d| d.events.contains(&position))
                .unwrap();
            assert_eq!(member.decision, Some(decision.action));
            assert_eq!(member.before.unwrap().action, decision.action);
        }
        let views: serde_json::Value = serde_json::from_str(&w.decisions().unwrap()).unwrap();
        assert_eq!(views[1]["kind"], "temper");
        assert_eq!(views[1]["annals"], serde_json::json!([]));
        assert!(views.as_array().unwrap().iter().all(|v| {
            v["annals"].as_array().unwrap().iter().all(|id| {
                entries.iter().any(|a| {
                    a.id == id.as_str().unwrap()
                        || a.members.iter().any(|m| m.id == id.as_str().unwrap())
                })
            })
        }));
    }

    #[test]
    fn document_title_author_round_trip_without_changing_recipe() {
        let mut w = bench();
        let recipe = w.chronicle.recipe();
        w.set_title("Hūhupam");
        w.set_author("Sol");
        let saved = w.save().unwrap();
        let mut loaded = Bench::load(&saved).unwrap();
        assert_eq!(loaded.title(), Some("Hūhupam"));
        assert_eq!(loaded.author(), Some("Sol"));
        assert_eq!(loaded.chronicle.recipe(), recipe);
        assert_eq!(loaded.read(0, "").unwrap().title(), Some("Hūhupam"));
        loaded.set_title("");
        loaded.set_author("");
        let cleared = Bench::load(&loaded.save().unwrap()).unwrap();
        assert_eq!((cleared.title(), cleared.author()), (None, None));
        let legacy = Bench::load(&to_json(&recipe).unwrap()).unwrap();
        assert_eq!((legacy.title(), legacy.author()), (None, None));
        assert_eq!(legacy.chronicle.recipe(), recipe);
    }

    #[test]
    fn a_same_year_change_invalidates_a_settlement_preview_without_mutation() {
        let mut w = Bench::new(5, "medium").unwrap();
        w.act(&found("Hill", "familiar")).unwrap();
        let point = serde_json::to_string(&w.chronicle.end()).unwrap();
        let preview: serde_json::Value =
            serde_json::from_str(&w.settlement(&point, 0, "settlers", 0.5, -1).unwrap()).unwrap();
        let destination = preview["options"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["reason"].is_null())
            .unwrap()["region"]
            .as_i64()
            .unwrap();
        let choice: serde_json::Value = serde_json::from_str(
            &w.settlement(&point, 0, "settlers", 0.5, destination as i32)
                .unwrap(),
        )
        .unwrap();
        let mut action = choice["plan"]["choice"].clone();
        action["kind"] = "settle".into();
        w.act(r#"{"kind":"craft","community":0,"craft":"writing"}"#)
            .unwrap();
        let before = w.save().unwrap();
        let view = w.overview(0).unwrap();
        assert!(
            w.act_at(
                &point,
                choice["mutation"].as_u64().unwrap() as u32,
                &action.to_string()
            )
            .is_err()
        );
        assert_eq!(w.save().unwrap(), before);
        assert_eq!(w.overview(0).unwrap(), view);
    }

    #[test]
    fn climate_scrubbing_restores_past_conditions_after_advancing() {
        let mut w = Bench::new(5, "medium").unwrap();
        let initial: serde_json::Value = serde_json::from_str(&w.climate(0).unwrap()).unwrap();
        w.act(r#"{"kind":"run","generations":12}"#).unwrap();
        let present: serde_json::Value = serde_json::from_str(&w.climate(12).unwrap()).unwrap();
        assert_eq!(present["generation"], 12);
        assert_ne!(present["zones"], initial["zones"]);
        let past: serde_json::Value = serde_json::from_str(&w.climate(0).unwrap()).unwrap();
        assert_eq!(past, initial);
        let clamped: serde_json::Value =
            serde_json::from_str(&w.climate(u32::MAX).unwrap()).unwrap();
        assert_eq!(clamped, present);
    }

    #[test]
    fn river_scrubbing_excludes_names_coined_after_the_requested_generation() {
        let mut w = Bench::new(5, "medium").unwrap();
        let home = w.chronicle.latest().map.rivers[0].course[0];
        let initial: serde_json::Value = serde_json::from_str(&w.river(0, 0).unwrap()).unwrap();
        w.act(r#"{"kind":"run","generations":1}"#).unwrap();
        w.act(&found_at("River", "familiar", home)).unwrap();
        let present: serde_json::Value = serde_json::from_str(&w.river(1, 0).unwrap()).unwrap();
        assert_eq!(present["names"][0]["since"], 1);
        let past: serde_json::Value = serde_json::from_str(&w.river(0, 0).unwrap()).unwrap();
        assert_eq!(past, initial);
        assert!(w.river(0, usize::MAX).is_err());
    }

    #[test]
    fn lake_names_scrub_and_notes_keep_the_exact_reading() {
        use notebook::{Destination, NoteKind};
        let mut w = (0..40)
            .map(|seed| Bench::new(seed, "medium").unwrap())
            .find(|bench| !bench.chronicle.latest().map.lakes.is_empty())
            .expect("medium V4 worlds have lakes");
        let home = w.chronicle.latest().map.lakes[0].regions[0];
        let initial: serde_json::Value = serde_json::from_str(&w.lake(0, 0).unwrap()).unwrap();
        assert!(initial["names"].as_array().unwrap().is_empty());
        w.act(r#"{"kind":"run","generations":1}"#).unwrap();
        w.act(&found_at("Lake", "familiar", home)).unwrap();
        let present: serde_json::Value = serde_json::from_str(&w.lake(1, 0).unwrap()).unwrap();
        assert_eq!(present["names"][0]["since"], 1);
        assert_eq!(present["names"][0]["by"], 0);
        let past: serde_json::Value = serde_json::from_str(&w.lake(0, 0).unwrap()).unwrap();
        assert_eq!(past, initial);
        assert!(w.lake(0, usize::MAX).is_err());
        let scope = w.scope(0, "").unwrap();
        let scoped: serde_json::Value =
            serde_json::from_str(&scope.borrow_mut().lake(1, 0).unwrap()).unwrap();
        assert_eq!(scoped, present);
        let note = Note {
            id: "lake-name".into(),
            title: "A shore name".into(),
            body: "Named after the arrival.".into(),
            kind: NoteKind::Observation,
            target: Some(Destination {
                reading: ReadingRef {
                    telling: 0,
                    point: w.chronicle.end(),
                },
                subject: Subject::Lake { id: 0 },
            }),
            label: "The lake".into(),
            generation: 1,
            revision: ENGINE_REVISION,
            archived: false,
        };
        w.save_note(&to_json(&note).unwrap()).unwrap();
        let mut restored = Bench::load(&w.save().unwrap()).unwrap();
        let resolved: Option<Destination> =
            serde_json::from_str(&restored.resolve_note(&note.id).unwrap()).unwrap();
        assert_eq!(resolved, note.target);
        let restored_names: serde_json::Value =
            serde_json::from_str(&restored.lake(1, 0).unwrap()).unwrap();
        assert_eq!(restored_names, present);
    }

    #[test]
    fn ethos_overview_scrubs_and_authored_nudges_report_thresholds() {
        let mut w = Bench::new(5, "medium").unwrap();
        let mut action: serde_json::Value =
            serde_json::from_str(&found("Hill", "familiar")).unwrap();
        action["ethos"] = serde_json::json!({"martial": 0.4});
        w.act(&action.to_string()).unwrap();
        let initial: serde_json::Value = serde_json::from_str(&w.overview(0).unwrap()).unwrap();
        w.act(r#"{"kind":"run","generations":1}"#).unwrap();
        w.act(r#"{"kind":"temper","community":0,"axis":"martial","amount":0.4}"#)
            .unwrap();
        let now: serde_json::Value = serde_json::from_str(&w.overview(1).unwrap()).unwrap();
        assert!(now["communities"][0]["ethos"]["martial"].as_f64().unwrap() > 0.75);
        let past: serde_json::Value = serde_json::from_str(&w.overview(0).unwrap()).unwrap();
        assert_eq!(
            past["communities"][0]["ethos"],
            initial["communities"][0]["ethos"]
        );
        let annals = now["annals"].as_array().unwrap();
        let temper = annals
            .iter()
            .find(|a| a["kind"] == "temper" && a["temper"]["cause"] == "fate")
            .unwrap();
        assert_eq!(temper["peoples"], serde_json::json!([0]));
        assert_eq!(
            temper["temper"],
            serde_json::json!({"axis":"martial","pole":"high","entered":true,"cause":"fate"})
        );
        assert!(
            annals
                .iter()
                .filter(|a| a["kind"] != "temper")
                .all(|a| a.get("temper") == Some(&serde_json::Value::Null))
        );
        assert!(
            w.act(r#"{"kind":"temper","community":0,"axis":"martial","amount":2}"#)
                .is_err()
        );
        let after: serde_json::Value = serde_json::from_str(&w.overview(1).unwrap()).unwrap();
        assert_eq!(
            after["communities"][0]["ethos"],
            now["communities"][0]["ethos"]
        );
    }

    #[test]
    fn landmasses_partition_land_and_identify_islands() {
        let w = Bench::new(5, "large").unwrap();
        let map: serde_json::Value = serde_json::from_str(&w.map().unwrap()).unwrap();
        let regions = map["regions"].as_array().unwrap();
        let landmasses = map["landmasses"].as_array().unwrap();
        for (id, landmass) in landmasses.iter().enumerate() {
            assert_eq!(landmass["id"], id);
            let members = landmass["regions"].as_array().unwrap();
            assert!(members.contains(&landmass["anchor"]));
            assert!(
                members
                    .windows(2)
                    .all(|pair| pair[0].as_u64() < pair[1].as_u64())
            );
            for member in members {
                let region = &regions[member.as_u64().unwrap() as usize];
                assert_eq!(region["landmass"], id);
                assert_ne!(region["terrain"], "sea");
                assert_eq!(region["island"], landmass["kind"] == "island");
            }
        }
        for region in regions {
            if region["terrain"] == "sea" {
                assert!(region["landmass"].is_null());
                assert_eq!(region["island"], false);
            } else {
                let landmass = &landmasses[region["landmass"].as_u64().unwrap() as usize];
                assert!(
                    landmass["regions"]
                        .as_array()
                        .unwrap()
                        .contains(&region["id"])
                );
            }
        }
    }

    #[test]
    fn spherical_map_exposes_physical_radius_and_consistent_source_chart() {
        for (size, count, radius) in [
            ("small", 642, 800.0),
            ("medium", 2562, 1600.0),
            ("large", 2562, 3200.0),
            ("vast", 10242, 6371.0),
        ] {
            let bench = Bench::new(5, size).unwrap();
            let map: serde_json::Value = serde_json::from_str(&bench.map().unwrap()).unwrap();
            let width = map["width"].as_f64().unwrap();
            let height = map["height"].as_f64().unwrap();
            let scale = map["kmPerUnit"].as_f64().unwrap();
            assert_eq!(map["radiusKm"], radius);
            assert!((width * scale / radius - 2.0 * std::f64::consts::PI).abs() < 1e-6);
            assert!((height * 2.0 - width).abs() < width * f64::from(f32::EPSILON));
            let regions = map["regions"].as_array().unwrap();
            assert_eq!(regions.len(), count);
            for region in regions {
                let lon = region["center"][0].as_f64().unwrap();
                let lat = region["center"][1].as_f64().unwrap();
                assert!((-180.0..=180.0).contains(&lon));
                assert!((-90.0..=90.0).contains(&lat));
                let x = region["site"][0].as_f64().unwrap();
                let y = region["site"][1].as_f64().unwrap();
                assert!((x - (lon + 180.0) / 360.0 * width).abs() < width * 1e-6);
                assert!((y - (90.0 - lat) / 180.0 * height).abs() < height * 1e-6);
                let ring = region["boundary"].as_array().unwrap();
                assert!(ring.len() >= 3);
                assert_ne!(ring.first(), ring.last(), "canonical rings are unclosed");
                for vertex in ring {
                    assert!((-180.0..=180.0).contains(&vertex[0].as_f64().unwrap()));
                    assert!((-90.0..=90.0).contains(&vertex[1].as_f64().unwrap()));
                }
            }
        }
    }

    #[test]
    fn river_lengths_follow_geodesic_courses_to_actual_outlets_and_confluences() {
        let mut map = Map::generate(5, MapSize::Medium);
        let radius = f64::from(map.radius_km);
        let original_positions = std::array::from_fn::<_, 4, _>(|id| map.regions[id].position);
        // Canonical equatorial centers at 179°, -179°, -178° and 0°. Their
        // three-degree route crosses the seam and must not visit the sea center.
        map.regions[0].position = [-0.9998476951563913, 0.01745240643728351, 0.0];
        map.regions[1].position = [-0.9998476951563913, -0.01745240643728351, 0.0];
        map.regions[2].position = [-0.9993908270190958, -0.03489949670250097, 0.0];
        map.regions[3].position = [1.0, 0.0, 0.0];
        map.drainage[1] = Some(2);
        let tributary = River {
            course: vec![0, 1],
            mouth: 3,
            catchment: vec![0, 1],
            joins: Some(0),
            channel: vec![
                map.regions[0].position,
                map.regions[1].position,
                map.regions[2].position,
            ],
        };
        let view = river_view(&map, 1, &tributary).unwrap();
        assert_eq!(view.join_at, Some(2));
        assert!((view.length_km - radius * 3.0 * std::f64::consts::PI / 180.0).abs() < 1e-7);
        // Source chart positions are neither involved in this length nor changed
        // when an author switches projections.
        map.regions[0].site = [0.0, 0.0];
        map.regions[1].site = [1_000_000.0, 1_000_000.0];
        assert_eq!(
            river_view(&map, 1, &tributary).unwrap().length_km,
            view.length_km
        );
        map.radius_km *= 2.0;
        assert_eq!(
            river_view(&map, 1, &tributary).unwrap().length_km,
            view.length_km * 2.0
        );
        map.radius_km /= 2.0;
        for (region, position) in map.regions.iter_mut().zip(original_positions) {
            region.position = position;
        }
        let coast = map
            .regions
            .iter()
            .enumerate()
            .find_map(|(id, region)| {
                region
                    .terrain
                    .is_land()
                    .then(|| {
                        region
                            .neighbours
                            .iter()
                            .copied()
                            .find(|&other| !map.regions[other].terrain.is_land())
                            .map(|mouth| (id, mouth))
                    })
                    .flatten()
            })
            .unwrap();
        let river = River {
            course: vec![coast.0],
            mouth: coast.1,
            catchment: vec![coast.0],
            joins: None,
            channel: vec![
                map.regions[coast.0].position,
                map.shared_midpoint(coast.0, coast.1).unwrap(),
            ],
        };
        let outlet = map.shared_midpoint(coast.0, coast.1).unwrap();
        let length = river_view(&map, 0, &river).unwrap().length_km;
        assert!(
            (length / radius - angular_distance(map.regions[coast.0].position, outlet)).abs()
                < 1e-12
        );
        map.regions[coast.1].position = map.regions[coast.0].position;
        assert_eq!(river_view(&map, 0, &river).unwrap().length_km, length);
    }

    #[test]
    fn legacy_river_lengths_keep_the_pre_channel_geometry() {
        for geography in ["spherical-v1", "continental-v2", "continental-v3"] {
            let bench = Bench::with_geography(7, "small", geography).unwrap();
            let map = &bench.chronicle.latest().map;
            assert!(map.lakes.is_empty());
            assert!(!map.rivers.is_empty());
            for (id, river) in map.rivers.iter().enumerate() {
                assert!(river.channel.is_empty());
                let last = *river.course.last().unwrap();
                let endpoint = if river.joins.is_some() {
                    map.regions[map.drainage[last].unwrap()].position
                } else {
                    map.shared_midpoint(last, river.mouth).unwrap()
                };
                let course: f64 = river
                    .course
                    .windows(2)
                    .map(|pair| {
                        angular_distance(
                            map.regions[pair[0]].position,
                            map.regions[pair[1]].position,
                        )
                    })
                    .sum();
                let expected = f64::from(map.radius_km)
                    * (course + angular_distance(map.regions[last].position, endpoint));
                assert_eq!(
                    river_view(map, id, river).unwrap().length_km.to_bits(),
                    expected.to_bits()
                );
            }
        }
    }

    #[test]
    fn continent_names_and_memberships_belong_to_the_requested_generation() {
        // The fixture needs two continents; not every world has them.
        let (mut w, map, continents) = (0..64)
            .find_map(|seed| {
                let w = Bench::new(seed, "large").unwrap();
                let map: serde_json::Value = serde_json::from_str(&w.map().unwrap()).unwrap();
                let continents: Vec<serde_json::Value> = map["landmasses"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|landmass| landmass["kind"] == "continent")
                    .cloned()
                    .collect();
                (continents.len() >= 2).then_some((w, map, continents))
            })
            .expect("a large world with two continents");
        let mut action: serde_json::Value =
            serde_json::from_str(&found("Hill", "familiar")).unwrap();
        action["region"] = continents[0]["anchor"].clone();
        w.act(&action.to_string()).unwrap();
        let founded: serde_json::Value = serde_json::from_str(&w.overview(0).unwrap()).unwrap();
        let first = &founded["continents"][0];
        assert_eq!(first["landmass"], continents[0]["id"]);
        assert_eq!(first["peoples"], serde_json::json!([0]));
        assert_eq!(first["name"]["people"], 0);
        assert_eq!(first["name"]["variety"], 0);
        assert_eq!(first["name"]["since"], 0);
        assert_eq!(first["name"]["witness"], action["region"]);
        assert!(
            continents[0]["regions"]
                .as_array()
                .unwrap()
                .contains(&first["name"]["witness"])
        );
        assert!(founded["continents"][1]["name"].is_null());

        w.act(r#"{"kind":"run","generations":1}"#).unwrap();
        action["region"] = continents[1]["anchor"].clone();
        w.act(&action.to_string()).unwrap();
        w.act(r#"{"kind":"religion","community":1}"#).unwrap();
        let later: serde_json::Value = serde_json::from_str(&w.overview(1).unwrap()).unwrap();
        assert_eq!(later["continents"][0]["name"], first["name"]);
        assert_eq!(later["continents"][1]["name"]["people"], 1);
        assert_eq!(later["continents"][1]["name"]["since"], 1);
        assert!(
            later["continents"][1]["peoples"]
                .as_array()
                .unwrap()
                .contains(&serde_json::json!(1))
        );
        let shrine = &later["religions"][0]["shrine"];
        let shrine_landmass =
            &map["regions"][shrine["region"].as_u64().unwrap() as usize]["landmass"];
        let sacred_continent = later["continents"]
            .as_array()
            .unwrap()
            .iter()
            .find(|continent| continent["landmass"] == *shrine_landmass)
            .unwrap();
        assert_eq!(sacred_continent["religions"], serde_json::json!([0]));

        let early: serde_json::Value = serde_json::from_str(&w.overview(0).unwrap()).unwrap();
        assert_eq!(early["continents"], founded["continents"]);
    }

    #[test]
    fn known_lands_keep_the_languages_names_after_it_falls_silent() {
        let mut w = Bench::new(5, "small").unwrap();
        w.act(&found("Hill", "familiar")).unwrap();
        w.act(&found("Coast", "polynesian")).unwrap();
        let before: serde_json::Value = serde_json::from_str(&w.overview(0).unwrap()).unwrap();
        let known = before["varieties"][0]["knownLands"].as_array().unwrap();
        let held = before["communities"][0]["lands"].as_array().unwrap();
        assert!(
            held.iter()
                .all(|region| known.iter().any(|land| land["region"] == *region))
        );
        assert!(
            known
                .windows(2)
                .all(|pair| pair[0]["region"].as_u64() < pair[1]["region"].as_u64())
        );
        let home = &before["communities"][0]["region"];
        let local = before["places"]
            .as_array()
            .unwrap()
            .iter()
            .find(|place| place["region"] == *home)
            .unwrap()["names"]
            .as_array()
            .unwrap()
            .last()
            .unwrap();
        let remembered = known.iter().find(|land| land["region"] == *home).unwrap();
        assert_eq!(remembered["spelled"], local["spelled"]);
        assert_eq!(remembered["ipa"], local["ipa"]);

        w.act(r#"{"kind":"shift","community":0,"toward":1}"#)
            .unwrap();
        let after: serde_json::Value = serde_json::from_str(&w.overview(0).unwrap()).unwrap();
        assert_eq!(after["varieties"][0]["spoken"], false);
        assert_eq!(
            after["varieties"][0]["knownLands"],
            before["varieties"][0]["knownLands"]
        );
    }

    #[test]
    fn shrines_retain_their_sacred_names_when_followers_change_speech() {
        let mut w = Bench::new(5, "small").unwrap();
        w.act(&found("Hill", "familiar")).unwrap();
        w.act(r#"{"kind":"religion","community":0}"#).unwrap();
        let before: serde_json::Value = serde_json::from_str(&w.overview(0).unwrap()).unwrap();
        let shrine = &before["religions"][0]["shrine"];
        let sacred = before["religions"][0]["sacred"].as_u64().unwrap() as usize;
        let known = before["varieties"][sacred]["knownLands"]
            .as_array()
            .unwrap()
            .iter()
            .find(|land| land["region"] == shrine["region"])
            .unwrap();
        assert_eq!(shrine["name"]["name"], known["spelled"]);
        assert_eq!(shrine["name"]["ipa"], known["ipa"]);
        w.act(&found("Coast", "polynesian")).unwrap();
        w.act(r#"{"kind":"shift","community":0,"toward":1}"#)
            .unwrap();
        w.act(r#"{"kind":"run","generations":30}"#).unwrap();
        let after: serde_json::Value = serde_json::from_str(&w.overview(30).unwrap()).unwrap();
        assert_eq!(after["religions"][0]["shrine"], *shrine);
    }

    #[test]
    fn the_chronicle_tells_sound_changes_through_words() {
        let mut w = bench();
        let overview: serde_json::Value =
            serde_json::from_str(&w.overview(w.latest()).unwrap()).unwrap();
        let annals = overview["annals"].as_array().unwrap();
        let laws: Vec<_> = annals.iter().filter(|a| a["kind"] == "law").collect();
        assert!(!laws.is_empty());
        for law in &laws {
            // One entry per language and year, with the laws as notes.
            assert!(!law["notes"].as_array().unwrap().is_empty());
        }
        assert!(
            laws.iter()
                .any(|a| a["text"].as_str().unwrap().contains('*')),
            "changes are shown through a word"
        );
        let years = |v: u64| {
            laws.iter()
                .filter(|a| a["variety"] == v)
                .map(|a| a["generation"].as_u64().unwrap())
                .collect::<Vec<_>>()
        };
        let mut unique = years(0);
        unique.dedup();
        assert_eq!(unique, years(0));
        // The same history is always told in the same words.
        let again: serde_json::Value = serde_json::from_str(
            &Bench::load(&w.save().unwrap())
                .unwrap()
                .overview(22)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(again["annals"], overview["annals"]);

        let captured: Vec<_> = laws
            .iter()
            .filter(|a| a["variety"] == 0)
            .map(|a| a["id"].clone())
            .collect();
        assert!(!captured.is_empty());
        w.act(r#"{"kind":"shift","community":0,"toward":1}"#)
            .unwrap();
        let shifted: serde_json::Value =
            serde_json::from_str(&w.overview(w.latest()).unwrap()).unwrap();
        for id in captured {
            let event = shifted["annals"]
                .as_array()
                .unwrap()
                .iter()
                .find(|a| a["id"] == id)
                .unwrap();
            assert!(
                event["peoples"]
                    .as_array()
                    .unwrap()
                    .contains(&serde_json::json!(0)),
                "a language shift cannot remove a people's earlier sound changes"
            );
        }
    }

    #[test]
    fn notebook_keeps_exact_readings_and_unavailable_references_without_changing_history() {
        use notebook::{Destination, NoteKind};
        let mut w = Bench::new(7, "small").unwrap();
        w.act(&found("Hill", "familiar")).unwrap();
        let reading = ReadingRef {
            telling: 0,
            point: w.chronicle.end(),
        };
        let note = Note {
            id: "a-discovery".into(),
            title: "Before the arrival".into(),
            body: "Will these words survive?".into(),
            kind: NoteKind::Question,
            target: Some(Destination {
                reading,
                subject: Subject::Event {
                    id: "world:0".into(),
                },
            }),
            label: "The first founding".into(),
            generation: 0,
            revision: ENGINE_REVISION,
            archived: false,
        };
        let recipe = w.chronicle.recipe();
        let mutation = w.mutation;
        w.save_note(&to_json(&note).unwrap()).unwrap();
        assert_eq!(w.chronicle.recipe(), recipe);
        assert_eq!(
            w.mutation, mutation,
            "annotation edits do not invalidate a settlement preview"
        );
        w.act(&found("Coast", "polynesian")).unwrap();
        let target: Option<Destination> =
            serde_json::from_str(&w.resolve_note(&note.id).unwrap()).unwrap();
        let mut exact = w
            .read(0, &to_json(&target.unwrap().reading.point).unwrap())
            .unwrap();
        assert_eq!(
            exact.world(0).communities.len(),
            1,
            "the bookmark precedes the same-year second founding"
        );
        w.act(r#"{"kind":"shift","community":0,"toward":1}"#)
            .unwrap();
        let speech = w.chronicle.latest().communities[0].variety;
        w.act(r#"{"kind":"religion","community":0}"#).unwrap();
        let events = annals(w.chronicle.latest());
        let shift = events.iter().find(|a| a.kind == "shift").unwrap();
        assert!(shift.languages.contains(&0) && shift.languages.contains(&speech));
        let faith = events.iter().find(|a| a.kind == "faith").unwrap();
        assert!(faith.languages.contains(&speech));
        assert!(
            !faith.languages.contains(&0),
            "a later same-year event uses the new speech"
        );
        w.chronicle
            .act_at(reading.point, Action::Run { generations: 1 })
            .unwrap();
        let mut saved: Document = serde_json::from_str(&w.save().unwrap()).unwrap();
        saved.recipe.tellings[0].actions.push(Action::Shift {
            community: 999,
            toward: 0,
        });
        let mut recovered = Bench::load(&to_json(&saved).unwrap()).unwrap();
        assert!(recovered.resolve_note(&note.id).is_err());
        let mut edited = note.clone();
        edited.body.push_str(" The original reading needs repair.");
        recovered.save_note(&to_json(&edited).unwrap()).unwrap();
        let back = Bench::load(&recovered.save().unwrap()).unwrap();
        assert_eq!(back.notebook, vec![edited]);
        let mut old = note;
        old.revision -= 1;
        assert!(
            w.validate_note(&old)
                .unwrap_err()
                .contains("different engine revision")
        );
    }

    #[test]
    fn sound_change_entries_tell_the_specimen_words_they_reached() {
        use std::collections::BTreeMap;
        let mut w = bench();
        w.act(r#"{"kind":"run","generations":60}"#).unwrap();
        let overview: serde_json::Value =
            serde_json::from_str(&w.overview(w.latest()).unwrap()).unwrap();
        let words = |specimen: &serde_json::Value| -> BTreeMap<String, (String, Option<String>)> {
            specimen
                .as_array()
                .unwrap()
                .iter()
                .map(|s| {
                    (
                        s["concept"].as_str().unwrap().to_string(),
                        (
                            s["spelled"].as_str().unwrap().to_string(),
                            s["was"].as_str().map(str::to_string),
                        ),
                    )
                })
                .collect()
        };
        let entries: Vec<_> = overview["annals"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["kind"] == "law" && a["variety"] == 0)
            .map(|a| words(&a["specimen"]))
            .collect();
        assert!(entries.len() > 3);
        assert!(
            entries
                .iter()
                .flat_map(|e| e.values())
                .any(|(_, was)| was.is_some()),
            "some change reaches a specimen word"
        );
        // Each entry picks up where the language's previous one left off,
        // and the last leaves the words as the language says them now.
        let now = words(&overview["varieties"][0]["specimen"]);
        let mut left: BTreeMap<String, String> = BTreeMap::new();
        for entry in &entries {
            for (concept, (spelled, was)) in entry {
                if let Some(before) = left.get(concept) {
                    assert_eq!(was.as_ref().unwrap_or(spelled), before, "{concept}");
                }
                left.insert(concept.clone(), spelled.clone());
            }
        }
        for (concept, (spelled, _)) in &now {
            // A word taken up after the last change has no entry yet.
            if let Some(last) = left.get(concept) {
                assert_eq!(last, spelled, "{concept}");
            }
        }
    }

    #[test]
    fn the_chronicle_tells_contacts_beginning_and_ending() {
        let mut w = Bench::new(5, "medium").unwrap();
        w.act(&found("Hill", "familiar")).unwrap();
        let home = w.chronicle.latest().communities[0].home();
        w.act(&found_at("Coast", "polynesian", home)).unwrap();
        w.act(r#"{"kind":"connect","a":0,"b":1,"intensity":0.6,"contact":"trade"}"#)
            .unwrap();
        w.act(r#"{"kind":"run","generations":80}"#).unwrap();
        let overview: serde_json::Value =
            serde_json::from_str(&w.overview(w.latest()).unwrap()).unwrap();
        let annals = overview["annals"].as_array().unwrap();
        let first = |kind: &str| {
            annals
                .iter()
                .find(|a| a["kind"] == kind)
                .map(|a| a["text"].as_str().unwrap().to_string())
        };
        let met = first("contact").expect("the trade is told");
        assert!(!met.contains('{'), "{met}");
        let parted = first("parted").expect("the trade ends within 2000 years");
        assert!(!parted.contains('{'), "{parted}");
    }

    #[test]
    fn comparison_resolves_each_telling_and_never_pairs_post_divergence_ids() {
        let mut w = Bench::new(5, "small").unwrap();
        w.act(&found("Hill", "familiar")).unwrap();
        let before = w.chronicle.end();
        w.act(&found("Coast", "polynesian")).unwrap();
        let original = w.chronicle.active();
        let reading = serde_json::to_string(&ReadingRef {
            telling: original,
            point: before,
        })
        .unwrap();
        w.act_at(&reading, w.mutation, &found("Different", "iranian"))
            .unwrap();
        let alternative = w.chronicle.active();
        w.rename(alternative, "The inland account").unwrap();
        let saved = w.save().unwrap();
        let comparison: serde_json::Value =
            serde_json::from_str(&w.compare(original, alternative, 0).unwrap()).unwrap();
        assert_eq!(comparison["sharedPeoples"], serde_json::json!([0]));
        assert_eq!(
            comparison["left"]["communities"][1]["id"],
            comparison["right"]["communities"][1]["id"]
        );
        assert_ne!(
            comparison["left"]["communities"][1]["name"],
            comparison["right"]["communities"][1]["name"]
        );
        assert_eq!(w.save().unwrap(), saved, "comparison is read-only");
        assert!(
            w.compare(original, alternative, 1).is_err(),
            "comparison cannot invent future years"
        );
        let mut exact = w
            .read(original, &serde_json::to_string(&before).unwrap())
            .unwrap();
        let shown: serde_json::Value = serde_json::from_str(&exact.overview(0).unwrap()).unwrap();
        assert_eq!(shown["communities"].as_array().unwrap().len(), 1);
        assert!(
            exact.lexicon(0, 1).is_err(),
            "word views must share the exact reading"
        );
        w.restore(original).unwrap();
        assert_eq!(w.chronicle.tellings().len(), 2);
        w.restore(alternative).unwrap();
        assert_eq!(w.save().unwrap(), saved);
        assert_eq!(Bench::load(&saved).unwrap().save().unwrap(), saved);
        // An alternate action can stop replaying without disappearing from
        // the document, its metadata, or the downloadable recipe.
        let mut recipe = w.chronicle.recipe();
        recipe
            .tellings
            .iter_mut()
            .find(|t| t.id == original)
            .unwrap()
            .actions
            .push(Action::Shift {
                community: 99,
                toward: 0,
            });
        let damaged = Bench::load(&serde_json::to_string(&recipe).unwrap()).unwrap();
        assert_eq!(damaged.tellings().len(), 2);
        assert!(damaged.read(original, "").is_err());
        assert!(damaged.save().unwrap().contains("99"));
    }

    #[test]
    fn founding_drafts_share_geography_and_replay_edited_founders() {
        use std::sync::Arc;

        let base = Bench::new(7, "small").unwrap();
        let mut draft = base.founding_draft().unwrap();
        let map = &base.chronicle.latest().map;
        assert!(Arc::ptr_eq(map, &draft.chronicle.latest().map));
        draft.act(&found("First", "familiar")).unwrap();
        assert!(draft.founding_draft().is_err());
        assert!(base.chronicle.actions().is_empty());

        let mut edited = base.founding_draft().unwrap();
        let mut action: serde_json::Value =
            serde_json::from_str(&found("First", "familiar")).unwrap();
        action["design"]["grammar"]["order"] = "SOV".into();
        edited.act(&action.to_string()).unwrap();
        assert!(Arc::ptr_eq(map, &edited.chronicle.latest().map));
        let mut replayed = Bench::load(&edited.save().unwrap()).unwrap();
        let view = |bench: &mut Bench| {
            let mut view: serde_json::Value =
                serde_json::from_str(&bench.overview(0).unwrap()).unwrap();
            // Preview tokens belong to this open session, not the saved world.
            view.as_object_mut().unwrap().remove("mutation");
            view
        };
        assert_eq!(view(&mut edited), view(&mut replayed));
        assert_eq!(edited.map().unwrap(), replayed.map().unwrap());

        let redrawn = Bench::new(8, "small").unwrap();
        assert!(!Arc::ptr_eq(map, &redrawn.chronicle.latest().map));
        assert_ne!(base.map().unwrap(), redrawn.map().unwrap());
    }

    #[test]
    fn founding_traits_match_draws_overrides_and_homeland_capacities() {
        use umran_sim::ethos::Axis;

        for seed in [0, 5, 42] {
            let base = Bench::new(seed, "small").unwrap();
            for related in [false, true] {
                let mut drawn = base.founding_draft().unwrap();
                if related {
                    let mut source: serde_json::Value =
                        serde_json::from_str(&found("Source", "familiar")).unwrap();
                    source["ethos"] = serde_json::json!({
                        "martial": 1.0, "open": 1.0, "pious": 1.0,
                        "hierarchical": 1.0, "roving": 1.0, "seaward": 1.0
                    });
                    drawn.act(&source.to_string()).unwrap();
                }
                let community = usize::from(related);
                let mut action: serde_json::Value = if related {
                    let home = drawn.chronicle.latest().communities[0].home();
                    serde_json::json!({
                        "kind": "found-related", "source": 0, "region": home,
                        "naming": {"kind": "people"}
                    })
                } else {
                    serde_json::from_str(&found("Founder", "familiar")).unwrap()
                };
                let before = drawn.save().unwrap();
                drawn.act(&action.to_string()).unwrap();
                let view: serde_json::Value =
                    serde_json::from_str(&drawn.founding_traits(community).unwrap()).unwrap();
                let world = drawn.chronicle.latest();
                let people = &world.communities[community];
                assert_eq!(view.as_object().unwrap().len(), 3);
                assert_eq!(
                    serde_json::from_value::<umran_sim::Ethos>(view["drawn"].clone()).unwrap(),
                    people.ethos
                );
                assert_eq!(
                    view["suggested"],
                    serde_json::to_value(people.livelihood).unwrap()
                );
                assert_eq!(view["feeds"].as_object().unwrap().len(), 3);
                for (id, livelihood) in [
                    ("farming", Livelihood::Farming),
                    ("herding", Livelihood::Herding),
                    ("foraging", Livelihood::Foraging),
                ] {
                    assert_eq!(
                        serde_json::from_value::<f32>(view["feeds"][id].clone()).unwrap(),
                        world.feeds(people.home(), livelihood)
                    );
                }
                if related {
                    assert_ne!(people.ethos, world.communities[0].ethos);
                    assert_eq!(people.parents, vec![0]);
                }
                for axis in Axis::ALL {
                    let mut authored = Bench::load(&before).unwrap();
                    action["ethos"] = serde_json::json!({axis.id(): 1.0});
                    authored.act(&action.to_string()).unwrap();
                    let traits = authored.founding_traits(community).unwrap();
                    assert_eq!(
                        serde_json::from_str::<serde_json::Value>(&traits).unwrap(),
                        view
                    );
                    assert_ne!(people.ethos.get(axis), 1.0);
                    let actual = authored.chronicle.latest().communities[community].ethos;
                    for other in Axis::ALL {
                        assert_eq!(
                            actual.get(other),
                            if other == axis {
                                1.0
                            } else {
                                people.ethos.get(other)
                            }
                        );
                    }
                }
                // An explicit livelihood controls the draw, but never the land's suggestion.
                action.as_object_mut().unwrap().remove("ethos");
                for livelihood in [
                    Livelihood::Farming,
                    Livelihood::Herding,
                    Livelihood::Foraging,
                ] {
                    let mut authored = Bench::load(&before).unwrap();
                    action["livelihood"] = serde_json::to_value(livelihood).unwrap();
                    authored.act(&action.to_string()).unwrap();
                    let traits: serde_json::Value =
                        serde_json::from_str(&authored.founding_traits(community).unwrap())
                            .unwrap();
                    assert_eq!(traits["suggested"], view["suggested"]);
                    assert_eq!(traits["feeds"], view["feeds"]);
                    assert_eq!(
                        serde_json::from_value::<umran_sim::Ethos>(traits["drawn"].clone())
                            .unwrap(),
                        authored.chronicle.latest().communities[community].ethos
                    );
                }
            }
        }
    }

    #[test]
    fn founding_traits_are_pure_and_reject_unknown_or_later_people() {
        let mut bench = Bench::new(7, "small").unwrap();
        assert!(bench.founding_traits(0).is_err());
        bench.act(&found("First", "familiar")).unwrap();
        let saved = bench.save().unwrap();
        let before = bench.overview(0).unwrap();
        let traits = bench.founding_traits(0).unwrap();
        assert_eq!(bench.founding_traits(0).unwrap(), traits);
        assert!(bench.founding_traits(1).is_err());
        assert!(bench.founding_traits(usize::MAX).is_err());
        assert_eq!(bench.save().unwrap(), saved);
        assert_eq!(bench.overview(0).unwrap(), before);

        let mut untouched = Bench::load(&saved).unwrap();
        for world in [&mut bench, &mut untouched] {
            world.act(&found("Second", "iranian")).unwrap();
            world.act(r#"{"kind":"run","generations":1}"#).unwrap();
        }
        let overview = |bench: &mut Bench| {
            let mut value: serde_json::Value =
                serde_json::from_str(&bench.overview(1).unwrap()).unwrap();
            value.as_object_mut().unwrap().remove("mutation");
            value
        };
        assert_eq!(overview(&mut bench), overview(&mut untouched));
        assert!(bench.founding_traits(0).is_err());
    }

    #[test]
    fn founding_sites_keep_apart_skip_occupied_and_leave_history_untouched() {
        let mut bench = Bench::with_geography(5, "medium", "spherical-v1").unwrap();
        let map = &bench.chronicle.latest().map;
        let anchor = map
            .regions
            .iter()
            .enumerate()
            .filter(|(_, r)| r.terrain.is_land())
            .max_by_key(|&(r, _)| map.walking_row(r, 800.0).len())
            .unwrap()
            .0;
        let sites: Vec<usize> =
            serde_json::from_str(&bench.founding_sites(anchor, 12).unwrap()).unwrap();
        let world = bench.chronicle.latest();
        let effort: HashMap<usize, f32> = world
            .map
            .walking_row(anchor, world.params.settle_apart)
            .iter()
            .map(|&(r, e)| (r as usize, e))
            .collect();
        let neighbours: Vec<Vec<usize>> = world
            .map
            .regions
            .iter()
            .map(|r| r.neighbours.clone())
            .collect();
        // No other homeland within two steps: two lands lie between them.
        let apart = |sites: &[usize], settled: &[usize]| {
            sites.iter().enumerate().all(|(i, &r)| {
                let near = neighbours[r]
                    .iter()
                    .flat_map(|&n| std::iter::once(n).chain(neighbours[n].iter().copied()));
                near.filter(|&n| n != r)
                    .all(|n| !settled.contains(&n) && !sites[..i].contains(&n))
            })
        };
        assert_eq!(sites.len(), 12);
        assert_eq!(sites[0], anchor);
        assert_eq!(
            sites.iter().copied().collect::<HashSet<_>>().len(),
            sites.len()
        );
        // The best-connected land has room for twelve homelands with two
        // lands between each pair, so none of them is a fallback, and they
        // come nearest first.
        assert!(apart(&sites, &[]));
        assert!(sites.windows(2).all(|w| effort[&w[0]] <= effort[&w[1]]));
        assert!(sites.iter().all(|&r| {
            world.map.regions[r].terrain.is_land()
                && world.map.regions[r].landmass == world.map.regions[anchor].landmass
                && world.map.distance(anchor, r).is_finite()
        }));
        bench.act(&found_at("Source", "familiar", anchor)).unwrap();
        bench
            .act(&found_at("Neighbour", "indic", sites[1]))
            .unwrap();
        let saved = bench.save().unwrap();
        let view = bench.overview(0).unwrap();
        let available: Vec<usize> =
            serde_json::from_str(&bench.founding_sites(anchor, 12).unwrap()).unwrap();
        assert!(!available.contains(&anchor));
        assert!(!available.contains(&sites[1]));
        assert!(apart(&available, &[anchor, sites[1]]));
        assert_eq!(
            bench.founding_sites(anchor, 1).unwrap(),
            to_json(&available[..1]).unwrap()
        );
        let sea = bench
            .chronicle
            .latest()
            .map
            .regions
            .iter()
            .position(|r| !r.terrain.is_land())
            .unwrap();
        for (region, count) in [(sea, 3), (usize::MAX, 3), (anchor, 0), (anchor, 13)] {
            assert!(bench.founding_sites(region, count).is_err());
        }
        assert_eq!(bench.save().unwrap(), saved);
        assert_eq!(bench.overview(0).unwrap(), view);
        let mut unqueried = Bench::load(&saved).unwrap();
        bench.act(r#"{"kind":"run","generations":4}"#).unwrap();
        unqueried.act(r#"{"kind":"run","generations":4}"#).unwrap();
        assert_eq!(
            bench.chronicle.latest().communities,
            unqueried.chronicle.latest().communities
        );
        let mut queried: serde_json::Value =
            serde_json::from_str(&bench.overview(4).unwrap()).unwrap();
        let mut untouched: serde_json::Value =
            serde_json::from_str(&unqueried.overview(4).unwrap()).unwrap();
        queried.as_object_mut().unwrap().remove("mutation");
        untouched.as_object_mut().unwrap().remove("mutation");
        assert_eq!(queried, untouched);
        for variety in 0..bench.chronicle.latest().varieties.len() {
            assert_eq!(
                bench.lexicon(4, variety).unwrap(),
                unqueried.lexicon(4, variety).unwrap()
            );
        }
        assert_eq!(
            bench.chronicle.latest().events,
            unqueried.chronicle.latest().events
        );
        assert!(bench.founding_sites(anchor, 3).is_err());
    }

    #[test]
    fn founding_sites_return_short_or_empty_lists_without_water_jumps() {
        let mut bench = Bench::with_geography(5, "medium", "spherical-v1").unwrap();
        let map = &bench.chronicle.latest().map;
        let anchor = map
            .regions
            .iter()
            .enumerate()
            .filter(|(_, r)| r.terrain.is_land())
            .min_by_key(|&(r, _)| map.walking_row(r, 800.0).len())
            .unwrap()
            .0;
        let reachable: Vec<usize> =
            serde_json::from_str(&bench.founding_sites(anchor, 12).unwrap()).unwrap();
        assert!(reachable.len() < 12, "fixture has limited nearby land");
        for region in reachable {
            bench
                .act(&found_at("Occupied", "familiar", region))
                .unwrap();
        }
        assert_eq!(bench.founding_sites(anchor, 12).unwrap(), "[]");
    }

    #[test]
    fn related_founding_views_and_export_preserve_actual_family_links() {
        let mut bench = Bench::new(5, "medium").unwrap();
        let map = &bench.chronicle.latest().map;
        let anchor = map
            .regions
            .iter()
            .enumerate()
            .filter(|(_, r)| r.terrain.is_land())
            .max_by_key(|&(r, _)| map.walking_row(r, 800.0).len())
            .unwrap()
            .0;
        let sites: Vec<usize> =
            serde_json::from_str(&bench.founding_sites(anchor, 3).unwrap()).unwrap();
        bench.act(&found_at("Source", "familiar", anchor)).unwrap();
        let source = bench.chronicle.latest().communities[0].clone();
        bench
            .act(
                &serde_json::json!({
                    "kind": "found-related", "source": 0, "region": sites[1],
                    "naming": {"kind": "people"}, "livelihood": "farming",
                    "ethos": {"open": 0.4}
                })
                .to_string(),
            )
            .unwrap();
        let overview: serde_json::Value =
            serde_json::from_str(&bench.overview(0).unwrap()).unwrap();
        assert_eq!(
            overview["communities"][1]["parents"],
            serde_json::json!([0])
        );
        assert_eq!(
            overview["communities"][1]["size"],
            overview["communities"][0]["size"]
        );
        assert_eq!(overview["varieties"][1]["parent"], 0);
        assert_eq!(overview["varieties"][1]["forkedAt"], 0);
        assert_eq!(
            overview["varieties"][1]["family"],
            overview["varieties"][0]["family"]
        );
        assert_eq!(
            overview["varieties"][1]["specimen"],
            overview["varieties"][0]["specimen"]
        );
        assert_eq!(bench.chronicle.latest().communities[0], source);
        let decisions: serde_json::Value =
            serde_json::from_str(&bench.decisions().unwrap()).unwrap();
        assert_eq!(decisions[1]["kind"], "found-related");
        assert_eq!(decisions[1]["people"], serde_json::json!([0, 1]));
        assert_eq!(decisions[1]["variety"], 1);
        let saved = bench.save().unwrap();
        let recipe: serde_json::Value = serde_json::from_str(&saved).unwrap();
        assert_eq!(recipe["geography"], "continental-v6");
        assert_eq!(recipe["tellings"][0]["actions"][1]["kind"], "found-related");
        let mut restored = Bench::load(&saved).unwrap();
        assert_eq!(restored.map().unwrap(), bench.map().unwrap());
        assert_eq!(restored.decisions().unwrap(), bench.decisions().unwrap());
        assert_eq!(
            restored.chronicle.latest().communities,
            bench.chronicle.latest().communities
        );
        for variety in 0..2 {
            assert_eq!(
                restored.lexicon(0, variety).unwrap(),
                bench.lexicon(0, variety).unwrap()
            );
        }
        assert_eq!(restored.save().unwrap(), saved);
    }

    #[test]
    fn revision_33_implicit_geography_survives_save_replay_and_branch() {
        let mut original = Bench::with_geography(5, "small", "spherical-v1").unwrap();
        let home = original.chronicle.latest().map.landmasses[0].anchor;
        original.act(&found_at("Old", "familiar", home)).unwrap();
        let first_people = original.chronicle.latest().communities.clone();
        let first_speech = original.lexicon(0, 0).unwrap();
        original.act(r#"{"kind":"run","generations":2}"#).unwrap();
        let old_map = original.map().unwrap();
        let mut legacy: serde_json::Value =
            serde_json::from_str(&original.save().unwrap()).unwrap();
        legacy["revision"] = SPHERICAL_GEOGRAPHY_REVISION.into();
        legacy.as_object_mut().unwrap().remove("geography");
        let mut loaded = Bench::load(&legacy.to_string()).unwrap();
        assert_eq!(loaded.map().unwrap(), old_map);
        assert_eq!(
            loaded.chronicle.latest().communities,
            original.chronicle.latest().communities
        );
        assert_eq!(
            loaded.lexicon(2, 0).unwrap(),
            original.lexicon(2, 0).unwrap()
        );
        let saved = loaded.save().unwrap();
        let exported: serde_json::Value = serde_json::from_str(&saved).unwrap();
        assert_eq!(exported["geography"], "spherical-v1");
        assert_eq!(Bench::load(&saved).unwrap().map().unwrap(), old_map);
        loaded.branch(0);
        assert_eq!(loaded.map().unwrap(), old_map);
        assert_eq!(loaded.chronicle.latest().communities, first_people);
        assert_eq!(loaded.lexicon(0, 0).unwrap(), first_speech);
        let fresh: serde_json::Value =
            serde_json::from_str(&Bench::new(5, "small").unwrap().map().unwrap()).unwrap();
        assert_eq!(fresh["geography"], "continental-v6");
        assert_ne!(
            fresh["regions"],
            serde_json::from_str::<serde_json::Value>(&old_map).unwrap()["regions"]
        );
    }

    #[test]
    fn founding_preview_is_pure_and_neighbours_form_real_contacts() {
        use umran_sim::world::Params;
        let mut w = Bench::new(5, "medium").unwrap();
        w.act(&found("Hill", "familiar")).unwrap();
        let alone: serde_json::Value =
            serde_json::from_str(&w.founding_preview().unwrap()).unwrap();
        assert!(alone["peoples"][0]["nearestOther"].is_null());
        let home = w.chronicle.latest().communities[0].home();
        let adjacent = w.chronicle.latest().map.regions[home]
            .neighbours
            .iter()
            .copied()
            .find(|&r| w.chronicle.latest().map.regions[r].terrain.is_land())
            .unwrap();
        w.act(&found_at("Coast", "polynesian", adjacent)).unwrap();
        let distant = w
            .chronicle
            .latest()
            .map
            .regions
            .iter()
            .enumerate()
            .find(|&(r, land)| {
                land.terrain.is_land()
                    && w.chronicle.latest().map.closeness(home, r) == 0.0
                    && w.chronicle.latest().map.closeness(adjacent, r) == 0.0
            })
            .unwrap()
            .0;
        w.act(&found_at("Far", "indic", distant)).unwrap();
        w.act(&found_at("Same", "semitic", home)).unwrap();
        let save = w.save().unwrap();
        let view = w.overview(0).unwrap();
        let preview = w.founding_preview().unwrap();
        assert_eq!(w.founding_preview().unwrap(), preview);
        assert_eq!(w.save().unwrap(), save);
        assert_eq!(w.overview(0).unwrap(), view);
        let preview: serde_json::Value = serde_json::from_str(&preview).unwrap();
        assert_eq!(preview["peoples"][0]["nearestOther"], 3);
        assert_eq!(preview["peoples"][3]["nearestOther"], 0);
        let mut world = w.chronicle.latest().clone();
        world.params = Params::static_society();
        world.params.neighbour_rate = 1000.0;
        world.step();
        for pair in preview["pairs"].as_array().unwrap() {
            let a = pair["a"].as_u64().unwrap() as usize;
            let b = pair["b"].as_u64().unwrap() as usize;
            assert_eq!(
                pair["reach"] == "neighbours",
                world.contacts.iter().any(|c| c.a == a && c.b == b),
                "first neighbour encounters agree with the preview"
            );
        }
        let mut unqueried = Bench::load(&save).unwrap();
        w.act(r#"{"kind":"run","generations":4}"#).unwrap();
        unqueried.act(r#"{"kind":"run","generations":4}"#).unwrap();
        let mut queried: serde_json::Value = serde_json::from_str(&w.overview(4).unwrap()).unwrap();
        let mut untouched: serde_json::Value =
            serde_json::from_str(&unqueried.overview(4).unwrap()).unwrap();
        queried.as_object_mut().unwrap().remove("mutation");
        untouched.as_object_mut().unwrap().remove("mutation");
        assert_eq!(queried, untouched);
        assert!(w.founding_preview().is_err());
    }

    #[test]
    fn founding_preview_keeps_route_evidence_and_merchant_reach() {
        let mut w = Bench::new(5, "medium").unwrap();
        let world = w.chronicle.latest();
        let map = &world.map;
        let reach = world.params.trade_reach;
        let (coast, across, walking, far) = map
            .regions
            .iter()
            .enumerate()
            .filter(|&(r, land)| {
                map.coastal(r)
                    && land
                        .landmass
                        .is_some_and(|mass| map.landmasses[mass].kind == LandmassKind::Continent)
            })
            .find_map(|(source, land)| {
                let across = map
                    .voyage_row(source, reach)
                    .iter()
                    .find(|&&(r, _)| map.regions[r as usize].landmass != land.landmass)?
                    .0 as usize;
                let walking = map
                    .walking_row(source, reach)
                    .iter()
                    .find(|&&(r, _)| map.closeness(source, r as usize) == 0.0)?
                    .0 as usize;
                let far = map
                    .regions
                    .iter()
                    .enumerate()
                    .find(|&(r, region)| {
                        region.terrain.is_land()
                            && region.landmass == land.landmass
                            && map.distance(source, r) > reach
                            && map.voyage(source, r) > reach
                    })?
                    .0;
                Some((source, across, walking, far))
            })
            .expect("the fixture has a coast with walking, sea, and out-of-reach land routes");
        let far_walk = map.distance(coast, far);
        let sea_effort = map.voyage(coast, across);
        for (i, region) in [coast, walking, across, far].into_iter().enumerate() {
            w.act(&found_at(&format!("Founder{i}"), "familiar", region))
                .unwrap();
        }
        let preview: serde_json::Value =
            serde_json::from_str(&w.founding_preview().unwrap()).unwrap();
        let pairs = preview["pairs"].as_array().unwrap();
        let walk = pairs.iter().find(|p| p["a"] == 0 && p["b"] == 1).unwrap();
        let sea = pairs.iter().find(|p| p["a"] == 0 && p["b"] == 2).unwrap();
        let apart = pairs.iter().find(|p| p["a"] == 0 && p["b"] == 3).unwrap();
        assert_eq!(walk["reach"], "walking");
        assert_eq!(sea["reach"], "sea");
        assert!(sea["walk"].is_null());
        assert_eq!(sea["voyage"].as_f64().unwrap() as f32, sea_effort);
        assert_eq!(sea["sameLandmass"], false);
        assert_eq!(apart["reach"], "apart");
        assert_eq!(apart["walk"].as_f64().unwrap() as f32, far_walk);
        assert_eq!(apart["sameLandmass"], true);
        assert_eq!(preview["peoples"][0]["coastal"], true);
    }

    #[test]
    fn founding_matches_its_preview() {
        let design = Bench::design("indic", 2).unwrap();
        let preview: serde_json::Value =
            serde_json::from_str(&Bench::preview(&design, 99, RIVER).unwrap()).unwrap();
        let mut w = Bench::new(1, "medium").unwrap();
        let action = format!(
            r#"{{"kind":"found","naming":{{"kind":"place","place":"river"}},"design":{design},"seed":99,"power":0.5,"openness":0.5}}"#
        );
        w.act(&action).unwrap();
        let word: serde_json::Value =
            serde_json::from_str(&w.word(0, 0, "water").unwrap()).unwrap();
        let shown = preview["words"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["gloss"] == "water")
            .unwrap();
        assert_eq!(word["variants"][0]["ipa"], shown["ipa"]);
        let overview: serde_json::Value = serde_json::from_str(&w.overview(0).unwrap()).unwrap();
        assert_eq!(
            overview["communities"][0]["name"],
            preview["people"]["name"]
        );
        assert_eq!(
            overview["communities"][0]["meaning"],
            "the people of the river"
        );
        assert_eq!(
            overview["varieties"][0]["name"],
            preview["language"]["name"]
        );
    }

    #[test]
    fn designs_preview_without_founding() {
        let design = Bench::design("semitic", 3).unwrap();
        let preview: serde_json::Value =
            serde_json::from_str(&Bench::preview(&design, 3, PEOPLE).unwrap()).unwrap();
        assert!(preview["words"].as_array().unwrap().len() > 20);
        assert!(!preview["families"].as_array().unwrap().is_empty());
        let drawn: serde_json::Value =
            serde_json::from_str(&Bench::frequency_design(4, 15, 5).unwrap()).unwrap();
        assert_eq!(drawn["sounds"].as_array().unwrap().len(), 20);
        assert!(Bench::preview("{}", 1, PEOPLE).is_err());
        assert!(Bench::preview(&design, 1, r#"{"kind":"place","place":"moon"}"#).is_err());
        let catalog: serde_json::Value = serde_json::from_str(&Bench::catalog().unwrap()).unwrap();
        assert!(catalog["sounds"].as_array().unwrap().len() > 70);
        assert!(catalog["presets"].as_array().unwrap().len() > 5);
    }

    fn keys(value: &serde_json::Value, expected: &[&str]) {
        let actual: std::collections::BTreeSet<_> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(actual, expected.iter().copied().collect());
    }

    #[test]
    fn concept_catalog_lists_every_meaning_with_its_sets() {
        let concepts: Vec<serde_json::Value> =
            serde_json::from_str(&Bench::concepts().unwrap()).unwrap();
        assert_eq!(concepts.len(), CONCEPTS.len());
        let find = |id: &str| concepts.iter().find(|c| c["id"] == id);
        assert_eq!(
            find("iron").unwrap()["foundable"],
            false,
            "waits for metalworking"
        );
        assert_eq!(
            find("till").unwrap()["foundable"],
            false,
            "waits for a way of life"
        );
        assert_eq!(
            find("2sg-polite").unwrap()["foundable"],
            false,
            "a cell a language may lack"
        );
        assert_eq!(find("iron").unwrap()["core"], false);
        let water = find("water").unwrap();
        assert_eq!(water["class"], "mass");
        assert_eq!(water["field"], "physical-world");
        assert_eq!(water["pronoun"], false);
        assert_eq!(water["foundable"], true);
        assert_eq!(water["core"], true);
        assert_eq!(water["specimen"], true);
        assert_eq!(
            concepts.iter().filter(|c| c["core"] == true).count(),
            CONCEPTS.iter().filter(|c| c.stability.is_some()).count()
        );
        assert_eq!(find("dog").unwrap()["class"], "count");
        assert_eq!(find("go").unwrap()["class"], "verb");
        assert_eq!(find("big").unwrap()["class"], "property");
        let me = find("1sg").unwrap();
        assert_eq!(me["class"], "function");
        assert_eq!(me["pronoun"], true);
        assert_eq!(me["gloss"], "I, me");
        assert_eq!(find("wolf").unwrap()["field"], "animals");
        for concept in &concepts {
            keys(
                concept,
                &[
                    "id",
                    "gloss",
                    "field",
                    "class",
                    "pronoun",
                    "foundable",
                    "core",
                    "specimen",
                    "custom",
                    "tier",
                ],
            );
        }
    }

    /// The familiar preset's design with `ipas` added where its draw left
    /// them out.
    fn familiar_with(seed: u32, ipas: &[&str]) -> serde_json::Value {
        let mut design: serde_json::Value =
            serde_json::from_str(&Bench::design("familiar", seed).unwrap()).unwrap();
        for ipa in ipas {
            if !design["sounds"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["ipa"] == *ipa)
            {
                design["sounds"]
                    .as_array_mut()
                    .unwrap()
                    .push(serde_json::json!({"ipa": ipa, "favoured": false}));
            }
        }
        design
    }

    #[test]
    fn root_lines_read_every_shape_and_refuse_with_a_reason() {
        let mut design = familiar_with(
            3,
            &[
                "n", "r", "a", "p", "t", "k", "ʃ", "m", "s", "i", "g", "o", "w", "l", "e",
            ],
        );
        assert!(
            !design["sounds"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["ipa"] == "q")
        );
        design["roots"] = serde_json::json!([
            {"concept": "fire", "ipa": "tutu"},
            {"concept": "night", "ipa": "noko"},
        ]);
        // A design that closes no word and keeps inner syllables open, so
        // long vowels, final consonants, and clusters all draw warnings.
        design["finalConsonants"] = serde_json::json!(0.0);
        design["innerClusters"] = serde_json::json!(false);
        let text = "# the author's roots\n\
                    water /nara/\n\
                    \n\
                    fire: pata\n\
                    king = kaːr\n\
                    song\t[ʃaːn]\n\
                    flesh, meat  misa\n\
                    stone = /go.ra/\n\
                    wolf waga\n\
                    you (singular) [ta]\n\
                    unicorn /tutu/\n\
                    water /nawa/\n\
                    sun /qala/\n\
                    star /ñaka/\n\
                    sky /kr/\n\
                    dream\n\
                    sea /ˈsola/\n\
                    iron /mira/\n\
                    peace /kraspantarkat/\n";
        let report: serde_json::Value =
            serde_json::from_str(&Bench::check_roots(&design.to_string(), text, "[]").unwrap())
                .unwrap();
        let roots = report["roots"].as_array().unwrap();
        let row = |line: u64| roots.iter().find(|r| r["line"] == line).unwrap();
        assert_eq!(roots.len(), 17, "comments and blank lines are skipped");
        let ok = |line: u64, concept: &str, ipa: &str, spelled: &str| {
            let r = row(line);
            assert_eq!(r["status"], "ok", "line {line}: {r}");
            assert_eq!(r["concept"], concept);
            assert_eq!(r["ipa"], ipa);
            assert_eq!(r["spelled"], spelled);
            assert!(r["detail"].is_null());
            assert!(r["warnings"].as_array().unwrap().is_empty());
        };
        ok(2, "water", "nara", "nara");
        ok(4, "fire", "pata", "pata");
        assert_eq!(row(4)["meaning"], "fire");
        ok(7, "flesh", "misa", "misa");
        assert_eq!(row(7)["meaning"], "flesh, meat");
        ok(8, "stone", "go.ra", "gora");
        ok(9, "wolf", "waga", "waga");
        ok(10, "2sg", "ta", "ta");
        assert_eq!(row(10)["meaning"], "you (singular)");
        // Long vowels the familiar preset never draws: accepted with a warning.
        for (line, concept) in [(5, "king"), (6, "song")] {
            let r = row(line);
            assert_eq!(r["status"], "warned", "{r}");
            assert_eq!(
                r["concept"],
                if concept == "king" { "chief" } else { "song" }
            );
            assert_eq!(r["warnings"], serde_json::json!(["length", "final"]));
            assert!(r["spelled"].is_string());
        }
        assert_eq!(row(5)["gloss"], "chief, king");
        let r = row(11);
        assert_eq!(r["status"], "unknown-meaning");
        assert!(r["concept"].is_null());
        assert_eq!(r["suggestions"], serde_json::json!([]));
        let r = row(12);
        assert_eq!(r["status"], "duplicate");
        assert_eq!(r["concept"], "water");
        assert_eq!(r["detail"], "2");
        let r = row(13);
        assert_eq!(r["status"], "outside-inventory");
        assert_eq!(r["detail"], "q");
        let r = row(14);
        assert_eq!(r["status"], "bad-ipa");
        assert_eq!(r["detail"], "ñ");
        let r = row(15);
        assert_eq!(r["status"], "bad-ipa");
        assert_eq!(r["detail"], "no-vowel");
        let r = row(16);
        assert_eq!(r["status"], "bad-ipa");
        assert_eq!(r["ipa"], "");
        assert!(r["detail"].is_null());
        let r = row(17);
        assert_eq!(r["status"], "bad-ipa");
        assert_eq!(r["detail"], "ˈ");
        let r = row(18);
        assert_eq!(r["status"], "unknown-meaning", "iron waits for a craft");
        assert_eq!(r["suggestions"], serde_json::json!([]));
        let r = row(19);
        assert_eq!(r["status"], "warned");
        assert_eq!(
            r["warnings"],
            serde_json::json!(["cluster", "length", "final"])
        );
        for r in roots {
            keys(
                r,
                &[
                    "line",
                    "meaning",
                    "ipa",
                    "affix",
                    "concept",
                    "gloss",
                    "spelled",
                    "status",
                    "detail",
                    "suggestions",
                    "warnings",
                ],
            );
        }
        // Suggestions name meanings whose id or gloss contains the text.
        let report: serde_json::Value =
            serde_json::from_str(&Bench::check_roots(&design.to_string(), "fish", "[]").unwrap())
                .unwrap();
        assert_eq!(report["roots"][0]["status"], "bad-ipa");
        let report: serde_json::Value = serde_json::from_str(
            &Bench::check_roots(&design.to_string(), "wat /a/", "[]").unwrap(),
        )
        .unwrap();
        assert_eq!(report["roots"][0]["status"], "unknown-meaning");
        assert_eq!(
            report["roots"][0]["suggestions"],
            serde_json::json!(["water"])
        );
        // The merged design: accepted roots replace the design's root for the
        // same meaning, keep the others, and are stored in catalog IPA.
        let merged: LanguageDesign = serde_json::from_value(report["design"].clone()).unwrap();
        assert_eq!(merged.roots.len(), 2);
        let report: serde_json::Value =
            serde_json::from_str(&Bench::check_roots(&design.to_string(), text, "[]").unwrap())
                .unwrap();
        let merged: LanguageDesign = serde_json::from_value(report["design"].clone()).unwrap();
        let root = |concept: &str| {
            merged
                .roots
                .iter()
                .find(|r| r.concept == concept)
                .map(|r| r.ipa.as_str())
        };
        assert_eq!(root("fire"), Some("pata"));
        assert_eq!(root("night"), Some("noko"));
        assert_eq!(root("water"), Some("nara"));
        assert_eq!(root("stone"), Some("gora"));
        assert_eq!(root("chief"), Some("kaːr"));
        assert_eq!(root("peace"), Some("kraspantarkat"));
        assert_eq!(root("sun"), None);
        assert_eq!(merged.validate(&umran_sim::ConceptTable::default()), Ok(()));
        assert!(Bench::check_roots("{}", text, "[]").is_err());
    }

    #[test]
    fn affix_lines_sit_among_the_roots_and_found_the_grammar() {
        let design = familiar_with(3, &["n", "a", "s", "t", "m", "i"]);
        let text = "water /nasa/\n\
                    plural -s\n\
                    future: na-\n\
                    past ta\n\
                    dative -s\n\
                    object -qa\n\
                    plural -ta\n\
                    Possessive = /-ni/\n\
                    progressive -a-\n";
        let report: serde_json::Value =
            serde_json::from_str(&Bench::check_roots(&design.to_string(), text, "[]").unwrap())
                .unwrap();
        let roots = report["roots"].as_array().unwrap();
        let row = |line: u64| roots.iter().find(|r| r["line"] == line).unwrap();
        assert_eq!(roots.len(), 9);
        // A root's line names no category; an affix's names its own.
        assert_eq!(row(1)["affix"], serde_json::Value::Null);
        assert_eq!(row(1)["status"], "ok");
        assert_eq!(row(2)["affix"], "plural");
        assert_eq!(row(2)["status"], "ok");
        assert_eq!(row(2)["spelled"], "-s");
        assert_eq!(row(3)["affix"], "future");
        assert_eq!(row(3)["spelled"], "na-");
        // Which side it joins must be said, and once.
        assert_eq!(row(4)["status"], "no-side");
        assert_eq!(row(9)["status"], "no-side");
        // A hyphenated form marks a category, and only the six there are.
        assert_eq!(row(5)["status"], "unknown-category");
        assert_eq!(
            row(5)["suggestions"],
            serde_json::json!([
                "plural",
                "past",
                "object",
                "future",
                "progressive",
                "genitive"
            ])
        );
        assert_eq!(row(6)["status"], "outside-inventory");
        assert_eq!(row(6)["detail"], "q");
        assert_eq!(row(7)["status"], "duplicate");
        assert_eq!(row(7)["detail"], "2");
        assert_eq!(row(8)["affix"], "genitive");
        assert_eq!(row(8)["status"], "ok");
        let merged: LanguageDesign = serde_json::from_value(report["design"].clone()).unwrap();
        assert_eq!(merged.roots.len(), 1);
        let written: Vec<(&str, String)> = merged
            .affixes
            .iter()
            .map(|affix| (affix.category.id(), affix.written()))
            .collect();
        assert_eq!(
            written,
            [
                ("plural", "-s".to_string()),
                ("future", "na-".to_string()),
                ("genitive", "-ni".to_string())
            ]
        );
        assert_eq!(merged.validate(&umran_sim::ConceptTable::default()), Ok(()));

        // The design founds a people whose grammar carries the affixes, and
        // the years wear them like any marker.
        let mut bench = Bench::new(5, "medium").unwrap();
        let mut action: serde_json::Value =
            serde_json::from_str(&found("Hill", "familiar")).unwrap();
        action["design"] = report["design"].clone();
        bench.act(&action.to_string()).unwrap();
        let overview: serde_json::Value =
            serde_json::from_str(&bench.overview(0).unwrap()).unwrap();
        let markers = overview["varieties"][0]["grammar"]["markers"]
            .as_array()
            .unwrap();
        let marker = |category: &str| {
            markers
                .iter()
                .find(|marker| marker["category"] == category)
                .unwrap()
        };
        assert_eq!(marker("plural")["origin"]["kind"], "authored");
        assert_eq!(marker("plural")["side"], "suffix");
        assert_eq!(marker("plural")["form"], "s");
        assert_eq!(marker("future")["side"], "prefix");
        assert_eq!(marker("future")["form"], "na");
        assert_eq!(marker("genitive")["form"], "ni");
        assert_ne!(marker("past")["origin"]["kind"], "authored");
        bench.act(r#"{"kind":"run","generations":40}"#).unwrap();
        let later: serde_json::Value = serde_json::from_str(&bench.overview(40).unwrap()).unwrap();
        assert!(
            later["varieties"][0]["grammar"]["markers"]
                .as_array()
                .unwrap()
                .iter()
                .any(|marker| marker["origin"]["kind"] == "authored")
        );
        // The save replays to the same grammar.
        let again = Bench::load(&bench.save().unwrap()).unwrap();
        assert_eq!(again.chronicle.recipe(), bench.chronicle.recipe());
    }

    #[test]
    fn a_listed_cluster_is_no_longer_an_unusual_shape() {
        let mut design = familiar_with(3, &["s", "t", "r", "k", "a", "i"]);
        let text = "water /strata/\nstone /skara/";
        let warnings = |design: &serde_json::Value, line: u64| {
            let report: serde_json::Value =
                serde_json::from_str(&Bench::check_roots(&design.to_string(), text, "[]").unwrap())
                    .unwrap();
            report["roots"]
                .as_array()
                .unwrap()
                .iter()
                .find(|root| root["line"] == line)
                .unwrap()["warnings"]
                .clone()
        };
        assert_eq!(warnings(&design, 1), serde_json::json!(["cluster"]));
        design["clusters"] = serde_json::json!(["str"]);
        design["onsetClusters"] = serde_json::json!(0.6);
        assert_eq!(warnings(&design, 1), serde_json::json!([]));
        assert_eq!(warnings(&design, 2), serde_json::json!(["cluster"]));
        // The preview draws words that open on the cluster.
        let preview: serde_json::Value = serde_json::from_str(
            &Bench::preview(&design.to_string(), 7, r#"{"kind":"people"}"#).unwrap(),
        )
        .unwrap();
        assert!(preview["words"].as_array().unwrap().iter().any(|word| {
            word["ipa"]
                .as_str()
                .unwrap()
                .replace('ˈ', "")
                .starts_with("str")
        }));
        design["clusters"] = serde_json::json!(["sq"]);
        let refused = Bench::preview(&design.to_string(), 7, r#"{"kind":"people"}"#);
        assert!(
            refused
                .unwrap_err()
                .contains("a sound these speakers do not have")
        );
    }

    #[test]
    fn previews_and_cards_mark_the_authors_roots() {
        let design = familiar_with(3, &["n", "a", "r", "w", "g"]);
        let report: serde_json::Value = serde_json::from_str(
            &Bench::check_roots(&design.to_string(), "water /nara/\nwolf /waga/", "[]").unwrap(),
        )
        .unwrap();
        assert!(
            report["roots"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["status"] == "ok"),
            "{}",
            report["roots"]
        );
        let design = report["design"].to_string();
        let preview: serde_json::Value =
            serde_json::from_str(&Bench::preview(&design, 5, PEOPLE).unwrap()).unwrap();
        let words = preview["words"].as_array().unwrap();
        let water = words.iter().find(|w| w["gloss"] == "water").unwrap();
        assert_eq!(water["ipa"], "ˈnara");
        assert_eq!(water["authored"], true);
        let wolf = words.iter().find(|w| w["gloss"] == "wolf").unwrap();
        assert_eq!(wolf["spelled"], "waga");
        assert_eq!(wolf["authored"], true);
        assert_eq!(words.iter().filter(|w| w["authored"] == true).count(), 2);
        assert_eq!(words.len(), PREVIEW.len() + 1);

        let mut w = Bench::new(1, "medium").unwrap();
        let action = format!(
            r#"{{"kind":"found","naming":{{"kind":"people"}},"design":{design},"seed":5,"power":0.5,"openness":0.5}}"#
        );
        w.act(&action).unwrap();
        let word: serde_json::Value =
            serde_json::from_str(&w.word(0, 0, "water").unwrap()).unwrap();
        assert_eq!(word["variants"][0]["ipa"], "ˈnara");
        assert_eq!(word["variants"][0]["origin"]["kind"], "inherited");
        assert_eq!(word["variants"][0]["origin"]["authored"], true);
        let fire: serde_json::Value = serde_json::from_str(&w.word(0, 0, "fire").unwrap()).unwrap();
        assert_eq!(fire["variants"][0]["origin"]["authored"], false);
        // Recipes carry the roots and replay them verbatim.
        let saved = w.save().unwrap();
        assert!(saved.contains("\"roots\""));
        let mut again = Bench::load(&saved).unwrap();
        let word: serde_json::Value =
            serde_json::from_str(&again.word(0, 0, "water").unwrap()).unwrap();
        assert_eq!(word["variants"][0]["ipa"], "ˈnara");
    }

    #[test]
    fn views_serialize_at_any_generation() {
        let mut w = bench();
        let latest: serde_json::Value = serde_json::from_str(&w.overview(22).unwrap()).unwrap();
        assert_eq!(latest["generation"], 22);
        assert!(latest["communities"].as_array().unwrap().len() >= 3);
        let early: serde_json::Value = serde_json::from_str(&w.overview(5).unwrap()).unwrap();
        assert_eq!(early["communities"].as_array().unwrap().len(), 2);
        let rows: serde_json::Value = serde_json::from_str(&w.lexicon(22, 2).unwrap()).unwrap();
        let meanings = latest["varieties"][2]["ownWords"]["meanings"]
            .as_u64()
            .unwrap();
        assert_eq!(rows.as_array().unwrap().len() as u64, meanings);
        assert!(
            meanings < CONCEPTS.len() as u64,
            "meanings that wait for ideas have no word"
        );
        let word: serde_json::Value =
            serde_json::from_str(&w.word(22, 2, "water").unwrap()).unwrap();
        assert!(!word["variants"].as_array().unwrap().is_empty());
        assert!(
            !word["cognates"].as_array().unwrap().is_empty(),
            "Upland's water is cognate with Hill's"
        );
    }

    #[test]
    fn sound_chart_counts_words_against_the_inventory_at_birth() {
        let mut w = bench();
        let overview: serde_json::Value = serde_json::from_str(&w.overview(22).unwrap()).unwrap();
        let variety = overview["varieties"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| !v["parent"].is_null())
            .map(|v| v["id"].as_u64().unwrap() as usize)
            .expect("a daughter language by generation 22");
        let chart: serde_json::Value =
            serde_json::from_str(&w.sound_chart(22, variety).unwrap()).unwrap();
        let born = overview["varieties"][variety]["born"].as_u64().unwrap();
        assert_eq!(chart["since"], born);
        let segments = chart["segments"].as_array().unwrap();
        let inventory: Vec<&str> = overview["varieties"][variety]["consonants"]
            .as_array()
            .unwrap()
            .iter()
            .chain(overview["varieties"][variety]["vowels"].as_array().unwrap())
            .map(|s| s.as_str().unwrap())
            .collect();
        let mut charted: Vec<&str> = segments
            .iter()
            .map(|s| s["ipa"].as_str().unwrap())
            .collect();
        charted.sort_unstable();
        let mut expected = inventory.clone();
        expected.sort_unstable();
        assert_eq!(charted, expected, "the chart is the inventory");
        let words = chart["words"].as_u64().unwrap();
        for segment in segments {
            let used = segment["words"].as_u64().unwrap();
            assert!(used <= words, "{segment}");
            let example = &segment["example"];
            assert!(
                example["ipa"]
                    .as_str()
                    .unwrap()
                    .contains(segment["ipa"].as_str().unwrap())
                    || segment["vowel"] == true,
                "the example says the sound: {segment}"
            );
        }
        // The baseline is the language's own inventory in the year it arose.
        let birth: serde_json::Value =
            serde_json::from_str(&w.sound_chart(born as u32, variety).unwrap()).unwrap();
        assert!(birth["lost"].as_array().unwrap().is_empty());
        assert!(
            birth["segments"]
                .as_array()
                .unwrap()
                .iter()
                .all(|s| s["new"] == false)
        );
        assert!(w.sound_chart(22, 99).is_err());
    }

    #[test]
    fn physically_refused_contacts_leave_the_book_and_world_unchanged() {
        let mut w = Bench::new(5, "medium").unwrap();
        let landmasses = &w.chronicle.latest().map.landmasses;
        let a = landmasses[0].anchor;
        let b = landmasses[1].anchor;
        w.act(&found_at("Hill", "familiar", a)).unwrap();
        w.act(&found_at("Coast", "polynesian", b)).unwrap();
        let saved = w.save().unwrap();
        let before = w.overview(0).unwrap();
        let point = to_json(&w.chronicle.end()).unwrap();
        for contact in ["neighbours", "trade", "intermarriage", "religion", "rule"] {
            let reach: serde_json::Value =
                serde_json::from_str(&w.contact_reach(&point, 0, 1, contact).unwrap()).unwrap();
            assert_eq!(reach["ok"], false);
            let action = serde_json::json!({
                "kind": "connect", "a": 0, "b": 1, "intensity": 0.8, "contact": contact
            });
            let reason = w.act(&action.to_string()).unwrap_err();
            assert_eq!(reach["reason"], reason);
            assert_eq!(w.save().unwrap(), saved, "{contact} changed the recipe");
            assert_eq!(
                w.overview(0).unwrap(),
                before,
                "{contact} changed the world"
            );
        }
        // The refusal does not prevent a later physically valid action.
        settle(&mut w, 0.0);
        let old_reach: serde_json::Value =
            serde_json::from_str(&w.contact_reach(&point, 0, 2, "trade").unwrap()).unwrap();
        assert_eq!(
            old_reach["ok"], false,
            "this people did not exist at the old point"
        );
        let current = to_json(&w.chronicle.end()).unwrap();
        let reach: serde_json::Value =
            serde_json::from_str(&w.contact_reach(&current, 0, 2, "trade").unwrap()).unwrap();
        assert_eq!(reach, serde_json::json!({ "ok": true, "reason": null }));
        w.act(r#"{"kind":"connect","a":0,"b":2,"intensity":0.6,"contact":"trade"}"#)
            .unwrap();
        assert_eq!(
            w.chronicle.latest().contacts[0].kind,
            umran_sim::ContactKind::Trade
        );
    }

    #[test]
    fn vast_recipes_replay_and_branch_on_the_same_physical_map() {
        let view = |bench: &mut Bench, generation| {
            let mut view: serde_json::Value =
                serde_json::from_str(&bench.overview(generation).unwrap()).unwrap();
            // Preview tokens belong to this open session, not to the saved world.
            view.as_object_mut().unwrap().remove("mutation");
            view
        };
        let mut w = Bench::new(7, "vast").unwrap();
        let map = w.map().unwrap();
        let home = w.chronicle.latest().map.landmasses[0].anchor;
        w.act(&found_at("Hill", "familiar", home)).unwrap();
        w.act(r#"{"kind":"run","generations":2}"#).unwrap();
        let mut loaded = Bench::load(&w.save().unwrap()).unwrap();
        assert_eq!(loaded.map().unwrap(), map);
        assert_eq!(view(&mut loaded, 2), view(&mut w, 2));
        loaded.branch(1);
        loaded
            .act(r#"{"kind":"craft","community":0,"craft":"writing"}"#)
            .unwrap();
        loaded.act(r#"{"kind":"run","generations":2}"#).unwrap();
        let recipe: umran_sim::Recipe = serde_json::from_str(&loaded.save().unwrap()).unwrap();
        assert_eq!(recipe.map, MapSize::Vast);
        assert_eq!(loaded.latest(), 3);
        let mut replayed = Bench::load(&loaded.save().unwrap()).unwrap();
        assert_eq!(replayed.map().unwrap(), map);
        assert_eq!(view(&mut replayed, 3), view(&mut loaded, 3));
    }

    #[test]
    fn saves_round_trip_and_bad_input_is_rejected() {
        let w = bench();
        let mut loaded = Bench::load(&w.save().unwrap()).unwrap();
        assert_eq!(loaded.latest(), 22);
        assert!(
            loaded
                .overview(22)
                .unwrap()
                .contains(r#""savedRevision":null"#)
        );
        assert!(Bench::load("{}").is_err());
        let mut w = bench();
        assert!(
            w.act(r#"{"kind":"settle","community":999,"intent":"migration","destination":0,"share":1,"naming":null,"intensity":0}"#)
                .is_err()
        );
        assert!(w.act("not json").is_err());
    }

    #[test]
    fn a_save_keeps_its_stamp_until_this_engine_writes_history_into_it() {
        let parsed = |save: &str| serde_json::from_str::<serde_json::Value>(save).unwrap();
        let overview = |w: &mut Bench| parsed(&w.overview(w.latest()).unwrap());
        // A new world is this engine's, with no earlier revisions.
        let mut new = bench();
        let fresh = parsed(&new.save().unwrap());
        assert_eq!(fresh["revision"], ENGINE_REVISION);
        assert!(fresh.get("earlierRevisions").is_none());
        assert_eq!(overview(&mut new)["firstRevision"], serde_json::Value::Null);

        let earlier = ENGINE_REVISION - 1;
        let mut old = fresh.clone();
        old["revision"] = earlier.into();
        let mut w = Bench::load(&old.to_string()).unwrap();
        assert_eq!(overview(&mut w)["savedRevision"], earlier);
        assert_eq!(overview(&mut w)["firstRevision"], earlier);
        // Reading, a title, a telling's name: none is history, so the stamp stays.
        w.set_title("Kept as it was");
        w.rename(0, "The first telling").unwrap();
        let kept = parsed(&w.save().unwrap());
        assert_eq!(kept["revision"], earlier);
        assert!(kept.get("earlierRevisions").is_none());
        assert_eq!(kept["title"], "Kept as it was");
        assert_eq!(
            kept["tellings"][0]["actions"],
            old["tellings"][0]["actions"]
        );

        // Written on by this engine, it is this engine's, and says what it was.
        w.act(r#"{"kind":"run","generations":1}"#).unwrap();
        let written = parsed(&w.save().unwrap());
        assert_eq!(written["revision"], ENGINE_REVISION);
        assert_eq!(written["earlierRevisions"], serde_json::json!([earlier]));
        assert_eq!(overview(&mut w)["firstRevision"], earlier);

        // The record outlasts the session, without repeating itself.
        let mut again = Bench::load(&written.to_string()).unwrap();
        assert_eq!(
            overview(&mut again)["savedRevision"],
            serde_json::Value::Null
        );
        assert_eq!(overview(&mut again)["firstRevision"], earlier);
        again.act(r#"{"kind":"run","generations":1}"#).unwrap();
        let later = parsed(&again.save().unwrap());
        assert_eq!(later["earlierRevisions"], serde_json::json!([earlier]));

        // A second crossing joins the first, oldest first.
        let mut twice = written.clone();
        twice["revision"] = earlier.into();
        twice["earlierRevisions"] = serde_json::json!([earlier - 1]);
        let mut w = Bench::load(&twice.to_string()).unwrap();
        w.act(r#"{"kind":"run","generations":1}"#).unwrap();
        let chained = parsed(&w.save().unwrap());
        assert_eq!(
            chained["earlierRevisions"],
            serde_json::json!([earlier - 1, earlier])
        );
        assert_eq!(overview(&mut w)["firstRevision"], earlier - 1);
    }

    #[test]
    fn flat_geography_recipes_are_rejected_without_reinterpreting_region_actions() {
        let mut bench = Bench::with_geography(5, "small", "spherical-v1").unwrap();
        let home = bench.chronicle.latest().map.landmasses[0].anchor;
        bench.act(&found_at("Hill", "familiar", home)).unwrap();
        bench.set_title("Kept original");
        let saved = bench.save().unwrap();
        let mut original: serde_json::Value = serde_json::from_str(&saved).unwrap();
        original.as_object_mut().unwrap().remove("geography");
        // This ID is valid on the new mesh, but did not identify this land on
        // the flat one. Successful action replay would still be misleading.
        for revision in [0, SPHERICAL_GEOGRAPHY_REVISION - 1] {
            original["revision"] = revision.into();
            assert!(Bench::load(&original.to_string()).is_err());
        }
        let current = Bench::load(&saved).unwrap();
        assert_eq!(current.chronicle.recipe(), bench.chronicle.recipe());
        assert_eq!(current.title(), bench.title());
        assert_eq!(current.map().unwrap(), bench.map().unwrap());
        // Later spherical revisions keep the ordinary mismatch warning rather
        // than incorrectly taking the pre-spherical recovery path.
        original["revision"] = (ENGINE_REVISION - 1).into();
        let mut different_revision = Bench::load(&original.to_string()).unwrap();
        let overview: serde_json::Value =
            serde_json::from_str(&different_revision.overview(0).unwrap()).unwrap();
        assert_eq!(overview["savedRevision"], ENGINE_REVISION - 1);
        assert_eq!(different_revision.map().unwrap(), current.map().unwrap());
        // A save from a newer engine is refused: this one might drop what
        // it does not know and then save over it.
        original["revision"] = (ENGINE_REVISION + 1).into();
        let refused = Bench::load(&original.to_string()).err().unwrap();
        assert!(refused.contains("saved by a newer Umran"), "{refused}");
        assert!(refused.contains("Update Umran"), "{refused}");
        // So is one holding an action this engine has never heard of.
        original["tellings"][0]["actions"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"kind": "not-yet-invented"}));
        assert_eq!(Bench::load(&original.to_string()).err().unwrap(), refused);
        original["revision"] = ENGINE_REVISION.into();
        let unreadable = Bench::load(&original.to_string()).err().unwrap();
        assert!(
            unreadable.starts_with("Not an Umran save: "),
            "{unreadable}"
        );
    }
    #[test]
    fn specimens_show_pure_stress_movement_and_consonant_length() {
        use umran_sim::StressRule;
        let mut profile = umran_sim::SoundProfile::base();
        profile.stress = Some(StressRule::Final);
        let mut variety = Variety::found(
            &umran_sim::ConceptTable::default(),
            7,
            &profile,
            Livelihood::Farming,
            Default::default(),
        );
        let word = variety
            .lexicon
            .slot(by_id("water").unwrap())
            .dominant()
            .unwrap();
        variety.lexicon.lexemes[word.0 as usize].form = Form::from_ipa("katːata").unwrap();
        variety.profile.stress = Some(StressRule::Initial);
        variety.stress_history.push((8, StressRule::Final));
        let rows = specimen(&variety, 8);
        let water = rows.iter().find(|w| w.concept == "water").unwrap();
        assert_eq!(water.spelled, "kattata");
        assert_eq!(water.ipa, "ˈkatːata");
        assert!(water.was.is_none());
        assert_eq!(water.was_ipa.as_deref(), Some("katːaˈta"));
        assert_eq!(water.stress, Some(0));
        let earlier = specimen(&variety, 7);
        let water = earlier.iter().find(|w| w.concept == "water").unwrap();
        assert_eq!(water.ipa, "katːaˈta");
        assert!(water.was_ipa.is_none());
    }

    #[test]
    fn tonal_names_specimens_and_word_renderings_use_diacritics_not_ipa_letters() {
        let mut profile = umran_sim::SoundProfile::base();
        profile.spelling.long_vowels = umran_sim::profile::LongVowel::Macron;
        let mut world = World::solo(8, &profile, umran_sim::Params::static_society());
        let water = by_id("water").unwrap();
        let word = world.varieties[0].lexicon.slot(water).dominant().unwrap();
        for (tone, spelled) in umran_sim::tone::Tone::ALL
            .into_iter()
            .zip(["ká", "kà", "kǎ", "kâ", "kả", "kạ"])
        {
            let ipa = format!("ka{}", tone.ipa());
            let variety = &mut world.varieties[0];
            variety.lexicon.get_mut(word).form = Form::from_ipa(&ipa).unwrap();
            variety.name.form = Form::from_ipa(&ipa).unwrap();
            let name = NameView::new(variety, &variety.name);
            assert_eq!(name.name, umran_sim::names::title(spelled));
            assert_eq!(name.ipa, ipa);
            let rows = specimen(variety, 0);
            let sample = rows.iter().find(|w| w.concept == "water").unwrap();
            assert_eq!(sample.spelled, spelled);
            assert_eq!(sample.ipa, ipa);
            assert_eq!(
                written_and_said(variety, variety.lexicon.get(word)),
                (spelled.to_string(), None),
            );
            let rendered = rendering(&world, 0, water).unwrap();
            assert_eq!(rendered.spelled, spelled);
            assert_eq!(rendered.ipa, ipa);
        }
    }

    #[test]
    fn grammatical_spelling_preserves_attestation_and_retired_particle_forms() {
        use umran_sim::grammar::{MarkerKind, Paradigm, Realization, Side};
        use umran_sim::lexicon::Entry;

        let form = |ipa: &str| Form::from_ipa(ipa).unwrap();
        let created = |generation| GrammarEntry {
            generation,
            event: GrammarEvent::Created,
        };
        let change = |generation, before: &str| GrammarEntry {
            generation,
            event: GrammarEvent::SoundLaw {
                law: std::borrow::Cow::Borrowed("fixture-law"),
                before: form(before),
            },
        };
        let mut bench = Bench::new(5, "medium").unwrap();
        bench.act(&found("Hill", "familiar")).unwrap();
        bench.act(&found("Lowland", "familiar")).unwrap();
        let mut world = bench.world(0).clone();
        world.generation = 10;
        world.varieties[1].profile.stress = Some(StressRule::Final);
        world.varieties[1].stress_history = vec![(8, StressRule::Initial)];
        let v = &mut world.varieties[0];
        v.written = Some(1);
        v.profile.stress = Some(StressRule::Initial);
        v.stress_history = vec![(8, StressRule::Final)];
        for word in &mut v.lexicon.lexemes {
            word.paradigms.clear();
        }
        v.grammar.markers = vec![
            GrammarMarker {
                id: 0,
                category: Category::Plural,
                kind: MarkerKind::Bound,
                scope: umran_sim::grammar::MarkerScope::All,
                side: Side::Suffix,
                form: form("i"),
                template: None,
                born: 0,
                origin: MarkerOrigin::Founding,
                productive: true,
                majority_generations: 0,
                retired: None,
                history: vec![created(0)],
            },
            GrammarMarker {
                id: 1,
                category: Category::Plural,
                kind: MarkerKind::Particle,
                scope: umran_sim::grammar::MarkerScope::All,
                side: Side::Suffix,
                form: form("meme"),
                template: None,
                born: 0,
                origin: MarkerOrigin::Imported {
                    from: 1,
                    marker: 9,
                    source: form("mimi"),
                },
                productive: false,
                majority_generations: 0,
                retired: None,
                history: vec![
                    GrammarEntry {
                        generation: 0,
                        event: GrammarEvent::Imported {
                            from: 1,
                            source: form("mimi"),
                        },
                    },
                    change(8, "mimi"),
                    change(9, "mimi"),
                ],
            },
        ];
        let stone = by_id("stone").unwrap();
        let id = v.lexicon.word_for(stone).unwrap().id;
        v.grammar.markers[0].origin = MarkerOrigin::Grammaticalized {
            source: id,
            concept: stone,
            source_form: form("kaka"),
        };
        let word = v.lexicon.get_mut(id);
        word.born = 0;
        word.form = form("tete");
        word.log = vec![
            Entry {
                generation: 6,
                event: Event::SoundLaw {
                    law: std::borrow::Cow::Borrowed("fixture-law"),
                    before: form("kaka"),
                },
            },
            Entry {
                generation: 9,
                event: Event::SoundLaw {
                    law: std::borrow::Cow::Borrowed("fixture-law"),
                    before: form("tata"),
                },
            },
        ];
        word.paradigms = vec![Paradigm {
            category: Category::Plural,
            realizations: vec![
                Realization {
                    marker: 0,
                    form: Some(form("tet")),
                    edge: 3,
                    share: 0.4,
                    born: 0,
                    retired: None,
                    history: vec![created(0), change(6, "kati")],
                },
                Realization {
                    marker: 1,
                    form: None,
                    edge: 0,
                    share: 0.3,
                    born: 0,
                    retired: None,
                    history: vec![GrammarEntry {
                        generation: 0,
                        event: GrammarEvent::Imported {
                            from: 1,
                            source: form("mimi"),
                        },
                    }],
                },
                Realization {
                    marker: 0,
                    form: Some(form("tei")),
                    edge: 2,
                    share: 0.3,
                    born: 7,
                    retired: None,
                    history: vec![created(7), change(9, "tai")],
                },
                Realization {
                    marker: 1,
                    form: None,
                    edge: 0,
                    share: 0.0,
                    born: 0,
                    retired: Some(7),
                    history: vec![
                        created(0),
                        GrammarEntry {
                            generation: 7,
                            event: GrammarEvent::Retired,
                        },
                    ],
                },
            ],
        }];
        let word = world.varieties[0].lexicon.get(id);
        let views = paradigm_views(&world, 0, word);
        let rows = &views[0].realizations;
        // An attached form keeps its own sound history, not base + today's marker.
        assert_eq!(rows[0].form, "tet");
        assert_eq!(rows[0].spelled, "kati");
        assert_eq!(rows[0].ipa, "tet");
        // A separate marker's shared history and the base's history both matter.
        assert_eq!(rows[1].form, "tete meme");
        assert_eq!(rows[1].spelled, "kaka mimi");
        assert_eq!(rows[1].ipa, "ˈtete ˈmeme");
        // A form first used after writing freezes at its own birth, not generation 1.
        assert_eq!(rows[2].form, "tei");
        assert_eq!(rows[2].spelled, "tai");
        // A retired particle pair stops changing even while the shared marker lives.
        assert_eq!(rows[3].form, "tata mimi");
        assert_eq!(rows[3].spelled, "kaka mimi");
        assert_eq!(rows[3].ipa, "taˈta miˈmi");
        assert!(rows[1].history[0].text.contains("/ˈmimi/"));
        assert!(rows[1].marker_history[1].text.contains("/miˈmi/"));
        assert!(rows[1].marker_history[1].text.contains("/ˈmimi/"));
        assert!(rows[1].marker_history[2].text.contains("/ˈmeme/"));
        let grammar = serde_json::to_value(grammar_view(&world, 0)).unwrap();
        assert_eq!(
            grammar["markers"][0]["origin"]["sourceForm"]["ipa"],
            "kaˈka"
        );
        assert_eq!(grammar["markers"][1]["origin"]["source"]["ipa"], "ˈmimi");
        // Later respelling cannot update a retired particle's host or marker.
        world.varieties[0].written = Some(10);
        let word = world.varieties[0].lexicon.get(id);
        let views = paradigm_views(&world, 0, word);
        assert_eq!(views[0].realizations[3].spelled, "tata mimi");
    }

    #[test]
    fn grammar_histories_preserve_each_stress_transition_within_one_generation() {
        use umran_sim::grammar::{MarkerKind, Paradigm, Realization, Side};

        let form = |ipa: &str| Form::from_ipa(ipa).unwrap();
        let created = || GrammarEntry {
            generation: 0,
            event: GrammarEvent::Created,
        };
        let mut bench = Bench::new(5, "medium").unwrap();
        bench.act(&found("Hill", "familiar")).unwrap();
        let mut world = bench.world(0).clone();
        world.generation = 5;
        let v = &mut world.varieties[0];
        v.profile.stress = Some(StressRule::Final);
        v.stress_history.clear();
        v.laws.clear();
        for word in &mut v.lexicon.lexemes {
            word.paradigms.clear();
        }
        v.grammar.markers = vec![
            GrammarMarker {
                id: 0,
                category: Category::Plural,
                kind: MarkerKind::Bound,
                scope: umran_sim::grammar::MarkerScope::All,
                side: Side::Suffix,
                form: form("ta"),
                template: None,
                born: 0,
                origin: MarkerOrigin::Founding,
                productive: true,
                majority_generations: 0,
                retired: None,
                history: vec![created()],
            },
            GrammarMarker {
                id: 1,
                category: Category::Plural,
                kind: MarkerKind::Particle,
                scope: umran_sim::grammar::MarkerScope::All,
                side: Side::Suffix,
                form: form("mamimi"),
                template: None,
                born: 0,
                origin: MarkerOrigin::Founding,
                productive: false,
                majority_generations: 0,
                retired: None,
                history: vec![created()],
            },
        ];
        let id = v.lexicon.word_for(by_id("person").unwrap()).unwrap().id;
        let word = v.lexicon.get_mut(id);
        word.form = form("kata");
        word.paradigms = vec![Paradigm {
            category: Category::Plural,
            realizations: vec![Realization {
                marker: 0,
                form: Some(form("katata")),
                edge: 4,
                share: 1.0,
                born: 0,
                retired: None,
                history: vec![created()],
            }],
        }];
        let laws = catalog();
        for (law_id, syllables) in [("initial-stress", (2, 0)), ("penult-stress", (0, 1))] {
            let law = laws.iter().find(|law| law.id == law_id).unwrap();
            let prior = v.stress();
            let before = v.lexicon.get(id).paradigms[0].realizations[0]
                .form
                .as_ref()
                .unwrap();
            let after = law.apply(before, v.minimal, prior);
            assert!(law.changes(before, &after, prior));
            assert_eq!(
                (
                    before.stressed_syllable(prior).unwrap(),
                    after.stressed_syllable(law.stress.unwrap()).unwrap(),
                ),
                syllables,
            );
            v.grammar
                .apply_law(&mut v.lexicon, law, v.minimal, prior, 5);
            v.laws.push((5, law.id.clone()));
            v.stress_history.push((5, prior));
            v.profile.stress = law.stress;
        }
        let word = world.varieties[0].lexicon.get(id);
        let paradigms = serde_json::to_value(paradigm_views(&world, 0, word)).unwrap();
        let history = &paradigms[0]["realizations"][0]["history"];
        assert!(
            history[1]["text"]
                .as_str()
                .unwrap()
                .ends_with("/kataˈta/ → /ˈkatata/")
        );
        assert!(
            history[2]["text"]
                .as_str()
                .unwrap()
                .ends_with("/ˈkatata/ → /kaˈtata/")
        );
        let grammar = serde_json::to_value(grammar_view(&world, 0)).unwrap();
        let history = &grammar["markers"][1]["history"];
        assert!(
            history[1]["text"]
                .as_str()
                .unwrap()
                .ends_with("/mamiˈmi/ → /ˈmamimi/")
        );
        assert!(
            history[2]["text"]
                .as_str()
                .unwrap()
                .ends_with("/ˈmamimi/ → /maˈmimi/")
        );
    }

    #[test]
    fn grammar_annals_keep_daughter_events_at_fork_without_retelling_inherited_events() {
        use umran_sim::grammar::{GrammarNotice, NoticeKind};

        let mut bench = Bench::new(5, "medium").unwrap();
        bench.act(&found("Hill", "familiar")).unwrap();
        let mut world = bench.world(0).clone();
        world.generation = 5;
        world.varieties[0].grammar.events = vec![GrammarNotice {
            generation: 5,
            category: Category::Plural,
            event: NoticeKind::ContrastLoss,
        }];
        let mut daughter = world.varieties[0].fork(0, 5);
        daughter.grammar.events.push(GrammarNotice {
            generation: 5,
            category: Category::Past,
            event: NoticeKind::ContrastLoss,
        });
        world.varieties.push(daughter);
        let entries = annals(&world);
        let grammar: Vec<_> = entries
            .iter()
            .filter_map(|entry| {
                entry.grammar.as_ref().map(|grammar| {
                    let data = serde_json::to_value(grammar).unwrap();
                    (
                        entry.variety.unwrap(),
                        data["category"].as_str().unwrap().to_string(),
                        data["event"].as_str().unwrap().to_string(),
                    )
                })
            })
            .collect();
        assert_eq!(
            grammar,
            vec![
                (0, "plural".to_string(), "contrast-loss".to_string()),
                (1, "past".to_string(), "contrast-loss".to_string()),
            ]
        );
    }
    #[test]
    fn possession_marks_the_possessor_with_bound_or_separate_genitive() {
        use umran_sim::grammar::{GrammarDesign, GrammarPrior};
        for choice in [
            GrammarChoice::Suffix,
            GrammarChoice::Prefix,
            GrammarChoice::Particle,
            GrammarChoice::None,
        ] {
            for order in [PossessorOrder::Before, PossessorOrder::After] {
                let mut profile = umran_sim::SoundProfile::base();
                profile.grammar = GrammarPrior::fixed(GrammarDesign {
                    genitive: Some(choice),
                    possessor: Some(order),
                    ..GrammarDesign::default()
                });
                let world = World::solo(11, &profile, umran_sim::Params::static_society());
                let variety = &world.varieties[0];
                let sample = grammar_sample(variety, 0).unwrap().possession;
                let child = variety
                    .lexicon
                    .word_for(umran_sim::concepts::by_id("child").unwrap())
                    .unwrap();
                let fish = variety
                    .lexicon
                    .word_for(umran_sim::concepts::by_id("fish").unwrap())
                    .unwrap();
                let realization = &child
                    .paradigms
                    .iter()
                    .find(|p| p.category == Category::Genitive)
                    .unwrap()
                    .realizations[0];
                let forms = variety.grammar.surface(&child.form, realization);
                let mut expected: Vec<_> = forms.iter().collect();
                if order == PossessorOrder::Before {
                    expected.push(&fish.form);
                } else {
                    expected.insert(0, &fish.form);
                }
                assert_eq!(
                    sample.ipa,
                    expected
                        .iter()
                        .map(|f| f.ipa_stressed(variety.stress()))
                        .collect::<Vec<_>>()
                        .join(" ")
                );
                assert_eq!(
                    sample.gloss.iter().filter(|g| g.contains("GEN")).count(),
                    usize::from(choice != GrammarChoice::None)
                );
                assert_eq!(
                    sample.gloss.iter().filter(|g| g.as_str() == "fish").count(),
                    1
                );
            }
        }
    }

    pub(super) fn grammar_world(object: GrammarChoice, order: WordOrder) -> World {
        use umran_sim::grammar::{GrammarDesign, GrammarPrior};
        let mut profile = umran_sim::SoundProfile::by_id("germanic").unwrap();
        profile.grammar = GrammarPrior::fixed(GrammarDesign {
            plural: GrammarChoice::None,
            past: GrammarChoice::Suffix,
            object: Some(object),
            genitive: Some(GrammarChoice::None),
            order: Some(order),
            possessor: Some(PossessorOrder::Before),
            future: Some(GrammarChoice::Suffix),
            progressive: Some(GrammarChoice::None),
            classes: Some(umran_sim::gender::ClassChoice::None),
            alignment: Some(umran_sim::Alignment::Accusative),
            ..GrammarDesign::default()
        });
        World::solo(7, &profile, umran_sim::Params::static_society())
    }

    #[test]
    fn grammar_sample_orders_subject_object_and_complete_past_form() {
        for (order, gloss) in [
            (WordOrder::SOV, ["1SG", "2SG.OBJ", "see-PAST"]),
            (WordOrder::SVO, ["1SG", "see-PAST", "2SG.OBJ"]),
            (WordOrder::VSO, ["see-PAST", "1SG", "2SG.OBJ"]),
        ] {
            let world = grammar_world(GrammarChoice::Suffix, order);
            let variety = &world.varieties[0];
            let view = grammar_view(&world, 0);
            assert_eq!(view.marking, "case");
            let sample = view.sample.unwrap();
            assert_eq!(sample.sentence.translation, "I saw you.");
            assert_eq!(sample.possession.translation, "The child’s fish.");
            assert_eq!(sample.future.translation, "The children will see the dog.");
            assert_eq!(sample.sentence.gloss, gloss);
            let expected: Vec<_> = gloss
                .iter()
                .map(|gloss| {
                    let concept = match *gloss {
                        "1SG" => "1sg",
                        "2SG.OBJ" => "2sg",
                        _ => "see",
                    };
                    let word = variety
                        .lexicon
                        .word_for(umran_sim::concepts::by_id(concept).unwrap())
                        .unwrap();
                    if concept == "1sg" {
                        word.form.clone()
                    } else {
                        let category = if concept == "see" {
                            Category::Past
                        } else {
                            Category::Object
                        };
                        word.paradigms
                            .iter()
                            .find(|p| p.category == category)
                            .unwrap()
                            .realizations[0]
                            .form
                            .clone()
                            .unwrap()
                    }
                })
                .collect();
            assert_eq!(sample.sentence.text, spell_surface(variety, &expected));
            assert_eq!(
                sample.sentence.ipa,
                ipa_surface(&expected, variety.stress())
            );
            assert_eq!(sample.possession.gloss, ["child", "fish"]);
        }
    }

    #[test]
    fn grammar_sample_keeps_particles_on_their_recorded_side_and_omits_absent_words() {
        let mut world = grammar_world(GrammarChoice::Particle, WordOrder::VSO);
        for side in [Side::Prefix, Side::Suffix] {
            let variety = &mut world.varieties[0];
            let object = variety
                .grammar
                .markers
                .iter_mut()
                .find(|m| m.category == Category::Object)
                .unwrap();
            object.side = side;
            let particle = object.form.clone();
            variety.grammar.possessor = PossessorOrder::After;
            let sample = grammar_view(&world, 0).sample.unwrap();
            let expected = match side {
                Side::Prefix => ["see-PAST", "1SG", "OBJ", "2SG"],
                Side::Suffix => ["see-PAST", "1SG", "2SG", "OBJ"],
            };
            assert_eq!(sample.sentence.gloss, expected);
            let position = expected.iter().position(|gloss| *gloss == "OBJ").unwrap();
            assert_eq!(
                sample.sentence.text.split_whitespace().nth(position),
                Some(world.varieties[0].spell(&particle).as_str()),
            );
            assert_eq!(sample.possession.gloss, ["fish", "child"]);
        }
        world.varieties[0]
            .lexicon
            .slot_mut(umran_sim::concepts::by_id("fish").unwrap())
            .variants
            .clear();
        let view = serde_json::to_value(grammar_view(&world, 0)).unwrap();
        assert!(view.get("sample").is_none());
    }

    #[test]
    fn grammar_object_apocope_loses_case_without_changing_inherited_order() {
        let mut world = grammar_world(GrammarChoice::Suffix, WordOrder::SOV);
        let variety = &mut world.varieties[0];
        variety.minimal = umran_sim::MinimalWord::Syllable;
        variety
            .grammar
            .markers
            .iter_mut()
            .find(|m| m.category == Category::Object)
            .unwrap()
            .form = Form::from_ipa("a").unwrap();
        for word in &mut variety.lexicon.lexemes {
            if word
                .paradigms
                .iter()
                .any(|p| p.category == Category::Object)
            {
                word.form = Form::from_ipa("kat").unwrap();
                word.paradigms.retain(|p| p.category != Category::Object);
            }
        }
        let stress = variety.stress();
        variety
            .grammar
            .sync(&mut variety.lexicon, &variety.morphology, stress, 0);
        assert_eq!(grammar_view(&world, 0).marking, "case");
        let variety = &mut world.varieties[0];
        let law = catalog()
            .into_iter()
            .find(|law| law.id == "apocope")
            .unwrap();
        variety
            .grammar
            .apply_law(&mut variety.lexicon, &law, variety.minimal, stress, 1);
        world.generation = 1;
        let view = grammar_view(&world, 0);
        assert_eq!(view.marking, "order");
        assert_eq!(view.order, WordOrder::SOV);
        assert_eq!(view.possessor, PossessorOrder::Before);
        let entries = annals(&world);
        let loss = entries
            .iter()
            .find(|entry| {
                entry.grammar.as_ref().is_some_and(|event| {
                    let event = serde_json::to_value(event).unwrap();
                    event["category"] == "object" && event["event"] == "contrast-loss"
                })
            })
            .expect("object contrast loss reaches the chronicle");
        println!("Object-loss annal: {}", loss.text);
        // The worn mark is no longer audible, so the sample shows a bare dog.
        let sample = view.sample.expect("sample survives the loss");
        assert!(
            !sample.sentence.gloss.iter().any(|g| g == "2SG.OBJ"),
            "an eroded bound mark must not be glossed: {:?}",
            sample.sentence.gloss
        );
    }

    #[test]
    fn grammar_sample_without_object_marking_uses_the_bare_object() {
        let world = grammar_world(GrammarChoice::None, WordOrder::SOV);
        let view = grammar_view(&world, 0);
        assert_eq!(view.marking, "order");
        assert_eq!(
            view.sample.unwrap().sentence.gloss,
            ["1SG", "2SG", "see-PAST"]
        );
    }
    #[test]
    fn pronoun_case_view_and_samples_use_real_object_forms_without_determiners() {
        for choice in [
            GrammarChoice::Suffix,
            GrammarChoice::Prefix,
            GrammarChoice::Particle,
            GrammarChoice::None,
        ] {
            for order in [WordOrder::SOV, WordOrder::SVO, WordOrder::VSO] {
                let world = grammar_world(choice, order);
                let v = &world.varieties[0];
                let sample = grammar_sample(v, 0).unwrap().pronoun.unwrap();
                assert_eq!(sample.first.translation, "I saw you.");
                assert_eq!(sample.second.translation, "You saw me.");
                assert!(sample.first.gloss.iter().all(|g| !g.starts_with("DEM")));
                for (sentence, subject, object) in [
                    (&sample.first, "1SG", "2SG"),
                    (&sample.second, "2SG", "1SG"),
                ] {
                    assert!(sentence.gloss.iter().any(|g| g == subject));
                    match choice {
                        GrammarChoice::Suffix | GrammarChoice::Prefix => {
                            assert!(sentence.gloss.contains(&format!("{object}.OBJ")))
                        }
                        GrammarChoice::Particle => assert!(
                            sentence.gloss.contains(&"OBJ".to_owned())
                                && sentence.gloss.contains(&object.to_owned())
                        ),
                        GrammarChoice::None => assert!(
                            sentence.gloss.contains(&object.to_owned())
                                && !sentence.gloss.iter().any(|g| g.contains("OBJ"))
                        ),
                    }
                    let subject_at = sentence.gloss.iter().position(|g| g == subject).unwrap();
                    let object_at = sentence
                        .gloss
                        .iter()
                        .position(|g| g.starts_with(object))
                        .unwrap();
                    let verb_at = sentence
                        .gloss
                        .iter()
                        .position(|g| g.starts_with("see"))
                        .unwrap();
                    assert!(match order {
                        WordOrder::SOV => subject_at < object_at && object_at < verb_at,
                        WordOrder::SVO => subject_at < verb_at && verb_at < object_at,
                        WordOrder::VSO => verb_at < subject_at && subject_at < object_at,
                    });
                }
                for cell in pronoun_view(v) {
                    assert_eq!(cell.object.is_some(), choice != GrammarChoice::None);
                    if let Some(object) = cell.object {
                        assert_eq!(object.since, 0);
                    }
                }
                let value = serde_json::to_value(grammar_view(&world, 0)).unwrap();
                assert_eq!(
                    value["pronounCase"],
                    if choice == GrammarChoice::None {
                        "none"
                    } else {
                        "like-nouns"
                    }
                );
            }
        }
        let mut world = grammar_world(GrammarChoice::Suffix, WordOrder::SVO);
        let v = &mut world.varieties[0];
        let concept = umran_sim::concepts::by_id("2sg").unwrap();
        v.lexicon.slot_mut(concept).variants.clear();
        assert!(grammar_sample(v, 0).is_none());
        assert!(phrasebook::render_id(v, 0, "see-future").is_some());
    }

    #[test]
    fn pronoun_case_notices_reach_annals_with_exact_event_ids() {
        use umran_sim::grammar::{GrammarNotice, NoticeKind};
        let mut world = grammar_world(GrammarChoice::Particle, WordOrder::SVO);
        world.varieties[0].grammar.events.extend([
            GrammarNotice {
                generation: 0,
                category: Category::Object,
                event: NoticeKind::PronounFusion {
                    particle: 2,
                    marker: 2,
                },
            },
            GrammarNotice {
                generation: 0,
                category: Category::Object,
                event: NoticeKind::PronounRelic {
                    cells: vec!["1sg", "2sg"],
                },
            },
        ]);
        let events: Vec<_> = annals(&world)
            .iter()
            .filter_map(|a| a.grammar.as_ref().map(|g| serde_json::to_value(g).unwrap()))
            .collect();
        for id in ["pronoun-fusion", "pronoun-relic"] {
            assert!(
                events
                    .iter()
                    .any(|e| e["category"] == "object" && e["event"] == id)
            );
        }
    }

    #[test]
    fn agreement_samples_show_clitics_affixes_and_pro_drop_and_reach_annals() {
        use umran_sim::Params;
        let forced = Params {
            agreement_rate: 1.0,
            agreement_fusion_rate: 1.0,
            pro_drop_rate: 1.0,
            ..Params::static_society()
        };
        for (order, side, clitic, affix, dropped, sentence, sentence_clitic) in [
            (
                WordOrder::SVO,
                "prefix",
                ["1SG=see-PAST", "2SG.OBJ"],
                ["1SG", "1SG-see-PAST", "2SG.OBJ"],
                ["1SG-see-PAST", "2SG.OBJ"],
                ["child", "3PL-see-FUT", "dog-OBJ"],
                ["child", "see-FUT", "dog-OBJ"],
            ),
            (
                WordOrder::VSO,
                "suffix",
                ["see-PAST=1SG", "2SG.OBJ"],
                ["see-PAST-1SG", "1SG", "2SG.OBJ"],
                ["see-PAST-1SG", "2SG.OBJ"],
                ["see-FUT-3PL", "child", "dog-OBJ"],
                ["see-FUT", "child", "dog-OBJ"],
            ),
        ] {
            let mut world = grammar_world(GrammarChoice::Suffix, order);
            let v = &mut world.varieties[0];
            for (cell, ipa) in [
                ("1sg", "kami"),
                ("1pl", "miko"),
                ("1pl-inclusive", "miko"),
                ("1pl-exclusive", "nata"),
                ("2sg", "tunu"),
                ("2pl", "sata"),
                ("3sg", "pano"),
                ("3pl", "lupi"),
            ] {
                let Some(word) = v
                    .lexicon
                    .word_for(umran_sim::concepts::by_id(cell).unwrap())
                else {
                    continue;
                };
                let id = word.id;
                v.lexicon.get_mut(id).form = Form::from_ipa(ipa).unwrap();
            }
            let stress = v.stress();
            let evolve = |v: &mut Variety, generation: u32| {
                v.grammar.evolve(
                    7,
                    0,
                    generation,
                    &mut v.lexicon,
                    &v.morphology,
                    stress,
                    &forced,
                );
            };
            evolve(v, 1);
            world.generation = 1;
            let view = grammar_view(&world, 0);
            let value = serde_json::to_value(&view).unwrap();
            assert_eq!(value["agreement"]["stage"], "clitic");
            assert_eq!(value["agreement"]["proDrop"], false);
            assert_eq!(value["agreement"]["side"], side);
            assert_eq!(value["agreement"]["since"], 1);
            assert_eq!(value["agreement"]["history"][0]["kind"], "clitics");
            let cells = value["agreement"]["cells"].as_array().unwrap();
            assert_eq!(cells.len(), 6);
            let first = cells.iter().find(|c| c["cell"] == "1sg").unwrap();
            assert_eq!(
                (first["person"].as_u64(), first["number"].as_str()),
                (Some(1), Some("sg"))
            );
            assert_eq!(first["source"]["ipa"], "ˈkami");
            assert_eq!(first["distinct"], true);
            assert!(!first["spelled"].as_str().unwrap().is_empty());
            let sample = view.sample.unwrap();
            let pronoun = sample.pronoun.unwrap();
            assert_eq!(pronoun.first.gloss, clitic);
            assert_eq!(pronoun.first.translation, "I saw you.");
            assert_eq!(pronoun.first.text.split(' ').count(), 2);
            assert_eq!(pronoun.first.ipa.matches('=').count(), 1);
            assert_eq!(sample.future.gloss, sentence_clitic);
            assert!(
                sample
                    .future
                    .gloss
                    .iter()
                    .all(|g| !g.contains("3SG") && !g.contains('='))
            );
            let v = &mut world.varieties[0];
            evolve(v, 9);
            world.generation = 9;
            let view = grammar_view(&world, 0);
            assert_eq!(view.agreement.stage, AgreementStage::Affix);
            let sample = view.sample.unwrap();
            let pronoun = sample.pronoun.unwrap();
            assert_eq!(pronoun.first.gloss, affix);
            assert!(!pronoun.first.text.contains('='));
            assert_eq!(pronoun.first.text.split(' ').count(), 3);
            assert_eq!(sample.future.gloss, sentence);
            let v = &mut world.varieties[0];
            evolve(v, 10);
            world.generation = 10;
            let view = grammar_view(&world, 0);
            assert!(view.agreement.pro_drop);
            let sample = view.sample.unwrap();
            let pronoun = sample.pronoun.unwrap();
            assert_eq!(pronoun.first.gloss, dropped);
            assert_eq!(pronoun.first.translation, "I saw you.");
            assert_eq!(pronoun.first.text.split(' ').count(), 2);
            assert_eq!(pronoun.second.gloss.len(), 2);
            assert!(
                pronoun.second.gloss[0].contains("2SG") || pronoun.second.gloss[1].contains("2SG")
            );
            assert_eq!(sample.future.gloss, sentence);
            let events: Vec<_> = annals(&world)
                .iter()
                .filter(|a| a.variety == Some(0))
                .filter_map(|a| {
                    a.grammar
                        .as_ref()
                        .map(|g| (a.generation, a.kind, serde_json::to_value(g).unwrap()))
                })
                .filter(|(_, _, g)| g["category"] == "agreement")
                .collect();
            let kinds: Vec<_> = events
                .iter()
                .map(|(_, _, g)| g["kind"].as_str().unwrap().to_owned())
                .collect();
            assert_eq!(kinds, ["clitics", "affixes", "pro-drop"]);
            for (generation, kind, event) in &events {
                assert_eq!(*kind, "grammar");
                assert_eq!(event["event"], "agreement");
                assert_eq!(event["cells"].as_array().unwrap().len(), 6);
                assert!(
                    event["cells"][0]["ipa"]
                        .as_str()
                        .is_some_and(|s| !s.is_empty())
                );
                assert!([1, 9, 10].contains(generation));
            }
        }
    }
}

#[cfg(test)]
mod polite_address_tests {
    use super::*;
    use umran_sim::{Params, SoundProfile};

    #[test]
    fn facade_lists_familiar_and_respectful_singular_separately() {
        let mut world = World::solo(8, &SoundProfile::base(), Params::static_society());
        world.raise_state(0, None, umran_sim::Rise::Proclaimed);
        world.params.pronoun_rate = 1.0;
        world.run(8);
        let view = pronoun_view(&world.varieties[0]);
        let familiar = view.iter().find(|p| p.cell == "2sg").unwrap();
        let polite = view.iter().find(|p| p.cell == "2sg-polite").unwrap();
        assert_eq!(
            (familiar.person, familiar.number, familiar.polite),
            (2, "sg", false)
        );
        assert_eq!(
            (polite.person, polite.number, polite.polite),
            (2, "sg", true)
        );
        assert_eq!(polite.since, 8);
    }
}

#[cfg(test)]
#[path = "agreement/tests.rs"]
mod agreement_tests;
