import { use, useState, type ReactNode } from "react";
import { Feather } from "lucide-react";
import type { Catalog, ClauseKind, ClauseSpec, ClauseTense, GrammarMarker, HistoryLine, LawOccurrence, LawOccurrenceRef, LexiconRow, LoanCause, Overview, PhraseNote, ReadEngine, Subject, Variant, Variety, VocabOption, WorldMap } from "../model";
import { YEARS } from "../model";
import type { LawDraft } from "./ActionDialog";
import { agreementPhrase, agreementStep, ALIGNMENT_PHRASE, CONTACT_NAME, DUCTUS_NAME, landCardLabel, MARKING_PHRASE, peopleLabel, POSSESSIVE_PHRASE, POSSESSOR_PHRASE, PRONOUN_CASE_PHRASE, SCRIPT_KIND_INFO, stateLabel, STRESS_RULE, WORD_ORDER_PHRASE } from "../lore";
import { individualAnnals, findAnnal } from "../history";
import { Dictionary, INITIAL_DICTIONARY, type DictionaryView } from "./Dictionary";
import { FamilyTree } from "./FamilyTree";
import { SoundChart } from "./SoundChart";
import { Sample } from "./Sample";
import { ScriptGlyphs, ScriptText } from "./ScriptText";
import { Select } from "./Phrase";
import { WordGloss } from "./WordGloss";
import { Explained } from "./Explained";
import { ChangeCauseText, EvidenceForm, LifeRibbon, lawSubject, occurrenceAnchor, occurrenceKey, sameOccurrence } from "./LifeRibbon";
import { Pending, useAnswer } from "./Pending";
import { TakeOut } from "./TakeOut";
import { EditionContext } from "../edition";
import { eras, languageEraChange } from "../eras";
import "./chapter.css";

/** Read-only evidence and navigation shared by a card and the book. */
export interface ChapterContext {
  engine: ReadEngine;
  version: number;
  generation: number;
  overview: Overview;
  map: WorldMap;
  catalog: Catalog;
  link: (subject: Subject, label: ReactNode) => ReactNode;
  open: (subject: Subject) => void;
  dictionaryView?: DictionaryView;
  onDictionaryView?: (view: DictionaryView) => void;
  onYear?: (generation: number) => void;
  /// Opens the law form with a law written out, to change or apply anew.
  onWriteLaw?: (draft: LawDraft) => void;
  onInscribe?: (title: string, clauses: ClauseSpec[]) => void;
  onMapPreview?: (preview: { law?: string | null; concept?: string | null; peoples?: number[]; lands?: number[] } | null) => void;
  wordAnchor?: (variety: number, concept: string) => string;
}
interface SectionProps { variety: Variety; ctx: ChapterContext }
const PERSON = { 1: "first", 2: "second", 3: "third" } as const;
const CLASS_BASIS = { sex: "by sex", animacy: "by animacy", shape: "by shape", formal: "by ending" } as const;
const HARMONY = { backness: "front with front and back with back", rounding: "rounded with rounded", atr: "tense with tense and lax with lax" } as const;

export interface ParadigmView {
  category: string;
  label: string;
  realizations: { marker: number; kind: string; side: string; form: string; spelled: string; said: string | null; ipa: string; share: number; retired: number | null; history: HistoryLine[] }[];
}

const language = (id: number, ctx: ChapterContext) => ctx.link({ kind: "language", variety: id }, ctx.overview.varieties[id]?.name ?? "An unrecorded language");
const people = (id: number, ctx: ChapterContext) => ctx.link({ kind: "people", id }, peopleLabel(ctx.overview, id));
const year = (at: number) => `year ${at * YEARS}`;

function highRegister(id: number, ctx: ChapterContext) {
  const high = ctx.overview.varieties[id];
  const standing = high?.sacredOf != null ? "sacred tongue"
    : high?.classicalOf != null ? "classical tongue"
    : high?.standardOf != null ? "court standard"
    : "high written tongue";
  return <>{language(id, ctx)}, their {standing}</>;
}

export function Position({ variety: v, ctx }: SectionProps) {
  const daughters = ctx.overview.varieties.filter((d) => d.parent === v.id);
  const kin = use(ctx.engine.kin(ctx.generation, v.id)).filter((k) => k.score >= 0.05);
  return <div className="language-section">
    <p>{v.parent === null ? <>A founding language of its family, first spoken in {year(v.born)}.</> : <>Descended from {language(v.parent, ctx)}, parted in {year(v.forkedAt ?? v.born)}.</>} {v.spoken ? "Spoken now." : `Silent${v.silentSince === null ? " now" : ` since ${year(v.silentSince)}`}.`}</p>
    <p>Family: {language(v.family, ctx)}. Daughters: {daughters.length ? daughters.map((d, i) => <span key={d.id}>{i ? ", " : ""}{language(d.id, ctx)}</span>) : "none recorded"}.</p>
    <FamilyTree overview={ctx.overview} family={v.family} chosen={v.id} onOpen={(id) => ctx.open({ kind: "language", variety: id })} onOpenLaw={ctx.open} />
    {ctx.overview.varieties.some((other) => other.family === v.family && other.id !== v.id) ? <TakeOut engine={ctx.engine} generation={ctx.generation} choices={[["Take this family as a Newick tree", { what: "tree", family: v.family }]]}>
      For tree-drawing and phylogenetics programs. Branch lengths are in years.</TakeOut> : null}
    <h4>Core-word sound similarity</h4>
    <p className="muted small">This compares the current forms for the same core meanings, corrects for chance, and is not a count of shared roots.</p>
    {kin.length ? <ul className="roster">{kin.map((k) => <li key={k.other} className="meter-row">{language(k.other, ctx)} <meter min={0} max={1} value={k.score} /> <span>{Math.round(k.score * 100)}%</span></li>)}</ul> : <p className="muted">No other spoken language has a core-word sound similarity of at least 5%.</p>}
    <h4>The language’s fortunes</h4>
    <LanguageFortunes variety={v} ctx={ctx} />
  </div>;
}

export function LanguageFortunes({ variety, ctx }: SectionProps) {
  const calendar = eras(ctx.overview.annals, ctx.generation, ctx.overview).filter((era) => era.end >= variety.born);
  return <ol className="language-fortunes">
    {calendar.map((era) => {
      const change = languageEraChange(era, ctx.overview.annals, variety.id);
      return <li key={era.start}>
        <span className="gen">{era.start * YEARS}–{era.end * YEARS}</span>
        <div><strong>{era.heading}</strong><p>{change ? <><span className="gen">{change.generation * YEARS}</span> {ctx.link({ kind: "event", id: change.id }, change.text.replaceAll("*", ""))}</> : <span className="muted">No recorded turning point for this language in the era.</span>}</p></div>
      </li>;
    })}
  </ol>;
}

export function Sounds({ variety: v, ctx }: SectionProps) {
  return <div className="language-section">
    <Pending reading={ctx.engine} label="Charting its sounds…"><SoundChart variety={v} ctx={ctx} /></Pending>
    {v.harmony ? <p>{v.harmony.lost === null ? <>Vowel harmony: within a word, vowels agree {HARMONY[v.harmony.feature]}, since {year(v.harmony.since)}.</> : <>Vowel harmony, {HARMONY[v.harmony.feature]}, from {year(v.harmony.since)} until {year(v.harmony.lost)}.</>}</p> : null}
    {v.tonal ? <p>{v.tonal.lost === null ? <>Tone: {v.tones} pitch {v.tones === 1 ? "pattern tells" : "patterns tell"} words apart, since {year(v.tonal.since)}. Spelling marks tones with vowel diacritics; IPA uses Chao tone letters after the vowel.</> : <>Tonal from {year(v.tonal.since)} until {year(v.tonal.lost)}.</>}</p> : null}
    <dl className="chapter-facts"><div><dt><Explained term="minimal word">Minimal word</Explained></dt><dd>{v.minimalWord.includes("heavy") ? <Explained term="heavy syllable">{v.minimalWord}</Explained> : v.minimalWord}. Founding and borrowed words may already be shorter. Sound change cannot shorten them further or take other words below this limit.</dd></div><div><dt><Explained term="stress">Stress</Explained></dt><dd>{v.stress === "weight" ? <>on a <Explained term="heavy syllable">heavy</Explained> next-to-last syllable, otherwise the syllable before it; on the first syllable in a two-syllable word</> : STRESS_RULE[v.stress]}.</dd></div><div><dt><Explained term="geminate">Geminates</Explained></dt><dd>{v.geminates ? "Long consonants occur in living words." : "No long consonants in living words."}</dd></div></dl>
    <p className="muted small"><Explained term="IPA">IPA</Explained>: International Phonetic Alphabet, symbols for speech sounds.</p>
    <LifeRibbon variety={v.id} ctx={ctx} />
  </div>;
}

/** Exact evidence for one application, supplied together by the engine. */
export function LawEvidence({ variety, occurrence, ctx }: SectionProps & { occurrence: LawOccurrence }) {
  const [expanded, setExpanded] = useState(false);
  const { complete } = use(EditionContext);
  const arrival = occurrence.arrival;
  return <div className="law-evidence">
    <p className="muted small">{arrival.kind === "wave" ? <>A <Explained term="wave">wave</Explained> from {language(arrival.from, ctx)}.</>
      : arrival.kind === "inherited" ? <>Inherited from {language(arrival.ancestor, ctx)}.</>
      : arrival.kind === "authored" ? <>The author’s decision {arrival.decision + 1}.</>
      : arrival.kind === "substrate" ? <><Explained term="substrate">Substrate</Explained>: traces of the speakers’ earlier tongue.</>
      : arrival.kind === "unrecorded" ? "How it arrived is not recorded."
      : "This language’s own change."}
      {occurrence.annal ? <> {ctx.link({ kind: "event", id: occurrence.annal }, "Read its chronicle entry")}.</> : null}
    </p>
    {occurrence.rules.length ? <ul className="law-rules">{occurrence.rules.filter((rule, i) => occurrence.rules.indexOf(rule) === i).map((rule) => <li key={rule}><code>{rule}</code></li>)}</ul> : null}
    <details open={complete || expanded} onToggle={(event) => setExpanded(event.currentTarget.open)}>
      <summary>{occurrence.words.length} {occurrence.words.length === 1 ? "word" : "words"}, {occurrence.markers.length} grammatical {occurrence.markers.length === 1 ? "form" : "forms"}, {occurrence.names.length} {occurrence.names.length === 1 ? "name" : "names"} · before and after</summary>
      {complete || expanded ? <>
        {occurrence.words.length ? <div className="table-wrap"><table className="law-words">
          <thead><tr><th>Meaning</th><th>Before → after</th></tr></thead>
          <tbody>{occurrence.words.map((word, i) => <tr key={i}>
            <td>{ctx.link({ kind: "word", variety: variety.id, concept: word.concept }, word.gloss)}{!word.dominant ? <span className="muted"> · competing word</span> : null}</td>
            <td><EvidenceForm form={word.before} /> → <EvidenceForm form={word.after} /></td>
          </tr>)}</tbody>
        </table></div> : <p className="muted small">No word records a changed form in this application.</p>}
        {occurrence.markers.length ? <><h5>Grammatical forms</h5><ul className="roster">{occurrence.markers.map((marker, i) => <li key={i}>{marker.category} · marker {marker.marker}: <EvidenceForm form={marker.before} /> → <EvidenceForm form={marker.after} /></li>)}</ul></> : null}
        {occurrence.names.length ? <><h5>Names</h5><ul className="roster">{occurrence.names.map((name, i) => <li key={i}>{ctx.link(name.subject, <><span className="word">{name.before}</span> → <span className="word">{name.after}</span></>)}</li>)}</ul></> : null}
      </> : null}
    </details>
  </div>;
}

export function SoundLaws({ variety, ctx }: SectionProps) {
  return <Pending reading={ctx.engine}><LawLedger variety={variety} ctx={ctx} /></Pending>;
}

function LawLedger({ variety, ctx }: SectionProps) {
  const [selected, setSelected] = useState<LawOccurrenceRef | null>(null);
  const chooseLaw = (next: LawOccurrenceRef | null) => {
    setSelected(next);
    ctx.onMapPreview?.(next ? { law: next.law } : null);
  };
  const ids = [...new Set(variety.laws.map((law) => law.id))];
  const reads = ids.map((id) => ctx.engine.lawOccurrences(ctx.generation, variety.id, id));
  const occurrences = reads.flatMap((read) => use(read)).sort((a, b) => a.ref.generation - b.ref.generation || a.ref.index - b.ref.index || a.ref.law.localeCompare(b.ref.law));
  return <div className="language-section">
    <LifeRibbon variety={variety.id} ctx={ctx} selected={selected} />
    <p className="muted small">A dated ledger of regular changes, from earliest to latest. Choose an application to highlight its ticks above and its reach on the chart.{ctx.overview.ownLaws ? " This world draws no sound law of its own: every law here is the author’s, written for this language or spread to it from a neighbour." : ""}</p>
    {occurrences.length ? <ol className="law-ledger">{occurrences.map((occurrence) => <li key={occurrenceKey(occurrence.ref)} id={occurrence.ref.variety === variety.id ? occurrenceAnchor(occurrence.ref) : undefined} data-law={occurrence.ref.law} data-selected={sameOccurrence(selected, occurrence.ref) || undefined}
      onMouseEnter={() => { if (!selected) ctx.onMapPreview?.({ law: occurrence.ref.law }); }}
      onMouseLeave={() => { if (!selected) ctx.onMapPreview?.(null); }}>
      <div className="law-ledger-head">
        <span className="gen">{occurrence.ref.generation * YEARS}</span>
        {occurrence.arrival.kind === "authored" ? <span className="pen" title="The author’s decision"><Feather size={12} aria-hidden="true" /></span> : null}
        <button type="button" className="link law-select" aria-pressed={sameOccurrence(selected, occurrence.ref)} onClick={() => chooseLaw(sameOccurrence(selected, occurrence.ref) ? null : occurrence.ref)}>{occurrence.label}</button>
        {ctx.link(lawSubject(occurrence.ref), "Read this application")}
        {ctx.onWriteLaw && occurrence.source ? <button type="button" className="link law-write-again" title="Open the law form with this law written out, to change it or give it to a living language"
          onClick={() => ctx.onWriteLaw!({ title: occurrence.label, source: occurrence.source!, variety: variety.spoken ? variety.id : -1 })}>Write one like it…</button> : null}
      </div>
      <LawEvidence variety={variety} occurrence={occurrence} ctx={ctx} />
    </li>)}</ol> : <p className="muted">No sound laws yet.</p>}
    {occurrences.length ? <TakeOut engine={ctx.engine} generation={ctx.generation} choices={[["Take the laws as text", { what: "laws", variety: variety.id }], ["As data (JSON)", { what: "laws-data", variety: variety.id }]]}>
      The text gives each law in the notation the law form reads. The data adds every form before and after.</TakeOut> : null}
  </div>;
}

export function WordBuilding({ variety: v, ctx }: SectionProps) {
  const examples = use(ctx.engine.builderExamples(ctx.generation, v.id));
  const patterns = v.wordBuilding.toLowerCase().includes("pattern");
  return <div className="language-section">
    <p>Words are built with <Explained term={patterns ? "root and pattern" : "affix"}>{v.wordBuilding}</Explained>.</p>
    {patterns ? <p className="muted small">C1, C2, and C3 are the root’s first, second, and third consonants; the pattern fits vowels and other sounds around them.</p> : null}
    <dl className="builders">{v.builders.map((builder) => {
      const worked = examples.filter((example) => example.builder === builder.relation);
      return <div key={builder.relation}><dt>{builder.relation}</dt><dd><span className="ipa">{builder.shape}</span>
        {worked.map((example, i) => <p className="builder-example" key={i}>
          {ctx.link({ kind: "word", variety: v.id, concept: example.base.concept }, <EvidenceForm form={example.base.form} />)} “{example.base.gloss}”
          {" "}→ {ctx.link({ kind: "word", variety: v.id, concept: example.built.concept }, <EvidenceForm form={example.built.form} />)} “{example.built.gloss}”
        </p>)}
        {!worked.length ? <p className="muted small">No surviving built word records an example of this pattern.</p> : null}
      </dd></div>;
    })}</dl>
  </div>;
}

export function GrammarSketch({ variety: v, ctx }: SectionProps) {
  const grammar = v.grammar;
  const object = grammar.markers.find((marker) => marker.category === "object" && marker.productive && marker.retired === null && marker.kind !== "none" && marker.ipa.length > 0);
  const objectMarker = object ? object.kind === "particle"
    ? <>the separate word <span className="word">{object.spelled}</span> {object.side === "prefix" ? "before" : "after"} it</>
    : object.kind === "bound"
      ? <>{object.side === "prefix" ? "the prefix" : "the suffix"} <span className="word">{object.side === "prefix" ? `${object.spelled}-` : `-${object.spelled}`}</span></>
      : <>the vowel pattern <span className="word">{object.spelled}</span></> : null;
  return <div className="language-section grammar-sketch">
    <p>{WORD_ORDER_PHRASE[grammar.order].prose}; {grammar.alignment === "ergative"
      ? <><Explained term="ergative">ergative alignment</Explained> marks the transitive agent{objectMarker ? <> with {objectMarker}</> : ""}</>
      : <>{MARKING_PHRASE[grammar.marking].prose}{objectMarker ? grammar.marking === "case" ? <> with {objectMarker}</> : <>, though {objectMarker} still marks the object in some uses</> : null}</>}; {POSSESSOR_PHRASE[grammar.possessor].prose}{grammar.adposition ? `; ${grammar.adposition === "postposition" ? "postpositions follow" : "prepositions precede"} the noun` : ""}{grammar.modifier ? `, and modifiers stand ${grammar.modifier} it` : ""}.</p>
    {grammar.sample ? <>
      <Sample rendering={grammar.sample.sentence} label="Sample sentence" />
      <Sample rendering={grammar.sample.possession} label="Sample possession" />
      <p className="muted small">“Child — fish” and “fish — child” both mean “the child’s fish”; possessor placement sets the order, while genitive marking is shown separately.</p>
      <Sample rendering={grammar.sample.future} label="Sample future" />
      {grammar.sample.pronoun ? <>
        <Sample rendering={grammar.sample.pronoun.first} label="Sample with pronouns" />
        <Sample rendering={grammar.sample.pronoun.second} label="Sample with pronouns reversed" />
      </> : null}
      {grammar.sample.possessive ? <Sample rendering={grammar.sample.possessive} label="Sample possessive" /> : null}
    </> : null}
    {PRONOUN_CASE_PHRASE[grammar.pronounCase] ? <p className="muted small">{PRONOUN_CASE_PHRASE[grammar.pronounCase]}.</p> : null}
    {POSSESSIVE_PHRASE[grammar.possessive] ? <p className="muted small">{POSSESSIVE_PHRASE[grammar.possessive]}.</p> : null}
    {[grammar.agreement, grammar.objectAgreement, grammar.possessorAgreement].map((a) => agreementPhrase(a) ? <p key={a.role} className="muted small">{agreementPhrase(a)}{a.since !== null ? `, since ${year(a.since)}` : ""}.</p> : null)}
    <p className="muted small">Grammatical forms can change through <Explained term="grammaticalization">grammaticalization</Explained>, <Explained term="fusion">fusion</Explained>, and <Explained term="analogy">analogy</Explained>.</p>
    {grammar.categories.map((category) => <GrammarCategory key={category.category} category={category} variety={v} ctx={ctx} />)}
    {v.pronouns.length ? <section className="grammar-category"><h5>Pronouns</h5><ul className="roster">{v.pronouns.map((p) => <li key={p.cell}><span className="word">{p.spelled}</span> <span className="ipa">/{p.ipa}/</span>{p.object ? <>, as object <span className="word">{p.object.spelled}</span> <span className="ipa">/{p.object.ipa}/</span></> : null}{p.possessive ? <>, as owner <span className="word">{p.possessive.spelled}</span> <span className="ipa">/{p.possessive.form}/</span></> : null} · {PERSON[p.person]} person {p.number === "sg" ? "singular" : "plural"}{p.clusivity ? <>, <Explained term="clusivity">{p.clusivity}</Explained></> : null}{p.polite ? `, respectful address since ${year(p.since)}` : p.origin === "renewed" ? `; renewed in ${year(p.since)}` : p.origin === "borrowed" ? `; borrowed in ${year(p.since)}` : ""}.</li>)}</ul></section> : null}
    {grammar.classes.some((c) => c.mergedInto === null && c.members > 0) ? <section className="grammar-category"><h5>Noun classes</h5><p>Every noun belongs to a class, and the word for “this” agrees with it.</p><ul className="roster">{grammar.classes.filter((c) => c.mergedInto === null && c.members > 0).map((c) => <li key={c.id}>{c.marker ? <><span className="word">{c.marker.spelled}</span> <span className="ipa">/{c.marker.ipa}/</span> · </> : null}{CLASS_BASIS[c.basis]}, {c.members} {c.members === 1 ? "noun" : "nouns"}; since {year(c.born)}.</li>)}</ul></section> : null}
    {[grammar.agreement, grammar.objectAgreement, grammar.possessorAgreement].some((a) => a.stage !== "none" || a.history.length) ? <section className="grammar-category"><h5>Person on the verb and the noun</h5>
      {[grammar.agreement, grammar.objectAgreement, grammar.possessorAgreement].filter((a) => a.stage !== "none").map((a) => <ul key={a.role} className="roster">{a.cells.map((cell) => <li key={cell.cell}>
        <span className="word">{a.side === "prefix" ? `${cell.spelled}${a.stage === "clitic" ? "=" : "-"}` : `${a.stage === "clitic" ? "=" : "-"}${cell.spelled}`}</span> <span className="ipa">/{cell.ipa}/</span> · {PERSON[cell.person]} person {cell.number === "sg" ? "singular" : "plural"}{cell.cell.endsWith("-inclusive") ? ", inclusive" : cell.cell.endsWith("-exclusive") ? ", exclusive" : ""}{a.role === "object" ? " as object" : a.role === "possessor" ? " as owner, on the noun" : ""}, from <span className="word">{cell.source.spelled}</span>{cell.distinct ? "" : "; no longer distinct"}.
      </li>)}</ul>)}
      {(() => {
        const steps = [grammar.agreement, grammar.objectAgreement, grammar.possessorAgreement].flatMap((a) => a.history.map((step) => ({ ...step, role: a.role }))).sort((x, y) => x.generation - y.generation);
        return steps.length ? <ol className="history">{steps.map((step, i) => <li key={i}><span className="gen">{step.generation * YEARS}</span><span>{agreementStep(step.role, step.kind).replace(/^./, (c) => c.toUpperCase())}.</span></li>)}</ol> : null;
      })()}
    </section> : null}
    <h4>Not yet modelled</h4>
    <p className="muted">Mood, voice, and subordinate clauses.</p>
  </div>;
}

const PHRASE_NOTE: Record<PhraseNote, string> = {
  "possessive-clitic": "the owner is a clitic on the noun",
  "possessive-affix": "the owner is an affix on the noun",
  "pronoun-dropped": "the pronoun is left unsaid",
  "noun-genitive": "the noun takes the genitive",
  "object-marked": "the object is marked",
  "ergative-marked": "the transitive agent takes the ergative",
  agreement: "the verb agrees",
};

export function ScriptSection({ variety: v, ctx }: SectionProps) {
  const s = v.script;
  if (!s) {
    if (v.high !== null && v.vernacular === null && ctx.overview.varieties[v.high]?.script) {
      return (
        <div className="language-section">
          <p>
            This speech has no separate script of its own. Its speakers {v.spoken ? "write" : "wrote"}{" "}
            {highRegister(v.high, ctx)} in that tongue’s {SCRIPT_KIND_INFO[ctx.overview.varieties[v.high].script!.kind].name.toLowerCase()}.
          </p>
        </div>
      );
    }
    return (
      <div className="language-section">
        <p className="muted">
          No writing system is recorded for this language yet. Speakers adopt or invent a script when they learn Writing, take up a scriptural faith, or receive one through Decide.
        </p>
      </div>
    );
  }
  const consonants = s.graphemes.filter((g) => !g.vowel);
  const vowels = s.graphemes.filter((g) => g.vowel);
  const kindLabel = s.kind === "alphabet" ? "alphabet" : <Explained term={s.kind}>{s.kind}</Explained>;
  return (
    <div className="language-section script-section">
      <p>
        Written in {s.kind === "syllabary" ? "a " : "an "}{kindLabel}, running{" "}
        {s.direction === "rtl" ? "right to left" : "left to right"} in {DUCTUS_NAME[s.ductus]}, since {year(s.born)}
        {s.inventor !== undefined ? <> among {people(s.inventor, ctx)}</> : null}.
      </p>
      {s.parentVariety !== undefined || s.daughters.length > 0 ? (
        <p className="muted small">
          {s.parentVariety !== undefined ? <>Adapted from the script of {language(s.parentVariety, ctx)}. </> : "Independently devised. "}
          {s.daughters.length > 0 ? (
            <>Daughter scripts: {s.daughters.map((d, i) => <span key={d}>{i ? ", " : ""}{language(d, ctx)}</span>)}.</>
          ) : null}
        </p>
      ) : null}
      {s.inherentVowel ? (
        <p className="muted small">
          Each consonant sign carries inherent /{s.inherentVowel}/ unless marked with another vowel sign or a coda stroke.
        </p>
      ) : null}
      {s.specimen.length > 0 ? (
        <figure className="script-specimen">
          <ScriptText words={s.specimen} direction={s.direction} large />
          <figcaption className="muted small">
            Specimen words ({v.specimen.map((w) => w.spelled).join(" · ")})
          </figcaption>
        </figure>
      ) : null}
      <h4>Consonant signs</h4>
      <div className="grapheme-grid">
        {consonants.map((g) => (
          <div key={g.ipa} className="grapheme-cell">
            <ScriptGlyphs glyphs={g.glyphs} direction={s.direction} />
            <span className="word">{g.spelled}</span>
            <span className="ipa">/{g.ipa}/</span>
          </div>
        ))}
      </div>
      <h4>{s.kind === "abugida" ? "Independent vowels and marks" : s.kind === "abjad" ? "Matres and vowel carriers" : "Vowel signs"}</h4>
      <div className="grapheme-grid">
        {vowels.map((g) => (
          <div key={g.ipa} className="grapheme-cell">
            <ScriptGlyphs glyphs={g.glyphs} direction={s.direction} />
            <span className="word">{g.spelled}</span>
            <span className="ipa">/{g.ipa}/</span>
          </div>
        ))}
      </div>
    </div>
  );
}

function ClauseComposer({
  variety,
  vocab,
  ctx,
}: {
  variety: Variety;
  vocab: {
    pronouns: VocabOption[];
    nouns: VocabOption[];
    verbs: VocabOption[];
    modifiers: VocabOption[];
    hasNegation: boolean;
    hasLocative: boolean;
  };
  ctx: ChapterContext;
}) {
  const { complete } = use(EditionContext);
  const nominals = [...vocab.pronouns, ...vocab.nouns];
  const prefer = (pool: VocabOption[], wants: string[], fallback: string) =>
    wants.find((id) => pool.some((item) => item.concept === id)) ?? pool[0]?.concept ?? fallback;
  const defaultSubj = prefer(nominals, ["person", "1sg", "child", "chief", "dog"], "person");
  const defaultObj = prefer(vocab.nouns, ["dog", "water", "fish", "house", "stone", "fire"], vocab.pronouns[1]?.concept ?? "water");
  const defaultVerb = prefer(vocab.verbs, ["see", "give", "know", "eat", "make", "go"], "see");
  const defaultMod = prefer(vocab.modifiers, ["good", "big", "new", "old"], "");

  const [kind, setKind] = useState<ClauseKind>("transitive");
  const [tense, setTense] = useState<ClauseTense>("past");
  const [negated, setNegated] = useState(false);
  const [subj, setSubj] = useState(defaultSubj);
  const [subjPlural, setSubjPlural] = useState(false);
  const [subjMod, setSubjMod] = useState("");
  const [subjPoss, setSubjPoss] = useState("");
  const [verb, setVerb] = useState(defaultVerb);
  const [pred, setPred] = useState(defaultMod || defaultObj);
  const [obj, setObj] = useState(defaultObj);
  const [objPlural, setObjPlural] = useState(false);
  const [objMod, setObjMod] = useState("");
  const [loc, setLoc] = useState("");
  const [stagedClauses, setStagedClauses] = useState<ClauseSpec[]>([]);
  const [title, setTitle] = useState("");

  if (complete || !nominals.length) return null;

  const activeSubj = nominals.some((n) => n.concept === subj) ? subj : nominals[0].concept;
  const activeObj = nominals.some((n) => n.concept === obj) ? obj : nominals[0].concept;
  const activeVerb = vocab.verbs.some((v) => v.concept === verb) ? verb : (vocab.verbs[0]?.concept ?? "see");
  const predPool = [...vocab.modifiers, ...vocab.nouns];
  const activePred = predPool.some((p) => p.concept === pred) ? pred : (predPool[0]?.concept ?? activeObj);
  const subjIsPronoun = vocab.pronouns.some((p) => p.concept === activeSubj);
  const objIsPronoun = vocab.pronouns.some((p) => p.concept === activeObj);

  const spec: ClauseSpec = {
    kind,
    subject: {
      concept: activeSubj,
      ...(subjMod ? { modifier: subjMod } : {}),
      ...(subjPlural && !subjIsPronoun ? { plural: true } : {}),
      ...(kind === "possessive" ? { possessor: subjPoss || vocab.pronouns[0]?.concept || activeObj } : subjPoss ? { possessor: subjPoss } : {}),
    },
    ...(kind === "transitive" || kind === "intransitive" ? { verb: activeVerb } : {}),
    ...(kind === "transitive"
      ? {
          object: {
            concept: activeObj,
            ...(objMod ? { modifier: objMod } : {}),
            ...(objPlural && !objIsPronoun ? { plural: true } : {}),
          },
        }
      : {}),
    ...(kind === "copular" ? { predicate: activePred } : {}),
    ...(loc && vocab.hasLocative && kind !== "possessive" ? { locative: { concept: loc } } : {}),
    tense,
    ...(negated && vocab.hasNegation && kind !== "possessive" ? { negated: true } : {}),
  };

  const live = useAnswer(ctx.engine.corpus(ctx.generation, variety.id, JSON.stringify(spec)));
  const composed = live?.composed ?? null;

  const nomOptions = nominals.map((n) => ({
    value: n.concept,
    label: `${n.gloss} (${n.spelled})`,
  }));
  const modOptions = [
    { value: "", label: "none" },
    ...vocab.modifiers.map((m) => ({ value: m.concept, label: `${m.gloss} (${m.spelled})` })),
  ];

  return (
    <section className="clause-composer" data-edition-omit aria-label="Sentence composer">
      <h4>Sentence composer</h4>
      <p className="muted small">
        Assemble an utterance from this language’s living words to test its word order, case alignment, agreement, and script.
      </p>
      <div className="composer-grid">
        <label>
          Clause
          <Select<ClauseKind>
            label="Clause"
            value={kind}
            options={[
              { value: "transitive", label: "Transitive (agent, verb, object)" },
              { value: "intransitive", label: "Intransitive (subject, verb)" },
              { value: "copular", label: "Copular (subject is quality)" },
              { value: "possessive", label: "Possessive noun phrase" },
            ]}
            onChange={setKind}
          />
        </label>
        {kind === "transitive" || kind === "intransitive" ? (
          <label>
            Time and aspect
            <Select<ClauseTense>
              label="Time and aspect"
              value={tense}
              options={[
                { value: "present", label: "Present" },
                { value: "past", label: "Past" },
                { value: "future", label: "Future" },
                { value: "progressive", label: "Progressive" },
              ]}
              onChange={setTense}
            />
          </label>
        ) : null}
        <label>
          {kind === "possessive" ? "Possessed noun" : "Subject"}
          <Select
            label={kind === "possessive" ? "Possessed noun" : "Subject"}
            value={activeSubj}
            options={kind === "possessive" ? vocab.nouns.map((n) => ({ value: n.concept, label: `${n.gloss} (${n.spelled})` })) : nomOptions}
            onChange={setSubj}
          />
        </label>
        {!subjIsPronoun ? (
          <label>
            Subject modifier
            <Select label="Subject modifier" value={subjMod} options={modOptions} onChange={setSubjMod} />
          </label>
        ) : null}
        {!subjIsPronoun ? (
          <label>
            Owner
            <Select
              label="Owner"
              value={kind === "possessive" ? (subjPoss || vocab.pronouns[0]?.concept || activeObj) : subjPoss}
              options={kind === "possessive" ? nomOptions : [{ value: "", label: "none" }, ...nomOptions]}
              onChange={setSubjPoss}
            />
          </label>
        ) : null}
        {(kind === "transitive" || kind === "intransitive") && vocab.verbs.length ? (
          <label>
            Verb
            <Select
              label="Verb"
              value={activeVerb}
              options={vocab.verbs.map((v) => ({ value: v.concept, label: `${v.gloss} (${v.spelled})` }))}
              onChange={setVerb}
            />
          </label>
        ) : null}
        {kind === "copular" && predPool.length ? (
          <label>
            Predicate
            <Select
              label="Predicate"
              value={activePred}
              options={predPool.map((p) => ({ value: p.concept, label: `${p.gloss} (${p.spelled})` }))}
              onChange={setPred}
            />
          </label>
        ) : null}
        {kind === "transitive" ? (
          <>
            <label>
              Object
              <Select label="Object" value={activeObj} options={nomOptions} onChange={setObj} />
            </label>
            {!objIsPronoun ? (
              <label>
                Object modifier
                <Select label="Object modifier" value={objMod} options={modOptions} onChange={setObjMod} />
              </label>
            ) : null}
          </>
        ) : null}
        {vocab.hasLocative && kind !== "possessive" ? (
          <label>
            Place (“in …”)
            <Select
              label="Place"
              value={loc}
              options={[
                { value: "", label: "none" },
                ...vocab.nouns.map((n) => ({ value: n.concept, label: `${n.gloss} (${n.spelled})` })),
              ]}
              onChange={setLoc}
            />
          </label>
        ) : null}
      </div>
      <div className="row composer-checks">
        {!subjIsPronoun ? (
          <label className="check">
            <input type="checkbox" checked={subjPlural} onChange={(e) => setSubjPlural(e.target.checked)} />
            Plural subject
          </label>
        ) : null}
        {kind === "transitive" && !objIsPronoun ? (
          <label className="check">
            <input type="checkbox" checked={objPlural} onChange={(e) => setObjPlural(e.target.checked)} />
            Plural object
          </label>
        ) : null}
        {vocab.hasNegation && kind !== "possessive" ? (
          <label className="check">
            <input type="checkbox" checked={negated} onChange={(e) => setNegated(e.target.checked)} />
            Negated
          </label>
        ) : null}
      </div>
      {composed ? (
        <Sample
          rendering={composed}
          label={
            composed.notes.length
              ? composed.notes.map((n) => PHRASE_NOTE[n]).join(", ").replace(/^./, (c) => c.toUpperCase())
              : "Composed utterance"
          }
        />
      ) : (
        <p className="muted small">This combination requires a grammatical form the language does not currently mark.</p>
      )}
      {ctx.onInscribe ? (
        <div className="composer-inscribe">
          <div className="row">
            <button
              type="button"
              disabled={!composed || stagedClauses.length >= 12}
              onClick={() => setStagedClauses((prev) => [...prev, spec])}
            >
              Add sentence to inscription ({stagedClauses.length || 0})
            </button>
            {stagedClauses.length > 0 ? (
              <button type="button" onClick={() => setStagedClauses([])}>
                Clear draft
              </button>
            ) : null}
          </div>
          {(stagedClauses.length > 0 || composed) ? (
            <div className="row composer-save-row">
              <input
                type="text"
                aria-label="Inscription title"
                value={title}
                onChange={(e) => setTitle(e.target.value)}
                placeholder="Title (such as Oath of the River)"
                maxLength={80}
              />
              <button
                type="button"
                className="primary"
                disabled={!title.trim() || (!stagedClauses.length && !composed)}
                onClick={() => {
                  const clauses = stagedClauses.length ? stagedClauses : [spec];
                  ctx.onInscribe!(title.trim(), clauses);
                  setStagedClauses([]);
                  setTitle("");
                }}
              >
                Inscribe in corpus
              </button>
            </div>
          ) : null}
        </div>
      ) : null}
    </section>
  );
}

/// Fixed utterances, grounded cultural texts, and live sentence composition.
export function Phrasebook({ variety: v, ctx }: SectionProps) {
  const reads = [
    ctx.engine.phrasebook(ctx.generation, v.id),
    ctx.engine.corpus(ctx.generation, v.id, ""),
  ] as const;
  const phrases = use(reads[0]);
  const corpus = use(reads[1]);
  if (!phrases.length && !corpus.texts.length) {
    return <p className="muted">No phrase can be said yet: the words are missing.</p>;
  }
  return <div className="language-section phrasebook">
    {corpus.texts.length > 0 ? (
      <section className="corpus-texts" aria-label="Texts and inscriptions">
        <h4>Texts and inscriptions</h4>
        {corpus.texts.map((text) => (
          <article key={text.id} className={`corpus-card corpus-${text.kind}`}>
            <header className="corpus-head">
              <h5>{text.title}</h5>
              <p className="muted small">{text.context}</p>
            </header>
            {text.clauses.map((clause, i) => (
              <Sample
                key={i}
                rendering={clause}
                label={
                  clause.notes.length
                    ? clause.notes.map((n) => PHRASE_NOTE[n]).join(", ").replace(/^./, (c) => c.toUpperCase())
                    : `Line ${i + 1}`
                }
              />
            ))}
          </article>
        ))}
      </section>
    ) : null}
    <ClauseComposer variety={v} vocab={corpus.vocabulary} ctx={ctx} />
    {phrases.length > 0 ? (
      <>
        <h4>Everyday utterances</h4>
        {phrases.map((phrase) => <div key={phrase.id} className="phrase">
          <Sample rendering={phrase} label={phrase.notes.length ? phrase.notes.map((note) => PHRASE_NOTE[note]).join("; ").replace(/^./, (c) => c.toUpperCase()) : "Said plainly"} />
        </div>)}
      </>
    ) : null}
    <TakeOut engine={ctx.engine} generation={ctx.generation} choices={[["Take phrasebook and texts as interlinear text", { what: "phrasebook", variety: v.id }]]}>
      Every utterance and cultural text with its sounds and a gloss set under every word.</TakeOut>
  </div>;
}

function GrammarCategory({ category, variety, ctx }: SectionProps & { category: Variety["grammar"]["categories"][number] }) {
  const { complete } = use(EditionContext);
  const markers = variety.grammar.markers.filter((marker) => marker.category === category.category);
  const current = markers.filter((marker) => marker.retired === null);
  const retired = markers.filter((marker) => marker.retired !== null).sort((a, b) => a.retired! - b.retired!);
  const unmarkedOnly = category.contrastRetention === 0 && current.length > 0 && current.every((m) => m.kind === "none");
  return <section className="grammar-category">
    <h5>{category.label}</h5>
    <p>{category.description} {category.eligible} {category.eligible === 1 ? "word" : "words"} can take this category. {unmarkedOnly
      ? "At present it carries no overt mark."
      : <>In {Math.round(category.howSynthetic * 100)}% of uses, it is distinguished within one word; in {Math.round(category.contrastRetention * 100)}% of uses, it remains <Explained term="grammatical contrast">audibly distinct</Explained>, including separate grammatical words.</>}</p>
    <h6 className="grammar-story-heading">How the marking changed</h6>
    <Pending reading={ctx.engine}><GrammarStoryList category={category} variety={variety} ctx={ctx} /></Pending>
    <h6>Current inventory</h6>
    {current.length ? <ul className="roster">{current.map((marker) => <GrammarInventoryMarker key={marker.id} marker={marker} variety={variety.id} ctx={ctx} />)}</ul> : <p className="muted small">No current marker is recorded.</p>}
    {retired.length ? <details className="grammar-appendix" open={complete || undefined}>
      <summary>Retired markers · dated appendix ({retired.length})</summary>
      <ul className="roster">{retired.map((marker) => <GrammarInventoryMarker key={marker.id} marker={marker} variety={variety.id} ctx={ctx} />)}</ul>
    </details> : null}
  </section>;
}

function GrammarStoryList({ category, variety, ctx }: SectionProps & { category: Variety["grammar"]["categories"][number] }) {
  const story = use(ctx.engine.grammarStory(ctx.generation, variety.id, category.category));
  const events: { generation: number; key: string; text: ReactNode }[] = [];
  for (const marker of story.markers) {
    const first = marker.forms[0];
    const label = marker.kind === "none"
      ? <span>Unmarked (∅)</span>
      : first ? <EvidenceForm form={first.form} /> : <span>Marker {marker.marker}</span>;
    events.push({ generation: marker.born, key: `${marker.marker}:born`, text: <>
      {marker.source ? <>{ctx.link({ kind: "word", variety: variety.id, concept: marker.source.concept }, <EvidenceForm form={marker.source.form} />)} “{marker.source.gloss}” → </> : null}
      {label}, {marker.kind === "none" ? "no overt marker" : marker.kind === "particle" ? "a separate grammatical word" : marker.kind === "pattern" ? "a vowel pattern" : "a bound marker"}.
      {first ? <> <ChangeCauseText cause={first.cause} ctx={ctx} />.</> : null}
    </> });
    marker.forms.slice(1).forEach((point, i) => events.push({ generation: point.generation, key: `${marker.marker}:form:${i}`, text: <>
      <EvidenceForm form={marker.forms[i].form} /> → <EvidenceForm form={point.form} />. <ChangeCauseText cause={point.cause} ctx={ctx} />.
    </> }));
    marker.shares.forEach((point, i) => events.push({ generation: point.generation, key: `${marker.marker}:share:${i}`, text: <>
      {label}: {Math.round(point.share * 100)}% of uses in this category.
    </> }));
    if (marker.retired !== null) events.push({ generation: marker.retired, key: `${marker.marker}:retired`, text: <>{label} retired; its dated forms are kept in the appendix.</> });
  }
  events.sort((a, b) => a.generation - b.generation);
  return events.length ? <ol className="history grammar-story">{events.map((event) => <li key={event.key}><span className="gen">{event.generation * YEARS}</span><span>{event.text}</span></li>)}</ol> : <p className="muted small">No dated marker story is recorded.</p>;
}

function GrammarInventoryMarker({ marker: m, variety, ctx }: { marker: GrammarMarker; variety: number; ctx: ChapterContext }) {
  const alternants = [...new Set(m.alternants?.map((form) => form.spelled).filter((spelled) => spelled !== m.spelled))];
  return <li>
    {m.kind === "none"
      ? <span className="word">Unmarked (∅)</span>
      : <><span className="word">{m.spelled || "∅"}</span>{m.said !== null ? <> · said <span className="word">{m.said}</span></> : null}{m.ipa ? <> <span className="ipa">/{m.ipa}/</span></> : null}</>}
    {alternants.length ? <> · by vowel harmony also {alternants.join(", ")}</> : null} · {m.kind === "pattern" ? <>vowel pattern <span className="ipa">{m.template}</span></> : m.kind === "none" ? "no overt marker" : m.kind === "particle" ? <Explained term="particle">separate word {m.side === "prefix" ? "before" : "after"} the stem</Explained> : <Explained term="affix">{m.side === "prefix" ? "prefix" : "suffix"}</Explained>}, {Math.round(m.share * 100)}% of uses; {m.scope === "pronouns" ? "on pronouns only" : <Explained term="productive">{m.productive ? "used to form new words in this category" : "not used to form new words in this category"}</Explained>}.
    {" "}Since {year(m.born)}{m.retired !== null ? `; retired in ${year(m.retired)}` : ""}.
    {m.origin.kind === "grammaticalized" ? <> From {ctx.link({ kind: "word", variety, concept: m.origin.concept }, `“${m.origin.gloss}”`)} through <Explained term="grammaticalization">grammaticalization</Explained>.</> : m.origin.kind === "imported" ? <> Imported from {language(m.origin.from, ctx)}.</> : m.origin.kind === "fused" ? <> Through <Explained term="fusion">fusion</Explained> from a <Explained term="particle">particle</Explained>.</> : m.origin.kind === "authored" ? " The author’s affix, given at founding." : " Founding marker."}
    {m.retired !== null ? <ol className="history">{m.history.map((line, i) => <li key={i}><span className="gen">{line.generation * YEARS}</span><span>{line.text}</span></li>)}</ol> : null}
  </li>;
}

export function LoanCauseText({ cause, ctx }: { cause: LoanCause; ctx: ChapterContext }) {
  let text: ReactNode;
  switch (cause.kind) {
    case "unrecorded": return <span className="muted"> Contact not recorded.</span>;
    case "contact": text = <>{CONTACT_NAME[cause.contact].toLowerCase()} between {people(cause.donor, ctx)} and {people(cause.recipient, ctx)}, since {year(cause.since)}</>; break;
    case "rule": text = <>the rule of {people(cause.ruler, ctx)} over {people(cause.ruled, ctx)}</>; break;
    case "faith": text = <>the faith of {ctx.link({ kind: "religion", id: cause.religion }, ctx.overview.religions[cause.religion]?.name ?? "an unrecorded faith")}{cause.teacher !== null ? <>, taught by {people(cause.teacher, ctx)}</> : null}</>; break;
    case "shift": text = <>{people(cause.community, ctx)} taking up another tongue, keeping words from {language(cause.fromVariety, ctx)}</>; break;
    case "city": text = <>contact in {ctx.overview.cities[cause.city]?.name.name ?? "a great city"}</>; break;
    case "coinage": text = <>a new idea among {cause.peoples.map((id, i) => <span key={id}>{i ? ", " : ""}{people(id, ctx)}</span>)}</>; break;
    case "classical": text = <>learning from {language(cause.classical, ctx)} by {people(cause.recipient, ctx)}</>; break;
  }
  const event = cause.event ? findAnnal(ctx.overview.annals, cause.event) : undefined;
  return <span className="loan-cause"> Through {text}{event ? <> ({ctx.link({ kind: "event", id: event.id }, year(event.generation))})</> : null}.</span>;
}

export function WordOrigin({ word: { origin, coined }, ctx }: { word: Pick<Variant, "origin" | "coined">; ctx: ChapterContext }) {
  return <span className={`origin origin-${origin.kind}`}>
    {coined ? coined.kind === "calque"
      ? <>Translated part by part from {language(coined.from!, ctx)} in {year(coined.generation)}.</>
      : <>{coined.kind === "compound" ? "Made" : "Derived"} in {year(coined.generation)} from {coined.parts.map((part, i) => <span key={i}>{i ? " and " : ""}<span className="word">{part.spelled}</span> “{part.gloss}”</span>)}.</>
      : <>{origin.kind === "borrowed" ? <>Borrowed from {origin.fromVariety !== null ? language(origin.fromVariety, ctx) : origin.from ?? "an unrecorded source"}</> : origin.kind === "kept" ? <>Kept from {origin.fromVariety !== null ? language(origin.fromVariety, ctx) : origin.from ?? "an earlier tongue"}</> : origin.kind === "derived" ? <>Built from “{origin.from}”</> : origin.kind === "coined" ? "Coined" : origin.kind === "authored" ? "Given by the author" : origin.authored ? "The author’s own root" : "Inherited"}, {year(origin.generation)}.</>}
    {coined?.opaqueSince !== null && coined?.opaqueSince !== undefined ? <> Its parts were no longer heard in it after {year(coined.opaqueSince)}.</> : null}
    {origin.cause ? <LoanCauseText cause={origin.cause} ctx={ctx} /> : null}
  </span>;
}

function LexicalEvidence({ row, variety, ctx }: SectionProps & { row: LexiconRow }) {
  const [open, setOpen] = useState(false);
  const { complete } = use(EditionContext);
  return <details className="lexical-evidence" open={complete || open} onToggle={(e) => setOpen(e.currentTarget.open)}>
    <summary>{row.competitors ? `${row.competitors} competing ${row.competitors === 1 ? "word" : "words"} · ` : ""}Origins, senses, and family cognates</summary>
    {complete || open ? <WordGloss engine={ctx.engine} generation={ctx.generation}
      variety={variety.id} concept={row.concept} onScrub={ctx.onYear}
      onOpenVariety={(id) => ctx.open({ kind: "word", variety: id, concept: row.concept })}
      renderCause={(cause) => <LoanCauseText cause={cause} ctx={ctx} />}
      renderOrigin={(word) => <WordOrigin word={word} ctx={ctx} />}
      renderLink={ctx.link}
      family={variety.family} overview={ctx.overview} /> : null}
  </details>;
}

export function Lexicon({ variety, ctx }: SectionProps) {
  const [view, setView] = useState(INITIAL_DICTIONARY);
  const { complete, apparatus } = use(EditionContext);
  return <div className="language-section">
    <details className="apparatus-note" open={complete || undefined}>
      <summary>How the lexicon is arranged · {variety.words.toLocaleString()} {variety.words === 1 ? "word" : "words"}</summary>
      <p>Vocabulary by semantic field first, tinted by origin, followed by every current meaning. Search and origin filters include competing words, and each entry opens competitors, stretched senses, <Explained term="paradigm">paradigms</Explained>, and cognates.</p>
    </details>
    <Dictionary engine={ctx.engine} version={ctx.version} generation={ctx.generation} variety={variety.id}
      view={complete ? INITIAL_DICTIONARY : ctx.dictionaryView ?? view} onView={ctx.onDictionaryView ?? setView}
      onConcept={(concept) => ctx.open({ kind: "word", variety: variety.id, concept })}
      onPreviewConcept={complete ? undefined : (concept) => ctx.onMapPreview?.(concept ? { concept } : null)}
      renderOrigin={(word) => <WordOrigin word={word} ctx={ctx} />}
      renderEvidence={complete && !apparatus ? undefined : (row) => <LexicalEvidence row={row} variety={variety} ctx={ctx} />}
      evidenceBelow={complete}
      rowId={ctx.wordAnchor ? (row) => ctx.wordAnchor!(variety.id, row.concept) : undefined}
      fieldMap />
    <TakeOut engine={ctx.engine} generation={ctx.generation} choices={[["Take the lexicon as CSV", { what: "lexicon", variety: variety.id }]]}>
      Every current word with its sounds, field, and origin, competing words included.</TakeOut>
  </div>;
}

export function Names({ variety: v, ctx }: SectionProps) {
  const lands = ctx.overview.places.flatMap((p) => p.names.filter((n) => n.variety === v.id).map((n) => ({ region: p.region, name: n })));
  const peoples = ctx.overview.communities.filter((c) => c.variety === v.id);
  const otherNames = ctx.overview.communities.flatMap((c) => c.exonyms
    .filter((name) => ctx.overview.communities[name.by]?.variety === v.id)
    .map((name) => ({ community: c.id, name })));
  return <div className="language-section">
    <p>{v.nameStyle === "double" ? "Two-part given names, built from two themes." : "One-word given names."}</p>
    <h4>Given names</h4>
    {v.names.length ? <ul className="roster given-names">{v.names.map((n, i) => <li key={i}>
      <span className="word">{n.name}</span> <span className="ipa">/{n.ipa}/</span> “{n.meaning}”
      {n.from !== null ? <> · from {language(n.from, ctx)} (sacred)</> : null}
    </li>)}</ul> : <p className="muted">No given names recorded.</p>}
    <h4>Lands named in this tongue</h4>
    {lands.length ? <ul className="roster">{lands.map(({ region, name: n }, i) => <li key={i}>
      {ctx.link({ kind: "land", region }, <span className="word">{landCardLabel(ctx.overview, ctx.map, region, n.spelled, lands.filter((other) => other.name.spelled === n.spelled).map((other) => other.region))}</span>)} <span className="ipa">/{n.ipa}/</span>
      {" "}“{n.meaning}” · {n.origin}, since {year(n.since)}
      {n.by !== null ? <>; coined by {people(n.by, ctx)}</> : null}{n.once ? `; once ${n.once}` : ""}.
    </li>)}</ul> : <p className="muted">No land names recorded in this tongue.</p>}
    <h4>Peoples named in this tongue</h4>
    {peoples.length ? <ul className="roster">{peoples.map((c) => <li key={c.id}>
      {people(c.id, ctx)} <span className="ipa">/{c.ipa}/</span> “{c.meaning}” · self-name coined in {year(c.coined)}
      {c.once ? `; once ${c.once}` : ""}.
    </li>)}</ul> : <p className="muted">No people’s self-name is recorded in this tongue.</p>}
    {otherNames.length ? <><h4>Names for other peoples</h4><ul className="roster">
      {otherNames.map(({ community, name }, i) => <li key={i}>
        <span className="word">{name.name}</span> for {people(community, ctx)}, as {people(name.by, ctx)} call them.
      </li>)}
    </ul></> : null}
    <TakeOut engine={ctx.engine} generation={ctx.generation} choices={[["Take every name as CSV", { what: "names", variety: v.id }]]}>
      Given names, peoples, lands, rivers, lakes, cities, states, and faiths, with what each meant.</TakeOut>
  </div>;
}

export function Standing({ variety: v, ctx }: SectionProps) {
  const speakers = ctx.overview.communities.filter((c) => c.ended === null && c.variety === v.id);
  const writers = ctx.overview.varieties.filter((w) => w.spoken && w.high === v.id && w.vernacular === null);
  const city = ctx.overview.cities.find((c) => c.townsfolk !== null && ctx.overview.communities[c.townsfolk]?.variety === v.id);
  const standing = individualAnnals(ctx.overview.annals).filter((a) =>
    (a.variety === v.id || a.languages.includes(v.id)) &&
    (a.kind === "standard" || a.kind === "classical" || a.kind === "vernacular" ||
      a.kind === "respelling" || a.kind === "koine" || a.kind === "faith" || (a.kind === "craft" && a.crafts.includes("writing"))));
  return <div className="language-section">
    <dl className="chapter-facts">
      <div><dt>Speech</dt><dd>{speakers.length ? speakers.map((c, i) => <span key={c.id}>
        {i ? ", " : ""}{people(c.id, ctx)}
      </span>) : "No living speakers"}.</dd></div>
      {v.standardOf !== null ? <div><dt>Standard</dt><dd>Of {ctx.link({ kind: "state", id: v.standardOf }, stateLabel(ctx.overview, v.standardOf))}.</dd></div> : null}
      {v.classicalOf !== null ? <div><dt>Classical</dt><dd>
        Kept by {ctx.link({ kind: "state", id: v.classicalOf }, stateLabel(ctx.overview, v.classicalOf))}
        {writers.length ? <>; written by speakers of {writers.map((w, i) => <span key={w.id}>{i ? ", " : ""}{language(w.id, ctx)}</span>)}</> : null}.
      </dd></div> : null}
      {v.sacredOf !== null ? <div><dt>Sacred</dt><dd>To {ctx.link({ kind: "religion", id: v.sacredOf }, ctx.overview.religions[v.sacredOf]?.name)}.</dd></div> : null}
      <div><dt>Writing</dt><dd>{v.high !== null && v.vernacular === null
        ? <>Its speakers {v.spoken ? "write" : "wrote"} {highRegister(v.high, ctx)}.</>
        : v.written !== null ? <>Written or last respelled in {year(v.written)}.</> : "Unwritten."}
      </dd></div>
      {v.vernacular !== null ? <div><dt>Vernacular</dt><dd>
        Its own speech written since {year(v.vernacular)}{v.high !== null ? <>, in place of {language(v.high, ctx)}</> : null}.
      </dd></div> : null}
      {v.purism.length ? <div><dt>Purism</dt><dd>
        {v.purism.map((p, i) => <span key={p.since}>{i ? "; " : ""}in {year(p.since)} its keepers wrote {p.replaced.slice(0, 3).map((w, j) => <span key={w.concept}>{j ? ", " : ""}<span className="word">{w.native}</span> for <span className="word">{w.loan}</span></span>)}{p.replaced.length > 3 ? `, and ${p.replaced.length - 3} more` : ""}</span>)}.
      </dd></div> : null}
      {v.koineOf !== null ? <div><dt>City speech</dt><dd>
        A koiné{city ? ` of ${city.name.name}` : ""}, levelled from {v.koineOf.map((s, i) => <span key={s.variety}>
          {i ? ", " : ""}{language(s.variety, ctx)} {Math.round(s.share * 100)}%
        </span>)}.
      </dd></div> : null}
    </dl>
    {standing.length ? <><h4>How it came to stand</h4><ol className="history">
      {standing.map((a) => <li key={a.id}><span className="gen">{a.generation * YEARS}</span>
        <span>{ctx.link({ kind: "event", id: a.id }, a.text.replaceAll("*", ""))}</span>
      </li>)}
    </ol></> : null}
  </div>;
}

export const CHAPTER = [
  { id: "position", title: "Position", tab: "Position", Section: Position },
  { id: "sounds", title: "Sounds", tab: "Sounds", Section: Sounds },
  { id: "laws", title: "Sound laws", tab: "Laws", Section: SoundLaws },
  { id: "script", title: "Writing", tab: "Script", Section: ScriptSection },
  { id: "building", title: "Word building", tab: "Builders", Section: WordBuilding },
  { id: "grammar", title: "Grammar", tab: "Grammar", Section: GrammarSketch },
  { id: "phrases", title: "Phrasebook and texts", tab: "Texts", Section: Phrasebook },
  { id: "lexicon", title: "Lexicon", tab: "Lexicon", Section: Lexicon },
  { id: "names", title: "Names", tab: "Names", Section: Names },
  { id: "standing", title: "Standing", tab: "Standing", Section: Standing },
];

export function ChapterSummary({ variety: v, section, ctx }: SectionProps & { section: string }) {
  switch (section) {
    case "position": {
      const size = ctx.overview.varieties.filter((d) => d.family === v.family).length;
      return <p>{v.parent === null ? "A founding tongue" : <>Descended from {language(v.parent, ctx)}</>};
        {" "}{size === 1 ? "the only language of its family" : `the ${size} languages of its family`}.
      </p>;
    }
    case "sounds": return <p>{v.consonants.length} {v.consonants.length === 1 ? "consonant" : "consonants"}, {v.vowels.length} {v.vowels.length === 1 ? "vowel" : "vowels"}; stress {STRESS_RULE[v.stress]}.</p>;
    case "laws": return <p>{v.laws.length ? <>{v.laws.length} {v.laws.length === 1 ? "law" : "laws"}; the latest in {year(v.laws.at(-1)!.generation)}: {v.laws.at(-1)!.label}.</> : "No sound laws yet."}</p>;
    case "script": return v.script
      ? <p>{SCRIPT_KIND_INFO[v.script.kind].name}, {v.script.direction === "rtl" ? "right to left" : "left to right"}, {v.script.graphemes.length} signs.</p>
      : v.high !== null && v.vernacular === null ? <p>Written in {language(v.high, ctx)}.</p> : <p>Unwritten.</p>;
    case "building": return <p>{v.wordBuilding}.</p>;
    case "grammar": return <p>{WORD_ORDER_PHRASE[v.grammar.order].summary}; {v.grammar.alignment === "ergative" ? ALIGNMENT_PHRASE.ergative.summary : MARKING_PHRASE[v.grammar.marking].summary}; {POSSESSOR_PHRASE[v.grammar.possessor].summary}.</p>;
    case "phrases": return <p>Texts, inscriptions, sentence composer, and everyday utterances.</p>;
    case "lexicon": return <p>{v.words.toLocaleString()} {v.words === 1 ? "word" : "words"}, with origins, competitors, and cognates.</p>;
    case "names": return <p>{v.names.slice(0, 3).map((n) => n.name).join(", ") || "No given names recorded"}; {v.nameStyle === "double" ? "two-part" : "one-word"} names.</p>;
    default: return <p>{v.spoken ? "Spoken" : "Silent"}{v.standardOf !== null ? "; standard" : ""}{v.classicalOf !== null ? "; classical" : ""}{v.sacredOf !== null ? "; sacred" : ""}; {v.high !== null && v.vernacular === null ? <>its speakers {v.spoken ? "write" : "wrote"} {highRegister(v.high, ctx)}</> : v.written !== null ? "written" : "unwritten"}.</p>;
  }
}
