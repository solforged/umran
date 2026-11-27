//! Fixed utterances, general clause composition, and grounded cultural corpora,
//! rendered strictly from the language's recorded lexicon, grammar, and script.
use super::*;
use umran_sim::{
    AdpositionOrder, Alignment, ClauseKind, ClauseSpec, ClauseTense, ModifierOrder, NounPhraseSpec,
    Script, ScriptDirection,
};

struct Frame {
    id: &'static str,
    words: &'static [FrameWord],
    translation: &'static str,
}

#[derive(Clone, Copy)]
struct FrameWord {
    concept: &'static str,
    category: Option<Category>,
    role: Option<AgreementRole>,
    possessor_of: Option<usize>,
}

const fn word(
    concept: &'static str,
    category: Option<Category>,
    role: Option<AgreementRole>,
) -> FrameWord {
    FrameWord {
        concept,
        category,
        role,
        possessor_of: None,
    }
}
const fn possessor(concept: &'static str) -> FrameWord {
    FrameWord {
        concept,
        category: Some(Category::Genitive),
        role: Some(AgreementRole::Possessor),
        possessor_of: Some(1),
    }
}
use AgreementRole::{Object, Subject};
use Category::{Future, Object as ObjectCase, Past, Plural, Progressive};

static FRAMES: &[Frame] = &[
    Frame {
        id: "see-past",
        words: &[
            word("1sg", None, Some(Subject)),
            word("see", Some(Past), None),
            word("2sg", Some(ObjectCase), Some(Object)),
        ],
        translation: "I saw you.",
    },
    Frame {
        id: "see-future",
        words: &[
            word("child", Some(Plural), Some(Subject)),
            word("see", Some(Future), None),
            word("dog", Some(ObjectCase), Some(Object)),
        ],
        translation: "The children will see the dog.",
    },
    Frame {
        id: "eat-progressive",
        words: &[
            word("1pl", None, Some(Subject)),
            word("eat", Some(Progressive), None),
            word("fish", Some(ObjectCase), Some(Object)),
        ],
        translation: "We are eating fish.",
    },
    Frame {
        id: "my-house",
        words: &[possessor("1sg"), word("house", None, None)],
        translation: "My house.",
    },
    Frame {
        id: "your-father",
        words: &[possessor("2sg"), word("father", None, None)],
        translation: "Your father.",
    },
    Frame {
        id: "their-children",
        words: &[possessor("3pl"), word("child", Some(Plural), None)],
        translation: "Their children.",
    },
    Frame {
        id: "go-past-plural",
        words: &[
            word("3pl", None, Some(Subject)),
            word("go", Some(Past), None),
        ],
        translation: "They went.",
    },
    Frame {
        id: "give-past",
        words: &[
            word("1sg", None, Some(Subject)),
            word("give", Some(Past), None),
            word("2sg", Some(ObjectCase), Some(Object)),
            word("water", None, Some(Object)),
        ],
        translation: "I gave you water.",
    },
    Frame {
        id: "peace",
        words: &[word("peace", None, None)],
        translation: "Peace (as a greeting).",
    },
    Frame {
        id: "child-of-fish",
        words: &[possessor("child"), word("fish", None, None)],
        translation: "The child’s fish.",
    },
    Frame {
        id: "i-you",
        words: &[
            word("2sg", None, Some(Subject)),
            word("see", Some(Past), None),
            word("1sg", Some(ObjectCase), Some(Object)),
        ],
        translation: "You saw me.",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Note {
    PossessiveClitic,
    PossessiveAffix,
    PronounDropped,
    NounGenitive,
    ObjectMarked,
    ErgativeMarked,
    Agreement,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Phrase {
    id: &'static str,
    #[serde(flatten)]
    pub(super) rendering: GrammarRendering,
    #[serde(skip_serializing_if = "Option::is_none")]
    script_words: Option<Vec<Vec<GlyphView>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    script_direction: Option<ScriptDirection>,
    notes: Vec<Note>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClauseView {
    pub(crate) text: String,
    pub(crate) ipa: String,
    pub(crate) gloss: Vec<String>,
    pub(crate) translation: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) script_words: Option<Vec<Vec<GlyphView>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) script_direction: Option<ScriptDirection>,
    pub(crate) notes: Vec<Note>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CorpusView {
    pub(crate) texts: Vec<CorpusTextView>,
    pub(crate) vocabulary: ComposerVocabView,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) composed: Option<ClauseView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CorpusTextView {
    pub(crate) id: String,
    pub(crate) kind: &'static str,
    pub(crate) title: String,
    pub(crate) context: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) generation: Option<u32>,
    pub(crate) clauses: Vec<ClauseView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VocabOption {
    pub(crate) concept: String,
    pub(crate) gloss: String,
    pub(crate) spelled: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ComposerVocabView {
    pub(crate) pronouns: Vec<VocabOption>,
    pub(crate) nouns: Vec<VocabOption>,
    pub(crate) verbs: Vec<VocabOption>,
    pub(crate) modifiers: Vec<VocabOption>,
    pub(crate) has_negation: bool,
    pub(crate) has_locative: bool,
}

pub(crate) fn active_script(world: &World, variety: usize) -> Option<&Script> {
    let v = world.varieties.get(variety)?;
    let sid = v
        .script
        .or_else(|| v.high.and_then(|h| world.varieties.get(h)?.script))?;
    world.scripts.get(sid)
}

pub(crate) fn encode_glyphs(script: &Script, form: &Form) -> Vec<GlyphView> {
    script
        .encode(form)
        .into_iter()
        .map(GlyphView::from)
        .collect()
}

pub(super) fn render_id(v: &Variety, generation: u32, id: &str) -> Option<Phrase> {
    render(v, None, generation, FRAMES.iter().find(|f| f.id == id)?)
}

fn render(v: &Variety, script: Option<&Script>, generation: u32, frame: &Frame) -> Option<Phrase> {
    let transitive = frame.words.iter().any(|w| w.role == Some(Subject))
        && frame.words.iter().any(|w| w.role == Some(Object));
    let is_pronoun_id = |concept: &str| by_id(concept).is_some_and(umran_sim::pronouns::is_pronoun);
    let effective_case = |w: &FrameWord| -> (Option<Category>, &'static str) {
        if is_pronoun_id(w.concept) {
            return match w.category {
                Some(Category::Genitive) => (Some(Category::Genitive), "GEN"),
                Some(Category::Object) => (Some(Category::Object), "OBJ"),
                _ => (None, ""),
            };
        }
        if w.category == Some(Category::Genitive) {
            return (Some(Category::Genitive), "GEN");
        }
        match v.grammar.alignment {
            Alignment::Ergative => {
                if transitive && w.role == Some(Subject) && v.grammar.has_object_marking() {
                    (Some(Category::Object), "ERG")
                } else {
                    (None, "")
                }
            }
            Alignment::Accusative => {
                if w.role == Some(Object) && w.category == Some(Category::Object) {
                    (Some(Category::Object), "OBJ")
                } else {
                    (None, "")
                }
            }
        }
    };

    // Validate even arguments later omitted by agreement: no invented forms.
    for w in frame.words {
        let concept = by_id(w.concept)?;
        let meta = &v.lexicon.concepts[concept];
        let lexeme = v.lexicon.word_for(concept)?;
        if lexeme.form.segs.is_empty() {
            return None;
        }
        let (case_cat, _) = effective_case(w);
        let check_cats = [
            (w.category == Some(Category::Plural)).then_some(Category::Plural),
            case_cat,
            w.category
                .filter(|c| matches!(c, Category::Past | Category::Future | Category::Progressive)),
        ];
        for cat in check_cats.into_iter().flatten() {
            if meta.categories.allows(cat)
                && !(cat == Category::Genitive
                    && umran_sim::pronouns::is_pronoun(concept)
                    && v.grammar.summary.possessive == umran_sim::grammar::PronounCase::None)
                && !lexeme.paradigms.iter().any(|p| {
                    p.category == cat
                        && p.realizations
                            .iter()
                            .any(|r| r.born <= generation && r.retired.is_none() && r.share > 0.0)
                })
            {
                return None;
            }
        }
    }
    let is_pronoun = |w: &FrameWord| is_pronoun_id(w.concept);
    let cell_for = |w: &FrameWord| {
        let cell = if is_pronoun(w) {
            w.concept
        } else if w.category == Some(Category::Plural) {
            "3pl"
        } else {
            "3sg"
        };
        agreement_cell(v.grammar.agreement_for(w.role?), cell, is_pronoun(w))
    };
    let subject = frame
        .words
        .iter()
        .find(|w| w.role == Some(Subject))
        .and_then(cell_for);
    let object = frame
        .words
        .iter()
        .find(|w| w.role == Some(Object))
        .and_then(cell_for);
    let mut order: Vec<usize> = (0..frame.words.len())
        .filter(|&i| frame.words[i].possessor_of.is_none())
        .collect();
    order.sort_by_key(|&i| {
        let role = frame.words[i].role;
        match (v.grammar.order, role) {
            (WordOrder::SOV, Some(Subject))
            | (WordOrder::SVO, Some(Subject))
            | (WordOrder::VSO, None) => 0,
            (WordOrder::SOV, Some(Object))
            | (WordOrder::SVO, None)
            | (WordOrder::VSO, Some(Subject)) => 1,
            _ => 2,
        }
    });
    let mut out = Phrase {
        id: frame.id,
        rendering: GrammarRendering {
            translation: frame.translation,
            ..Default::default()
        },
        script_words: None,
        script_direction: script.map(|s| s.direction),
        notes: Vec::new(),
    };
    let mut spoken_forms: Vec<Form> = Vec::new();
    let mut add_note = |notes: &mut Vec<Note>, n: Note| {
        if !notes.contains(&n) {
            notes.push(n);
        }
    };
    for index in order {
        let w = &frame.words[index];
        if let Some(role @ (Subject | Object)) = w.role {
            let cell = if role == Subject { subject } else { object };
            let indexed = role == Subject
                || frame.words.iter().position(|w| w.role == Some(Object)) == Some(index);
            if indexed && is_pronoun(w) && omitted_pronoun(v.grammar.agreement_for(role), cell) {
                continue;
            }
        }
        let poss = frame.words.iter().find(|p| p.possessor_of == Some(index));
        let possessive = poss.filter(|p| is_pronoun(p)).and_then(cell_for);
        let omit = poss.is_some_and(is_pronoun)
            && omitted_pronoun(v.grammar.possessor_agreement(), possessive);
        let allow_det = frame.words.len() > 1 || w.role.is_some();
        if v.grammar.possessor == PossessorOrder::Before
            && !omit
            && let Some(p) = poss
        {
            emit_frame_word(
                v,
                p,
                effective_case(p),
                true,
                generation,
                [None; 3],
                &mut out.rendering,
                &mut spoken_forms,
                &mut out.notes,
                &mut add_note,
            )?;
        }
        let verb = v.lexicon.concepts[by_id(w.concept)?].class == umran_sim::concepts::Class::Event;
        emit_frame_word(
            v,
            w,
            effective_case(w),
            allow_det,
            generation,
            if verb {
                [subject, object, None]
            } else {
                [None, None, possessive]
            },
            &mut out.rendering,
            &mut spoken_forms,
            &mut out.notes,
            &mut add_note,
        )?;
        if v.grammar.possessor == PossessorOrder::After
            && !omit
            && let Some(p) = poss
        {
            emit_frame_word(
                v,
                p,
                effective_case(p),
                true,
                generation,
                [None; 3],
                &mut out.rendering,
                &mut spoken_forms,
                &mut out.notes,
                &mut add_note,
            )?;
        }
    }
    if subject.is_some() || object.is_some() {
        add_note(&mut out.notes, Note::Agreement);
    }
    for w in frame.words {
        let Some(role) = w.role else { continue };
        let cell = cell_for(w);
        if role == AgreementRole::Possessor && is_pronoun(w) && cell.is_some() {
            match v.grammar.possessor_agreement().stage {
                AgreementStage::Clitic => add_note(&mut out.notes, Note::PossessiveClitic),
                AgreementStage::Affix => add_note(&mut out.notes, Note::PossessiveAffix),
                AgreementStage::None => {}
            }
        }
        let state = v.grammar.agreement_for(role);
        if is_pronoun(w) && state.stage == AgreementStage::Affix && omitted_pronoun(state, cell) {
            add_note(&mut out.notes, Note::PronounDropped);
        }
    }
    if let Some(s) = script {
        out.script_words = Some(spoken_forms.iter().map(|f| encode_glyphs(s, f)).collect());
    }
    Some(out)
}

#[allow(clippy::too_many_arguments)]
fn emit_frame_word(
    v: &Variety,
    w: &FrameWord,
    (case_cat, case_label): (Option<Category>, &'static str),
    allow_det: bool,
    generation: u32,
    agreement: [Option<&AgreementForm>; 3],
    rendering: &mut GrammarRendering,
    forms_out: &mut Vec<Form>,
    notes: &mut Vec<Note>,
    add_note: &mut impl FnMut(&mut Vec<Note>, Note),
) -> Option<()> {
    let concept_id = by_id(w.concept)?;
    let meta = &v.lexicon.concepts[concept_id];
    let is_pron = umran_sim::pronouns::is_pronoun(concept_id);
    if allow_det
        && meta.class == umran_sim::concepts::Class::Entity
        && w.possessor_of.is_none()
        && let Some(det) = determiner_form(v, concept_id, generation)
    {
        append_token(
            rendering,
            &SampleToken {
                text: v.spell(det.0),
                ipa: det.0.ipa_stressed(v.stress()),
                gloss: format!("DEM.CL{}", det.1 + 1),
            },
        );
        forms_out.push(det.0.clone());
    }
    if meta.class == umran_sim::concepts::Class::Event {
        let before_count = rendering.gloss.len();
        sample_word(v, w.concept, w.category, generation, rendering, agreement)?;
        for _ in rendering.text.split_whitespace().skip(before_count) {
            if let Some(f) = v.lexicon.word_for(concept_id).map(|l| &l.form) {
                forms_out.push(f.clone());
            }
        }
        return Some(());
    }
    // Nominal or pronoun emission using crossed `inflect_nominal` when plural + case co-occur.
    let plural = w.category == Some(Category::Plural) && !is_pron;
    emit_nominal_lexeme(
        v,
        concept_id,
        w.concept,
        plural,
        case_cat,
        case_label,
        generation,
        agreement[2],
        rendering,
        forms_out,
        notes,
        add_note,
    )
}

fn determiner_form(
    v: &Variety,
    concept: umran_sim::ConceptId,
    generation: u32,
) -> Option<(&Form, u32)> {
    let word = v.lexicon.word_for(concept)?;
    let class = v.gender.agreement(word.id)?;
    Some((class.agreement_at(generation), class.id))
}

fn append_token(rendering: &mut GrammarRendering, token: &SampleToken) {
    if !rendering.gloss.is_empty() {
        rendering.text.push(' ');
        rendering.ipa.push(' ');
    }
    rendering.text.push_str(&token.text);
    rendering.ipa.push_str(&token.ipa);
    rendering.gloss.push(token.gloss.clone());
}

#[allow(clippy::too_many_arguments)]
fn emit_nominal_lexeme(
    v: &Variety,
    concept_id: umran_sim::ConceptId,
    concept_key: &str,
    plural: bool,
    case_cat: Option<Category>,
    case_label: &'static str,
    generation: u32,
    possessor_agree: Option<&AgreementForm>,
    rendering: &mut GrammarRendering,
    forms_out: &mut Vec<Form>,
    notes: &mut Vec<Note>,
    add_note: &mut impl FnMut(&mut Vec<Note>, Note),
) -> Option<()> {
    let word = v.lexicon.word_for(concept_id)?;
    let is_pron = umran_sim::pronouns::is_pronoun(concept_id);
    let effective_case = if case_cat == Some(Category::Genitive)
        && is_pron
        && v.grammar.summary.possessive == umran_sim::grammar::PronounCase::None
    {
        None
    } else if let Some(cat) = case_cat
        && !v.lexicon.concepts[concept_id].categories.allows(cat)
    {
        None
    } else {
        case_cat
    };
    if let Some(cat) = effective_case {
        let has_rel = word.paradigms.iter().any(|p| {
            p.category == cat
                && p.realizations
                    .iter()
                    .any(|r| r.born <= generation && r.retired.is_none() && r.share > 0.0)
        });
        if !has_rel {
            return None;
        }
    }
    let nom = v.grammar.inflect_nominal(
        word,
        plural
            && v.lexicon.concepts[concept_id]
                .categories
                .allows(Category::Plural),
        effective_case,
        &v.morphology,
        v.stress(),
        generation,
    )?;
    if nom.case_audible {
        match (effective_case, case_label) {
            (Some(Category::Object), "ERG") => add_note(notes, Note::ErgativeMarked),
            (Some(Category::Object), _) => add_note(notes, Note::ObjectMarked),
            (Some(Category::Genitive), _) if !is_pron => add_note(notes, Note::NounGenitive),
            _ => {}
        }
    }
    let gloss_base = if is_pron {
        agreement_gloss(concept_key)
    } else {
        concept_key
    };
    let bound_plural =
        nom.plural_audible && !nom.pieces.iter().any(|(_, p)| *p == Some(Category::Plural));
    let bound_case = nom.case_audible
        && effective_case.is_some_and(|cat| !nom.pieces.iter().any(|(_, p)| *p == Some(cat)));

    let mut host_gloss = gloss_base.to_string();
    if bound_plural {
        host_gloss = format!("{host_gloss}-PL");
    }
    if bound_case && !case_label.is_empty() {
        host_gloss = if is_pron {
            format!("{host_gloss}.{case_label}")
        } else {
            format!("{host_gloss}-{case_label}")
        };
    }

    let stress = v.stress();
    let mut tokens: Vec<(Form, SampleToken)> = nom
        .pieces
        .iter()
        .enumerate()
        .map(|(idx, (f, part))| {
            let g = match part {
                Some(Category::Plural) => "PL".to_string(),
                Some(_) => case_label.to_string(),
                None if idx == nom.host => host_gloss.clone(),
                None => gloss_base.to_string(),
            };
            (
                f.clone(),
                SampleToken {
                    text: v.spell(f),
                    ipa: f.ipa_stressed(stress),
                    gloss: g,
                },
            )
        })
        .collect();

    if let Some(cell) = possessor_agree {
        let form = cell.form_at(generation);
        if !form.segs.is_empty() {
            let (noun_form, _) = &tokens[nom.host];
            let host_gl = tokens[nom.host].1.gloss.clone();
            let joined_tok = possessive_token(v, noun_form, &host_gl, cell.cell, form);
            let (joined_form, _) =
                v.grammar
                    .attach_possessor(noun_form, form, &v.morphology, stress);
            tokens[nom.host] = (joined_form, joined_tok);
        }
    }

    for (f, tok) in tokens {
        append_token(rendering, &tok);
        forms_out.push(f);
    }
    Some(())
}

/// Renders an arbitrary structured `ClauseSpec` using `variety`'s own lexicon,
/// syntax, morphology, alignment, and script.
pub(crate) fn render_clause(
    world: &World,
    variety: usize,
    generation: u32,
    spec: &ClauseSpec,
) -> Option<ClauseView> {
    let v = world.varieties.get(variety)?;
    let script = active_script(world, variety);
    let mut rendering = GrammarRendering::default();
    let mut forms_out: Vec<Form> = Vec::new();
    let mut notes: Vec<Note> = Vec::new();
    let mut add_note = |notes: &mut Vec<Note>, n: Note| {
        if !notes.contains(&n) {
            notes.push(n);
        }
    };

    let resolve = |id: &str| world.concepts.by_id(id);
    let is_pron = |id: &str| resolve(id).is_some_and(umran_sim::pronouns::is_pronoun);
    let np_cell = |np: &NounPhraseSpec, role: AgreementRole| {
        let p = is_pron(&np.concept);
        let cell = if p {
            np.concept.as_str()
        } else if np.plural {
            "3pl"
        } else {
            "3sg"
        };
        agreement_cell(v.grammar.agreement_for(role), cell, p)
    };

    let emit_simple_word = |concept_key: &str,
                            gloss_override: Option<&str>,
                            rendering: &mut GrammarRendering,
                            forms_out: &mut Vec<Form>|
     -> Option<()> {
        let cid = resolve(concept_key)?;
        let word = v.lexicon.word_for(cid)?;
        if word.form.segs.is_empty() {
            return None;
        }
        append_token(
            rendering,
            &SampleToken {
                text: v.spell(&word.form),
                ipa: word.form.ipa_stressed(v.stress()),
                gloss: gloss_override.unwrap_or(concept_key).to_string(),
            },
        );
        forms_out.push(word.form.clone());
        Some(())
    };

    let emit_np = |np: &NounPhraseSpec,
                   case_cat: Option<Category>,
                   case_label: &'static str,
                   rendering: &mut GrammarRendering,
                   forms_out: &mut Vec<Form>,
                   notes: &mut Vec<Note>,
                   add_note: &mut dyn FnMut(&mut Vec<Note>, Note)|
     -> Option<()> {
        let cid = resolve(&np.concept)?;
        let meta = &world.concepts[cid];
        let poss_spec = np.possessor.as_deref();
        let poss_is_pron = poss_spec.is_some_and(is_pron);
        let poss_cell = poss_spec.and_then(|p| {
            let cell = if poss_is_pron {
                p
            } else if np.possessor_plural {
                "3pl"
            } else {
                "3sg"
            };
            agreement_cell(v.grammar.possessor_agreement(), cell, poss_is_pron)
        });
        let omit_poss = poss_is_pron && omitted_pronoun(v.grammar.possessor_agreement(), poss_cell);

        if v.grammar.possessor == PossessorOrder::Before
            && !omit_poss
            && let Some(p) = poss_spec
        {
            let pcid = resolve(p)?;
            emit_nominal_lexeme(
                v,
                pcid,
                p,
                np.possessor_plural && !poss_is_pron,
                Some(Category::Genitive),
                "GEN",
                generation,
                None,
                rendering,
                forms_out,
                notes,
                &mut |ns, n| add_note(ns, n),
            )?;
        }

        if meta.class == umran_sim::concepts::Class::Entity
            && !is_pron(&np.concept)
            && let Some(det) = determiner_form(v, cid, generation)
        {
            append_token(
                rendering,
                &SampleToken {
                    text: v.spell(det.0),
                    ipa: det.0.ipa_stressed(v.stress()),
                    gloss: format!("DEM.CL{}", det.1 + 1),
                },
            );
            forms_out.push(det.0.clone());
        }

        if v.grammar.modifier == ModifierOrder::Before
            && let Some(mod_id) = &np.modifier
        {
            emit_simple_word(mod_id, None, rendering, forms_out)?;
        }

        emit_nominal_lexeme(
            v,
            cid,
            &np.concept,
            np.plural && !is_pron(&np.concept),
            case_cat,
            case_label,
            generation,
            poss_cell.filter(|_| poss_is_pron),
            rendering,
            forms_out,
            notes,
            &mut |ns, n| add_note(ns, n),
        )?;

        if v.grammar.modifier == ModifierOrder::After
            && let Some(mod_id) = &np.modifier
        {
            emit_simple_word(mod_id, None, rendering, forms_out)?;
        }

        if v.grammar.possessor == PossessorOrder::After
            && !omit_poss
            && let Some(p) = poss_spec
        {
            let pcid = resolve(p)?;
            emit_nominal_lexeme(
                v,
                pcid,
                p,
                np.possessor_plural && !poss_is_pron,
                Some(Category::Genitive),
                "GEN",
                generation,
                None,
                rendering,
                forms_out,
                notes,
                &mut |ns, n| add_note(ns, n),
            )?;
        }

        if poss_is_pron && poss_cell.is_some() {
            match v.grammar.possessor_agreement().stage {
                AgreementStage::Clitic => add_note(notes, Note::PossessiveClitic),
                AgreementStage::Affix => add_note(notes, Note::PossessiveAffix),
                AgreementStage::None => {}
            }
            if v.grammar.possessor_agreement().stage == AgreementStage::Affix && omit_poss {
                add_note(notes, Note::PronounDropped);
            }
        }
        Some(())
    };

    let emit_loc = |loc: &NounPhraseSpec,
                    rendering: &mut GrammarRendering,
                    forms_out: &mut Vec<Form>,
                    notes: &mut Vec<Note>,
                    add_note: &mut dyn FnMut(&mut Vec<Note>, Note)|
     -> Option<()> {
        if v.grammar.adposition == AdpositionOrder::Preposition {
            emit_simple_word("in", Some("LOC"), rendering, forms_out)?;
            emit_np(loc, None, "", rendering, forms_out, notes, add_note)?;
        } else {
            emit_np(loc, None, "", rendering, forms_out, notes, add_note)?;
            emit_simple_word("in", Some("LOC"), rendering, forms_out)?;
        }
        Some(())
    };

    let tam_cat = match spec.tense {
        ClauseTense::Present => None,
        ClauseTense::Past => Some(Category::Past),
        ClauseTense::Future => Some(Category::Future),
        ClauseTense::Progressive => Some(Category::Progressive),
    };

    let emit_verb = |verb_id: &str,
                     subj_ag: Option<&AgreementForm>,
                     obj_ag: Option<&AgreementForm>,
                     rendering: &mut GrammarRendering,
                     forms_out: &mut Vec<Form>|
     -> Option<()> {
        if spec.negated {
            emit_simple_word("not", Some("NEG"), rendering, forms_out)?;
        }
        let vcid = resolve(verb_id)?;
        let word = v.lexicon.word_for(vcid)?;
        if word.form.segs.is_empty() {
            return None;
        }
        let stress = v.stress();
        let rel = tam_cat.and_then(|cat| {
            word.paradigms
                .iter()
                .find(|p| p.category == cat)?
                .realizations
                .iter()
                .filter(|r| r.born <= generation && r.retired.is_none() && r.share > 0.0)
                .max_by(|a, b| a.share.total_cmp(&b.share))
        });
        if tam_cat.is_some_and(|c| world.concepts[vcid].categories.allows(c)) && rel.is_none() {
            return None;
        }
        let mut pieces: Vec<(Form, String)> = Vec::with_capacity(2);
        let mut host = 0;
        if let Some(r) = rel {
            let marker = v.grammar.marker(r.marker);
            let surface = v.grammar.surface_at(&word.form, r, generation);
            if surface.iter().any(|f| f.segs.is_empty()) {
                return None;
            }
            let label = match tam_cat? {
                Category::Past => "PAST",
                Category::Future => "FUT",
                Category::Progressive => "PROG",
                _ => "",
            };
            for (idx, f) in surface.iter().enumerate() {
                let particle = marker.kind == MarkerKind::Particle
                    && ((marker.side == Side::Prefix && idx == 0)
                        || (marker.side == Side::Suffix && idx == 1));
                let g = match marker.kind {
                    MarkerKind::Bound | MarkerKind::Pattern
                        if v.grammar.audible(&word.form, r, stress) =>
                    {
                        format!("{verb_id}-{label}")
                    }
                    MarkerKind::Particle if particle => label.to_string(),
                    _ => verb_id.to_string(),
                };
                if !particle {
                    host = idx;
                }
                pieces.push((f.clone(), g));
            }
        } else {
            pieces.push((word.form.clone(), verb_id.to_string()));
        }

        let mut tokens: Vec<(Form, SampleToken)> = pieces
            .iter()
            .map(|(f, g)| {
                (
                    f.clone(),
                    SampleToken {
                        text: v.spell(f),
                        ipa: f.ipa_stressed(stress),
                        gloss: g.clone(),
                    },
                )
            })
            .collect();

        let s_pair = subj_ag
            .map(|c| (c.cell, c.form_at(generation)))
            .filter(|(_, f)| !f.segs.is_empty());
        let o_pair = obj_ag
            .map(|c| (c.cell, c.form_at(generation)))
            .filter(|(_, f)| !f.segs.is_empty());
        if s_pair.is_some() || o_pair.is_some() {
            let (vf, vg) = &pieces[host];
            let tok = agree_token(v, vf, vg, s_pair, o_pair);
            let joined = v.grammar.affix_agreement(
                vf,
                s_pair.map(|(_, f)| f),
                o_pair.map(|(_, f)| f),
                &v.morphology,
                stress,
            );
            tokens[host] = (joined, tok);
        }
        for (f, tok) in tokens {
            append_token(rendering, &tok);
            forms_out.push(f);
        }
        Some(())
    };

    match spec.kind {
        ClauseKind::Possessive => {
            emit_np(
                &spec.subject,
                None,
                "",
                &mut rendering,
                &mut forms_out,
                &mut notes,
                &mut add_note,
            )?;
        }
        ClauseKind::Copular => {
            let pred = spec.predicate.as_deref()?;
            if v.grammar.order == WordOrder::VSO {
                if spec.negated {
                    emit_simple_word("not", Some("NEG"), &mut rendering, &mut forms_out)?;
                }
                emit_simple_word(pred, None, &mut rendering, &mut forms_out)?;
                emit_np(
                    &spec.subject,
                    None,
                    "",
                    &mut rendering,
                    &mut forms_out,
                    &mut notes,
                    &mut add_note,
                )?;
            } else {
                emit_np(
                    &spec.subject,
                    None,
                    "",
                    &mut rendering,
                    &mut forms_out,
                    &mut notes,
                    &mut add_note,
                )?;
                if spec.negated {
                    emit_simple_word("not", Some("NEG"), &mut rendering, &mut forms_out)?;
                }
                emit_simple_word(pred, None, &mut rendering, &mut forms_out)?;
            }
            if let Some(loc) = &spec.locative {
                emit_loc(
                    loc,
                    &mut rendering,
                    &mut forms_out,
                    &mut notes,
                    &mut add_note,
                )?;
            }
        }
        ClauseKind::Intransitive | ClauseKind::Transitive => {
            let verb_id = spec.verb.as_deref()?;
            let obj_np = if spec.kind == ClauseKind::Transitive {
                Some(spec.object.as_ref()?)
            } else {
                None
            };
            let subj_ag = np_cell(&spec.subject, Subject);
            let obj_ag = obj_np.and_then(|o| np_cell(o, Object));
            let drop_s =
                is_pron(&spec.subject.concept) && omitted_pronoun(v.grammar.agreement(), subj_ag);
            let drop_o = obj_np.is_some_and(|o| {
                is_pron(&o.concept) && omitted_pronoun(v.grammar.object_agreement(), obj_ag)
            });
            if (drop_s && v.grammar.agreement().stage == AgreementStage::Affix)
                || (drop_o && v.grammar.object_agreement().stage == AgreementStage::Affix)
            {
                add_note(&mut notes, Note::PronounDropped);
            }
            if subj_ag.is_some() || obj_ag.is_some() {
                add_note(&mut notes, Note::Agreement);
            }
            let (s_case, s_lbl) = if obj_np.is_some()
                && !is_pron(&spec.subject.concept)
                && v.grammar.alignment == Alignment::Ergative
                && v.grammar.has_object_marking()
            {
                (Some(Category::Object), "ERG")
            } else {
                (None, "")
            };
            let (o_case, o_lbl) = match obj_np {
                Some(o) if is_pron(&o.concept) => (
                    (v.grammar.pronoun_case() != umran_sim::grammar::PronounCase::None
                        || v.grammar.has_object_marking())
                    .then_some(Category::Object),
                    "OBJ",
                ),
                Some(_)
                    if v.grammar.alignment == Alignment::Accusative
                        && v.grammar.has_object_marking() =>
                {
                    (Some(Category::Object), "OBJ")
                }
                _ => (None, ""),
            };
            enum Slot {
                Subj,
                Obj,
                Loc,
                Verb,
            }
            let order = match v.grammar.order {
                WordOrder::SOV => [Slot::Subj, Slot::Obj, Slot::Loc, Slot::Verb],
                WordOrder::SVO => [Slot::Subj, Slot::Verb, Slot::Obj, Slot::Loc],
                WordOrder::VSO => [Slot::Verb, Slot::Subj, Slot::Obj, Slot::Loc],
            };
            for slot in order {
                match slot {
                    Slot::Subj if !drop_s => emit_np(
                        &spec.subject,
                        s_case,
                        s_lbl,
                        &mut rendering,
                        &mut forms_out,
                        &mut notes,
                        &mut add_note,
                    )?,
                    Slot::Obj => {
                        if let Some(o) = obj_np.filter(|_| !drop_o) {
                            emit_np(
                                o,
                                o_case,
                                o_lbl,
                                &mut rendering,
                                &mut forms_out,
                                &mut notes,
                                &mut add_note,
                            )?;
                        }
                    }
                    Slot::Loc => {
                        if let Some(loc) = &spec.locative {
                            emit_loc(
                                loc,
                                &mut rendering,
                                &mut forms_out,
                                &mut notes,
                                &mut add_note,
                            )?;
                        }
                    }
                    Slot::Verb => {
                        emit_verb(verb_id, subj_ag, obj_ag, &mut rendering, &mut forms_out)?;
                    }
                    Slot::Subj => {}
                }
            }
        }
    }

    Some(ClauseView {
        text: capitalise_sentence(&rendering.text),
        ipa: rendering.ipa,
        gloss: rendering.gloss,
        translation: english_clause(world, spec),
        script_words: script.map(|s| forms_out.iter().map(|f| encode_glyphs(s, f)).collect()),
        script_direction: script.map(|s| s.direction),
        notes,
    })
}

fn capitalise_sentence(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => format!("{}{}.", first.to_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

fn primary_gloss(world: &World, id: &str) -> String {
    let raw = world
        .concepts
        .by_id(id)
        .map_or(id, |c| world.concepts[c].gloss.as_ref());
    let first = raw.split(',').next().unwrap_or(raw).trim();
    first
        .split_once(" (")
        .map_or(first, |(head, _)| head.trim())
        .to_string()
}

fn english_np(world: &World, np: &NounPhraseSpec, object_role: bool) -> String {
    let gloss_of = |id: &str| primary_gloss(world, id);
    match np.concept.as_str() {
        "1sg" => return (if object_role { "me" } else { "I" }).into(),
        "2sg" | "2sg-polite" | "2pl" => return "you".into(),
        "1pl" | "1pl-inclusive" | "1pl-exclusive" => {
            return (if object_role { "us" } else { "we" }).into();
        }
        "3sg" => return (if object_role { "them" } else { "they" }).into(),
        "3pl" => return (if object_role { "them" } else { "they" }).into(),
        _ => {}
    }
    let det = if let Some(p) = &np.possessor {
        match p.as_str() {
            "1sg" => "my".to_string(),
            "2sg" | "2sg-polite" | "2pl" => "your".to_string(),
            "1pl" | "1pl-inclusive" | "1pl-exclusive" => "our".to_string(),
            "3sg" => "their".to_string(),
            "3pl" => "their".to_string(),
            other => {
                let base = english_noun(&gloss_of(other), np.possessor_plural);
                if base.ends_with('s') {
                    format!("the {base}’")
                } else {
                    format!("the {base}’s")
                }
            }
        }
    } else {
        "the".to_string()
    };
    let head = english_noun(&gloss_of(&np.concept), np.plural);
    if let Some(m) = &np.modifier {
        format!("{det} {} {head}", gloss_of(m))
    } else {
        format!("{det} {head}")
    }
}

fn english_noun(singular: &str, plural: bool) -> String {
    if !plural {
        return singular.to_string();
    }
    match singular {
        "person" => "people".into(),
        "child" => "children".into(),
        "woman" => "women".into(),
        "man" => "men".into(),
        "tooth" => "teeth".into(),
        "foot" => "feet".into(),
        "louse" => "lice".into(),
        "wolf" => "wolves".into(),
        "leaf" => "leaves".into(),
        "knife" => "knives".into(),
        "fish" | "sheep" | "cattle" | "people" | "water" | "fire" | "blood" | "sand" | "grain"
        | "food" | "bread" | "beer" | "cloth" | "wood" | "ash" | "soil" | "hair" | "flesh"
        | "skin" | "salt" | "smoke" | "rain" | "wind" | "sky" | "light" | "gold" | "iron"
        | "bronze" | "wealth" | "life" | "death" | "peace" | "heaven" | "herd" => singular.into(),
        s if s.ends_with('s') || s.ends_with("sh") || s.ends_with("ch") || s.ends_with('x') => {
            format!("{s}es")
        }
        s if s.ends_with('y') && !s.ends_with("ay") && !s.ends_with("ey") && !s.ends_with("oy") => {
            format!("{}ies", &s[..s.len() - 1])
        }
        s => format!("{s}s"),
    }
}

fn english_verb(base: &str, tense: ClauseTense, negated: bool, third_sg: bool) -> String {
    let bare = base.strip_prefix("to ").unwrap_or(base);
    match (tense, negated) {
        (ClauseTense::Present, false) => {
            if third_sg {
                match bare {
                    "have" => "has".into(),
                    "go" => "goes".into(),
                    "do" => "does".into(),
                    s if s.ends_with('s')
                        || s.ends_with("sh")
                        || s.ends_with("ch")
                        || s.ends_with('x') =>
                    {
                        format!("{s}es")
                    }
                    s if s.ends_with('y')
                        && !s.ends_with("ay")
                        && !s.ends_with("ey")
                        && !s.ends_with("oy") =>
                    {
                        format!("{}ies", &s[..s.len() - 1])
                    }
                    s => format!("{s}s"),
                }
            } else {
                bare.into()
            }
        }
        (ClauseTense::Present, true) => {
            if third_sg {
                format!("does not {bare}")
            } else {
                format!("do not {bare}")
            }
        }
        (ClauseTense::Past, false) => match bare {
            "bite" => "bit".into(),
            "blow" => "blew".into(),
            "break" => "broke".into(),
            "build" => "built".into(),
            "buy" => "bought".into(),
            "catch" => "caught".into(),
            "choose" => "chose".into(),
            "come" => "came".into(),
            "cut" => "cut".into(),
            "dig" => "dug".into(),
            "do" => "did".into(),
            "draw" => "drew".into(),
            "drink" => "drank".into(),
            "eat" => "ate".into(),
            "fall" => "fell".into(),
            "feel" => "felt".into(),
            "fight" => "fought".into(),
            "find" => "found".into(),
            "fly" => "flew".into(),
            "forget" => "forgot".into(),
            "get" => "got".into(),
            "give" => "gave".into(),
            "go" => "went".into(),
            "grind" => "ground".into(),
            "grow" => "grew".into(),
            "hang" => "hung".into(),
            "have" => "had".into(),
            "hear" => "heard".into(),
            "hide" => "hid".into(),
            "hit" => "hit".into(),
            "hold" => "held".into(),
            "keep" => "kept".into(),
            "know" => "knew".into(),
            "lead" => "led".into(),
            "leave" => "left".into(),
            "lie" => "lay".into(),
            "lose" => "lost".into(),
            "make" => "made".into(),
            "meet" => "met".into(),
            "pay" => "paid".into(),
            "put" => "put".into(),
            "read" => "read".into(),
            "ride" => "rode".into(),
            "rise" => "rose".into(),
            "run" => "ran".into(),
            "say" => "said".into(),
            "see" => "saw".into(),
            "sell" => "sold".into(),
            "send" => "sent".into(),
            "set" => "set".into(),
            "shake" => "shook".into(),
            "shine" => "shone".into(),
            "shoot" => "shot".into(),
            "shut" => "shut".into(),
            "sing" => "sang".into(),
            "sink" => "sank".into(),
            "sit" => "sat".into(),
            "sleep" => "slept".into(),
            "speak" => "spoke".into(),
            "spit" => "spat".into(),
            "split" => "split".into(),
            "stand" => "stood".into(),
            "steal" => "stole".into(),
            "stick" => "stuck".into(),
            "strike" => "struck".into(),
            "swim" => "swam".into(),
            "take" => "took".into(),
            "teach" => "taught".into(),
            "tear" => "tore".into(),
            "tell" => "told".into(),
            "think" => "thought".into(),
            "throw" => "threw".into(),
            "wake" => "woke".into(),
            "wear" => "wore".into(),
            "weave" => "wove".into(),
            "win" => "won".into(),
            "write" => "wrote".into(),
            "rub" | "stab" | "drop" | "stop" => {
                let last = bare.chars().last().unwrap();
                format!("{bare}{last}ed")
            }
            s if s.ends_with('e') => format!("{s}d"),
            s if s.ends_with('y')
                && !s.ends_with("ay")
                && !s.ends_with("ey")
                && !s.ends_with("oy") =>
            {
                format!("{}ied", &s[..s.len() - 1])
            }
            s => format!("{s}ed"),
        },
        (ClauseTense::Past, true) => format!("did not {bare}"),
        (ClauseTense::Future, false) => format!("will {bare}"),
        (ClauseTense::Future, true) => format!("will not {bare}"),
        (ClauseTense::Progressive, neg) => {
            let aux = if third_sg { "is" } else { "are" };
            let ing = match bare {
                "die" => "dying".into(),
                "lie" => "lying".into(),
                "tie" => "tying".into(),
                "dig" | "run" | "sit" | "swim" | "cut" | "hit" | "rub" | "stab" | "spit"
                | "get" | "put" | "set" | "shut" | "win" | "drop" | "stop" => {
                    let last = bare.chars().last().unwrap();
                    format!("{bare}{last}ing")
                }
                s if s.ends_with('e') && s != "see" && s != "be" => {
                    format!("{}ing", &s[..s.len() - 1])
                }
                s => format!("{s}ing"),
            };
            if neg {
                format!("{aux} not {ing}")
            } else {
                format!("{aux} {ing}")
            }
        }
    }
}

fn english_clause(world: &World, spec: &ClauseSpec) -> String {
    let gloss_of = |id: &str| primary_gloss(world, id);
    let subj = english_np(world, &spec.subject, false);
    let third_sg = !matches!(
        spec.subject.concept.as_str(),
        "1sg" | "2sg" | "2sg-polite" | "1pl" | "1pl-inclusive" | "1pl-exclusive" | "2pl" | "3pl"
    ) && !spec.subject.plural
        && spec.subject.concept != "people";
    let loc = spec
        .locative
        .as_ref()
        .map(|l| format!(" in {}", english_np(world, l, true)))
        .unwrap_or_default();

    let raw = match spec.kind {
        ClauseKind::Possessive => format!("{subj}."),
        ClauseKind::Copular => {
            let pred = spec.predicate.as_deref().map(gloss_of).unwrap_or_default();
            let cop = match (spec.subject.concept.as_str(), third_sg, spec.negated) {
                ("1sg", _, false) => "am",
                ("1sg", _, true) => "am not",
                (_, true, false) => "is",
                (_, true, true) => "is not",
                (_, false, false) => "are",
                (_, false, true) => "are not",
            };
            format!("{subj} {cop} {pred}{loc}.")
        }
        ClauseKind::Intransitive => {
            let v = spec.verb.as_deref().map(gloss_of).unwrap_or_default();
            let vp = english_verb(&v, spec.tense, spec.negated, third_sg);
            let vp = if spec.subject.concept == "1sg" && spec.tense == ClauseTense::Progressive {
                vp.replacen("are ", "am ", 1)
            } else {
                vp
            };
            format!("{subj} {vp}{loc}.")
        }
        ClauseKind::Transitive => {
            let v = spec.verb.as_deref().map(gloss_of).unwrap_or_default();
            let vp = english_verb(&v, spec.tense, spec.negated, third_sg);
            let vp = if spec.subject.concept == "1sg" && spec.tense == ClauseTense::Progressive {
                vp.replacen("are ", "am ", 1)
            } else {
                vp
            };
            let obj = spec
                .object
                .as_ref()
                .map(|o| english_np(world, o, true))
                .unwrap_or_default();
            format!("{subj} {vp} {obj}{loc}.")
        }
    };
    let mut chars = raw.chars();
    match chars.next() {
        Some(f) => format!("{}{}", f.to_uppercase(), chars.as_str()),
        None => raw,
    }
}

/// Builds grounded cultural texts and composer vocabulary for `variety`.
pub(crate) fn build_corpus(
    world: &World,
    variety: usize,
    generation: u32,
    draft: Option<&ClauseSpec>,
) -> Result<CorpusView, String> {
    let v = world
        .varieties
        .get(variety)
        .ok_or("No such language variety.")?;

    let has = |id: &str| -> bool {
        world
            .concepts
            .by_id(id)
            .and_then(|c| v.lexicon.word_for(c))
            .is_some_and(|w| !w.form.segs.is_empty())
    };
    let pick = |candidates: &[&str]| -> Option<String> {
        candidates.iter().find(|&&c| has(c)).map(|&c| c.to_string())
    };
    let np = |concept: &str, modifier: Option<&str>, plural: bool, possessor: Option<&str>| {
        NounPhraseSpec {
            concept: concept.to_string(),
            modifier: modifier.filter(|m| has(m)).map(str::to_string),
            plural,
            possessor: possessor.filter(|p| has(p)).map(str::to_string),
            possessor_plural: false,
        }
    };

    let mut texts: Vec<CorpusTextView> = Vec::new();
    let speakers: Vec<usize> = world
        .communities
        .iter()
        .enumerate()
        .filter(|(_, c)| c.living() && (c.variety == variety || v.high == Some(variety)))
        .map(|(id, _)| id)
        .collect();
    let primary_people = speakers
        .first()
        .copied()
        .or_else(|| world.communities.iter().position(|c| c.variety == variety));

    // 1. Royal Stela (if associated with a state as standard, classical, or rulers' tongue)
    let standards = world.standards();
    let state_idx = standards.get(variety).copied().flatten().or_else(|| {
        world.states.iter().position(|s| {
            s.classical.is_some_and(|k| k.variety == variety)
                || world.communities[s.rulers].variety == variety
        })
    });
    if let Some(sid) = state_idx {
        let st = &world.states[sid];
        let ruler_var = &world.varieties[world.communities[st.rulers].variety];
        let st_name = ruler_var.title(&st.name.form);
        let founder = ruler_var.title(&st.founder.form);
        let ruler_noun = pick(&["chief", "person"]).unwrap_or_else(|| "person".into());
        let monument = pick(&["city", "wall", "stone", "house"]).unwrap_or_else(|| "stone".into());
        let law_word = pick(&["law", "oath", "word", "stone"]).unwrap_or_else(|| "stone".into());
        let build_verb = pick(&["build", "make", "give", "stand"]).unwrap_or_else(|| "make".into());
        let keep_verb = pick(&["hold", "keep", "see", "know"]).unwrap_or_else(|| "see".into());
        let specs = [
            ClauseSpec {
                kind: ClauseKind::Transitive,
                subject: np(&ruler_noun, Some("big"), false, None),
                verb: Some(build_verb),
                object: Some(np(&monument, Some("new"), false, None)),
                predicate: None,
                locative: pick(&["land", "mountain"]).map(|l| np(&l, None, false, None)),
                tense: ClauseTense::Past,
                negated: false,
            },
            ClauseSpec {
                kind: ClauseKind::Transitive,
                subject: np("person", None, true, None),
                verb: Some(keep_verb),
                object: Some(np(&law_word, Some("good"), false, Some("1pl"))),
                predicate: None,
                locative: None,
                tense: ClauseTense::Present,
                negated: false,
            },
        ];
        let rendered: Vec<ClauseView> = specs
            .iter()
            .filter_map(|s| render_clause(world, variety, generation, s))
            .collect();
        if !rendered.is_empty() {
            texts.push(CorpusTextView {
                id: format!("stela-{sid}"),
                kind: "stela",
                title: format!("Stela of {st_name}"),
                context: format!("Set up in the court tradition of {founder}."),
                generation: Some(st.rose),
                clauses: rendered,
            });
        }
    }

    // 2. Sacred Verse (if sacred tongue or speakers hold a founded faith)
    let faith_idx = world
        .religions
        .iter()
        .position(|r| r.sacred == variety)
        .or_else(|| primary_people.and_then(|p| world.communities[p].faith));
    if let Some(fid) = faith_idx {
        let rel = &world.religions[fid];
        let faith_name = world.faith_name(fid);
        let sacred_subj = pick(&["god", "sky", "sun"]).unwrap_or_else(|| "sun".into());
        let world_obj = pick(&["earth", "land", "person"]).unwrap_or_else(|| "earth".into());
        let shrine_loc =
            pick(&["temple", "mountain", "fire", "water"]).unwrap_or_else(|| "mountain".into());
        let worship_verb =
            pick(&["pray", "sing", "stand", "hear"]).unwrap_or_else(|| "sing".into());
        let specs = [
            ClauseSpec {
                kind: ClauseKind::Transitive,
                subject: np(&sacred_subj, Some("holy"), false, None),
                verb: Some("see".into()),
                object: Some(np(&world_obj, None, false, None)),
                predicate: None,
                locative: None,
                tense: ClauseTense::Present,
                negated: false,
            },
            ClauseSpec {
                kind: if has("in") {
                    ClauseKind::Intransitive
                } else {
                    ClauseKind::Transitive
                },
                subject: np(if has("1pl") { "1pl" } else { "person" }, None, true, None),
                verb: Some(worship_verb),
                object: (!has("in")).then(|| np(&shrine_loc, None, false, None)),
                predicate: None,
                locative: has("in").then(|| np(&shrine_loc, Some("holy"), false, None)),
                tense: ClauseTense::Present,
                negated: false,
            },
        ];
        let rendered: Vec<ClauseView> = specs
            .iter()
            .filter_map(|s| render_clause(world, variety, generation, s))
            .collect();
        if !rendered.is_empty() {
            texts.push(CorpusTextView {
                id: format!("sacred-{fid}"),
                kind: "sacred",
                title: format!("Hymn of {faith_name}"),
                context: format!("Recited among followers of {faith_name}."),
                generation: Some(rel.founded),
                clauses: rendered,
            });
        }
    }

    // 3. Migration / Homeland Memory
    if let Some(pid) = primary_people {
        let people_name = world.community_name(pid);
        let ancestor = pick(&["father", "mother", "person"]).unwrap_or_else(|| "person".into());
        let way =
            pick(&["water", "river", "mountain", "path", "land"]).unwrap_or_else(|| "water".into());
        let motion = pick(&["come", "go"]).unwrap_or_else(|| "go".into());
        let specs = [
            ClauseSpec {
                kind: ClauseKind::Intransitive,
                subject: np(&ancestor, Some("old"), true, Some("1pl")),
                verb: Some(motion),
                object: None,
                predicate: None,
                locative: has("in").then(|| np(&way, None, false, None)),
                tense: ClauseTense::Past,
                negated: false,
            },
            ClauseSpec {
                kind: ClauseKind::Transitive,
                subject: np(if has("1pl") { "1pl" } else { "person" }, None, true, None),
                verb: pick(&["know", "see"]).or_else(|| Some("see".into())),
                object: Some(np(
                    &pick(&["house", "fire", "land"]).unwrap_or_else(|| "fire".into()),
                    None,
                    false,
                    Some("1pl"),
                )),
                predicate: None,
                locative: None,
                tense: ClauseTense::Present,
                negated: false,
            },
        ];
        let rendered: Vec<ClauseView> = specs
            .iter()
            .filter_map(|s| render_clause(world, variety, generation, s))
            .collect();
        if !rendered.is_empty() {
            texts.push(CorpusTextView {
                id: format!("memory-{pid}"),
                kind: "memory",
                title: format!("Remembrance of the {people_name}"),
                context: format!(
                    "Oral memory kept by speakers of {}.",
                    language_label(world, variety)
                ),
                generation: None,
                clauses: rendered,
            });
        }
    }

    // 4. Folk Proverb grounded in livelihood
    let livelihood = primary_people
        .map(|p| world.communities[p].livelihood)
        .unwrap_or(Livelihood::Farming);
    let (prov_s, prov_mod, prov_v, prov_o) = match livelihood {
        Livelihood::Farming => (
            pick(&["earth", "water", "rain"]).unwrap_or_else(|| "water".into()),
            Some("good"),
            pick(&["give", "make"]).unwrap_or_else(|| "give".into()),
            pick(&["grain", "seed", "food", "child"]).unwrap_or_else(|| "food".into()),
        ),
        Livelihood::Herding => (
            pick(&["grass", "water", "land"]).unwrap_or_else(|| "water".into()),
            Some("good"),
            pick(&["give", "make"]).unwrap_or_else(|| "give".into()),
            pick(&["cattle", "sheep", "dog", "food"]).unwrap_or_else(|| "dog".into()),
        ),
        Livelihood::Foraging => (
            pick(&["tree", "water", "night"]).unwrap_or_else(|| "water".into()),
            Some("old"),
            pick(&["give", "know"]).unwrap_or_else(|| "give".into()),
            pick(&["fish", "bird", "food"]).unwrap_or_else(|| "fish".into()),
        ),
    };
    let proverb_specs = [ClauseSpec {
        kind: ClauseKind::Transitive,
        subject: np(&prov_s, prov_mod, false, None),
        verb: Some(prov_v),
        object: Some(np(&prov_o, None, false, None)),
        predicate: None,
        locative: None,
        tense: ClauseTense::Present,
        negated: false,
    }];
    let prov_rendered: Vec<ClauseView> = proverb_specs
        .iter()
        .filter_map(|s| render_clause(world, variety, generation, s))
        .collect();
    if !prov_rendered.is_empty() {
        texts.push(CorpusTextView {
            id: format!("proverb-{variety}"),
            kind: "proverb",
            title: "Common Saying".into(),
            context: match livelihood {
                Livelihood::Farming => "A saying of settled fields.".into(),
                Livelihood::Herding => "A saying of open pasture.".into(),
                Livelihood::Foraging => "A saying of camp and woods.".into(),
            },
            generation: None,
            clauses: prov_rendered,
        });
    }

    // 5. Authored Inscriptions saved in `world.inscriptions`
    for (idx, ins) in world
        .inscriptions
        .iter()
        .enumerate()
        .filter(|(_, ins)| ins.variety == variety && ins.generation <= generation)
    {
        let rendered: Vec<ClauseView> = ins
            .clauses
            .iter()
            .filter_map(|s| render_clause(world, variety, generation, s))
            .collect();
        if !rendered.is_empty() {
            texts.push(CorpusTextView {
                id: format!("authored-{idx}"),
                kind: "authored",
                title: ins.title.clone(),
                context: format!(
                    "Inscribed by the author in year {}.",
                    ins.generation * YEARS
                ),
                generation: Some(ins.generation),
                clauses: rendered,
            });
        }
    }

    // Build composer vocabulary from living words in `v`.
    let mut pronouns = Vec::new();
    let mut nouns = Vec::new();
    let mut verbs = Vec::new();
    let mut modifiers = Vec::new();
    for slot in &v.lexicon.slots {
        let Some(dom) = slot.dominant() else { continue };
        let word = v.lexicon.get(dom);
        if word.form.segs.is_empty() {
            continue;
        }
        let meta = &world.concepts[slot.concept];
        let opt = VocabOption {
            concept: meta.id.to_string(),
            gloss: meta.gloss.to_string(),
            spelled: v.written_word(word),
        };
        if umran_sim::pronouns::is_pronoun(slot.concept) {
            pronouns.push(opt);
        } else {
            match meta.class {
                umran_sim::concepts::Class::Entity => nouns.push(opt),
                umran_sim::concepts::Class::Event => verbs.push(opt),
                umran_sim::concepts::Class::Property => modifiers.push(opt),
                _ => {}
            }
        }
    }
    nouns.sort_by(|a, b| a.gloss.cmp(&b.gloss));
    verbs.sort_by(|a, b| a.gloss.cmp(&b.gloss));
    modifiers.sort_by(|a, b| a.gloss.cmp(&b.gloss));

    let composed = draft.and_then(|d| render_clause(world, variety, generation, d));

    Ok(CorpusView {
        texts,
        vocabulary: ComposerVocabView {
            pronouns,
            nouns,
            verbs,
            modifiers,
            has_negation: has("not"),
            has_locative: has("in"),
        },
        composed,
    })
}

pub(super) fn possessive_token(
    v: &Variety,
    noun: &Form,
    gloss: &str,
    cell: &str,
    form: &Form,
) -> SampleToken {
    let state = v.grammar.possessor_agreement();
    let (joined, edge) = v
        .grammar
        .attach_possessor(noun, form, &v.morphology, v.stress());
    let mut token = SampleToken {
        text: v.spell(&joined),
        ipa: joined.ipa_stressed(v.stress()),
        gloss: String::new(),
    };
    let separator = if state.stage == AgreementStage::Clitic {
        "="
    } else {
        "-"
    };
    if state.stage == AgreementStage::Clitic {
        let left_vowels = (0..edge).filter(|&i| joined.is_vowel(i)).count();
        let part = |start: usize, end: usize, preceding: usize| Form {
            segs: joined.segs[start..end].to_vec(),
            boundaries: joined
                .boundaries
                .iter()
                .copied()
                .filter(|&b| b > start && b < end)
                .map(|b| b - start)
                .collect(),
            stress: joined
                .stress
                .and_then(|s| s.checked_sub(preceding))
                .filter(|&s| s < (start..end).filter(|&i| joined.is_vowel(i)).count()),
        };
        let left = part(0, edge, 0);
        let right = part(edge, joined.segs.len(), left_vowels);
        token.text = format!("{}={}", v.spell(&left), v.spell(&right));
        token.ipa = format!(
            "{}={}",
            left.ipa_stressed(v.stress()),
            right.ipa_stressed(v.stress())
        );
    }
    let label = agreement_gloss(cell);
    token.gloss = match state.side {
        Side::Prefix => format!("{label}.POSS{separator}{gloss}"),
        Side::Suffix => format!("{gloss}{separator}{label}.POSS"),
    };
    token
}

impl Bench {
    pub fn phrasebook(&mut self, generation: u32, variety: usize) -> Result<String, String> {
        let world = self.world(generation);
        if variety >= world.varieties.len() {
            return Err("No such language variety.".into());
        }
        to_json(&phrases_in_world(world, variety, world.generation))
    }

    pub fn corpus(
        &mut self,
        generation: u32,
        variety: usize,
        draft: &str,
    ) -> Result<String, String> {
        let parsed: Option<ClauseSpec> = if draft.trim().is_empty() {
            None
        } else {
            Some(
                serde_json::from_str(draft)
                    .map_err(|e| format!("Invalid clause specification: {e}"))?,
            )
        };
        let world = self.world(generation);
        let g = world.generation;
        to_json(&build_corpus(world, variety, g, parsed.as_ref())?)
    }
}

pub(crate) fn phrases_in_world(world: &World, variety: usize, generation: u32) -> Vec<Phrase> {
    let v = &world.varieties[variety];
    let script = active_script(world, variety);
    FRAMES
        .iter()
        .filter_map(|f| render(v, script, generation, f))
        .collect()
}

impl Note {
    fn says(self) -> &'static str {
        match self {
            Note::PossessiveClitic => "the owner is a clitic on the noun",
            Note::PossessiveAffix => "the owner is an affix on the noun",
            Note::PronounDropped => "the pronoun is left unsaid",
            Note::NounGenitive => "the noun takes the genitive",
            Note::ObjectMarked => "the object is marked",
            Note::ErgativeMarked => "the transitive agent takes the ergative",
            Note::Agreement => "the verb agrees",
        }
    }
}

/// Whether a character takes a column of its own in plain text.
pub(crate) fn wide(c: char) -> bool {
    !matches!(
        u32::from(c),
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF
    )
}

fn width(text: &str) -> usize {
    text.chars().filter(|&c| wide(c)).count()
}

fn format_interlinear_block(
    out: &mut String,
    number: usize,
    text: &str,
    ipa: &str,
    gloss: &[String],
    translation: &str,
    notes: &[Note],
) {
    const INDENT: usize = 6;
    let lines: [Vec<&str>; 3] = [
        text.split_whitespace().collect(),
        ipa.split_whitespace().collect(),
        gloss.iter().map(String::as_str).collect(),
    ];
    let columns = lines.iter().map(Vec::len).max().unwrap_or(0);
    let widths: Vec<usize> = (0..columns)
        .map(|column| {
            lines
                .iter()
                .filter_map(|line| line.get(column))
                .map(|word| width(word))
                .max()
                .unwrap_or(0)
        })
        .collect();
    out.push('\n');
    for (at, line) in lines.iter().enumerate() {
        let tag = if at == 0 {
            format!("({})", number)
        } else {
            String::new()
        };
        let mut row = format!("{tag:<INDENT$}");
        for (column, word) in line.iter().enumerate() {
            row.push_str(word);
            row.push_str(&" ".repeat(widths[column] - width(word) + 2));
        }
        out.push_str(row.trim_end());
        out.push('\n');
    }
    let indent = " ".repeat(INDENT);
    out.push_str(&format!("{indent}‘{translation}’\n"));
    if !notes.is_empty() {
        let note_strs: Vec<&str> = notes.iter().map(|note| note.says()).collect();
        out.push_str(&format!("{indent}Here {}.\n", note_strs.join("; ")));
    }
}

/// A language's phrasebook and corpus texts as interlinear text.
pub(crate) fn interlinear(world: &World, variety: usize) -> Result<String, String> {
    if variety >= world.varieties.len() {
        return Err("No such language variety.".into());
    }
    let mut out = format!(
        "The phrasebook of {}, year {}\n",
        language_label(world, variety),
        world.generation * YEARS
    );
    let phrases = phrases_in_world(world, variety, world.generation);
    if phrases.is_empty() {
        out.push_str("\nNo phrase can be said yet: the words are missing.\n");
    }
    let mut count = 0;
    for phrase in &phrases {
        count += 1;
        let said = &phrase.rendering;
        format_interlinear_block(
            &mut out,
            count,
            &said.text,
            &said.ipa,
            &said.gloss,
            said.translation,
            &phrase.notes,
        );
    }
    if let Ok(corpus) = build_corpus(world, variety, world.generation, None)
        && !corpus.texts.is_empty()
    {
        out.push_str("\nTexts and inscriptions\n");
        for text in &corpus.texts {
            out.push_str(&format!("\n— {} ({})\n", text.title, text.context));
            for clause in &text.clauses {
                count += 1;
                format_interlinear_block(
                    &mut out,
                    count,
                    &clause.text,
                    &clause.ipa,
                    &clause.gloss,
                    &clause.translation,
                    &clause.notes,
                );
            }
        }
    }
    Ok(out)
}

#[wasm_bindgen]
impl Workbench {
    pub fn phrasebook(&mut self, generation: u32, variety: f64) -> Result<String, JsValue> {
        self.bench
            .phrasebook(generation, entity_id(variety).map_err(fail)?)
            .map_err(fail)
    }

    pub fn corpus(
        &mut self,
        generation: u32,
        variety: f64,
        draft: &str,
    ) -> Result<String, JsValue> {
        self.bench
            .corpus(generation, entity_id(variety).map_err(fail)?, draft)
            .map_err(fail)
    }
}
#[wasm_bindgen]
impl ReadView {
    pub fn phrasebook(&mut self, generation: u32, variety: f64) -> Result<String, JsValue> {
        self.bench
            .borrow_mut()
            .phrasebook(generation, entity_id(variety).map_err(fail)?)
            .map_err(fail)
    }

    pub fn corpus(
        &mut self,
        generation: u32,
        variety: f64,
        draft: &str,
    ) -> Result<String, JsValue> {
        self.bench
            .borrow_mut()
            .corpus(generation, entity_id(variety).map_err(fail)?, draft)
            .map_err(fail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use umran_sim::Params;

    fn forced() -> Params {
        Params {
            possessive_case_rate: 1.0,
            possessive_fusion_rate: 1.0,
            possessive_drop_rate: 1.0,
            ..Params::static_society()
        }
    }
    fn evolve(world: &mut World, generation: u32) {
        let v = &mut world.varieties[0];
        let stress = v.stress();
        v.grammar.evolve(
            7,
            0,
            generation,
            &mut v.lexicon,
            &v.morphology,
            stress,
            &forced(),
        );
        world.generation = generation;
    }

    #[test]
    fn every_frame_renders_from_catalog_words_and_omits_missing_forms() {
        let mut world = crate::tests::grammar_world(GrammarChoice::Suffix, WordOrder::SOV);
        let v = &mut world.varieties[0];
        for frame in FRAMES {
            for word in frame.words {
                assert!(by_id(word.concept).is_some(), "{}", word.concept);
            }
            let p =
                render(v, None, 0, frame).unwrap_or_else(|| panic!("missing frame {}", frame.id));
            assert!(!p.rendering.text.is_empty());
            assert!(!p.rendering.ipa.is_empty());
            assert!(!p.rendering.gloss.is_empty());
            assert_eq!(p.rendering.translation, frame.translation);
        }
        let see = v.lexicon.word_for(by_id("see").unwrap()).unwrap().id;
        v.lexicon
            .get_mut(see)
            .paradigms
            .retain(|p| p.category != Category::Past);
        assert!(render_id(v, 0, "see-past").is_none());
        assert!(render_id(v, 0, "see-future").is_some());
        v.lexicon.slot_mut(by_id("house").unwrap()).variants.clear();
        assert!(render_id(v, 0, "my-house").is_none());
        assert!(render_id(v, 0, "your-father").is_some());
    }

    #[test]
    fn ergative_alignment_and_clause_composer_render_cleanly() {
        let mut world = crate::tests::grammar_world(GrammarChoice::Suffix, WordOrder::SOV);
        world.varieties[0].grammar.alignment = Alignment::Ergative;
        world.adopt_script_for(0, Some(0), None);

        let trans = ClauseSpec {
            kind: ClauseKind::Transitive,
            subject: NounPhraseSpec {
                concept: "person".into(),
                modifier: Some("good".into()),
                plural: false,
                possessor: None,
                possessor_plural: false,
            },
            verb: Some("see".into()),
            object: Some(NounPhraseSpec {
                concept: "dog".into(),
                modifier: None,
                plural: false,
                possessor: None,
                possessor_plural: false,
            }),
            predicate: None,
            locative: Some(NounPhraseSpec {
                concept: "mountain".into(),
                modifier: None,
                plural: false,
                possessor: None,
                possessor_plural: false,
            }),
            tense: ClauseTense::Past,
            negated: true,
        };
        let rendered = render_clause(&world, 0, 0, &trans).unwrap();
        assert!(rendered.gloss.iter().any(|g| g == "person-ERG"));
        assert!(rendered.gloss.iter().any(|g| g == "dog"));
        assert!(rendered.gloss.iter().any(|g| g == "NEG"));
        assert!(rendered.gloss.iter().any(|g| g == "LOC"));
        assert!(
            rendered
                .script_words
                .as_ref()
                .is_some_and(|w| !w.is_empty())
        );

        let intrans = ClauseSpec {
            kind: ClauseKind::Intransitive,
            subject: NounPhraseSpec {
                concept: "person".into(),
                modifier: None,
                plural: false,
                possessor: None,
                possessor_plural: false,
            },
            verb: Some("go".into()),
            object: None,
            predicate: None,
            locative: None,
            tense: ClauseTense::Past,
            negated: false,
        };
        let intrans_r = render_clause(&world, 0, 0, &intrans).unwrap();
        // Intransitive S in ergative alignment is unmarked absolutive.
        assert!(intrans_r.gloss.iter().any(|g| g == "person"));
        assert!(!intrans_r.gloss.iter().any(|g| g.contains("ERG")));

        let corpus = build_corpus(&world, 0, 0, Some(&trans)).unwrap();
        assert!(!corpus.texts.is_empty());
        assert!(corpus.composed.is_some());
    }

    #[test]
    fn possession_frames_follow_order_clitic_affix_and_drop() {
        for order in [PossessorOrder::Before, PossessorOrder::After] {
            let mut world = crate::tests::grammar_world(GrammarChoice::Suffix, WordOrder::SOV);
            world.varieties[0].grammar.possessor = order;
            let free = render_id(&world.varieties[0], 0, "my-house").unwrap();
            assert_eq!(
                free.rendering.gloss,
                if order == PossessorOrder::Before {
                    vec!["1SG", "house"]
                } else {
                    vec!["house", "1SG"]
                }
            );
            assert!(free.notes.is_empty());
            evolve(&mut world, 1);
            let clitic = render_id(&world.varieties[0], 1, "my-house").unwrap();
            assert_eq!(
                clitic.rendering.gloss,
                [if order == PossessorOrder::Before {
                    "1SG.POSS=house"
                } else {
                    "house=1SG.POSS"
                }]
            );
            assert!(clitic.notes.contains(&Note::PossessiveClitic));
            assert_eq!(clitic.rendering.text.matches('=').count(), 1);
            evolve(&mut world, 9);
            let affix = render_id(&world.varieties[0], 9, "my-house").unwrap();
            assert_eq!(affix.rendering.gloss.len(), 2);
            assert!(affix.notes.contains(&Note::PossessiveAffix));
            assert!(!affix.notes.contains(&Note::PronounDropped));
            evolve(&mut world, 10);
            let dropped = render_id(&world.varieties[0], 10, "my-house").unwrap();
            assert_eq!(dropped.rendering.gloss.len(), 1);
            assert!(dropped.notes.contains(&Note::PronounDropped));
            let view = serde_json::to_value(grammar_view(&world, 0)).unwrap();
            assert_eq!(view["possessorAgreement"]["stage"], "affix");
            assert_eq!(view["possessorAgreement"]["role"], "possessor");
            assert!(
                view["possessorAgreement"]["cells"]
                    .as_array()
                    .unwrap()
                    .len()
                    >= 6
            );
            assert!(!view["sample"]["possessive"].is_null());
            let events = annals(&world);
            assert_eq!(
                events
                    .iter()
                    .filter(|e| e.grammar.as_ref().is_some_and(|g| {
                        let g = serde_json::to_value(g).unwrap();
                        g["event"] == "agreement" && g["role"] == "possessor"
                    }))
                    .count(),
                3
            );
        }
    }

    #[test]
    fn facade_phrasebook_and_genitive_story_are_read_only() {
        let mut bench = Bench::load(
            &serde_json::to_string(
                &umran_sim::Chronicle::new(21, umran_sim::MapSize::Small).recipe(),
            )
            .unwrap(),
        )
        .unwrap();
        assert!(bench.phrasebook(0, 0).is_err());
        let mut history = umran_sim::Chronicle::new(21, umran_sim::MapSize::Small);
        history
            .act(umran_sim::Action::Found {
                naming: umran_sim::Naming::People,
                design: umran_sim::LanguageDesign::preset("familiar", 7).unwrap(),
                seed: 7,
                power: 0.5,
                openness: 0.5,
                region: None,
                livelihood: None,
                ethos: None,
            })
            .unwrap();
        let recipe = serde_json::to_string(&history.recipe()).unwrap();
        let mut bench = Bench::load(&recipe).unwrap();
        let before = bench.save().unwrap();
        let phrases: serde_json::Value =
            serde_json::from_str(&bench.phrasebook(0, 0).unwrap()).unwrap();
        assert!(
            phrases
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["id"] == "my-house" && p["gloss"].is_array())
        );
        let story: serde_json::Value =
            serde_json::from_str(&bench.grammar_story(0, 0, "genitive").unwrap()).unwrap();
        assert_eq!(story["agreement"]["role"], "possessor");
        assert_eq!(story["agreement"]["stage"], "none");
        assert_eq!(bench.save().unwrap(), before);
    }

    #[test]
    fn translations_use_primary_headwords_irregular_verbs_and_one_based_classes() {
        let mut world = crate::tests::grammar_world(GrammarChoice::Suffix, WordOrder::SOV);
        let v = &mut world.varieties[0];
        let peace = render_id(v, 0, "peace").unwrap();
        assert_eq!(peace.rendering.gloss, vec!["peace"]);

        let spec = ClauseSpec {
            kind: ClauseKind::Transitive,
            subject: NounPhraseSpec {
                concept: "chief".into(),
                modifier: None,
                plural: false,
                possessor: None,
                possessor_plural: false,
            },
            verb: Some("bite".into()),
            object: Some(NounPhraseSpec {
                concept: "child".into(),
                modifier: None,
                plural: true,
                possessor: None,
                possessor_plural: false,
            }),
            predicate: None,
            locative: Some(NounPhraseSpec {
                concept: "land".into(),
                modifier: None,
                plural: false,
                possessor: None,
                possessor_plural: false,
            }),
            tense: ClauseTense::Past,
            negated: false,
        };
        let rendered = render_clause(&world, 0, 0, &spec).unwrap();
        assert_eq!(
            rendered.translation,
            "The chief bit the children in the land."
        );
        assert!(!rendered.gloss.iter().any(|g| g == "DEM.CL0"));
        assert_eq!(
            english_verb("to cry", ClauseTense::Past, false, true),
            "cried"
        );
        assert_eq!(
            english_verb("to die", ClauseTense::Progressive, false, true),
            "is dying"
        );
    }
}
