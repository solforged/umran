import { useState, type FormEvent, type ReactNode } from "react";
import { LawDecision, MeaningDecision, WordDecision } from "./AuthorDecisions";
import type {
  Action,
  Catalog,
  ContactKind,
  ContactReach,
  Craft,
  EthosAxis,
  Overview,
  Read,
  ReadEngine,
  SchismCause,
  ScriptDirection,
  ScriptKind,
  ShockKind,
  SimMode,
  WorldMap,
} from "../model";
import { YEARS } from "../model";
import type { Focus } from "./Pedia";
import {
  CONTACT_NAME,
  ETHOS_AXES,
  ETHOS_POLES,
  FAITH_NAME,
  landCardLabel,
  PEOPLE_NAME,
  SCHISM_CAUSE,
  SCRIPT_KIND_INFO,
  SHOCK_KIND,
  SIM_MODE,
  stateLabel,
  temperament,
} from "../lore";
import { Modal } from "./Modal";
import { Select } from "./Phrase";
import { useAnswer } from "./Pending";

/// "found" opens the language designer; the rest are here.
export type DialogKind =
  | "found"
  | "connect"
  | "conquer"
  | "part"
  | "shift"
  | "state"
  | "standard"
  | "collapse"
  | "religion"
  | "convert"
  | "schism"
  | "craft"
  | "shock"
  | "temper"
  | "pace"
  | "law"
  | "respell"
  | "script"
  | "meaning"
  | "word";
export type InterventionKind = DialogKind | "settlement";
/// A law to begin the form from: one the language took, written again.
export interface LawDraft { title: string; source: string; variety: number }

const TITLES: Record<Exclude<DialogKind, "found">, string> = {
  connect: "Two peoples meet",
  conquer: "Conquer another people",
  part: "Throw off rule or end dealings",
  shift: "A people takes up another language",
  state: "Found a state",
  standard: "Choose a standard language",
  collapse: "A state collapses",
  religion: FAITH_NAME.action,
  convert: "Spread or take up a faith",
  schism: "A branch breaks away",
  craft: "Teach a craft",
  shock: "Hard times strike a land",
  temper: "A people's temper turns",
  pace: "Simulation pace",
  law: "A sound change",
  respell: "Reform spelling",
  script: "Found or reform a script",
  meaning: "A meaning of your own",
  word: "Coin, build, or borrow a word",
};

function ContactRecipient({
  id,
  name,
  selected,
  read,
  onPick,
}: {
  id: number;
  name: string;
  selected: boolean;
  read: Read<ContactReach> | null;
  onPick: () => void;
}) {
  const reach = useAnswer(read);
  return (
    <button
      type="button"
      className="select-option"
      role="menuitemradio"
      aria-checked={selected}
      onClick={onPick}
    >
      <span className="select-option-body">
        <span>{name}</span>
        {!reach ? <small>Checking reach…</small> : reach.ok ? null : <small>Out of reach: {reach.reason}</small>}
      </span>
    </button>
  );
}

function ContactChoice({ choice, read, selected, onSelect }: {
  choice: Catalog["contacts"][number];
  read: Read<ContactReach> | null;
  selected: boolean;
  onSelect: () => void;
}) {
  const reach = useAnswer(read);
  return <label className="choice contact-choice">
    <input type="radio" name="contact" checked={selected} onChange={onSelect} />
    <span>
      <strong>{CONTACT_NAME[choice.id as ContactKind]}</strong> {choice.description}
      {!reach ? <small>Checking physical reach…</small> : !reach.ok ? <small>Out of reach: {reach.reason}</small> : null}
    </span>
  </label>;
}

/// Forms for shaping a people's history. Each validates the basics;
/// the engine has the last word and reports anything it rejects.
export function ActionDialog({
  open,
  kind,
  catalog,
  overview,
  map,
  focus,
  engine,
  selected,
  lawDraft = null,
  retelling = false,
  onClose,
  onAction,
}: {
  open: boolean;
  kind: Exclude<DialogKind, "found">;
  lawDraft?: LawDraft | null;
  /// The decision made here replaces an earlier one in a new telling.
  retelling?: boolean;
  catalog: Catalog;
  overview: Overview;
  map?: WorldMap;
  focus?: Focus;
  engine: ReadEngine;
  selected: number;
  onClose: () => void;
  onAction: (action: Action, afterYears?: number) => void;
}) {
  const living = overview.communities.filter((c) => c.ended === null);
  const communities = living.filter((c) =>
    (kind !== "state" || !overview.states.some((s) => s.fell === null &&
      (s.rulers === c.id || s.members.some((m) => m.community === c.id && m.left === null)))) &&
    (kind !== "craft" || catalog.crafts.some((craft) => !c.crafts.includes(craft.id as Craft))) &&
    (kind !== "part" || overview.contacts.some((k) => k.a === c.id || k.b === c.id)));
  const first = communities.find((c) => c.id === selected)?.id ?? communities[0]?.id ?? -1;
  const others = communities.filter((c) => c.id !== first);
  const [community, setCommunity] = useState(first);
  const [other, setOther] = useState(others[0]?.id ?? -1);
  const [contact, setContact] = useState<ContactKind>("neighbours");
  const [intensity, setIntensity] = useState(0.6);
  const [capital, setCapital] = useState(overview.communities[first]?.region ?? -1);
  const [craft, setCraft] = useState<Craft>((catalog.crafts.find((c) =>
    !overview.communities[first]?.crafts.includes(c.id as Craft))?.id ?? "metalworking") as Craft);
  const people = communities.find((c) => c.id === community);
  const [axis, setAxis] = useState<EthosAxis>("martial");
  const [toward, setToward] = useState<1 | -1>(1);
  const [amount, setAmount] = useState(0.3);

  // State standard / collapse
  const standingStates = overview.states.filter((s) =>
    s.fell === null && overview.communities[s.rulers]?.ended === null && (kind !== "standard" || s.standard === null));
  const initialStateId = focus?.kind === "state" && standingStates.some((s) => s.id === focus.id)
    ? focus.id
    : standingStates.find((s) => s.rulers === selected)?.id ?? standingStates[0]?.id ?? -1;
  const [stateId, setStateId] = useState(initialStateId);
  const activeState = standingStates.find((s) => s.id === stateId) ?? standingStates[0] ?? null;

  // Parting
  const partners = overview.contacts
    .filter((k) => k.a === community || k.b === community)
    .map((k) => ({
      id: k.a === community ? k.b : k.a,
      kind: k.kind,
      ruler: k.kind === "rule" ? k.a : null,
    }))
    .filter((p) => overview.communities[p.id]?.ended === null);
  const [partWith, setPartWith] = useState(partners[0]?.id ?? -1);
  const activePartner = partners.some((p) => p.id === partWith) ? partWith : (partners[0]?.id ?? -1);

  // Faith conversion & schism
  const availableFaiths = overview.religions.filter((r) => overview.communities.some((c) => c.faith === r.id));
  const initialFaith = focus?.kind === "religion" && availableFaiths.some((r) => r.id === focus.id)
    ? focus.id
    : availableFaiths[0]?.id ?? -1;
  const [faithId, setFaithId] = useState(initialFaith);
  const activeFaithId = availableFaiths.some((r) => r.id === faithId) ? faithId : initialFaith;
  const convertTargets = living.filter((c) => c.faith !== activeFaithId);
  const activeConvertTarget = convertTargets.some((c) => c.id === community) ? community : (convertTargets[0]?.id ?? -1);
  const teacher = overview.communities.find((c) => c.ended === null && c.faith === activeFaithId)
    ?? overview.communities.find((c) => c.faith === activeFaithId);

  const faithful = living.filter((c) => c.faith !== null);
  const initialSchismPeople = focus?.kind === "religion"
    ? (faithful.find((c) => c.faith === focus.id)?.id ?? faithful[0]?.id ?? -1)
    : (faithful.find((c) => c.id === selected)?.id ?? faithful[0]?.id ?? -1);
  const activeFaithful = faithful.find((c) => c.id === community) ?? faithful.find((c) => c.id === initialSchismPeople) ?? faithful[0] ?? null;
  const parentFaith = activeFaithful && activeFaithful.faith !== null ? overview.religions[activeFaithful.faith] : null;
  const rulesRealm = !!activeFaithful && overview.states.some((s) => s.fell === null && s.rulers === activeFaithful.id);
  const faithAge = parentFaith ? overview.generation - parentFaith.founded : 0;
  const canSuccession = !!parentFaith && parentFaith.parent === null && faithAge >= 1 && faithAge <= 6;
  const schismCauses: { id: SchismCause; label: string }[] = [
    { id: "reform", label: "Vernacular reform (sacred speech grown remote)" },
    { id: "distance", label: "Far-flung faithful (distant shrines and lands)" },
    ...(rulesRealm ? [{ id: "rule" as const, label: "Church of the realm (rulers break away)" }] : []),
    ...(canSuccession ? [{ id: "succession" as const, label: "Dispute over the founder's successor" }] : []),
  ];
  const [schismCause, setSchismCause] = useState<SchismCause>("reform");
  const activeSchismCause = schismCauses.some((c) => c.id === schismCause) ? schismCause : "reform";

  // Ecological / demographic shocks
  const inhabitedLands = [...new Set(living.flatMap((c) => c.lands))].sort((a, b) => a - b);
  const initialRegion = focus?.kind === "land" && inhabitedLands.includes(focus.region)
    ? focus.region
    : people && inhabitedLands.includes(people.region)
      ? people.region
      : inhabitedLands[0] ?? -1;
  const [shockRegion, setShockRegion] = useState(initialRegion);
  const activeRegion = inhabitedLands.includes(shockRegion) ? shockRegion : initialRegion;
  const [shock, setShock] = useState<ShockKind>("famine");

  // Languages & spelling reform
  const languages = overview.varieties.filter((v) => living.some((c) => c.variety === v.id));
  const chosen = focus?.kind === "language" ? focus.variety : overview.communities[first]?.variety;
  const spoken = chosen !== undefined && languages.some((v) => v.id === chosen)
    ? [...languages.filter((v) => v.id === chosen), ...languages.filter((v) => v.id !== chosen)]
    : languages;
  const writtenLanguages = spoken.filter((v) => v.written !== null);
  const [respellVariety, setRespellVariety] = useState(writtenLanguages[0]?.id ?? -1);
  const activeRespell = writtenLanguages.some((v) => v.id === respellVariety) ? respellVariety : (writtenLanguages[0]?.id ?? -1);
  const [scriptVariety, setScriptVariety] = useState(spoken[0]?.id ?? -1);
  const activeScriptVariety = spoken.some((v) => v.id === scriptVariety) ? scriptVariety : (spoken[0]?.id ?? -1);
  const currentScript = overview.varieties[activeScriptVariety]?.script;
  const [scriptKind, setScriptKind] = useState<ScriptKind>(currentScript?.kind ?? "alphabet");
  const [scriptDirection, setScriptDirection] = useState<ScriptDirection>(currentScript?.direction ?? "ltr");

  // Simulation pace
  const currentMode: SimMode = overview.simMode ?? (overview.ownLaws ? "own-laws" : "full");
  const [paceMode, setPaceMode] = useState<SimMode>(currentMode);

  // The language forms stage their own action once the engine accepts it.
  const [staged, setStaged] = useState<Action | null>(null);
  const authored = kind === "law" || kind === "meaning" || kind === "word";
  const reach = useAnswer(open && kind === "connect" && !!people && other >= 0 && other !== community
    ? engine.contactReach(overview.point, community, other, contact) : null);
  const conquestReach = useAnswer(open && kind === "conquer" && !!people && other >= 0 && other !== community
    ? engine.contactReach(overview.point, community, other, "conquest") : null);

  const canSubmit = authored ? staged !== null :
    kind === "pace" ? paceMode !== currentMode :
    kind === "standard" || kind === "collapse" ? activeState !== null :
    kind === "convert" ? activeConvertTarget >= 0 && !!teacher :
    kind === "schism" ? activeFaithful !== null :
    kind === "shock" ? activeRegion >= 0 :
    kind === "respell" ? activeRespell >= 0 :
    kind === "script" ? activeScriptVariety >= 0 :
    kind === "part" ? !!people && activePartner >= 0 :
    kind === "conquer" ? !!people && other >= 0 && other !== community && conquestReach?.ok === true :
    !!people && (kind === "state" ? people.lands.includes(capital) :
      kind === "craft" ? !people.crafts.includes(craft) :
      kind === "temper" ? amount > 0 :
      kind === "connect" ? reach?.ok === true :
      kind === "religion" || communities.some((c) => c.id === other && c.id !== community));

  const buildAction = (): Action | null => {
    if (!canSubmit) return null;
    switch (kind) {
      case "law": case "meaning": case "word":
        return staged;
      case "connect":
        return { kind: "connect", a: community, b: other, intensity, contact };
      case "conquer":
        return { kind: "conquer", rulers: community, ruled: other, intensity };
      case "part":
        return { kind: "part", a: community, b: activePartner };
      case "shift":
        return { kind: "shift", community, toward: other };
      case "state":
        return { kind: "state", community, capital };
      case "standard":
        return activeState ? { kind: "standard", rulers: activeState.rulers } : null;
      case "collapse":
        return activeState ? { kind: "collapse", rulers: activeState.rulers } : null;
      case "religion":
        return { kind: "religion", community };
      case "convert":
        return teacher ? { kind: "convert", community: activeConvertTarget, from: teacher.id } : null;
      case "schism":
        return activeFaithful ? { kind: "schism", community: activeFaithful.id, cause: activeSchismCause } : null;
      case "craft":
        return { kind: "craft", community, craft };
      case "shock":
        return { kind: "shock", region: activeRegion, shock };
      case "temper":
        return { kind: "temper", community, axis, amount: toward * amount };
      case "respell":
        return { kind: "respell", variety: activeRespell };
      case "script":
        return { kind: "script", variety: activeScriptVariety, script: scriptKind, direction: scriptDirection };
      case "pace":
        return { kind: "pace", mode: paceMode };
    }
  };

  const submitAction = (afterYears?: number) => {
    const action = buildAction();
    if (action) onAction(action, afterYears);
  };

  const submit = (event: FormEvent) => {
    event.preventDefault();
    submitAction();
  };

  const pick = (label: string, value: number, set: (n: number) => void, exclude?: number, list = communities) => (
    <label>
      {label}
      <Select
        label={label}
        value={value}
        options={list.filter((c) => c.id !== exclude).map((c) => ({ value: c.id, label: c.name }))}
        onChange={set}
      />
    </label>
  );

  const slider = (label: string, value: number, set: (n: number) => void, hint: string) => (
    <label>
      {label} <output>{value.toFixed(2)}</output>
      <input type="range" min={0} max={1} step={0.05} value={value} onChange={(e) => set(Number(e.target.value))} />
      <small>{hint}</small>
    </label>
  );

  const placeLabel = (region: number) =>
    map ? landCardLabel(overview, map, region) : (overview.places.find((p) => p.region === region)?.names.at(-1)?.spelled ?? `Land ${region + 1}`);

  const body: ReactNode = (() => {
    switch (kind) {
      case "law":
        return <LawDecision key={lawDraft ? `${lawDraft.variety}:${lawDraft.source}` : "fresh"} open={open} overview={overview} engine={engine} languages={spoken} initialVariety={chosen} draft={lawDraft} onStage={setStaged} />;
      case "meaning":
        return <MeaningDecision open={open} overview={overview} engine={engine} onStage={setStaged} />;
      case "word":
        return spoken.length ? <WordDecision open={open} overview={overview} engine={engine} languages={spoken} initialVariety={chosen} onStage={setStaged} />
          : <p className="muted">No living language can take a word.</p>;
      case "respell":
        return writtenLanguages.length === 0 ? (
          <p className="muted">No living language is written yet. Teach a people writing or spread a scriptural faith first.</p>
        ) : (
          <>
            <label>
              Written language
              <Select
                label="Written language"
                value={activeRespell}
                options={writtenLanguages.map((v) => ({ value: v.id, label: v.name }))}
                onChange={setRespellVariety}
              />
            </label>
             <p className="muted">
              Scribes reform the orthography so every word and name is spelled again as it is spoken now.
            </p>
          </>
        );
      case "script":
        return spoken.length === 0 ? (
          <p className="muted">No living language can adopt a script.</p>
        ) : (
          <>
            <label>
              Language
              <Select
                label="Language"
                value={activeScriptVariety}
                options={spoken.map((v) => ({ value: v.id, label: v.name }))}
                onChange={(id) => {
                  setScriptVariety(id);
                  const existing = overview.varieties[id]?.script;
                  if (existing) {
                    setScriptKind(existing.kind);
                    setScriptDirection(existing.direction);
                  }
                }}
              />
            </label>
            <fieldset>
              <legend>Writing system</legend>
              {(["alphabet", "abjad", "abugida", "syllabary"] as const).map((k) => (
                <label key={k} className="choice contact-choice">
                  <input type="radio" name="script-kind" checked={scriptKind === k} onChange={() => setScriptKind(k)} />
                  <span>
                    <strong>{SCRIPT_KIND_INFO[k].name}</strong>
                    <small>{SCRIPT_KIND_INFO[k].summary}</small>
                  </span>
                </label>
              ))}
            </fieldset>
            <label>
              Direction of lines
              <Select<ScriptDirection>
                label="Direction of lines"
                value={scriptDirection}
                options={[
                  { value: "ltr", label: "Left to right" },
                  { value: "rtl", label: "Right to left" },
                ]}
                onChange={setScriptDirection}
              />
            </label>
          </>
        );
      case "pace":
        return (
          <fieldset>
            <legend>How history unfolds from year {overview.generation * YEARS}</legend>
            {(["full", "own-laws", "guided", "studio"] as const).map((m) => (
              <label key={m} className="choice contact-choice">
                <input type="radio" name="pace-mode" checked={paceMode === m} onChange={() => setPaceMode(m)} />
                <span>
                  <strong>{SIM_MODE[m].name}</strong> · {SIM_MODE[m].summary}
                  <small>{SIM_MODE[m].drives}</small>
                </span>
              </label>
            ))}
          </fieldset>
        );
      case "temper":
        return communities.length === 0 ? (
          <p className="muted">No living people is left to temper.</p>
        ) : (
          <>
            {pick("People", community, setCommunity)}
            <label>
              They grow more
              <Select
                label="They grow more"
                value={`${axis} ${toward}`}
                options={ETHOS_AXES.flatMap((a) => [1, -1].map((t) => ({
                  value: `${a} ${t}`,
                  label: ETHOS_POLES[a][t > 0 ? 1 : 0],
                })))}
                onChange={(val) => {
                  const [a, t] = val.split(" ");
                  setAxis(a as EthosAxis);
                  setToward(Number(t) as 1 | -1);
                }}
              />
              <small>
                Now {people ? temperament(people.ethos).join(", ") || "even-tempered" : ""}.
              </small>
            </label>
            {slider("How far", amount, setAmount, "How far along the line toward that end; 1 is half its length.")}
            <p className="muted">
              Fate's hand, not a law: their temper still drifts, follows their neighbours', and turns again with what befalls them.
            </p>
          </>
        );
      case "religion":
        return communities.length === 0 ? (
          <p className="muted">No living people can found a religion.</p>
        ) : (
          <>
            {pick("Founder's people", community, setCommunity)}
            <p className="muted">A founder teaches a new faith. Its sacred language keeps the words and sounds used now.</p>
          </>
        );
      case "convert":
        return availableFaiths.length === 0 || convertTargets.length === 0 ? (
          <p className="muted">No living people is left outside the founded faiths.</p>
        ) : (
          <>
            <label>
              Faith
              <Select
                label="Faith"
                value={activeFaithId}
                options={availableFaiths.map((r) => ({ value: r.id, label: r.name }))}
                onChange={setFaithId}
              />
            </label>
            {pick("People", activeConvertTarget, setCommunity, undefined, convertTargets)}
            <p className="muted">
              They take up this faith, borrow or translate its sacred words according to its teaching, and gain writing if it keeps scripture.
            </p>
          </>
        );
      case "schism":
        return faithful.length === 0 ? (
          <p className="muted">No living people follows a founded faith yet.</p>
        ) : (
          <>
            {pick("People breaking away", activeFaithful?.id ?? -1, setCommunity, undefined, faithful)}
            <label>
              Why they part{parentFaith ? ` from ${parentFaith.name}` : ""}
              <Select
                label="Why they part"
                value={activeSchismCause}
                options={schismCauses.map((c) => ({ value: c.id, label: c.label }))}
                onChange={setSchismCause}
              />
              <small>It broke from its parent {SCHISM_CAUSE[activeSchismCause]}.</small>
            </label>
            <p className="muted">
              A reform schism translates teaching into their own speech and can stir purist renewal.
            </p>
          </>
        );
      case "craft":
        return communities.length === 0 ? (
          <p className="muted">No living people lacks a craft.</p>
        ) : (
          <>
            {pick("People", community, (id) => {
              setCommunity(id);
              setCraft(catalog.crafts.find((c) => !overview.communities[id].crafts.includes(c.id as Craft))!.id as Craft);
            })}
            <label>
              Craft
              <Select
                label="Craft"
                value={craft}
                options={catalog.crafts.filter((c) => !people?.crafts.includes(c.id as Craft)).map((c) => ({
                  value: c.id as Craft,
                  label: c.name,
                  detail: c.description,
                }))}
                onChange={setCraft}
              />
              <small>{catalog.crafts.find((c) => c.id === craft)?.description}</small>
            </label>
            <p className="muted">They come upon this craft and find words for it.</p>
          </>
        );
      case "shock":
        return inhabitedLands.length === 0 ? (
          <p className="muted">No land is held by a living people.</p>
        ) : (
          <>
            <label>
              Land
              <Select
                label="Land"
                value={activeRegion}
                options={inhabitedLands.map((region) => {
                  const holders = living.filter((c) => c.lands.includes(region)).map((c) => c.name).join(", ");
                  return {
                    value: region,
                    label: `${placeLabel(region)} (${holders})`,
                  };
                })}
                onChange={setShockRegion}
              />
            </label>
            <label>
              Hardship
              <Select
                label="Hardship"
                value={shock}
                options={(Object.keys(SHOCK_KIND) as ShockKind[]).map((k) => ({
                  value: k,
                  label: SHOCK_KIND[k].name,
                  detail: SHOCK_KIND[k].drives,
                }))}
                onChange={setShock}
              />
              <small>{SHOCK_KIND[shock].drives}</small>
            </label>
          </>
        );
      case "state":
        return (
          <>
            {communities.length === 0 ? (
              <p className="muted">No living people is outside a standing state. A ruler or subject cannot found another state.</p>
            ) : (
              <>
                {pick("Ruling people", community, (id) => {
                  setCommunity(id);
                  setCapital(overview.communities[id].region);
                })}
                <label>
                  Capital
                  <Select
                    label="Capital"
                    value={capital}
                    options={(people?.lands ?? []).map((region) => ({
                      value: region,
                      label: `${placeLabel(region)}${region === people?.region ? " (heart land)" : ""}`,
                    }))}
                    onChange={setCapital}
                  />
                </label>
                <p className="muted">They organize a realm around this capital. Tribute will feed its city, and in time its court’s speech may become a standard language.</p>
              </>
            )}
          </>
        );
      case "standard":
        return standingStates.length === 0 ? (
          <p className="muted">Every standing state already has a standard language, or no state stands now.</p>
        ) : (
          <>
            <label>
              State
              <Select
                label="State"
                value={activeState?.id ?? -1}
                options={standingStates.map((s) => ({
                  value: s.id,
                  label: `${stateLabel(overview, s.id)} (ruled by the ${overview.communities[s.rulers].name})`,
                }))}
                onChange={setStateId}
              />
            </label>
            <p className="muted">
              Fixes the rulers’ speech as the realm’s written court standard. Kindred dialects level toward it and its changes slow.
            </p>
          </>
        );
      case "collapse":
        return standingStates.length === 0 ? (
          <p className="muted">No standing state can collapse right now.</p>
        ) : (
          <>
            <label>
              State
              <Select
                label="State"
                value={activeState?.id ?? -1}
                options={standingStates.map((s) => ({
                  value: s.id,
                  label: `${stateLabel(overview, s.id)} (ruled by the ${overview.communities[s.rulers].name})`,
                }))}
                onChange={setStateId}
              />
            </label>
            <p className="muted">
              The realm falls apart, its subject peoples go free, and any written court standard is fixed as a classical language.
            </p>
          </>
        );
      case "conquer":
        return communities.length < 2 ? (
          <p className="muted">There is no other living people to conquer.</p>
        ) : (
          <>
            {pick("Conquering people", community, (id) => {
              setCommunity(id);
              if (other === id) setOther(communities.find((c) => c.id !== id)?.id ?? -1);
            })}
            <label>
              Conquered people
              <Select
                label="Conquered people"
                value={other}
                summary={communities.find((c) => c.id === other)?.name ?? "Choose a people"}
              >
                {(close) => communities.filter((c) => c.id !== community).map((c) => (
                  <ContactRecipient
                    key={c.id}
                    id={c.id}
                    name={c.name}
                    selected={other === c.id}
                    read={open ? engine.contactReach(overview.point, community, c.id, "conquest") : null}
                    onPick={() => { setOther(c.id); close(); }}
                  />
                ))}
              </Select>
            </label>
            <p className={conquestReach?.ok === false ? "notice error" : "muted small"} role="status">
              {!conquestReach ? "Checking reach…" : conquestReach.ok
                ? "Within reach of conquest. Even a smaller or nomadic people can rule a wealthier neighbour, founding a realm or in time taking up their subjects’ speech."
                : `Out of reach: ${conquestReach.reason}`}
            </p>
            {slider("Tightness of rule", intensity, setIntensity, "How closely the rulers govern and tax the conquered.")}
          </>
        );
      case "part":
        return communities.length === 0 ? (
          <p className="muted">No living people has active dealings or foreign rule to end.</p>
        ) : (
          <>
            {pick(PEOPLE_NAME, community, setCommunity)}
            <label>
              End dealings with
              <Select
                label="End dealings with"
                value={activePartner}
                options={partners.map((p) => ({
                  value: p.id,
                  label: `${overview.communities[p.id].name} (${p.ruler !== null
                    ? (p.ruler === community ? "their subject" : "their rulers")
                    : CONTACT_NAME[p.kind].toLowerCase()})`,
                }))}
                onChange={setPartWith}
              />
            </label>
            <p className="muted">
              Ends their contact at once. When a subject people throws off rule, it leaves the realm and its temper turns warlike.
            </p>
          </>
        );
      case "connect":
        return communities.length < 2 ? (
          <p className="muted">There is no other living people to meet. Let a people part, or wait for one to.</p>
        ) : (
          <>
            {pick(PEOPLE_NAME, community, (id) => {
              setCommunity(id);
              if (other === id) setOther(communities.find((c) => c.id !== id)?.id ?? -1);
            })}
            <label>
              With
              <Select
                label="With"
                value={other}
                summary={communities.find((c) => c.id === other)?.name ?? "Choose a people"}
              >
                {(close) => communities.filter((c) => c.id !== community).map((c) => (
                  <ContactRecipient
                    key={c.id}
                    id={c.id}
                    name={c.name}
                    selected={other === c.id}
                    read={open ? engine.contactReach(overview.point, community, c.id, contact) : null}
                    onPick={() => { setOther(c.id); close(); }}
                  />
                ))}
              </Select>
            </label>
            <fieldset>
              <legend>Kind of contact</legend>
              {catalog.contacts.map((c) => <ContactChoice key={c.id} choice={c}
                read={open && other >= 0 && other !== community
                  ? engine.contactReach(overview.point, community, other, c.id as ContactKind) : null}
                selected={contact === c.id} onSelect={() => setContact(c.id as ContactKind)} />)}
            </fieldset>
            <p className={reach?.ok === false ? "notice error" : "muted small"} role="status">
              {!reach ? "Checking physical reach…" : reach.ok
                ? `These peoples can sustain ${CONTACT_NAME[contact].toLowerCase()} contact.`
                : `Out of reach: ${reach.reason}`}
            </p>
            {slider("Intensity", intensity, setIntensity, "How much they deal with each other.")}
          </>
        );
      case "shift":
        return communities.length < 2 ? (
          <p className="muted">There is no other living people whose language they could take up.</p>
        ) : (
          <>
            {pick(PEOPLE_NAME, community, setCommunity)}
            {pick("Adopts the language of", other, setOther, community)}
            <p className="muted">
              They keep their own sound preferences and some old words, mostly about the land around them.
            </p>
          </>
        );
    }
  })();

  const showRun250 = !retelling && kind !== "meaning" && kind !== "pace";

  return (
    <Modal
      open={open}
      wide={authored}
      title={TITLES[kind]}
      onClose={onClose}
      footer={
        <>
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          {showRun250 ? (
            <button
              type="button"
              disabled={!canSubmit}
              onClick={() => submitAction(250)}
            >
              Decide and run 250y
            </button>
          ) : null}
          <button
            type="submit"
            form={`form-${kind}`}
            className="primary"
            disabled={!canSubmit}
          >
            {kind === "law" ? "Let it happen"
              : kind === "meaning" ? "Add this meaning"
              : kind === "word" ? "Give them this word"
              : kind === "pace" ? "Set this pace"
              : "Make this decision"}
          </button>
        </>
      }
    >
      {retelling ? <p className="telling-note">
        This takes the place of the decision made in year {overview.generation * YEARS}, in a new telling.
        The years and decisions after it are told again, and the telling you were reading stays as it is.
      </p> : <p className="telling-note">A decision in year {overview.generation * YEARS}.
        {!overview.atTip ? <> This begins another telling. The years through {overview.latest * YEARS} stay in the chronicle.</> : null}
      </p>}
      <form id={`form-${kind}`} className="form" onSubmit={submit}>
        {body}
      </form>
    </Modal>
  );
}
