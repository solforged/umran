import { useEffect, useMemo, useRef, useState } from "react";
import type { LawDraft } from "./ActionDialog";
import type { Action, LawPreview, LawRequest, Meaning, MeaningClass, MeaningField, MeaningRelation, MeaningTier, Overview, ReadEngine, Variety, WordBuild } from "../model";
import { YEARS } from "../model";
import { attempt, checkLaw } from "../engine";
import { capitalized, MEANING_CLASS, MEANING_RELATION, MEANING_TIER, NAME_KIND, RULE_TROUBLE, STRESS_RULE } from "../lore";
import { Specimen } from "./Specimen";
import { SoundKeys } from "./SoundKeys";
import { useAnswer } from "./Pending";

/// The author's decisions that write language rather than history: a sound
/// law, a meaning, a word. Each form stages its action for the dialog's
/// footer and clears it while the engine refuses.

const NONE: never[] = [];
/// A language's sounds in catalog IPA, for the keys beside a field.
function inventory(overview: Overview, variety: number): string[] | null {
  const language = overview.varieties[variety];
  return language ? [...language.consonants, ...language.vowels] : null;
}

/// Meaning sets that are not fields of the catalog.
const NOT_FIELDS = ["core", "specimen", "custom"];

/// A value once it has stopped changing for `ms`, so a full-lexicon preview
/// waits for the typing to settle.
function useSettled<T>(value: T, ms: number): T {
  const [settled, setSettled] = useState(value);
  useEffect(() => {
    const timer = window.setTimeout(() => setSettled(value), ms);
    return () => window.clearTimeout(timer);
  }, [value, ms]);
  return settled;
}

function LanguagePick({ languages, variety, onChange }: { languages: Variety[]; variety: number; onChange: (id: number) => void }) {
  return <label>
    Language
    <select value={variety} onChange={(e) => onChange(Number(e.target.value))}>
      {languages.map((v) => <option key={v.id} value={v.id}>{v.name}</option>)}
    </select>
  </label>;
}

/// Every word and name the law would change, through the engine's own path.
function LawPreviewTable({ preview }: { preview: LawPreview }) {
  const [all, setAll] = useState(false);
  const shown = all ? preview.words : preview.words.slice(0, 24);
  const changed = preview.words.length + preview.names.length;
  // Competing words share a meaning; the lexicon counts meanings.
  const meanings = new Set(preview.words.map((word) => word.concept)).size;
  return <div className="law-preview">
    <p className={changed ? "muted small" : "notice"}>
      {changed ? <>{preview.words.length} {preview.words.length === 1 ? "word" : "words"}{meanings !== preview.words.length ? ` (in ${meanings} meanings, with competing words)` : ""} and {preview.names.length} {preview.names.length === 1 ? "name" : "names"} change; {preview.unchangedWords} words and {preview.unchangedNames} names stay as they are.</>
        : "This law would change nothing that is said now."}
      {preview.stress ? <> Stress moves from {STRESS_RULE[preview.stress.before]} to {STRESS_RULE[preview.stress.after]}.</> : null}
    </p>
    {preview.rules.some((rule) => rule.unrealisable) ? <p className="notice">
      {preview.rules.filter((rule) => rule.unrealisable).map((rule) => <span key={rule.source}><code>{rule.source}</code> matched {rule.unrealisable} {rule.unrealisable === 1 ? "sound" : "sounds"} it cannot turn into any catalog sound; those stay. </span>)}
    </p> : null}
    {preview.rules.length > 1 ? <ul className="law-preview-rules">{preview.rules.map((rule) => <li key={rule.source}><code>{rule.source}</code> <span className="muted small">{rule.changed} {rule.changed === 1 ? "change" : "changes"}</span></li>)}</ul> : null}
    {preview.scratch?.length ? <div className="law-scratch-results">
      <p className="muted small">Scratch test forms</p>
      <ul className="law-preview-rules">
        {preview.scratch.map((item, i) => <li key={`${item.input}-${i}`}>
          <span className="ipa">/{item.input}/</span>{" "}
          {item.error ? <span className="muted small">{item.error}</span> : <>
            {item.steps.map((step, j) => <span key={j} className="law-step">→ <span className="ipa">/{step}/</span> </span>)}
            → <span className="ipa">/{item.after}/</span>
            {item.spelled ? <> (<span className="word">{item.spelled}</span>)</> : null}
          </>}
        </li>)}
      </ul>
    </div> : null}
    {preview.words.length ? <div className="table-wrap"><table className="law-words">
      <thead><tr><th>Meaning</th><th>Before → after</th></tr></thead>
      <tbody>{shown.map((word, i) => <tr key={i}>
        <td>{word.gloss}</td>
        <td>
          <span className="word">{word.spelledBefore}</span> <span className="ipa">/{word.before}/</span>
          {word.steps?.map((step, j) => <span key={j} className="law-step"> → <span className="ipa">/{step}/</span></span>)}
          {" "}→ <span className="word">{word.spelledAfter}</span> <span className="ipa">/{word.after}/</span>
        </td>
      </tr>)}</tbody>
    </table></div> : null}
    {preview.words.length > shown.length ? <button type="button" className="link" onClick={() => setAll(true)}>All {preview.words.length} words</button> : null}
    {preview.names.length ? <ul className="law-preview-names">{preview.names.map((name, i) => <li key={i}>
      <span className="muted small">{NAME_KIND[name.kind]}{name.of ? <> <span className="word">{capitalized(name.of)}</span></> : name.kind.endsWith("exonym") ? " a place the chart leaves unnamed" : null}</span> <span className="word">{capitalized(name.spelledBefore)}</span> <span className="ipa">/{name.before}/</span> → <span className="word">{capitalized(name.spelledAfter)}</span> <span className="ipa">/{name.after}/</span>
    </li>)}</ul> : null}
  </div>;
}

function LawPreviewRead({ engine, overview, variety, law }: { engine: ReadEngine; overview: Overview; variety: number; law: LawRequest }) {
  const outcome = useAnswer(attempt(engine.lawPreview(overview.point, variety, law)), true);
  if (!outcome) return <p className="pending" role="status">Applying the law to every word…</p>;
  if (outcome.error !== null) return <p className="notice error" role="alert">{outcome.error}</p>;
  return <LawPreviewTable preview={outcome.value} />;
}

export function LawDecision({ open, overview, engine, languages, initialVariety, draft = null, onStage }: {
  open: boolean; overview: Overview; engine: ReadEngine; languages: Variety[];
  initialVariety?: number;
  draft?: LawDraft | null;
  onStage: (action: Action | null) => void;
}) {
  const defaultVariety = draft && languages.some((v) => v.id === draft.variety)
    ? draft.variety
    : initialVariety !== undefined && languages.some((v) => v.id === initialVariety)
      ? initialVariety
      : languages[0]?.id ?? -1;
  const [variety, setVariety] = useState(defaultVariety);
  const [mode, setMode] = useState<"catalog" | "written">(draft ? "written" : "catalog");
  const [catalog, setCatalog] = useState<string | null>(null);
  const [title, setTitle] = useState(draft?.title ?? "");
  const [source, setSource] = useState(draft?.source ?? "");
  const [scratchRaw, setScratchRaw] = useState("");
  const choices = useAnswer(open && mode === "catalog" && variety >= 0 ? engine.lawChoices(overview.point, variety) : null) ?? NONE;
  const report = useMemo(() => title.trim() || source.trim() ? checkLaw(title, source) : null, [title, source]);
  // The full preview applies the law to every word; wait for the typing to settle.
  const settled = useSettled(report?.law ?? null, 350);
  const settledScratch = useSettled(scratchRaw, 300);
  const scratchList = useMemo(() => settledScratch.split(/[\s,]+/).map((w) => w.trim()).filter(Boolean).slice(0, 12), [settledScratch]);
  const written: LawRequest | null = useMemo(
    () => settled ? { authored: settled, ...(scratchList.length ? { scratch: scratchList } : {}) } : null,
    [settled, scratchList],
  );
  const outcome = useAnswer(open && mode === "written" && variety >= 0 && written ? attempt(engine.lawPreview(overview.point, variety, written)) : null, true);
  const writtenChanges = outcome && outcome.error === null && outcome.value.words.length + outcome.value.names.length > 0;
  useEffect(() => {
    if (mode === "catalog") onStage(catalog && choices.some((choice) => choice.id === catalog) ? { kind: "law", variety, law: catalog } : null);
    else onStage(writtenChanges && settled ? { kind: "authored", variety, law: settled } : null);
  }, [mode, catalog, choices, variety, settled, writtenChanges, onStage]);
  const trouble = report?.rules.filter((rule) => rule.status !== "ok" && rule.status !== "empty") ?? NONE;
  const rules = useRef<HTMLTextAreaElement>(null);
  return <>
    <LanguagePick languages={languages} variety={variety} onChange={(id) => { setVariety(id); setCatalog(null); }} />
    <div className="segmented" role="tablist" aria-label="Where the law comes from">
      <button type="button" role="tab" aria-selected={mode === "catalog"} onClick={() => setMode("catalog")}>From the catalog</button>
      <button type="button" role="tab" aria-selected={mode === "written"} onClick={() => setMode("written")}>In your own hand</button>
    </div>
    {mode === "catalog" ? <>
      {choices.length ? <fieldset className="law-choices">
        <legend>Sound change</legend>
        {choices.map((choice) => <div className="law-choice" key={choice.id}>
          <input type="radio" name="law" id={`law-choice-${choice.id}`} checked={catalog === choice.id}
            onChange={() => setCatalog(choice.id)} />
          <div>
            <label htmlFor={`law-choice-${choice.id}`}><strong>{choice.label}</strong><span className="muted small">{choice.words} {choice.words === 1 ? "word" : "words"}{choice.names ? `, ${choice.names} ${choice.names === 1 ? "name" : "names"}` : ""}</span></label>
            {catalog === choice.id ? <LawPreviewRead engine={engine} overview={overview} variety={variety} law={{ catalog: choice.id, ...(scratchList.length ? { scratch: scratchList } : {}) }} /> : <Specimen words={choice.specimen} changes />}
            {choice.recent ? <small>happened here lately</small> : null}
          </div>
        </div>)}
      </fieldset> : <p className="muted">Nothing in the catalog would change a word of this language now.</p>}
    </> : <>
      <label>
        Name of the law
        <input type="text" value={title} maxLength={60} placeholder="The great lenition" onChange={(e) => setTitle(e.target.value)} />
      </label>
      <label>
        Rules, one to a line
        <textarea ref={rules} className="law-source" value={source} rows={Math.min(10, Math.max(3, source.split("\n").length + 1))} spellCheck={false} autoCapitalize="off" autoCorrect="off"
          placeholder={"p > f / _ #\n[voiceless stop] > [voiced] / V _ V\na > e / _ .. [front]"} onChange={(e) => setSource(e.target.value)} />
        <small>Sounds are the catalog’s IPA. <code>C</code> and <code>V</code> are any consonant or vowel; <code>[voiceless stop]</code>, <code>[front]</code>, <code>[long]</code>, <code>[stressed]</code> name classes; <code>#</code> is the edge of the word; <code>∅</code> is no sound, so <code>h &gt; ∅</code> drops one and <code>∅ &gt; e / # _ sC</code> adds one; <code>!s</code> is anything but s; <code>_ .. [front]</code> looks to the next syllable’s vowel; <code>stress &gt; initial</code> moves the stress. Two sounds may trade places (<code>sk &gt; ks</code>) or become one (<code>ai &gt; e</code>), and one may become two (<code>e &gt; je</code>). Up to three sounds stand on each side of the blank.</small>
      </label>
      <SoundKeys sounds={inventory(overview, variety)} field={rules} value={source} onChange={setSource} notation />
      <label>
        Scratch test words (optional)
        <input type="text" value={scratchRaw} spellCheck={false} autoCapitalize="off" autoCorrect="off" placeholder="pater kʷetwores" onChange={(e) => setScratchRaw(e.target.value)} />
        <small>Space-separated catalog IPA forms to step through your rules without adding them to the lexicon.</small>
      </label>
      {report ? <ul className="law-rules-check">{report.rules.filter((rule) => rule.status !== "empty").map((rule) => <li key={rule.line} className={rule.status === "ok" ? "ok" : "trouble"}>
        <code>{rule.source}</code>
        <span className="small">{rule.status === "ok" ? rule.reading : <>{RULE_TROUBLE[rule.status]}{rule.message ? `: ${rule.message}` : ""}</>}</span>
      </li>)}</ul> : null}
      {report && !trouble.length && report.law && written ? <LawPreviewRead engine={engine} overview={overview} variety={variety} law={written} /> : null}
    </>}
  </>;
}

function slug(gloss: string): string {
  return gloss.toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/^to /, "").replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "").slice(0, 32);
}

export function MeaningDecision({ open, overview, engine, onStage }: {
  open: boolean; overview: Overview; engine: ReadEngine; onStage: (action: Action | null) => void;
}) {
  const [gloss, setGloss] = useState("");
  const [id, setId] = useState("");
  const [idTouched, setIdTouched] = useState(false);
  const [field, setField] = useState<MeaningField>("house");
  const [shape, setShape] = useState<"count" | "mass" | "event" | "property">("count");
  const [tier, setTier] = useState<MeaningTier>("everyday");
  const [base, setBase] = useState("");
  const [relation, setRelation] = useState<MeaningRelation>("place");
  const sets = useAnswer(open ? engine.meaningSets() : null) ?? NONE;
  const meanings = useAnswer(open ? engine.meanings(overview.generation) : null) ?? NONE;
  const name = idTouched ? id : slug(gloss);
  const meaning: Meaning = useMemo(() => ({
    id: name, gloss: gloss.trim(), field,
    class: (shape === "event" ? "event" : shape === "property" ? "property" : "entity") as MeaningClass,
    countable: shape === "count", tier,
    from: base ? { base, relation } : null,
  }), [name, gloss, field, shape, tier, base, relation]);
  const check = useAnswer(open && meaning.gloss && meaning.id ? attempt(engine.checkMeaning(overview.point, meaning)) : null, true);
  const ok = check?.error === null && check.value.status === "ok";
  useEffect(() => { onStage(ok ? { kind: "meaning", meaning } : null); }, [ok, meaning, onStage]);
  const baseMeaning = meanings.find((concept) => concept.id === base);
  const taken = check?.error === null && check.value.status === "taken" ? meanings.find((concept) => concept.id === meaning.id) : undefined;
  return <>
    <label>
      Meaning
      <input type="text" value={gloss} maxLength={40} placeholder="hearth" onChange={(e) => setGloss(e.target.value)} />
      <small>In English, as the catalog glosses its meanings: <i>hearth</i>, <i>to forge</i>, <i>sacred</i>.</small>
    </label>
    <label>
      Short name
      <input type="text" value={name} maxLength={32} spellCheck={false} onChange={(e) => { setIdTouched(true); setId(e.target.value.toLowerCase().replace(/[^a-z0-9-]/g, "-")); }} />
      <small>How tables, roots, and exports refer to it; letters, digits, and hyphens.</small>
    </label>
    <div className="form-row">
      <label>
        Kind
        <select value={shape} onChange={(e) => setShape(e.target.value as typeof shape)}>
          {(["count", "mass", "event", "property"] as const).map((kind) => <option key={kind} value={kind}>{MEANING_CLASS[kind]}</option>)}
        </select>
      </label>
      <label>
        Field
        <select value={field} onChange={(e) => setField(e.target.value as MeaningField)}>
          {sets.filter((set) => !NOT_FIELDS.includes(set.id)).map((set) => <option key={set.id} value={set.id}>{set.label}</option>)}
        </select>
      </label>
      <label>
        How bound to a way of life
        <select value={tier} onChange={(e) => setTier(e.target.value as MeaningTier)}>
          {(["basic", "everyday", "specialized"] as const).map((t) => <option key={t} value={t}>{MEANING_TIER[t].name}</option>)}
        </select>
        <small>{MEANING_TIER[tier].drives}</small>
      </label>
    </div>
    <div className="form-row">
      <label>
        Built from
        <input type="text" list="meaning-bases" value={base} spellCheck={false} placeholder="none; a fresh root" onChange={(e) => setBase(e.target.value.trim())} />
        <datalist id="meaning-bases">{meanings.filter((concept) => !concept.pronoun).map((concept) => <option key={concept.id} value={concept.id}>{concept.gloss}</option>)}</datalist>
        <small>{baseMeaning ? <>Languages that build words will derive it from their word for “{baseMeaning.gloss}”.</> : "Another meaning’s short name, where a language should derive this one from it."}</small>
      </label>
      {base ? <label>
        As its
        <select value={relation} onChange={(e) => setRelation(e.target.value as MeaningRelation)}>
          {(Object.keys(MEANING_RELATION) as MeaningRelation[]).map((r) => <option key={r} value={r}>{MEANING_RELATION[r]}</option>)}
        </select>
      </label> : null}
    </div>
    {check ? <p className={ok ? "muted small" : "notice"} role="status">
      {check.error !== null ? check.error : ok ? `Every living language will find a word for “${meaning.gloss}” in the years after ${overview.generation * YEARS}${overview.generation === 0 ? ", or carry one from its founding" : ""}.` : taken ? <>This world has “{taken.gloss}” already{taken.custom ? ", as a meaning of yours" : ", from the catalog"}, so every language has or will find a word for it. To add a different meaning, give it another short name.</>
        : <>{check.value.message}{check.value.suggestions.length ? <> Perhaps you mean {check.value.suggestions.map((s, i) => <span key={s}>{i ? ", " : ""}<code>{s}</code></span>)}.</> : null}</>}
    </p> : null}
  </>;
}

export function WordDecision({ open, overview, engine, languages, initialVariety, onStage }: {
  open: boolean; overview: Overview; engine: ReadEngine; languages: Variety[]; initialVariety?: number; onStage: (action: Action | null) => void;
}) {
  const defaultVariety = initialVariety !== undefined && languages.some((v) => v.id === initialVariety)
    ? initialVariety
    : languages[0]?.id ?? -1;
  const [variety, setVariety] = useState(defaultVariety);
  const [mode, setMode] = useState<"root" | "compound" | "derived" | "loan">("root");
  const [concept, setConcept] = useState("");
  const [ipa, setIpa] = useState("");
  const [modifier, setModifier] = useState("");
  const [head, setHead] = useState("");
  const [base, setBase] = useState("");
  const [relation, setRelation] = useState<MeaningRelation>("place");
  const donors = useMemo(
    () => overview.varieties.filter((v) => v.id !== variety && v.born <= overview.generation),
    [overview.varieties, overview.generation, variety],
  );
  const [donor, setDonor] = useState(donors[0]?.id ?? -1);
  const [sourceConcept, setSourceConcept] = useState("");
  useEffect(() => {
    if (!donors.some((v) => v.id === donor)) setDonor(donors[0]?.id ?? -1);
  }, [donors, donor]);
  const meanings = useAnswer(open ? engine.meanings(overview.generation) : null) ?? NONE;
  const chosen = meanings.find((m) => m.id === concept);
  const build: WordBuild | null = useMemo(() => {
    if (mode === "compound") return modifier && head ? { kind: "compound", modifier, head } : null;
    if (mode === "derived") return base ? { kind: "derived", base, relation } : null;
    if (mode === "loan") return donor >= 0 && (sourceConcept || concept) ? { kind: "loan", from: donor, sourceConcept: sourceConcept || concept } : null;
    return null;
  }, [mode, modifier, head, base, relation, donor, sourceConcept, concept]);
  const payload = mode === "root" ? ipa.trim() : build ? JSON.stringify(build) : "";
  const check = useAnswer(open && variety >= 0 && concept && payload ? attempt(engine.checkWord(overview.point, variety, concept, payload)) : null, true);
  const ok = check?.error === null && check.value.status === "ok";
  useEffect(() => {
    if (!ok) { onStage(null); return; }
    if (mode === "root") onStage({ kind: "word", variety, concept, ipa: ipa.trim() });
    else if (build) onStage({ kind: "build-word", variety, concept, build });
  }, [ok, mode, variety, concept, ipa, build, onStage]);
  const current = check?.error === null ? check.value.current : null;
  const form = useRef<HTMLInputElement>(null);
  return <>
    <LanguagePick languages={languages} variety={variety} onChange={setVariety} />
    <div className="segmented" role="tablist" aria-label="How the word is made">
      <button type="button" role="tab" aria-selected={mode === "root"} onClick={() => setMode("root")}>Fresh root</button>
      <button type="button" role="tab" aria-selected={mode === "compound"} onClick={() => setMode("compound")}>Compound</button>
      <button type="button" role="tab" aria-selected={mode === "derived"} onClick={() => setMode("derived")}>Derive</button>
      <button type="button" role="tab" aria-selected={mode === "loan"} disabled={!donors.length} onClick={() => setMode("loan")}>Borrow</button>
    </div>
    <label>
      Meaning
      <input type="text" list="word-meanings" value={concept} spellCheck={false} placeholder="water" onChange={(e) => setConcept(e.target.value.trim())} />
      <datalist id="word-meanings">{meanings.filter((m) => !m.pronoun).map((m) => <option key={m.id} value={m.id}>{m.gloss}</option>)}</datalist>
      <small>{chosen ? current ? <>They say <span className="word">{current.spelled}</span> <span className="ipa">/{current.form}/</span> for “{chosen.gloss}” now; yours takes its place and the old word may linger beside it.</> : <>“{chosen.gloss}”: they have no word for it yet.</> : "A meaning’s short name from the catalog or one you added."}</small>
    </label>
    {mode === "root" ? <>
      <label>
        Their word
        <input ref={form} type="text" value={ipa} spellCheck={false} autoCapitalize="off" autoCorrect="off" placeholder="kaːr" onChange={(e) => setIpa(e.target.value)} />
        <small>In the catalog’s IPA, using sounds this language has. Sound change wears it like any word from here on.</small>
      </label>
      <SoundKeys sounds={inventory(overview, variety)} field={form} value={ipa} onChange={setIpa} />
    </> : mode === "compound" ? <div className="form-row">
      <label>
        Modifier meaning
        <input type="text" list="word-meanings" value={modifier} spellCheck={false} placeholder="big" onChange={(e) => setModifier(e.target.value.trim())} />
      </label>
      <label>
        Head meaning
        <input type="text" list="word-meanings" value={head} spellCheck={false} placeholder="stone" onChange={(e) => setHead(e.target.value.trim())} />
        <small>Joined in this language’s own compound order and sandhi.</small>
      </label>
    </div> : mode === "derived" ? <div className="form-row">
      <label>
        Base meaning
        <input type="text" list="word-meanings" value={base} spellCheck={false} placeholder="fire" onChange={(e) => setBase(e.target.value.trim())} />
      </label>
      <label>
        As its
        <select value={relation} onChange={(e) => setRelation(e.target.value as MeaningRelation)}>
          {(Object.keys(MEANING_RELATION) as MeaningRelation[]).map((r) => <option key={r} value={r}>{MEANING_RELATION[r]}</option>)}
        </select>
      </label>
    </div> : <div className="form-row">
      <label>
        Borrow from
        <select value={donor} onChange={(e) => setDonor(Number(e.target.value))}>
          {donors.map((v) => <option key={v.id} value={v.id}>{v.name}{v.spoken ? "" : " (silent or classical)"}</option>)}
        </select>
      </label>
      <label>
        Donor meaning
        <input type="text" list="word-meanings" value={sourceConcept} spellCheck={false} placeholder={concept || "same meaning"} onChange={(e) => setSourceConcept(e.target.value.trim())} />
        <small>Leave blank to borrow their word for the same meaning, adapted through this language’s ear.</small>
      </label>
    </div>}
    {check ? <p className={ok ? "muted small" : "notice"} role="status">
      {check.error !== null ? check.error : ok ? <>Spelled <span className="word">{check.value.spelled}</span>{check.value.ipa ? <> <span className="ipa">/{check.value.ipa}/</span></> : null} in their hand.</>
        : <>{WORD_TROUBLE[check.value.status]}{check.value.detail ? ` (${check.value.detail})` : ""}{check.value.suggestions.length ? <>; try {check.value.suggestions.map((s, i) => <span key={s}>{i ? ", " : ""}<code>{s}</code></span>)}</> : null}.</>}
    </p> : null}
  </>;
}

const WORD_TROUBLE = {
  ok: "",
  "unknown-meaning": "No meaning by that name",
  "bad-ipa": "The form cannot be read as catalog IPA",
  "no-vowel": "The form has no vowel",
  "outside-inventory": "The form uses a sound this language does not have",
  pronoun: "Pronouns are not given this way",
  dead: "No one speaks this language now",
  "build-error": "Cannot build that word",
} as const;
