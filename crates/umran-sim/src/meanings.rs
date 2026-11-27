//! Author-defined meanings and words in a world's replay.
use crate::coinage::{Coinage, CoinageKind, Part};
use crate::provenance::LoanCause;
use crate::rng::{key, stream};
use crate::{
    ConceptId, Form, LexemeId, Meaning, MeaningError, Origin, Relation, Root, RootError, World,
    WorldEvent,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "how",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum WordBuild {
    Compound { modifier: String, head: String },
    Derived { base: String, relation: Relation },
    Loan { from: usize, source_concept: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WordError {
    Root(RootError),
    Pronoun,
    Dead,
}

impl World {
    pub fn define_meaning(&mut self, meaning: Meaning) -> Result<ConceptId, MeaningError> {
        let concept = self.concepts.append(meaning)?;
        for variety in &mut self.varieties {
            variety.lexicon.extend(&self.concepts);
        }
        self.events
            .push((self.generation, WorldEvent::MeaningDefined { concept }));
        Ok(concept)
    }

    pub fn check_word(&self, variety: usize, root: &Root) -> Result<(ConceptId, Form), WordError> {
        let concept = self
            .concepts
            .by_id(&root.concept)
            .ok_or(WordError::Root(RootError::UnknownConcept))?;
        if crate::pronouns::is_pronoun(concept) {
            return Err(WordError::Pronoun);
        }
        if !self
            .communities
            .iter()
            .any(|c| c.living() && c.variety == variety)
        {
            return Err(WordError::Dead);
        }
        let speech = &self.varieties[variety];
        let form = root.form().map_err(WordError::Root)?;
        let (consonants, vowels) = speech.inventory();
        if let Some(phone) = form
            .phones()
            .find(|p| !consonants.contains(p) && !vowels.contains(p))
        {
            return Err(WordError::Root(RootError::OutsideInventory(
                crate::CATALOG.get(phone).ipa().into(),
            )));
        }
        Ok((concept, form))
    }

    pub fn give_word(&mut self, variety: usize, root: &Root) -> Result<LexemeId, WordError> {
        let (concept, form) = self.check_word(variety, root)?;
        let lexicon = &mut self.varieties[variety].lexicon;
        let word = lexicon.coin(form, Origin::Authored, concept, self.generation);
        lexicon.get_mut(word).authored = true;
        // Keep incumbents in competition, but make the author's form dominant now.
        lexicon.slot_mut(concept).introduce(word, 0.75);
        self.varieties[variety].sync_grammar(self.generation);
        self.events.push((
            self.generation,
            WorldEvent::WordAuthored {
                variety,
                concept,
                word,
            },
        ));
        Ok(word)
    }

    pub fn preview_word_build(
        &self,
        variety: usize,
        concept_name: &str,
        build: &WordBuild,
    ) -> Result<(ConceptId, Form, Origin, Option<Coinage>), String> {
        let concept = self
            .concepts
            .by_id(concept_name)
            .ok_or_else(|| format!("unknown meaning '{concept_name}'"))?;
        if crate::pronouns::is_pronoun(concept) {
            return Err("pronouns are not built this way".into());
        }
        let recipient = self
            .communities
            .iter()
            .position(|c| c.living() && c.variety == variety)
            .ok_or_else(|| "no one speaks this language now".to_string())?;
        let speech = &self.varieties[variety];
        match build {
            WordBuild::Compound { modifier, head } => {
                let m_id = self
                    .concepts
                    .by_id(modifier)
                    .ok_or_else(|| format!("unknown modifier meaning '{modifier}'"))?;
                let h_id = self
                    .concepts
                    .by_id(head)
                    .ok_or_else(|| format!("unknown head meaning '{head}'"))?;
                let m = speech
                    .lexicon
                    .word_for(m_id)
                    .ok_or_else(|| format!("this language has no word for '{modifier}'"))?;
                let h = speech
                    .lexicon
                    .word_for(h_id)
                    .ok_or_else(|| format!("this language has no word for '{head}'"))?;
                let form = speech.morphology.compound(&m.form, &h.form);
                if form.vowel_count() == 0 {
                    return Err("the built form has no vowel".into());
                }
                Ok((
                    concept,
                    form,
                    Origin::Compound {
                        modifier: m.id,
                        head: h.id,
                    },
                    Some(Coinage {
                        parts: vec![
                            Part {
                                concept: m_id,
                                form: m.form.clone(),
                            },
                            Part {
                                concept: h_id,
                                form: h.form.clone(),
                            },
                        ],
                        kind: CoinageKind::Compound,
                        generation: self.generation,
                        from: None,
                        opaque_since: None,
                    }),
                ))
            }
            WordBuild::Derived { base, relation } => {
                let b_id = self
                    .concepts
                    .by_id(base)
                    .ok_or_else(|| format!("unknown base meaning '{base}'"))?;
                let b = speech
                    .lexicon
                    .word_for(b_id)
                    .ok_or_else(|| format!("this language has no word for '{base}'"))?;
                let root = speech.lexicon.root_skeleton(b.id);
                let form = speech
                    .morphology
                    .derive(&b.form, root, *relation)
                    .ok_or_else(|| "this language has no builder for that relation".to_string())?;
                if form.vowel_count() == 0 {
                    return Err("the built form has no vowel".into());
                }
                Ok((
                    concept,
                    form,
                    Origin::Derived {
                        base: b.id,
                        relation: *relation,
                    },
                    Some(Coinage {
                        parts: vec![Part {
                            concept: b_id,
                            form: b.form.clone(),
                        }],
                        kind: CoinageKind::Derived,
                        generation: self.generation,
                        from: None,
                        opaque_since: None,
                    }),
                ))
            }
            WordBuild::Loan {
                from,
                source_concept,
            } => {
                if *from == variety {
                    return Err("choose another language to borrow from".into());
                }
                let donor = self
                    .varieties
                    .get(*from)
                    .ok_or_else(|| format!("unknown donor language {from}"))?;
                let src_id = self
                    .concepts
                    .by_id(source_concept)
                    .ok_or_else(|| format!("unknown source meaning '{source_concept}'"))?;
                let src = donor.lexicon.word_for(src_id).ok_or_else(|| {
                    format!(
                        "{} has no word for '{source_concept}'",
                        self.language_title(*from)
                    )
                })?;
                let mut rng = stream(
                    self.seed,
                    &[
                        key("authored loan"),
                        variety as u64,
                        *from as u64,
                        u64::from(self.generation),
                        key(concept_name),
                    ],
                );
                let form = self.ear(variety).adapt(&src.form, 0.0, &mut rng);
                if form.vowel_count() == 0 {
                    return Err("the adapted loan has no vowel".into());
                }
                let cause = if self
                    .states
                    .iter()
                    .any(|s| s.classical.is_some_and(|c| c.variety == *from))
                {
                    LoanCause::Classical {
                        classical: *from,
                        recipient,
                    }
                } else if let Some(donor_people) = self
                    .communities
                    .iter()
                    .position(|c| c.living() && c.variety == *from)
                    .or_else(|| self.communities.iter().position(|c| c.variety == *from))
                {
                    if let Some(contact) = self.contacts.iter().find(|k| {
                        (k.a == donor_people && k.b == recipient)
                            || (k.a == recipient && k.b == donor_people)
                    }) {
                        self.contact_loan_cause(contact, donor_people, recipient)
                    } else {
                        LoanCause::Coinage {
                            donor: donor_people,
                            recipient,
                        }
                    }
                } else {
                    LoanCause::Unrecorded
                };
                Ok((
                    concept,
                    form,
                    Origin::Borrowed {
                        from: *from,
                        source: src.id,
                        cause,
                    },
                    None,
                ))
            }
        }
    }

    pub fn build_word(
        &mut self,
        variety: usize,
        concept_name: &str,
        build: &WordBuild,
    ) -> Result<LexemeId, String> {
        let (concept, form, origin, coined) =
            self.preview_word_build(variety, concept_name, build)?;
        let borrowed = match origin {
            Origin::Borrowed {
                from,
                source,
                cause,
            } => Some((
                from,
                self.varieties[from].lexicon.get(source).form.clone(),
                cause,
            )),
            _ => None,
        };
        let lexicon = &mut self.varieties[variety].lexicon;
        let word = lexicon.coin(form, origin, concept, self.generation);
        let lexeme = lexicon.get_mut(word);
        lexeme.authored = true;
        lexeme.coined = coined;
        if let Some((from, donor_form, cause)) = borrowed {
            lexeme.log.push(crate::Entry {
                generation: self.generation,
                event: crate::Event::Borrowed {
                    from,
                    source: donor_form,
                    cause,
                },
            });
        }
        lexicon.slot_mut(concept).introduce(word, 0.75);
        self.varieties[variety].sync_grammar(self.generation);
        self.events.push((
            self.generation,
            WorldEvent::WordAuthored {
                variety,
                concept,
                word,
            },
        ));
        Ok(word)
    }
}
