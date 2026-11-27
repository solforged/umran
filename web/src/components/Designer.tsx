import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { frequencyDesign, presetDesign, preview } from "../engine";
import type { Alignment, Catalog, LanguageDesign, LongVowelStyle, Naming, SoundInfo, StressRule } from "../model";
import { NamingSelect } from "./NamingSelect";
import { Select } from "./Phrase";
import { ALIGNMENT_PHRASE, PEOPLE_NAME, STRESS_RULE } from "../lore";
import { Explained } from "./Explained";

export interface Founding {
  naming: Naming;
  design: LanguageDesign;
  /// The language's own seed, the one previewed.
  seed: number;
  power: number;
  openness: number;
}

export function randomSeed(): number {
  return Math.floor(Math.random() * 0xffff_ffff);
}

const SECONDARY_ORDER = ["plain", "aspirated", "breathy", "labialized", "rounded"];

/// Design a language before founding it: pick its sounds on a chart, set a
/// few knobs, and watch the words it would have.
export function Designer({
  catalog,
  submit,
  initial,
  onFound,
  onCancel,
}: {
  catalog: Catalog;
  /// What the button that accepts the design says.
  submit: string;
  /// The design to start from, if any.
  initial?: Founding;
  onFound: (founding: Founding) => void;
  onCancel?: () => void;
}) {
  const [seed, setSeed] = useState(() => initial?.seed ?? randomSeed());
  const [consonants, setConsonants] = useState(18);
  const [vowels, setVowels] = useState(5);
  const [design, setDesign] = useState<LanguageDesign>(() => initial?.design ?? frequencyDesign(seed, 18, 5));
  const [naming, setNaming] = useState<Naming>(initial?.naming ?? { kind: "people" });
  const [power, setPower] = useState(initial?.power ?? 0.5);
  const [openness, setOpenness] = useState(initial?.openness ?? 0.5);
  const result = useMemo(() => preview(design, seed, naming), [design, seed, naming]);
  const chartRef = useRef<HTMLDivElement>(null);
  const [moreSounds, setMoreSounds] = useState(false);
  useEffect(() => {
    const chart = chartRef.current;
    if (!chart) return;
    const update = () => setMoreSounds(chart.scrollWidth - chart.clientWidth - chart.scrollLeft > 1);
    const observer = new ResizeObserver(update);
    observer.observe(chart);
    if (chart.firstElementChild) observer.observe(chart.firstElementChild);
    chart.addEventListener("scroll", update);
    update();
    return () => {
      observer.disconnect();
      chart.removeEventListener("scroll", update);
    };
  }, []);
  const set = (patch: Partial<LanguageDesign>) => setDesign((d) => ({ ...d, ...patch }));
  // The clusters as typed, so a space can be typed before the next one.
  const [clusters, setClusters] = useState(() => (initial?.design.clusters ?? []).join(" "));

  const state = (ipa: string) => design.sounds.find((s) => s.ipa === ipa);
  const cycle = (ipa: string) => {
    const current = state(ipa);
    const sounds = design.sounds.filter((s) => s.ipa !== ipa);
    if (!current) sounds.push({ ipa, favoured: false });
    else if (!current.favoured) sounds.push({ ipa, favoured: true });
    set({ sounds });
  };

  const chip = (sound: SoundInfo) => {
    const s = state(sound.ipa);
    const label = s ? (s.favoured ? "favoured" : "used") : "not used";
    return (
      <button
        key={sound.ipa}
        type="button"
        className={`chip ${s ? (s.favoured ? "favoured" : "used") : "off"}`}
        title={`${sound.ipa} · written ${sound.roman} · in ${Math.round(sound.share * 100)}% of languages · ${label}`}
        aria-pressed={Boolean(s)}
        onClick={() => cycle(sound.ipa)}
      >
        {sound.ipa}
      </button>
    );
  };

  const order = (a: SoundInfo, b: SoundInfo) =>
    SECONDARY_ORDER.indexOf(a.secondary) - SECONDARY_ORDER.indexOf(b.secondary) ||
    Number(a.voiced) - Number(b.voiced);
  const consonantSounds = catalog.sounds.filter((s) => !s.vowel);
  const vowelSounds = catalog.sounds.filter((s) => s.vowel);
  const places = catalog.places.filter((p) => consonantSounds.some((s) => s.column === p));
  const manners = catalog.manners.filter((m) => consonantSounds.some((s) => s.row === m));
  const heights = catalog.heights.filter((h) => vowelSounds.some((s) => s.row === h));
  const backs = ["front", "central", "back"];

  const knob = (label: string, value: number, update: (v: number) => void, low: string, high: string) => (
    <label className="knob">
      <span>{label}</span>
      <span className="knob-scale">
        <small>{low}</small>
        <input type="range" min={0} max={1} step={0.05} value={value} onChange={(e) => update(Number(e.target.value))} />
        <small>{high}</small>
      </span>
    </label>
  );

  const letters = (ipa: string) => design.spelling.overrides.find(([from]) => from === ipa)?.[1] ?? "";
  const setLetters = (ipa: string, to: string) => {
    const overrides = design.spelling.overrides.filter(([from]) => from !== ipa);
    if (to.trim() !== "") overrides.push([ipa, to.trim()]);
    set({ spelling: { ...design.spelling, overrides } });
  };

  const sounds = design.sounds.length;
  const chosenVowels = design.sounds.filter((s) => vowelSounds.some((v) => v.ipa === s.ipa)).length;

  return (
    <form
      className="designer"
      onSubmit={(e) => {
        e.preventDefault();
        if (typeof result === "string") return;
        onFound({ naming, design, seed, power, openness });
      }}
    >
      <div className="designer-controls">
        <section className="designer-row">
          <label>
            Start from
            <Select
              label="Start from"
              value=""
              summary="Choose a starting point…"
              options={catalog.presets.map((p) => ({ value: p.id, label: p.name, detail: p.description }))}
              onChange={(preset) => {
                if (preset) {
                  setDesign((current) => ({ ...presetDesign(preset, seed), ...(current.grammar ? { grammar: current.grammar } : {}) }));
                  setClusters("");
                }
              }}
            />
          </label>
          <label>
            Consonants for a redraw <output>{consonants}</output>
            <input type="range" min={6} max={30} value={consonants} onChange={(e) => setConsonants(Number(e.target.value))} />
            <small>{sounds - chosenVowels} chosen now; the slider sets the redraw target.</small>
          </label>
          <label>
            Vowels for a redraw <output>{vowels}</output>
            <input type="range" min={2} max={10} value={vowels} onChange={(e) => setVowels(Number(e.target.value))} />
            <small>{chosenVowels} chosen now; the slider sets the redraw target.</small>
          </label>
          <button type="button" onClick={() => { setDesign((current) => ({ ...frequencyDesign(seed, consonants, vowels), ...(current.grammar ? { grammar: current.grammar } : {}) })); setClusters(""); }}>
            Draw by world frequency
          </button>
        </section>

        <Section title={`Consonants · ${sounds - chosenVowels} chosen`}>
          <p className="muted small">Click a sound: not used → used → favoured. Favoured sounds appear more often and sound changes lean toward them.</p>
          <div ref={chartRef} className={`chart-wrap${moreSounds ? " has-more" : ""}`}>
            <table className="chart">
              <thead>
                <tr>
                  <th />
                  {places.map((p) => (
                    <th key={p}>{p}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {manners.map((m) => (
                  <tr key={m}>
                    <th>{m}</th>
                    {places.map((p) => (
                      <td key={p}>
                        {consonantSounds
                          .filter((s) => s.row === m && s.column === p)
                          .sort(order)
                          .map(chip)}
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Section>

        <Section title={`Vowels · ${chosenVowels} chosen`}>
          <table className="chart vowels">
            <thead>
              <tr>
                <th />
                {backs.map((b) => (
                  <th key={b}>{b}</th>
                ))}
              </tr>
            </thead>
            <tbody>
              {heights.map((h) => (
                <tr key={h}>
                  <th>{h}</th>
                  {backs.map((b) => (
                    <td key={b}>
                      {vowelSounds
                        .filter((s) => s.row === h && s.column === b)
                        .sort(order)
                        .map(chip)}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </Section>

        <Section title="Shape">
          {knob("Word length", design.wordLength, (v) => set({ wordLength: v }), "short", "long")}
          {knob("Final consonants", design.finalConsonants, (v) => set({ finalConsonants: v }), "open", "closed")}
          {knob("Long vowels", design.longVowels, (v) => set({ longVowels: v }), "none", "many")}
          {knob("Long consonants", design.geminates ?? 0, (v) => set({ geminates: v }), "none", "many")}
          <p className="muted small">A <Explained term="geminate">long consonant</Explained> inside a word, as in Italian fatto.</p>
          {knob("Consonants repeated across syllables", design.repetition, (v) => set({ repetition: v }), "avoided", "common")}
          <p className="muted small">As in mama; not a long consonant such as tt.</p>
          <label>
            <Explained term="stress">Stress</Explained> falls
            <Select<StressRule | "">
              label="Stress falls"
              value={design.stress ?? ""}
              options={[
                { value: "", label: "as their speech falls out" },
                ...(Object.keys(STRESS_RULE) as StressRule[]).map((rule) => ({ value: rule, label: STRESS_RULE[rule] })),
              ]}
              onChange={(val) => set({ stress: val === "" ? null : val })}
            />
          </label>
          <label className="check">
            <input type="checkbox" checked={design.innerClusters} onChange={(e) => set({ innerClusters: e.target.checked })} />
            Consonants may meet inside words (kasta, not only kasata)
          </label>
          <label>
            Clusters that may begin a syllable
            <input type="text" value={clusters} placeholder="st tr kw" spellCheck={false} autoCapitalize="off" autoCorrect="off"
              onChange={(e) => {
                setClusters(e.target.value);
                const listed = e.target.value.split(/[\s,]+/).filter(Boolean);
                // Listing the first cluster starts drawing them; clearing the list stops.
                set({ clusters: listed, onsetClusters: listed.length ? design.onsetClusters || 0.2 : 0 });
              }} />
            <small>Two or three of the consonants above, with spaces between. Drawn words begin with them, and borrowed words may keep them.</small>
          </label>
          {design.clusters?.length ? knob("Words that begin with a cluster", design.onsetClusters ?? 0, (v) => set({ onsetClusters: v }), "none", "many") : null}
        </Section>

        <Section title="Word building">
          <div className="row">
            {(
              [
                ["concatenative", "Affixes"],
                ["root-pattern", "Root and pattern (k-t-b)"],
              ] as const
            ).map(([id, label]) => (
              <label key={id} className="check">
                <input type="radio" name="building" checked={design.building === id} onChange={() => set({ building: id })} />
                <Explained term={id === "concatenative" ? "affix" : "root and pattern"}>{label}</Explained>
              </label>
            ))}
          </div>
          {design.building === "concatenative"
            ? knob("Affix position", design.suffixing, (v) => set({ suffixing: v }), "prefixes", "suffixes")
            : null}
          {knob("Word families", design.derivation, (v) => set({ derivation: v }), "few", "many")}
          <label>
            Grammatical <Explained term="ergative">alignment</Explained>
            <Select<Alignment | "">
              label="Grammatical alignment"
              value={design.grammar?.alignment ?? ""}
              options={[
                { value: "", label: "as their speech falls out" },
                { value: "accusative", label: ALIGNMENT_PHRASE.accusative.choice },
                { value: "ergative", label: ALIGNMENT_PHRASE.ergative.choice },
              ]}
              onChange={(val) =>
                set({
                  grammar: {
                    plural: design.grammar?.plural ?? "suffix",
                    past: design.grammar?.past ?? "suffix",
                    ...design.grammar,
                    alignment: val === "" ? null : val,
                  },
                })
              }
            />
          </label>
        </Section>

        <details className="section">
          <summary>Spelling</summary>
          <label>
            Long vowels written
            <Select<LongVowelStyle>
              label="Long vowels written"
              value={design.spelling.long_vowels}
              options={[
                { value: "Macron", label: "ā (macron)" },
                { value: "Acute", label: "á (acute)" },
                { value: "Double", label: "aa (doubled)" },
                { value: "Unmarked", label: "a (unmarked)" },
              ]}
              onChange={(style) => set({ spelling: { ...design.spelling, long_vowels: style } })}
            />
          </label>
          <div className="letters">
            {design.sounds.map((s) => {
              const info = catalog.sounds.find((c) => c.ipa === s.ipa);
              return (
                <label key={s.ipa}>
                  <span className="ipa">{s.ipa}</span>
                  <input value={letters(s.ipa)} placeholder={info?.roman ?? s.ipa} onChange={(e) => setLetters(s.ipa, e.target.value)} />
                </label>
              );
            })}
          </div>
        </details>

        <Section title={PEOPLE_NAME}>
          <label>
            They call themselves
            <NamingSelect catalog={catalog} value={naming} onChange={(n) => n && setNaming(n)} />
            <small>Built from their own words; see the preview.</small>
          </label>
          {knob("Standing", power, setPower, "low", "high")}
          {knob("Foreign words", openness, setOpenness, "guarded", "open")}
        </Section>
      </div>

      <aside className="designer-preview">
        <div className="row spread">
          <h3>Preview</h3>
          <button type="button" onClick={() => setSeed(randomSeed())} title="Draw a new vocabulary and names">
            Draw other words
          </button>
        </div>
        {typeof result === "string" ? (
          <p className="error">{result}</p>
        ) : (
          <>
            <div className="names">
              <p>
                <span className="endonym">{result.people.name}</span>{" "}
                <span className="muted">“{result.people.meaning}” /{result.people.ipa}/</span>
              </p>
              <p>
                speaking <span className="glottonym">{result.language.name}</span>{" "}
                <span className="muted">“{result.language.meaning}”</span>
              </p>
            </div>
            <p className="muted small">
              {result.homophones} words share a form · {result.syllables.toFixed(1)} syllables per word · seed {seed}
            </p>
            <table className="preview">
              <tbody>
                {result.words.map((w) => (
                  <tr key={w.gloss}>
                    <td className="muted">{w.gloss}</td>
                    <td className="word">{w.spelled}</td>
                    <td className="ipa">/{w.ipa}/</td>
                  </tr>
                ))}
              </tbody>
            </table>
            {result.families.length > 0 ? (
              <>
                <h4>Word families</h4>
                <table className="preview">
                  <tbody>
                    {result.families.map((w) => (
                      <tr key={w.gloss}>
                        <td className="muted">{w.gloss}</td>
                        <td className="word">{w.spelled}</td>
                        <td className="muted small">from {w.from}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </>
            ) : null}
          </>
        )}
      </aside>
      <div className="row designer-actions">
        {onCancel ? (
          <button type="button" onClick={onCancel}>
            Cancel
          </button>
        ) : null}
        <button type="submit" className="primary" disabled={typeof result === "string"}>
          {submit}
        </button>
      </div>
    </form>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="section">
      <h3>{title}</h3>
      {children}
    </section>
  );
}
