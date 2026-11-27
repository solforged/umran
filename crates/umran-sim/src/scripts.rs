//! Writing systems: alphabets, abjads, abugidas, and syllabaries that arise
//! at court cities or by the author's hand and diffuse with `Craft::Writing`
//! and scriptural faiths. Glyphs map catalog phonemes onto deterministic
//! calligraphic stroke vectors so every script renders without external fonts.

use crate::form::Form;
use crate::phoneme::{CATALOG, PhonemeId};
use crate::profile::MorphologyKind;
use crate::rng::{index, key, stream, weighted_index};
use crate::world::World;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ScriptKind {
    /// Separate letters for consonants and vowels (Greek, Latin, Runic).
    Alphabet,
    /// Consonant letters with initial and long-vowel matres (Phoenician, Aramaic).
    Abjad,
    /// Consonant letters with an inherent vowel and vowel marks (Brahmi, Ge'ez).
    Abugida,
    /// Unit signs for CV/V syllables plus coda marks (Linear B, Kana).
    Syllabary,
}

impl ScriptKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Alphabet => "alphabet",
            Self::Abjad => "abjad",
            Self::Abugida => "abugida",
            Self::Syllabary => "syllabary",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScriptDirection {
    #[default]
    Ltr,
    Rtl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Ductus {
    /// Angular, incised strokes cut into stone or wood.
    Chiselled,
    /// Slanted, hooked strokes drawn with a reed pen.
    Reed,
    /// Characters suspended beneath a horizontal head-bar.
    Barred,
    /// Curved bowls and loops scratched on palm leaf or parchment.
    Rounded,
}

impl Ductus {
    pub const ALL: [Self; 4] = [Self::Chiselled, Self::Reed, Self::Barred, Self::Rounded];

    pub fn label(self) -> &'static str {
        match self {
            Self::Chiselled => "chiselled",
            Self::Reed => "reed-drawn",
            Self::Barred => "head-barred",
            Self::Rounded => "rounded",
        }
    }

    fn pool_range(self) -> std::ops::Range<usize> {
        match self {
            Self::Chiselled => 0..24,
            Self::Reed => 24..48,
            Self::Barred => 48..72,
            Self::Rounded => 72..96,
        }
    }
}

/// 96 calligraphic base glyphs in a `0 0 12 16` viewBox (baseline y=13, cap y=3),
/// grouped in four 24-glyph ductus families.
pub const BASE_PATHS: &[&str] = &[
    // 0..24 Chiselled (epigraphic / runic / Sabaean / Old Turkic angular strokes)
    "M6 3 V13 M3 5.5 L6 3 L9 5.5",
    "M3.5 3 V13 M3.5 4.5 L9 7.5 L3.5 10.5",
    "M6 3 V13 M2.5 5.5 L6 8.5 L9.5 5.5",
    "M6 3 V13 M2.5 10.5 L6 7.5 L9.5 10.5",
    "M4 3 V13 M4 4.5 L9.5 7 M4 8.5 L9.5 11",
    "M8.5 3 V13 M8.5 4 L3 7.5 L8.5 11",
    "M6 3 L10 8 L6 13 L2 8 Z",
    "M6 3 L9.5 6.5 L6 10 L2.5 6.5 Z M6 10 V13",
    "M3 3 L9 13 V3 L3 13 Z",
    "M2.5 12.5 L6 3.5 L9.5 12.5 M4.5 12.5 L6 8.5 L7.5 12.5",
    "M3.5 3 L8.5 6.5 L3.5 9.5 L8.5 13",
    "M8.5 3 L3.5 6.5 L8.5 9.5 L3.5 13",
    "M3 3 H9 V8 H3 Z M6 8 V13",
    "M4 3 V13 M8 3 V8 L4 11",
    "M6 3 V13 M3 3 H9 M3 3 L4.5 6 M9 3 L7.5 6",
    "M6 3 V13 M3 5 L9 11",
    "M6 3 V13 M9 5 L3 11",
    "M3 3 V13 M3 5.5 L9 3.5 M3 9.5 L9 7.5",
    "M6 3 L9.5 9.5 H2.5 Z M3 13 H9",
    "M2.5 3.5 H9.5 L6 10 Z M6 10 V13",
    "M3.5 3 V13 M8.5 3 V13 M3.5 5.5 L8.5 9.5",
    "M2.5 7 L6 3 L9.5 7 M6 3 V13 M4 11 H8",
    "M4 13 V3 L9.5 5.5 L6 8.5 L9.5 13",
    "M2.5 6 L6 3 L9.5 6 M2.5 11.5 L6 8.5 L9.5 11.5",
    // 24..48 Reed (Aramaic / Syriac / Nabataean / Avestan curves & hooks)
    "M8.5 3.5 Q3 4 3.5 8.5 Q4 13 9 12.5",
    "M3 4 Q8.5 3.5 8 8.5 Q7.5 13 3 12.5 M6 8 H9.5",
    "M3 12.5 Q3.5 4 7.5 4 Q10 4 9 8.5 L6 13",
    "M9 3.5 L4.5 11.5 Q3.5 13 2.5 11.5 M4.5 6.5 H8.5",
    "M2.5 6 Q6 2.5 9.5 6 Q8.5 12.5 3.5 13",
    "M4 3.5 V10.5 Q4 13 7 13 Q9.5 13 9.5 9.5",
    "M2.5 12.5 Q5 4 6 4 Q7 4 9.5 12.5 M4 9.5 Q6 7.5 8 9.5",
    "M8.5 3.5 V12.5 Q5 13 3 10.5 Q2.5 7.5 6.5 7",
    "M3 4.5 Q6 8 9 4.5 M6 7 V13",
    "M3 10.5 Q3 4 7.5 4 Q9.5 4 9.5 7 Q9.5 10 5.5 10 L9 13",
    "M2.5 4.5 Q6 3 6.5 6.5 Q7 10 3.5 12.5 M6.5 7 Q9.5 7.5 9.5 12.5",
    "M3.5 3.5 Q9 3.5 8.5 7.5 Q8 11 4.5 12.5 L2.5 11",
    "M2.5 11.5 Q5.5 13 8.5 10 Q10 7.5 7.5 3.5",
    "M3 4 Q7 3.5 8.5 6 Q9.5 8.5 5 9 Q2.5 9.5 4 12.5 H9",
    "M8.5 3.5 Q5.5 6 5.5 12.5 M2.5 5.5 Q5.5 8 8.5 9.5",
    "M2.5 4.5 Q4 10.5 9.5 9.5 M5.5 3.5 Q6 7.5 9.5 6.5",
    "M4.5 3.5 Q3 8 4 12.5 Q7.5 13 9.5 10.5 M4 7.5 Q7.5 6.5 9 4.5",
    "M9.5 11.5 Q6.5 13 3.5 10 Q2 7.5 4.5 3.5 M4 8 H8",
    "M8.5 3.5 Q4 4.5 3 8 Q2.5 11.5 6.5 11 L9.5 13",
    "M2.5 5 Q6 3 9.5 5 M4.5 4.5 Q3.5 10 7.5 12.5",
    "M6 3.5 Q9.5 6 6.5 9.5 Q4 12 3 13 M6 3.5 Q3 6 5.5 8.5",
    "M2.5 4 H7.5 Q9.5 4 8.5 7.5 Q7.5 11 3.5 12.5 M5 7.5 L9 12.5",
    "M3.5 3.5 Q2.5 9 5.5 12.5 M7.5 3.5 Q6.5 9 9.5 12.5",
    "M3 8 Q6 3.5 9 8 Q6 12.5 3 8 M6 8 L9.5 12.5",
    // 48..72 Barred (Brahmi / Devanagari / Tibetan head-bar)
    "M1.5 3.5 H10.5 M6 3.5 V13 M6 7.5 Q2.5 7.5 3 10.5 Q3.5 12.5 6 11",
    "M1.5 3.5 H10.5 M4 3.5 V11 Q4 13 6.5 13 Q9 13 9 9.5 V3.5",
    "M1.5 3.5 H10.5 M8.5 3.5 V13 M8.5 6.5 Q3.5 6 3.5 9.5 Q3.5 12.5 8.5 11.5",
    "M1.5 3.5 H10.5 M3.5 3.5 Q3.5 9 6.5 9 Q9 9 9 6 V13",
    "M1.5 3.5 H10.5 M5 3.5 L3 8.5 Q5.5 13 9 11.5 V3.5",
    "M1.5 3.5 H10.5 M6 3.5 V8.5 Q3 8.5 3 11 Q3 13 6.5 13 Q9.5 13 9.5 10",
    "M1.5 3.5 H10.5 M3.5 3.5 V13 M3.5 8 H8.5 V13",
    "M1.5 3.5 H10.5 M8 3.5 Q3 5.5 3.5 9.5 Q4 13 8.5 12.5",
    "M1.5 3.5 H10.5 M4 3.5 L8.5 8.5 L4 13",
    "M1.5 3.5 H10.5 M5 3.5 V13 M8.5 3.5 V10.5",
    "M1.5 3.5 H10.5 M4 3.5 V13 M4 7 Q9 7 9 9.8 Q9 12.5 4 11.5",
    "M1.5 3.5 H10.5 M7.5 3.5 Q3.5 5 3.5 7.5 Q3.5 9.5 8 10 Q9 12.5 4 13",
    "M1.5 3.5 H10.5 M3.5 3.5 L6 9.5 L8.5 3.5 M6 9.5 V13",
    "M1.5 3.5 H10.5 M6 3.5 V13 M3 8 Q6 6 9 8",
    "M1.5 3.5 H10.5 M3 3.5 Q3 9 6 8.5 M8.5 3.5 V13",
    "M1.5 3.5 H10.5 M3.5 12.5 V8.5 Q3.5 5.5 6 5.5 Q8.5 5.5 8.5 8.5 V12.5",
    "M1.5 3.5 H10.5 M3.5 3.5 Q3.5 8.5 6 8.5 Q8.5 8.5 8.5 3.5 M6 8.5 Q6 12.5 9.5 12.5",
    "M1.5 3.5 H10.5 M4 3.5 V11.5 Q4 13 7 12 M4 7.5 H9",
    "M1.5 3.5 H10.5 M8.5 3.5 L3.5 8.5 L8.5 13",
    "M1.5 3.5 H10.5 M8 3.5 V13 M3.5 3.5 V9.5 Q3.5 12 6 11.5 L8 9.5",
    "M1.5 3.5 H10.5 M3 3.5 V10.5 M6 3.5 V13 M9 3.5 V10.5",
    "M1.5 3.5 H10.5 M4.5 3.5 Q8.5 5.5 8 8.5 Q7.5 11.5 3.5 10.5 L7.5 13",
    "M1.5 3.5 H10.5 M6 4.5 L9 8.5 L6 12.5 L3 8.5 Z",
    "M1.5 3.5 H10.5 M4 3.5 V8.5 Q4 12 9.5 12.5 M8.5 3.5 V9",
    // 72..96 Rounded (Georgian / Burmese / Sinhala / Pallava bowls & arches)
    "M3 12.5 V7 Q3 3.5 6 3.5 Q9 3.5 9 7 V12.5",
    "M8.5 5.5 Q6 2.5 3.5 5.5 Q2 9 4.5 12 Q7.5 13.5 9.5 10.5",
    "M3.5 4 Q8.5 4 8.5 6.8 Q8.5 8.5 5.5 8.5 Q9 8.5 9 11.2 Q9 13 3.5 13",
    "M3 5.5 Q3 3.5 5.5 3.5 Q8 3.5 8 6.5 V13 M8 9 Q4 9 4 11.5 Q4 13 7 13",
    "M6 3.5 Q9.5 3.5 9.5 8.2 Q9.5 13 6 13 Q2.5 13 2.5 8.2 Q2.5 3.5 6 3.5 M6 6.5 V10",
    "M3 3.5 Q3 9.5 6 9.5 Q9 9.5 9 3.5 M6 9.5 V13",
    "M3 13 Q2.5 6 6 4 Q9.5 6 9 13 M4 10.5 Q6 8.5 8 10.5",
    "M8.5 3.5 Q4 3.5 4 7.5 Q4 10.5 7 10.5 Q9.5 10.5 9.5 12.5 Q9.5 13.5 4.5 13",
    "M3 8 Q3 3.5 6.5 3.5 Q9.5 3.5 9.5 7 Q9.5 10 6.5 10 V13",
    "M3.5 13 V6.5 Q3.5 3.5 6 3.5 Q8.5 3.5 8.5 6.5 Q8.5 9.5 5.5 9.5",
    "M2 8.5 Q2 12.5 4.2 12.5 Q6 12.5 6 8.5 Q6 12.5 7.8 12.5 Q10 12.5 10 8.5 Q10 4.5 7.5 4.5",
    "M2 12.5 V7.5 Q2 4.5 4 4.5 Q6 4.5 6 7.5 V12.5 M6 7.5 Q6 4.5 8 4.5 Q10 4.5 10 7.5 V12.5",
    "M6 3.5 Q9.5 7.5 8.5 11 Q6 13.5 3.5 11 Q2.5 7.5 6 3.5",
    "M6 13 Q9.5 9 8.5 5.5 Q6 3 3.5 5.5 Q2.5 9 6 13",
    "M3 6.5 Q3 3.5 6 3.5 Q9 3.5 9 6.5 Q9 9.5 6 9.5 Q3 9.5 3 11.5 Q3 13 8.5 13",
    "M3.5 3.5 Q2.5 12.5 6 12.5 Q9.5 12.5 8.5 3.5 M4.5 7 Q6 8.5 7.5 7",
    "M9 12.5 V7 Q9 3.5 6 3.5 Q3 3.5 3 7 Q3 10 6 10",
    "M6 3.5 Q8.5 3.5 8.5 6 Q8.5 8.2 6 8.2 Q3.5 8.2 3.5 6 Q3.5 3.5 6 3.5 M6 8.2 Q9 8.2 9 10.8 Q9 13 6 13 Q3 13 3 10.8 Q3 8.2 6 8.2",
    "M3 4.5 Q6 3 9 4.5 M6 3.8 V8 Q9 8 9 10.5 Q9 13 6 13 Q3 13 3 10.5 Q3 8 6 8",
    "M9 8 Q9 3.5 5.5 3.5 Q2.5 3.5 2.5 8 Q2.5 12.5 6.5 12.5 Q9.5 12.5 9.5 9.5 Q9.5 7 6.5 7 Q4.5 7 4.5 9",
    "M2.5 9 Q2.5 4 5.5 4 Q8.5 4 8.5 7.5 M5.5 7.5 Q9.5 7.5 9.5 10.5 Q9.5 13 5.5 13 Q2.5 13 2.5 10.5",
    "M3 3.5 Q9 5 9 8.2 Q9 11.5 3 13 M3 8.2 Q6 6.5 9 8.2",
    "M2.5 5.5 Q2.5 3.5 4.5 3.5 Q6 3.5 6 5.5 Q6 3.5 7.5 3.5 Q9.5 3.5 9.5 5.5 Q9.5 12.5 6 12.5 Q2.5 12.5 2.5 5.5",
    "M6 3.5 Q3 3.5 3 6.5 Q3 9 6 9 V12.5 Q8.5 13 9.5 11",
];

/// Diacritic paths in the same `0 0 12 16` viewBox for vowel marks, virama, and length.
pub const MARK_PATHS: &[&str] = &[
    "M4.5 1.8 L7.5 0.6",               // 0: acute/front hook above
    "M4 1.2 Q6 -0.2 8 1.2",            // 1: arch above
    "M5.2 1.2 A0.9 0.9 0 1 0 6.8 1.2", // 2: ring/dot above
    "M4 14.4 Q6 15.8 8 14.4",          // 3: bowl below
    "M6 13.8 L4.5 15.4",               // 4: hook below
    "M3.5 1.4 H8.5",                   // 5: macron/bar above
    "M7.5 1.8 L4.5 0.6",               // 6: grave/back hook above
    "M3.8 1.6 L6 0.4 L8.2 1.6",        // 7: chevron above
    "M3.8 14.2 L6 15.5 L8.2 14.2",     // 8: wedge below
    "M4.2 1.2 H5.2 M6.8 1.2 H7.8",     // 9: twin dots above
];
pub const VIRAMA_PATH: &str = "M7.5 13.6 L10 15.2";
pub const GEMINATE_PATH: &str = "M4.5 14.8 H7.5";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EncodedGlyph {
    pub base: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<u8>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub virama: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub long: bool,
}

impl EncodedGlyph {
    pub fn base_path(self) -> &'static str {
        BASE_PATHS[usize::from(self.base) % BASE_PATHS.len()]
    }
    pub fn mark_path(self) -> Option<&'static str> {
        self.mark
            .map(|m| MARK_PATHS[usize::from(m) % MARK_PATHS.len()])
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Script {
    pub id: usize,
    pub family: usize,
    pub parent: Option<usize>,
    pub variety: usize,
    pub inventor: Option<usize>,
    pub born: u32,
    pub kind: ScriptKind,
    pub direction: ScriptDirection,
    pub ductus: Ductus,
    pub inherent_vowel: Option<PhonemeId>,
    pub carrier: u8,
    pub consonants: BTreeMap<u16, u8>,
    pub vowels: BTreeMap<u16, u8>,
}

impl Script {
    /// Encodes one phonological `Form` into script glyphs according to this
    /// writing system's structural rules.
    pub fn encode(&self, form: &Form) -> Vec<EncodedGlyph> {
        if form.segs.is_empty() {
            return Vec::new();
        }
        match self.kind {
            ScriptKind::Alphabet => form
                .segs
                .iter()
                .map(|seg| EncodedGlyph {
                    base: self.glyph_for(seg.phone),
                    mark: None,
                    virama: false,
                    long: seg.long,
                })
                .collect(),
            ScriptKind::Abjad => {
                let mut out = Vec::new();
                for (i, seg) in form.segs.iter().enumerate() {
                    if CATALOG.get(seg.phone).is_vowel() {
                        if i == 0 {
                            out.push(EncodedGlyph {
                                base: self.carrier,
                                mark: Some(self.vowel_mark(seg.phone)),
                                virama: false,
                                long: seg.long,
                            });
                        } else if seg.long {
                            // Long vowels write a mater lectionis letter.
                            out.push(EncodedGlyph {
                                base: self.glyph_for(seg.phone),
                                mark: None,
                                virama: false,
                                long: false,
                            });
                        }
                    } else {
                        out.push(EncodedGlyph {
                            base: self.glyph_for(seg.phone),
                            mark: None,
                            virama: false,
                            long: seg.long,
                        });
                    }
                }
                if out.is_empty() {
                    out.push(EncodedGlyph {
                        base: self.carrier,
                        mark: Some(self.vowel_mark(form.segs[0].phone)),
                        virama: false,
                        long: form.segs[0].long,
                    });
                }
                out
            }
            ScriptKind::Abugida => {
                let mut out = Vec::new();
                let mut i = 0;
                while i < form.segs.len() {
                    let seg = form.segs[i];
                    if !CATALOG.get(seg.phone).is_vowel() {
                        let base = self.glyph_for(seg.phone);
                        if i + 1 < form.segs.len() && CATALOG.get(form.segs[i + 1].phone).is_vowel()
                        {
                            let v = form.segs[i + 1];
                            let is_inherent = self.inherent_vowel == Some(v.phone) && !v.long;
                            out.push(EncodedGlyph {
                                base,
                                mark: if is_inherent {
                                    None
                                } else {
                                    Some(self.vowel_mark(v.phone))
                                },
                                virama: false,
                                long: seg.long || v.long,
                            });
                            i += 2;
                        } else {
                            out.push(EncodedGlyph {
                                base,
                                mark: None,
                                virama: true,
                                long: seg.long,
                            });
                            i += 1;
                        }
                    } else {
                        out.push(EncodedGlyph {
                            base: self.carrier,
                            mark: if self.inherent_vowel == Some(seg.phone) && !seg.long {
                                None
                            } else {
                                Some(self.vowel_mark(seg.phone))
                            },
                            virama: false,
                            long: seg.long,
                        });
                        i += 1;
                    }
                }
                out
            }
            ScriptKind::Syllabary => {
                let range = self.ductus.pool_range();
                let span = range.len() as u8;
                let start = range.start as u8;
                let mut out = Vec::new();
                let mut i = 0;
                while i < form.segs.len() {
                    let seg = form.segs[i];
                    if !CATALOG.get(seg.phone).is_vowel() {
                        let c_glyph = self.glyph_for(seg.phone);
                        if i + 1 < form.segs.len() && CATALOG.get(form.segs[i + 1].phone).is_vowel()
                        {
                            let v = form.segs[i + 1];
                            let v_shift = usize::from(self.vowel_mark(v.phone)) * 3;
                            let syll = start
                                + ((usize::from(c_glyph) + v_shift) % usize::from(span)) as u8;
                            out.push(EncodedGlyph {
                                base: syll,
                                mark: None,
                                virama: false,
                                long: v.long,
                            });
                            i += 2;
                        } else {
                            out.push(EncodedGlyph {
                                base: c_glyph,
                                mark: None,
                                virama: true,
                                long: seg.long,
                            });
                            i += 1;
                        }
                    } else {
                        out.push(EncodedGlyph {
                            base: self.glyph_for(seg.phone),
                            mark: None,
                            virama: false,
                            long: seg.long,
                        });
                        i += 1;
                    }
                }
                out
            }
        }
    }

    pub fn glyph_for(&self, phone: PhonemeId) -> u8 {
        if CATALOG.get(phone).is_vowel() {
            self.vowels.get(&phone.0).copied().unwrap_or_else(|| {
                let r = self.ductus.pool_range();
                r.start as u8 + (phone.0 as usize % r.len()) as u8
            })
        } else {
            self.consonants.get(&phone.0).copied().unwrap_or_else(|| {
                let r = self.ductus.pool_range();
                r.start as u8 + (phone.0 as usize % r.len()) as u8
            })
        }
    }

    pub fn vowel_mark(&self, phone: PhonemeId) -> u8 {
        self.vowels
            .get(&phone.0)
            .copied()
            .map(|g| g % MARK_PATHS.len() as u8)
            .unwrap_or((phone.0 as usize % MARK_PATHS.len()) as u8)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ClauseKind {
    #[default]
    Transitive,
    Intransitive,
    Copular,
    Possessive,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ClauseTense {
    #[default]
    Present,
    Past,
    Future,
    Progressive,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NounPhraseSpec {
    pub concept: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modifier: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub plural: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub possessor: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub possessor_plural: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClauseSpec {
    #[serde(default)]
    pub kind: ClauseKind,
    pub subject: NounPhraseSpec,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verb: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object: Option<NounPhraseSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub predicate: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locative: Option<NounPhraseSpec>,
    #[serde(default)]
    pub tense: ClauseTense,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub negated: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Inscription {
    pub variety: usize,
    pub generation: u32,
    pub title: String,
    pub clauses: Vec<ClauseSpec>,
}

impl World {
    /// Assigns an invented or borrowed writing system to `variety` if it does
    /// not yet have one, drawing from a dedicated stream so earlier simulation
    /// draws never shift.
    pub fn adopt_script_for(
        &mut self,
        variety: usize,
        inventor: Option<usize>,
        donor_script: Option<usize>,
    ) -> usize {
        self.adopt_script_with(variety, inventor, donor_script, None, None)
    }

    fn adopt_script_with(
        &mut self,
        variety: usize,
        inventor: Option<usize>,
        donor_script: Option<usize>,
        forced_kind: Option<ScriptKind>,
        forced_direction: Option<ScriptDirection>,
    ) -> usize {
        if let Some(existing) = self.varieties[variety].script {
            return existing;
        }
        let donor = donor_script.or_else(|| {
            self.varieties[variety]
                .high
                .and_then(|h| self.varieties[h].script)
        });
        let id = self.scripts.len();
        let mut rng = stream(
            self.seed,
            &[
                key("script"),
                id as u64,
                variety as u64,
                u64::from(self.generation),
            ],
        );
        let speech = &self.varieties[variety];
        let (cons, vows) = speech.inventory();
        let open_syllables = speech.profile.phonotactics.final_coda < 0.32
            && speech.profile.phonotactics.open_medial;
        let root_pattern = speech.morphology.kind == MorphologyKind::RootPattern;

        let (family, parent, drawn_kind, drawn_direction, ductus, mut consonants, mut vowels) =
            if let Some(parent_id) = donor.filter(|&p| p < self.scripts.len()) {
                let p = &self.scripts[parent_id];
                // A non-templatic language borrowing an abjad often adapts vowel letters (as Greek from Phoenician).
                let adapted_kind =
                    if p.kind == ScriptKind::Abjad && !root_pattern && rng.r#gen::<f32>() < 0.65 {
                        ScriptKind::Alphabet
                    } else {
                        p.kind
                    };
                (
                    p.family,
                    Some(parent_id),
                    adapted_kind,
                    p.direction,
                    p.ductus,
                    p.consonants.clone(),
                    p.vowels.clone(),
                )
            } else {
                let kind_weights = if root_pattern {
                    [0.15, 0.65, 0.15, 0.05]
                } else if open_syllables {
                    [0.25, 0.05, 0.35, 0.35]
                } else {
                    [0.50, 0.10, 0.30, 0.10]
                };
                let kind = [
                    ScriptKind::Alphabet,
                    ScriptKind::Abjad,
                    ScriptKind::Abugida,
                    ScriptKind::Syllabary,
                ][weighted_index(&mut rng, kind_weights.into_iter())];
                let rtl_chance = match kind {
                    ScriptKind::Abjad => 0.75,
                    ScriptKind::Alphabet => 0.20,
                    ScriptKind::Abugida => 0.10,
                    ScriptKind::Syllabary => 0.25,
                };
                let direction = if rng.r#gen::<f32>() < rtl_chance {
                    ScriptDirection::Rtl
                } else {
                    ScriptDirection::Ltr
                };
                let ductus = Ductus::ALL[index(&mut rng, Ductus::ALL.len())];
                (
                    id,
                    None,
                    kind,
                    direction,
                    ductus,
                    BTreeMap::new(),
                    BTreeMap::new(),
                )
            };

        let kind = forced_kind.unwrap_or(drawn_kind);
        let direction = forced_direction.unwrap_or(drawn_direction);

        let primary = ductus.pool_range();
        let pool: Vec<u8> = primary
            .clone()
            .chain((0..BASE_PATHS.len()).filter(|i| !primary.contains(i)))
            .map(|i| i as u8)
            .collect();
        let mut cursor = index(&mut rng, primary.len());
        let mut used: BTreeSet<u8> = consonants.values().copied().collect();
        if kind != ScriptKind::Abugida {
            used.extend(vowels.values().copied());
        }
        let next_glyph = |cursor: &mut usize, used: &mut BTreeSet<u8>| -> u8 {
            for _ in 0..pool.len() {
                let g = pool[*cursor % pool.len()];
                *cursor += 1;
                if used.insert(g) {
                    return g;
                }
            }
            let g = pool[*cursor % pool.len()];
            *cursor += 1;
            g
        };

        for c in &cons {
            consonants
                .entry(c.0)
                .or_insert_with(|| next_glyph(&mut cursor, &mut used));
        }
        for (vi, v) in vows.iter().enumerate() {
            vowels.entry(v.0).or_insert_with(|| {
                if kind == ScriptKind::Abugida {
                    (vi % MARK_PATHS.len()) as u8
                } else {
                    next_glyph(&mut cursor, &mut used)
                }
            });
        }
        let inherent_vowel = (kind == ScriptKind::Abugida)
            .then(|| {
                CATALOG
                    .id_by_ipa("a")
                    .filter(|a| vows.contains(a))
                    .or_else(|| vows.first().copied())
            })
            .flatten();
        let carrier = next_glyph(&mut cursor, &mut used);
        let script = Script {
            id,
            family,
            parent,
            variety,
            inventor,
            born: self.generation,
            kind,
            direction,
            ductus,
            inherent_vowel,
            carrier,
            consonants,
            vowels,
        };
        self.scripts.push(script);
        self.varieties[variety].script = Some(id);
        id
    }

    /// Creates or reforms a living language's script by the author's decision.
    pub fn set_script(
        &mut self,
        variety: usize,
        kind: ScriptKind,
        direction: ScriptDirection,
    ) -> Result<usize, String> {
        let Some(speaker) = self
            .communities
            .iter()
            .position(|c| c.living() && c.variety == variety)
        else {
            return Err(format!("language {variety} has no living speakers"));
        };
        if !self.communities[speaker]
            .crafts
            .contains(&crate::Craft::Writing)
        {
            self.communities[speaker].crafts.push(crate::Craft::Writing);
            self.communities[speaker].crafts.sort();
        }
        let old_parent = self.varieties[variety].script;
        self.varieties[variety].script = None;
        let old_family = old_parent.map(|p| self.scripts[p].family);
        let id = self.adopt_script_with(variety, Some(speaker), None, Some(kind), Some(direction));
        let script = &mut self.scripts[id];
        script.parent = old_parent;
        if let Some(fam) = old_family {
            script.family = fam;
        }
        self.varieties[variety].written = Some(self.generation);
        Ok(id)
    }

    /// Records a titled multi-clause inscription in `variety`'s corpus.
    pub fn inscribe(
        &mut self,
        variety: usize,
        title: String,
        clauses: Vec<ClauseSpec>,
    ) -> Result<(), String> {
        if variety >= self.varieties.len() {
            return Err(format!("unknown language {variety}"));
        }
        let trimmed = title.trim();
        if trimmed.is_empty() || trimmed.chars().count() > 80 {
            return Err("give the text a title of 1 to 80 characters".into());
        }
        if clauses.is_empty() || clauses.len() > 12 {
            return Err("an inscription needs between 1 and 12 clauses".into());
        }
        for clause in &clauses {
            for np in [
                Some(&clause.subject),
                clause.object.as_ref(),
                clause.locative.as_ref(),
            ]
            .into_iter()
            .flatten()
            {
                if self.concepts.by_id(&np.concept).is_none() {
                    return Err(format!("unknown meaning '{}'", np.concept));
                }
                if let Some(m) = &np.modifier
                    && self.concepts.by_id(m).is_none()
                {
                    return Err(format!("unknown modifier meaning '{m}'"));
                }
                if let Some(p) = &np.possessor
                    && self.concepts.by_id(p).is_none()
                {
                    return Err(format!("unknown possessor meaning '{p}'"));
                }
            }
            if let Some(v) = &clause.verb
                && self.concepts.by_id(v).is_none()
            {
                return Err(format!("unknown verb meaning '{v}'"));
            }
            if let Some(pred) = &clause.predicate
                && self.concepts.by_id(pred).is_none()
            {
                return Err(format!("unknown predicate meaning '{pred}'"));
            }
        }
        self.inscriptions.push(Inscription {
            variety,
            generation: self.generation,
            title: trimmed.to_string(),
            clauses,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, Chronicle, LanguageDesign, MapSize, Naming, Sound};
    use std::collections::BTreeSet;

    #[test]
    fn glyph_catalog_has_distinct_entries_and_no_script_collisions() {
        let unique_bases: BTreeSet<&str> = BASE_PATHS.iter().copied().collect();
        assert_eq!(unique_bases.len(), BASE_PATHS.len());
        assert_eq!(BASE_PATHS.len(), 96);
        let unique_marks: BTreeSet<&str> = MARK_PATHS.iter().copied().collect();
        assert_eq!(unique_marks.len(), MARK_PATHS.len());

        let mut chronicle = Chronicle::new(21, MapSize::Small);
        // Use a rich consonant/vowel inventory (22 consonants + 8 vowels) to stress glyph assignment.
        let mut design = LanguageDesign::preset("familiar", 11).unwrap();
        design.sounds = CATALOG
            .consonants()
            .take(22)
            .map(|(id, _)| id)
            .chain(CATALOG.vowels().take(8).map(|(id, _)| id))
            .map(|id| Sound {
                ipa: CATALOG.get(id).ipa().to_string(),
                favoured: false,
            })
            .collect();
        chronicle
            .act(Action::Found {
                naming: Naming::People,
                design,
                seed: 11,
                power: 0.5,
                openness: 0.5,
                region: None,
                livelihood: None,
                ethos: None,
            })
            .unwrap();
        let mut world = chronicle.latest().clone();

        for kind in [
            ScriptKind::Alphabet,
            ScriptKind::Abjad,
            ScriptKind::Abugida,
            ScriptKind::Syllabary,
        ] {
            let sid = world.set_script(0, kind, ScriptDirection::Ltr).unwrap();
            let s = &world.scripts[sid];
            assert_eq!(s.kind, kind);
            let mut seen: BTreeSet<u8> = BTreeSet::new();
            for &g in s.consonants.values() {
                assert!(seen.insert(g), "duplicate consonant glyph {g} for {kind:?}");
            }
            if kind != ScriptKind::Abugida {
                for &g in s.vowels.values() {
                    assert!(seen.insert(g), "duplicate vowel glyph {g} for {kind:?}");
                }
            } else {
                let marks: BTreeSet<u8> = s.vowels.values().copied().collect();
                assert_eq!(marks.len(), s.vowels.len(), "abugida vowel marks collided");
            }
            assert!(
                seen.insert(s.carrier),
                "carrier glyph {} collided with phoneme glyph for {kind:?}",
                s.carrier
            );
        }
    }
}
