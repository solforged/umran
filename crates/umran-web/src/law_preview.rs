//! Read-only law inspection through the real engine application path.
use crate::{Bench, ReadView, Workbench, entity_id, fail, to_json};
use serde::{Deserialize, Serialize};
use umran_sim::notation::{self, AuthoredLaw};
use umran_sim::{Form, HistoryPoint, Law, StressRule, World};
use wasm_bindgen::prelude::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Request {
    #[serde(flatten)]
    choice: Choice,
    #[serde(default)]
    scratch: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Choice {
    Catalog(String),
    Authored(AuthoredLaw),
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Preview {
    title: String,
    rules: Vec<Rule>,
    words: Vec<Word>,
    names: Vec<Name>,
    scratch: Vec<ScratchWord>,
    unchanged_words: usize,
    unchanged_names: usize,
    stress: Option<Stress>,
}
#[derive(Serialize)]
struct Rule {
    source: String,
    changed: usize,
    unrealisable: usize,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Word {
    concept: String,
    gloss: String,
    before: String,
    after: String,
    spelled_before: String,
    spelled_after: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    steps: Vec<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ScratchWord {
    input: String,
    after: Option<String>,
    spelled: Option<String>,
    steps: Vec<String>,
    error: Option<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Name {
    kind: &'static str,
    subject: Option<usize>,
    before: String,
    after: String,
    spelled_before: String,
    spelled_after: String,
    /// What a name for others names, as the chart now spells it.
    of: Option<String>,
}
#[derive(Serialize)]
struct Stress {
    before: StressRule,
    after: StressRule,
}

/// An inventory of IPA sounds (a JSON array) as catalog ids, or none.
fn inventory_ids(inventory: &str) -> Result<Option<Vec<umran_sim::PhonemeId>>, String> {
    let sounds: Option<Vec<String>> = serde_json::from_str(inventory).map_err(|e| e.to_string())?;
    Ok(sounds.map(|sounds| {
        sounds
            .iter()
            .filter_map(|ipa| umran_sim::CATALOG.id_by_ipa(ipa))
            .collect()
    }))
}

impl Bench {
    pub fn check_law(title: &str, source: &str) -> Result<String, String> {
        to_json(&notation::parse(title, source))
    }

    /// Hints for sounds written as a romanization would, against an
    /// inventory of IPA sounds (JSON array) or none.
    pub fn sound_hints(text: &str, inventory: &str, notation: bool) -> Result<String, String> {
        let ids = inventory_ids(inventory)?;
        to_json(&notation::sound_hints(text, ids.as_deref(), notation))
    }

    /// `text` with the hint for `written` taken, against the same inventory.
    /// The engine rewrites the sounds; the page never edits a form itself.
    pub fn write_hint(
        text: &str,
        inventory: &str,
        notation: bool,
        written: &str,
    ) -> Result<String, String> {
        let ids = inventory_ids(inventory)?;
        Ok(notation::write_hint(
            text,
            ids.as_deref(),
            notation,
            written,
        ))
    }

    pub fn law_preview(&self, point: &str, variety: usize, law: &str) -> Result<String, String> {
        let point: HistoryPoint = serde_json::from_str(point).map_err(|e| e.to_string())?;
        let world = self.chronicle.world_at_point(point)?;
        if !world
            .communities
            .iter()
            .any(|c| c.living() && c.variety == variety)
        {
            return Err(format!("language {variety} has no living speakers"));
        }
        let request: Request = serde_json::from_str(law).map_err(|e| e.to_string())?;
        let law = match request.choice {
            Choice::Catalog(id) => world
                .law_catalog()
                .iter()
                .find(|law| law.id == id)
                .filter(|law| law.id != "koine-levelling")
                .cloned()
                .ok_or_else(|| format!("there is no portable sound law {id}"))?,
            Choice::Authored(law) => law.law(world.generation),
        };
        to_json(&preview(&world, variety, &law, &request.scratch))
    }
}

fn rule_steps(
    law: &Law,
    form: &Form,
    minimal: umran_sim::MinimalWord,
    stress: StressRule,
) -> Vec<String> {
    if law.rules.len() <= 1 {
        return Vec::new();
    }
    let mut steps = Vec::new();
    let mut current = form.clone();
    for rule in &law.rules {
        let next = rule.apply(&current, stress);
        if !minimal.blocks(&current, &next) && current != next {
            current = next;
            steps.push(current.ipa_stressed(stress));
        }
    }
    if steps.len() <= 1 {
        steps.clear();
    } else {
        steps.pop();
    }
    steps
}

fn preview(world: &World, variety: usize, law: &Law, scratch_inputs: &[String]) -> Preview {
    let speech = &world.varieties[variety];
    let stress = speech.stress();
    let mut rules: Vec<_> = law
        .rule_sources()
        .into_iter()
        .map(|source| Rule {
            source,
            changed: 0,
            unrealisable: 0,
        })
        .collect();
    let mut count = |form: &Form| {
        let mut current = std::borrow::Cow::Borrowed(form);
        for (i, rule) in law.rules.iter().enumerate() {
            rules[i].unrealisable += rule.unrealisable(&current, stress);
            let next = rule.apply(&current, stress);
            if !speech.minimal.blocks(&current, &next) && *current != next {
                rules[i].changed += 1;
                current = std::borrow::Cow::Owned(next);
            }
        }
        if let Some(next) = law.stress {
            rules[law.rules.len()].changed +=
                usize::from(current.stressed_syllable(stress) != current.stressed_syllable(next));
        }
    };
    for (form, _) in speech.spoken_forms() {
        count(form);
    }
    world.visit_law_names(variety, |_, _, name| count(&name.form));

    // This exact path includes grammar, productive harmony, tone observation,
    // and Name::change. No stochastic selection or generation runs on the copy.
    let mut applied = world.clone();
    applied.apply_law(variety, law);
    let next = &applied.varieties[variety];
    let mut words = Vec::new();
    let mut unchanged_words = 0;
    for slot in &speech.lexicon.slots {
        for variant in &slot.variants {
            let word = speech.lexicon.get(variant.lexeme);
            if word.obsolete.is_some() {
                continue;
            }
            let after = &next.lexicon.get(word.id).form;
            if !law.changes(&word.form, after, stress) {
                unchanged_words += 1;
                continue;
            }
            let concept = &speech.lexicon.concepts[slot.concept];
            words.push(Word {
                concept: concept.id.to_string(),
                gloss: concept.gloss.to_string(),
                before: word.form.ipa_stressed(stress),
                after: after.ipa_stressed(next.stress()),
                spelled_before: speech.spell(&word.form),
                spelled_after: next.spell(after),
                steps: rule_steps(law, &word.form, speech.minimal, stress),
            });
        }
    }
    let mut originals = Vec::new();
    world.visit_law_names(variety, |kind, subject, name| {
        originals.push((kind, subject, name))
    });
    let mut names = Vec::new();
    let mut unchanged_names = 0;
    let mut i = 0;
    applied.visit_law_names(variety, |kind, subject, name| {
        let (old_kind, old_subject, before) = originals[i];
        i += 1;
        debug_assert_eq!((kind, subject), (old_kind, old_subject));
        if law.changes(&before.form, &name.form, stress) {
            names.push(Name {
                kind,
                subject,
                before: before.form.ipa_stressed(stress),
                after: name.form.ipa_stressed(next.stress()),
                spelled_before: speech.spell(&before.form),
                spelled_after: next.spell(&name.form),
                of: subject.and_then(|id| named(world, kind, id)),
            });
        } else {
            unchanged_names += 1;
        }
    });
    names.sort_by_key(|n| (n.kind, n.subject));
    // A length class expands to a rule for vowels and one for consonants;
    // the author wrote one line, so it reads as one.
    rules.dedup_by(|next, kept| {
        next.source == kept.source && {
            kept.changed += next.changed;
            kept.unrealisable += next.unrealisable;
            true
        }
    });
    let next_stress = next.stress();
    let scratch = scratch_inputs
        .iter()
        .map(|raw| {
            let trimmed = raw.trim();
            let Some(form) = Form::from_ipa(trimmed) else {
                return ScratchWord {
                    input: trimmed.into(),
                    after: None,
                    spelled: None,
                    steps: Vec::new(),
                    error: Some("Cannot read as catalog IPA".into()),
                };
            };
            if form.vowel_count() == 0 {
                return ScratchWord {
                    input: trimmed.into(),
                    after: None,
                    spelled: None,
                    steps: Vec::new(),
                    error: Some("Needs at least one vowel".into()),
                };
            }
            let steps = rule_steps(law, &form, speech.minimal, stress);
            let out = law.apply(&form, speech.minimal, stress);
            ScratchWord {
                input: form.ipa_stressed(stress),
                after: Some(out.ipa_stressed(next_stress)),
                spelled: Some(next.spell(&out)),
                steps,
                error: None,
            }
        })
        .collect();
    Preview {
        title: law.label.to_string(),
        rules,
        words,
        names,
        scratch,
        unchanged_words,
        unchanged_names,
        stress: law.stress.map(|after| Stress {
            before: stress,
            after,
        }),
    }
}

/// The chart's present name for what another people's name refers to.
fn named(world: &World, kind: &str, id: usize) -> Option<String> {
    let names = match kind {
        "exonym" => world.places.get(id),
        "river-exonym" => world.river_names.get(id),
        "lake-exonym" => world.lake_names.get(id),
        _ => None,
    }?;
    let name = names.last()?;
    Some(world.varieties[name.variety].spell(&name.name.form))
}

#[wasm_bindgen]
impl Workbench {
    #[wasm_bindgen(js_name = checkLaw)]
    pub fn check_law(title: &str, source: &str) -> Result<String, JsValue> {
        Bench::check_law(title, source).map_err(fail)
    }
    #[wasm_bindgen(js_name = soundHints)]
    pub fn sound_hints(text: &str, inventory: &str, notation: bool) -> Result<String, JsValue> {
        Bench::sound_hints(text, inventory, notation).map_err(fail)
    }
    #[wasm_bindgen(js_name = writeHint)]
    pub fn write_hint(
        text: &str,
        inventory: &str,
        notation: bool,
        written: &str,
    ) -> Result<String, JsValue> {
        Bench::write_hint(text, inventory, notation, written).map_err(fail)
    }
    #[wasm_bindgen(js_name = lawPreview)]
    pub fn law_preview(&self, point: &str, variety: f64, law: &str) -> Result<String, JsValue> {
        self.bench
            .law_preview(point, entity_id(variety).map_err(fail)?, law)
            .map_err(fail)
    }
}
#[wasm_bindgen]
impl ReadView {
    #[wasm_bindgen(js_name = lawPreview)]
    pub fn law_preview(&self, point: &str, variety: f64, law: &str) -> Result<String, JsValue> {
        self.bench
            .borrow()
            .law_preview(point, entity_id(variety).map_err(fail)?, law)
            .map_err(fail)
    }
}

#[cfg(test)]
mod tests {
    use super::Bench;

    #[test]
    fn a_hint_is_taken_by_the_engine_against_the_same_inventory() {
        // No inventory: a doubled letter is a long sound, a class is not.
        assert_eq!(
            Bench::write_hint("ss > s / [stressed] _", "null", true, "ss").unwrap(),
            "sː > s / [stressed] _"
        );
        // With the language's sounds, the letter it lacks names its own.
        let sounds = r#"["p","t","k","ɾ","a","i","u"]"#;
        let hints = Bench::sound_hints("lar", sounds, false).unwrap();
        assert_eq!(hints, r#"[{"written":"r","ipa":"ɾ"}]"#);
        assert_eq!(Bench::write_hint("lar", sounds, false, "r").unwrap(), "laɾ");
        // A hint the engine does not offer is not written.
        assert_eq!(Bench::write_hint("lar", sounds, false, "l").unwrap(), "lar");
        assert!(Bench::write_hint("lar", "not json", false, "r").is_err());
    }

    #[test]
    fn law_preview_reports_cascade_steps_and_scratch_forms() {
        let recipe = serde_json::to_string(&umran_sim::sample::sample().recipe()).unwrap();
        let bench = Bench::load(&recipe).unwrap();
        let point = r#"{"action":1,"offset":0}"#;
        let check: serde_json::Value =
            serde_json::from_str(&Bench::check_law("Shift", "p > f\nf > h").unwrap()).unwrap();
        let request = serde_json::json!({
            "authored": check["law"],
            "scratch": ["pata", "???"]
        });
        let preview: serde_json::Value =
            serde_json::from_str(&bench.law_preview(point, 0, &request.to_string()).unwrap())
                .unwrap();
        let scratch = preview["scratch"].as_array().unwrap();
        assert_eq!(scratch.len(), 2);
        assert_eq!(scratch[0]["steps"], serde_json::json!(["ˈfata"]));
        assert_eq!(scratch[0]["after"], serde_json::json!("ˈhata"));
        assert!(scratch[1]["error"].is_string());
    }
}
