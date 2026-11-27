import { readFileSync } from "node:fs";
import { describe, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { initSync } from "../web/src/wasm/umran_web";
import { ActionDialog } from "../web/src/components/ActionDialog";
import { WordDecision } from "../web/src/components/AuthorDecisions";
import { GrammarSketch, ScriptSection, type ChapterContext } from "../web/src/components/LanguageChapter";
import { plainTitle } from "../web/src/components/Modal";
import { Sample } from "../web/src/components/Sample";
import { quietLine, quietRuns, quietSummary, spanSummary, speechLine, type EraYear } from "../web/src/eras";
import type { Annal, Catalog, Overview, ReadEngine, Variety } from "../web/src/model";

const quiet = (kind: Annal["kind"], members: Annal[] = []) => ({
  kind, members, text: "Recorded activity.", languages: [], variety: null,
}) as Annal;

describe("quiet-year disclosure", () => {
  test("keep the collapsed account short, counting grouped entries individually", () => {
    const year: EraYear = { generation: 160, headlines: [], quiet: [quiet("law"), quiet("neighbours", [quiet("contact"), quiet("contact")]), quiet("climate")] };
    expect(quietSummary(year)).toMatch(/\b4 quieter entries\b/);
    const detail = quietLine(year, { varieties: [] } as unknown as Overview);
    expect(detail).toContain(";");
    expect(detail.length).toBeGreaterThan(quietSummary(year).length);
    expect(quietSummary({ ...year, quiet: [quiet("law")] })).toMatch(/\b1 quieter entry\b/);
  });
  test("read consecutive quiet years as one run, broken by a headline year or a year kept apart", () => {
    const year = (generation: number, headline = false): EraYear => ({ generation, headlines: headline ? [quiet("found")] : [], quiet: [quiet("law")] });
    const runs = quietRuns([year(1), year(2), year(3), year(4, true), year(5), year(6), year(7)], (y) => y.generation === 6);
    expect(runs.map((r) => [r.generation, r.through ?? null, r.quiet.length])).toEqual([[1, 3, 3], [4, null, 1], [5, null, 1], [6, null, 1], [7, null, 1]]);
    expect(quietSummary(runs[0])).toMatch(/^In these years: 3 quieter entries/);
  });
});

describe("an era's speech", () => {
  const law = (variety: number) => ({ ...quiet("law"), variety });
  const world = { varieties: [{ id: 0, name: "Tal" }, { id: 1, name: "Iffi" }, { id: 2, name: "Opuw" }] } as unknown as Overview;
  test("counts grouped entries one by one and names the languages that changed most", () => {
    const annals = [law(1), law(0), { ...quiet("law"), languages: [1] }, quiet("grammar", [quiet("grammar"), quiet("tone-gained")]), quiet("coinage"), quiet("neighbours")];
    expect(speechLine(annals, world, [2])).toBe("In speech: Opuw arose; three sound changes, most in Iffi and Tal; one new word; two grammar changes.");
    expect(speechLine(annals, world, [2], true)).toBe("one language arose · three sound changes · one new word · two grammar changes");
  });
  test("says nothing when speech was quiet", () => {
    expect(speechLine([quiet("neighbours"), quiet("climate")], world)).toBeNull();
  });
});

describe("a stepped span's digest", () => {
  const entry = (generation: number, kind: Annal["kind"], variety: number | null = null) => ({
    ...quiet(kind), id: `world:${generation}:${kind}`, generation, variety,
  });
  const world = {
    varieties: [{ id: 0, name: "Tal", born: 0, parent: null }, { id: 1, name: "Iffi", born: 4, parent: 0 }],
    annals: [entry(0, "found"), entry(2, "law", 0), entry(4, "rose"), entry(5, "spread")],
  } as unknown as Overview;
  test("summarises turning points and speech strictly after the starting generation", () => {
    const span = spanSummary(world, 0, 5);
    expect(span.label).toBe("Years 0–125");
    expect(span.speech).toBe("In speech: Iffi arose; one sound change in Tal.");
    expect(span.headlines.map((a) => a.kind)).toEqual(["rose"]);
    expect(span.quietCount).toBe(2);
  });
  test("labels a single generation by its year and counts quiet entries", () => {
    const step = spanSummary(world, 4, 5);
    expect(step.label).toBe("Year 125");
    expect(step.speech).toBeNull();
    expect(step.headlines).toHaveLength(0);
    expect(step.quietCount).toBe(1);
  });
});

describe("harmony marker presentation", () => {
  const render = (spellings: string[]) => {
    const variety = {
      grammar: {
        order: "SOV", marking: "case", possessor: "before", sample: null, classes: [], pronounCase: "none", possessive: "none",
        agreement: { role: "subject", stage: "none", proDrop: false, side: "prefix", since: null, cells: [], history: [] },
        objectAgreement: { role: "object", stage: "none", proDrop: false, side: "suffix", since: null, cells: [], history: [] },
        possessorAgreement: { role: "possessor", stage: "none", proDrop: false, side: "suffix", since: null, cells: [], history: [] },
        categories: [{ category: "past", label: "Past", description: "Past time.", eligible: 1, howSynthetic: 1, contrastRetention: 1 }],
        markers: [{ id: 0, category: "past", spelled: "ry", ipa: "ry", said: null, kind: "bound", side: "suffix", share: 1, productive: true, born: 0, retired: null, history: [], origin: { kind: "founding" }, alternants: spellings.map((spelled) => ({ spelled, ipa: spelled })) }],
      }, pronouns: [],
    } as unknown as Variety;
    return renderToStaticMarkup(<GrammarSketch variety={variety} ctx={{} as ChapterContext} />);
  };
  test("only additional unique spellings follow also", () => {
    const html = render(["ri", "ry", "ri"]);
    expect(html).toContain("by vowel harmony also ri");
    expect(html).not.toContain("also ri, ry");
    expect(html).not.toContain("also ri, ri");
  });
  test("omit also when no additional form remains", () => {
    expect(render(["ry", "ry"])).not.toContain("by vowel harmony also");
    expect(render([])).not.toContain("by vowel harmony also");
  });
});

describe("what-if decisions, simulation pace, and word builder", () => {
  const catalog = { crafts: [{ id: "writing", name: "Writing", description: "Script." }], contacts: [] } as unknown as Catalog;
  const overview = {
    telling: 0,
    atTip: true,
    ownLaws: false,
    simMode: "full",
    point: { action: 2, offset: 0 },
    mutation: 1,
    generation: 4,
    latest: 4,
    communities: [
      { id: 0, name: "Tal", ended: null, variety: 0, region: 1, lands: [1], crafts: ["writing"], faith: 0, ethos: { martial: 0, open: 0, pious: 0, hierarchical: 0, roving: 0, seaward: 0 } },
      { id: 1, name: "Iffi", ended: null, variety: 1, region: 2, lands: [2], crafts: [], faith: null, ethos: { martial: 0, open: 0, pious: 0, hierarchical: 0, roving: 0, seaward: 0 } },
    ],
    varieties: [
      { id: 0, name: "Talic", spoken: true, born: 0, written: 2, consonants: ["t", "l"], vowels: ["a", "i"] },
      { id: 1, name: "Iffic", spoken: true, born: 0, written: null, consonants: ["f"], vowels: ["i"] },
    ],
    states: [{ id: 0, name: "Talon", rulers: 0, members: [], fell: null, standard: 2 }],
    religions: [{ id: 0, name: "Solari", people: 0, founded: 1, parent: null, followers: [0] }],
    contacts: [{ a: 0, b: 1, kind: "rule", intensity: 0.7 }],
    places: [{ region: 1, names: [{ spelled: "Talar" }], exonyms: [] }],
  } as unknown as Overview;
  const engine = {} as ReadEngine;

  test("pace dialog offers all four modes without counterfactual 250y button", () => {
    const html = renderToStaticMarkup(
      <ActionDialog open={false} kind="pace" catalog={catalog} overview={overview} engine={engine} selected={0} onClose={() => undefined} onAction={() => undefined} />,
    );
    expect(html).toContain("Full history");
    expect(html).toContain("Author&#x27;s sound laws");
    expect(html).toContain("Guided history");
    expect(html).toContain("Language studio");
    expect(html).not.toContain("Decide and run 250y");
  });

  test("historical decisions offer counterfactual Decide and run 250y", () => {
    const html = renderToStaticMarkup(
      <ActionDialog open={false} kind="collapse" catalog={catalog} overview={overview} engine={engine} selected={0} onClose={() => undefined} onAction={() => undefined} />,
    );
    expect(html).toContain("Talon (ruled by the Tal)");
    expect(html).toContain("select-button");
    expect(html).not.toContain("<select");
    expect(html).toContain("Decide and run 250y");
  });

  test("word builder offers root, compound, derived, and loan tabs", () => {
    initSync({ module: readFileSync(new URL("../web/src/wasm/umran_web_bg.wasm", import.meta.url)) });
    const html = renderToStaticMarkup(
      <WordDecision open={false} overview={overview} engine={engine} languages={overview.varieties} onStage={() => undefined} />,
    );
    expect(html).toContain("Fresh root");
    expect(html).toContain("Compound");
    expect(html).toContain("Derive");
    expect(html).toContain("Borrow");
  });

  test("script decision, script section, and sample glyphs render vector strokes and ergative glosses", () => {
    const dialogHtml = renderToStaticMarkup(
      <ActionDialog open={false} kind="script" catalog={catalog} overview={overview} engine={engine} selected={0} onClose={() => undefined} onAction={() => undefined} />,
    );
    expect(dialogHtml).toContain("Alphabet");
    expect(dialogHtml).toContain("Abjad");
    expect(dialogHtml).toContain("Abugida");
    expect(dialogHtml).toContain("Syllabary");
    expect(dialogHtml).not.toContain("<select");

    const scriptedVariety = {
      id: 0,
      name: "Talic",
      spoken: true,
      born: 0,
      written: 2,
      high: null,
      vernacular: null,
      specimen: [{ concept: "stone", gloss: "stone", spelled: "tala", ipa: "tala", was: null, stress: 0, wasIpa: null }],
      script: {
        id: 0,
        family: 0,
        daughters: [1],
        inventor: 0,
        born: 2,
        kind: "abjad",
        direction: "rtl",
        ductus: "reed",
        specimen: [[{ base: "M3 3 V13", mark: "M4.5 1.8 L7.5 0.6" }]],
        graphemes: [
          { ipa: "t", spelled: "t", vowel: false, glyphs: [{ base: "M3 3 V13" }] },
          { ipa: "a", spelled: "a", vowel: true, glyphs: [{ base: "M6 3 V13", mark: "M4.5 1.8 L7.5 0.6" }] },
        ],
      },
    } as unknown as Variety;
    const ctx = {
      overview,
      link: (_s: unknown, label: unknown) => <span>{label as string}</span>,
    } as unknown as ChapterContext;
    const scriptHtml = renderToStaticMarkup(<ScriptSection variety={scriptedVariety} ctx={ctx} />);
    expect(scriptHtml).toContain("right to left");
    expect(scriptHtml).toContain("slanted reed-pen strokes");
    expect(scriptHtml).toContain("dir=\"rtl\"");
    expect(scriptHtml).toContain("<svg");

    const sampleHtml = renderToStaticMarkup(
      <Sample
        label="Ergative clause"
        rendering={{
          text: "Talar kala.",
          ipa: "talar kala",
          gloss: ["person-PL-ERG", "dog"],
          translation: "The people saw the dog.",
          scriptWords: [[{ base: "M3 3 V13" }], [{ base: "M6 3 V13" }]],
          scriptDirection: "rtl",
        }}
      />,
    );
    expect(sampleHtml).toContain("erg");
    expect(sampleHtml).toContain("pl");
    expect(sampleHtml).toContain("script-glyph");
  });

  test("plainTitle skips boxed drop-caps for one-letter articles and unmarked categories omit empty slashes", () => {
    expect(plainTitle("A sound change")).toBe(true);
    expect(plainTitle("Found a script")).toBe(false);
    const unmarkedVariety = {
      grammar: {
        order: "SVO", marking: "order", possessor: "before", sample: null, classes: [], pronounCase: "none", possessive: "none",
        agreement: { role: "subject", stage: "none", proDrop: false, side: "prefix", since: null, cells: [], history: [] },
        objectAgreement: { role: "object", stage: "none", proDrop: false, side: "suffix", since: null, cells: [], history: [] },
        possessorAgreement: { role: "possessor", stage: "none", proDrop: false, side: "suffix", since: null, cells: [], history: [] },
        categories: [{ category: "future", label: "Future", description: "Future time.", eligible: 12, howSynthetic: 0, contrastRetention: 0 }],
        markers: [{ id: 1, category: "future", spelled: "", ipa: "", said: null, kind: "none", side: "suffix", share: 1, productive: true, born: 0, retired: null, history: [], origin: { kind: "founding" } }],
      }, pronouns: [],
    } as unknown as Variety;
    const html = renderToStaticMarkup(<GrammarSketch variety={unmarkedVariety} ctx={{} as ChapterContext} />);
    expect(html).toContain("Unmarked (∅)");
    expect(html).not.toContain("//");
    expect(html).toContain("At present it carries no overt mark.");
    expect(html).not.toContain("Tenses beyond past and future");
  });
});
