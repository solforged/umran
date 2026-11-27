import { use, useEffect, useMemo, useRef, useState, type ReactNode, type RefObject } from "react";
import { flushSync } from "react-dom";
import { ChevronDown, Feather, Layers, Pause, Play, ScrollText, Search, SkipForward, Square, StepForward, Undo2, X } from "lucide-react";
import type { Action, Annal, Catalog, Craft, Destination, HistoryPoint, NotebookNote, ReadEngine, ReadingRef, EthosAxis, Overview, SettlementChoice, SettlementPreview, WorldMap } from "../model";
import { YEARS } from "../model";
import { ETHOS_AXES, ETHOS_POLES, EVENT_KIND, hue } from "../lore";
import { PACES } from "../words";
import type { DialogKind, InterventionKind, LawDraft } from "./ActionDialog";
import { attempt, message } from "../engine";
import { Pending, useAnswer } from "./Pending";
import { SettlementDesk, type SettlementDraft } from "./SettlementDesk";
import { concerns, findAnnal, individualAnnals, INITIAL_HISTORY } from "../history";
import { latestTold } from "../eras";
import { AtlasIndex } from "./AtlasIndex";
import type { DictionaryView } from "./Dictionary";
import { Told } from "./Told";
import { MapView, type MapMotionReading, type Tint } from "./MapView";
import { useMapProjection } from "./MapProjectionSwitch";
import { MapInspector, type MapInspection } from "./MapInspector";
import { EntryAnnotations, Pedia, type DeskMapPreview, type Focus } from "./Pedia";
import { emphasizeInk, useLiftedValue } from "../motion";
import { LightChoice } from "./LightSwitch";
import { Popover } from "./Popover";
import { Select } from "./Phrase";
import { Timeline, marksFromAnnals } from "./Timeline";
import { Sheet, type SheetDetent } from "./Sheet";
import type { ChartReadingPlace } from "../shelf";
import { FortunesTour, fortuneSteps, type FortuneStep } from "./FortunesTour";

/// What stops the years passing on their own.
type PauseOn = "nothing" | "peoples" | "sounds" | "anything";

const PAUSE_ON: [PauseOn, string][] = [
  ["nothing", "nothing"],
  ["peoples", "peoples meeting, parting, moving"],
  ["sounds", "sound changes"],
  ["anything", "anything at all"],
];

function stops(on: PauseOn, annal: Annal): boolean {
  switch (on) {
    case "nothing":
      return false;
    case "peoples":
      // Neighbours and gradual spread happen too often to stop the years for.
      return annal.kind !== "law" && annal.kind !== "grammar" && annal.kind !== "neighbours" && annal.kind !== "spread";
    case "sounds":
      return annal.kind === "law";
    case "anything":
      return true;
  }
}

/// Most cards the back button remembers.
const TRAIL_LENGTH = 40;

function cardPath(path: Destination[], next: Destination): Destination[] {
  const key = JSON.stringify(next.subject);
  const existing = path.findIndex((visit) => JSON.stringify(visit.subject) === key);
  return [...(existing < 0 ? path.slice(-TRAIL_LENGTH) : path.slice(0, existing)), next];
}

function exists(subject: Focus, overview: Overview, map: WorldMap): boolean {
  switch (subject.kind) {
    case "event": return !!findAnnal(overview.annals, subject.id);
    case "people": return !!overview.communities[subject.id];
    case "state": return !!overview.states[subject.id];
    case "religion": return !!overview.religions[subject.id];
    case "language": case "word": return !!overview.varieties[subject.variety];
    case "law": return overview.varieties.some((v) => v.laws.some((l) => l.id === subject.id));
    case "craft": return overview.crafts.some((c) => c.id === subject.id);
    case "land": return !!map.regions[subject.region];
    case "continent": return !!map.landmasses[subject.landmass];
    case "river": return !!map.rivers[subject.id];
    case "lake": return !!map.lakes[subject.id];
    case "zone": return !!map.climateZones[subject.id];
    default: return true;
  }
}

const nextRunYear = (latest: number) => Math.max(250, Math.ceil((latest * YEARS + 250) / 250) * 250);
interface FortunesReading {
  name: string;
  steps: FortuneStep[];
  index: number;
  returnPoint: HistoryPoint;
  trail: Destination[];
  leaf: string | null;
  detent: SheetDetent;
  projection: "chart" | "globe";
  opener: HTMLElement | null;
}

export interface UndoDestination {
  reading: ReadingRef;
  label: string;
}

function ContinueReadingPoint({ engine, generation }: { engine: ReadEngine; generation: number }) {
  const decisions = use(engine.decisions());
  const last = decisions.findLast((decision) => decision.generation <= generation);
  return <p className="small">{last ? <>Last decision, year {last.generation * YEARS}: <Told text={last.text} /></> : "No decision recorded at this reading point."}</p>;
}

/// The world as a stage: the map in the middle, what just happened beside
/// it, the encyclopedia card for whatever is in focus to the side, and
/// time along the bottom.
export function Stage({
  engine,
  catalog,
  map,
  version,
  generation,
  overview,
  title,
  notices,
  hidden = false,
  canUndo,
  undoDestination,
  selected,
  onSelect,
  onShelf,
  onBook,
  onRestore,
  onRenameTelling,
  onPutAwayTelling,
  onRemoveTelling,
  onCompare,
  onScrub,
  onTick,
  onRun,
  onContinueTelling,
  onRunStart,
  onRunTarget,
  onStop,
  interruptedRun,
  onDismissRun,
  onNextEvent,
  onUndo,
  onDialog,
  onAct,
  runOnOpen,
  onRunOpened,
  initialFocus,
  onFocus,
  onSettle,
  notes,
  onSaveNote,
  onRemoveNote,
  onReadNote,
  onReadPoint,
  onRetell,
  comparisonReturn,
  sheetReturn,
  mapMotion,
  initialChart,
  onChart,
}: {
  engine: ReadEngine;
  catalog: Catalog;
  map: WorldMap;
  version: number;
  generation: number;
  overview: Overview;
  title: string;
  notices: ReactNode;
  /// Keep the workshop mounted while its book is being read.
  hidden?: boolean;
  canUndo: boolean;
  undoDestination: UndoDestination | null;
  selected: number;
  onSelect: (community: number) => void;
  onShelf: () => void;
  /// Open the book of this world.
  onBook: (chapter?: string) => void;
  /// Tell the history again as a telling set aside told it.
  onRestore: (telling: number) => void;
  onRenameTelling: (telling: number, name: string) => void;
  onPutAwayTelling: (telling: number, away: boolean) => void;
  onRemoveTelling: (telling: number) => void;
  onCompare: (telling: number) => void;
  onScrub: (generation: number) => Promise<HistoryPoint | null>;
  /// One generation at the present, while the years pass on their own.
  onTick: () => Promise<boolean>;
  /// A frame's worth of generations, committed together.
  onRun: (generations: number) => Promise<boolean>;
  /// Continue this exact past reading in a new telling, then run to a year.
  onContinueTelling: (targetYear: number) => Promise<boolean>;
  onRunStart: (target: number) => void;
  /// Study has no fixed end; keep the next year it intends to write.
  onRunTarget: (target: number) => void;
  /// The years stopped passing; a chance to save.
  onStop: () => void;
  interruptedRun: { year: number; target: number } | null;
  onDismissRun: () => void;
  onNextEvent: () => Promise<boolean>;
  onUndo: () => void;
  onDialog: (kind: DialogKind, draft?: LawDraft) => void;
  onAct?: (action: Action) => void;
  initialFocus: Focus | null;
  /// The open card changed; the app keeps it as the reader's place.
  onFocus: (focus: Focus) => void;
  onSettle: (choice: SettlementChoice, preview: SettlementPreview) => void;
  notes: NotebookNote[];
  onSaveNote: (note: NotebookNote) => Promise<string | null>;
  onRemoveNote: (id: string) => Promise<string | null>;
  onReadNote: (note: NotebookNote) => Promise<string | null>;
  onReadPoint: (point: HistoryPoint) => void;
  onRetell: (annal: Annal, change: boolean) => void;
  comparisonReturn: number;
  sheetReturn: number;
  mapMotion: RefObject<MapMotionReading | null>;
  initialChart?: ChartReadingPlace;
  onChart: (chart: ChartReadingPlace) => void;
  /// A year to run to as soon as the workshop opens, once.
  runOnOpen: number | null;
  onRunOpened: () => void;
}) {
  const { latest } = overview;
  const atPresent = overview.atTip;

  const mapContainer = useRef<HTMLElement>(null);
  const chartPlace = useRef<ChartReadingPlace>({ ...initialChart });
  const [projection, setProjection] = useMapProjection(mapContainer, initialChart?.projection);
  useEffect(() => {
    chartPlace.current = { ...chartPlace.current, projection };
    onChart(chartPlace.current);
  }, [projection]);
  const [inspection, setInspection] = useState<MapInspection | null>(null);
  const [fortunes, setFortunes] = useState<FortunesReading | null>(null);
  const fortunesRef = useRef<FortunesReading | null>(null);
  const fortunesPending = useRef<Promise<HistoryPoint | null> | null>(null);
  const [fortunesBusy, setFortunesBusy] = useState(false);
  const [fortunesError, setFortunesError] = useState<string | null>(null);
  // The encyclopedia's trail of cards; the last is the one open.
  const [trail, setTrail] = useState<Destination[]>([{ subject: initialFocus ?? { kind: "world" }, reading: { telling: overview.telling, point: overview.point } }]);
  const focus = trail.at(-1)!.subject;
  const focusKey = JSON.stringify(focus);
  useEffect(() => { onFocus(focus); }, [focusKey]); // eslint-disable-line react-hooks/exhaustive-deps
  const destination = (subject: Focus): Destination => ({ subject, reading: { telling: overview.telling, point: overview.point } });
  // The folio page open over the map, by its section's id.
  const [leaf, setLeaf] = useState<string | null>(null);
  const leavesByCard = useRef(new Map<string, string | null>());
  const [instantFolio, setInstantFolio] = useState(false);
  const [folioFromCard, setFolioFromCard] = useState(false);
  const [cardMotion, setCardMotion] = useState({ direction: "none", keyboard: false, ink: false });
  const keyboardActivation = useRef(false);
  const afterLift = useRef<(() => void) | null>(null);
  const comparing = useRef(false);
  const suspendedLeaf = useRef<{ card: string; leaf: string } | null>(null);
  const resumeFolio = () => {
    if (document.querySelector("dialog:modal") || afterLift.current || settlement !== null) return;
    const previous = suspendedLeaf.current;
    suspendedLeaf.current = null;
    if (previous?.card === JSON.stringify(focus)) { comparing.current = false; setInstantFolio(true); setLeaf(previous.leaf); }
  };
  useEffect(resumeFolio, [sheetReturn]);
  const showLeaf = (next: string | null) => {
    setFolioFromCard(false);
    if (next) {
      afterLift.current = null; suspendedLeaf.current = null; comparing.current = false;
      if (liftedSettlement.closing) liftedSettlement.finishLift();
    }
    leavesByCard.current.set(JSON.stringify(focus), next);
    setInstantFolio(false);
    setLeaf(next);
  };
  const [folioHost, setFolioHost] = useState<HTMLDivElement | null>(null);
  const [wideDesk, setWideDesk] = useState(false);
  const [deskMapPreview, setDeskMapPreview] = useState<DeskMapPreview | null>(null);
  useEffect(() => { setDeskMapPreview(null); }, [focusKey, leaf, generation]);
  const [historyView, setHistoryView] = useState(INITIAL_HISTORY);
  const [storyViews, setStoryViews] = useState<Record<string, typeof INITIAL_HISTORY>>({});
  const [followed, setFollowed] = useState<{ subject: Focus; label: string } | null>(null);
  const [dictionaryViews, setDictionaryViews] = useState<Record<number, DictionaryView>>({});
  const [indexOpen, setIndexOpen] = useState(false);
  useLiftedValue(indexOpen ? true : null, resumeFolio);
  const [detent, setDetent] = useState<SheetDetent>(initialFocus ? "half" : "peek");
  const completeLift = () => {
    const action = afterLift.current;
    afterLift.current = null;
    if (action) action(); else resumeFolio();
  };
  const [settlement, setSettlement] = useState<SettlementDraft | null>(null);
  const settlementOpener = useRef<HTMLElement | null>(null);
  const liftedSettlement = useLiftedValue(settlement, completeLift);
  const desk = liftedSettlement.value;
  // The desk reads its own year; until it has, it shows the year on screen.
  const deskReading = useAnswer(desk ? engine.overviewAt(desk.point) : null);
  const settlementReading = desk && deskReading ? deskReading : overview;
  const deskPresent = useAnswer(desk ? engine.overview(overview.latest) : null);
  const present = desk && deskPresent ? deskPresent : overview;
  const deskPreview = useAnswer(desk ? attempt(engine.settlement(desk.point, desk.community, desk.intent, desk.share, desk.destination)) : null);
  const settlementPreview = { preview: deskPreview?.value ?? null, error: deskPreview?.error ?? null };
  const liftThen = (action: () => void, returnTo?: HTMLElement | null) => {
    const caller = returnTo?.closest("details")?.querySelector<HTMLElement>("summary") ?? returnTo;
    const next = () => { caller?.focus({ preventScroll: true }); action(); };
    if (leaf !== null || desk !== null || document.querySelector(".folio")) {
      if (leaf) suspendedLeaf.current = { card: JSON.stringify(focus), leaf };
      afterLift.current = next;
      setLeaf(null); setSettlement(null);
    } else next();
  };
  useEffect(() => {
    if (!comparing.current || document.querySelector("dialog:modal") || afterLift.current || settlement !== null) return;
    comparing.current = false;
    suspendedLeaf.current = null;
    setInstantFolio(true);
    setLeaf("tellings");
  }, [comparisonReturn]);
  // A reader's next choice supersedes any return queued by a lifted sheet.
  const go = (next: Focus, point: HistoryPoint = overview.point) => {
    afterLift.current = null; suspendedLeaf.current = null; comparing.current = false;
    if (liftedSettlement.closing) liftedSettlement.finishLift();
    setFolioFromCard(JSON.stringify(focus) !== JSON.stringify(next));
    setDetent((current) => current === "peek" ? "half" : current);
    leavesByCard.current.set(JSON.stringify(focus), leaf);
    setInstantFolio(false);
    if (JSON.stringify(focus) !== JSON.stringify(next)) {
      const origin = document.activeElement;
      const ink = next.kind === "event" && origin instanceof HTMLElement && !!origin.closest(".moment, .chronicle-latest");
      if (ink && origin instanceof HTMLElement) emphasizeInk(origin);
      setCardMotion({ direction: "forward", keyboard: keyboardActivation.current, ink });
    }
    if (next.kind === "people") onSelect(next.id);
    // The history card is the whole history, so it opens in the folio.
    setLeaf(next.kind === "history" ? "history" : null);
    // Revisiting a card returns to that point in the path, at this reading.
    setTrail((t) => cardPath([...t.slice(0, -1), destination(t.at(-1)!.subject)], { subject: next, reading: { telling: overview.telling, point } }));
  };
  const returnTo = (index: number) => {
    halt();
    setSpanDigest(null);
    setFolioFromCard(true);
    setInstantFolio(false);
    setCardMotion({ direction: "back", keyboard: keyboardActivation.current, ink: true });
    setTrail((t) => t.slice(0, index + 1));
    const visit = trail[index];
    setLeaf(leavesByCard.current.get(JSON.stringify(visit.subject)) ?? (visit.subject.kind === "history" ? "history" : null));
    setDetent((current) => current === "peek" ? "half" : current);
    onReadPoint(visit.reading.point);
  };
  // Back navigation and time travel must keep actions attached to the
  // person on the card, just as following a link does.
  useEffect(() => {
    if (focus.kind === "people" && overview.communities[focus.id]) onSelect(focus.id);
    if (focus.kind === "language") {
      const speaker = overview.communities.find((c) => c.variety === focus.variety && c.ended === null);
      if (speaker) onSelect(speaker.id);
    }
  }, [focus, overview.communities, onSelect]);
  // A viewpoint is a reader's explicit choice, never the card in focus.
  const [viewpoint, setViewpoint] = useState<number | null>(null);
  const [theirNames, setTheirNames] = useState(true);
  const [onlyKnown, setOnlyKnown] = useState(true);
  const viewpointPeople = viewpoint === null ? undefined : overview.communities.find((people) => people.id === viewpoint);
  const namingVariety = theirNames ? viewpointPeople?.variety : undefined;
  const knownBy = onlyKnown ? viewpointPeople?.variety ?? null : null;
  const known = useMemo(
    () => knownBy === null ? null : new Set(overview.varieties[knownBy]?.knownLands.map((land) => land.region) ?? []),
    [knownBy, overview],
  );

  // What the map draws beside the lands and peoples.
  const [layers, setLayers] = useState({ names: true, routes: true, contacts: true, states: true });
  const [landLayer, setLandLayer] = useState<"peoples" | "faiths" | "crafts" | "temper" | "weather">("peoples");
  const [craft, setCraft] = useState<Craft>("metalworking");
  const [axis, setAxis] = useState<EthosAxis>("martial");

  // The primary run yields between chunks so the chart and Stop stay live.
  const [playing, setPlaying] = useState(false);
  const [running, setRunning] = useState<number | null>(null);
  const [stopAtTurn, setStopAtTurn] = useState(false);
  const [stepping, setStepping] = useState(false);
  const runBeganAt = useRef<number | null>(null);
  const [spanDigest, setSpanDigest] = useState<{ from: number; to: number } | null>(null);
  const [runYear, setRunYear] = useState(() => nextRunYear(latest));
  const [runError, setRunError] = useState<string | null>(null);
  const [continueYear, setContinueYear] = useState((latest > generation ? latest * YEARS : generation * YEARS + 500));
  const [continuing, setContinuing] = useState(false);
  const [pace, setPace] = useState(PACES[1][0]);
  const [pauseOn, setPauseOn] = useState<PauseOn>("peoples");
  const tick = useRef(onTick);
  tick.current = onTick;
  const run = useRef(onRun);
  run.current = onRun;
  const stop = useRef(onStop);
  stop.current = onStop;
  const target = useRef(onRunTarget);
  target.current = onRunTarget;
  const paceRef = useRef(pace);
  paceRef.current = pace;
  const advancing = useRef(false);
  const beginSpan = () => {
    runBeganAt.current = generation;
    setSpanDigest(null);
  };
  useEffect(() => { setSpanDigest(null); }, [overview.telling]);
  useEffect(() => {
    if (running !== null || playing || stepping || runBeganAt.current === null) return;
    const from = runBeganAt.current;
    runBeganAt.current = null;
    if (generation > from) setSpanDigest({ from, to: generation });
  }, [running, playing, stepping, generation]);
  const closeDecisions = (targetYear: number) => {
    afterLift.current = null; suspendedLeaf.current = null; comparing.current = false;
    setSettlement(null); onRunStart(targetYear); setRunError(null);
    setTrail((visits) => {
      const current = visits.at(-1)!.subject;
      const subjects = visits.filter((visit) => visit.subject.kind !== "event");
      return current.kind === "event" ? cardPath(subjects, destination({ kind: "world" })) : subjects;
    });
    if (focus.kind === "event") setLeaf(null);
  };
  const finishStudy = async (advance: () => Promise<boolean>) => {
    if (advancing.current || running !== null || playing) return;
    beginSpan();
    closeDecisions((generation + 1) * YEARS);
    advancing.current = true; setStepping(true);
    try { await advance(); }
    catch (error) { setRunError(message(error)); }
    finally { advancing.current = false; setStepping(false); stop.current(); }
  };
  const startRun = (targetYear = runYear) => {
    if (!atPresent || playing || advancing.current || running !== null || !Number.isFinite(targetYear) || targetYear <= generation * YEARS) return;
    const end = Math.ceil(targetYear / YEARS);
    beginSpan();
    closeDecisions(end * YEARS); setPlaying(false); setStopAtTurn(false);
    setRunYear(targetYear); setRunning(end);
  };
  const startNextTurn = () => {
    if (!atPresent || playing || advancing.current || running !== null) return;
    const end = generation + 40;
    beginSpan();
    closeDecisions(end * YEARS); setPlaying(false); setStopAtTurn(true);
    setRunning(end);
  };
  const startStudy = () => {
    if (advancing.current) return;
    beginSpan();
    closeDecisions((generation + 1) * YEARS); setStopAtTurn(false); setRunning(null); setPlaying(true);
  };
  const halt = () => { setPlaying(false); setStopAtTurn(false); setRunning(null); };
  useEffect(() => { if (hidden) halt(); }, [hidden]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    if (running !== null || playing) return;
    setRunYear((value) => Number.isFinite(value) && value <= latest * YEARS ? nextRunYear(latest) : value);
  }, [latest, running, playing]);
  useEffect(() => {
    if (runOnOpen === null) return;
    onRunOpened();
    if (!atPresent || runOnOpen <= generation * YEARS) return;
    const end = Math.ceil(runOnOpen / YEARS);
    beginSpan();
    onRunStart(end * YEARS);
    setStopAtTurn(false);
    setRunYear(runOnOpen);
    setRunning(end);
  }, [runOnOpen]);
  useEffect(() => {
    if (running === null) return;
    let frame = 0;
    let cancelled = false;
    let pending = false;
    let current = generation;
    let chunk = 1;
    const advance = async () => {
      if (cancelled) return;
      const amount = stopAtTurn ? 1 : Math.min(chunk, running - current);
      const before = performance.now();
      let advanced: boolean;
      // The app commits the new year before this resolves, so the next chunk
      // reads its point and mutation guard.
      pending = true; advancing.current = true;
      try { advanced = await run.current(amount); }
      catch (error) {
        pending = false; advancing.current = false;
        if (cancelled) stop.current();
        else { setRunError(message(error)); setStopAtTurn(false); setRunning(null); }
        return;
      }
      pending = false; advancing.current = false;
      if (cancelled) { stop.current(); return; }
      if (!advanced) { setStopAtTurn(false); setRunning(null); return; }
      current += amount;
      // The years pass on the engine's thread, so the page stays live; size
      // chunks so the chart is redrawn every sixty milliseconds or so.
      chunk = Math.max(1, Math.min(16, Math.round(amount * 60 / Math.max(1, performance.now() - before))));
      if (current >= running) { setStopAtTurn(false); setRunning(null); }
      else frame = requestAnimationFrame(() => void advance());
    };
    frame = requestAnimationFrame(() => void advance());
    return () => {
      cancelled = true; cancelAnimationFrame(frame);
      // A Stop can arrive while the worker is finishing a chunk. Save that
      // completed chunk, not the preceding frame.
      if (!pending) stop.current();
    };
  }, [running]);
  const previousYear = useRef(generation);
  useEffect(() => {
    if (previousYear.current === generation) return;
    previousYear.current = generation;
    if (fortunesRef.current) return;
    const valid = trail.filter((visit, index) => exists(visit.subject, overview, map) && (visit.subject.kind !== "event" || index === trail.length - 1));
    if (!exists(focus, overview, map)) {
      setLeaf(null);
      const home = valid.findIndex((visit) => visit.subject.kind === "world");
      if (home >= 0) valid.splice(home + 1);
      else valid.push(destination({ kind: "world" }));
    }
    setTrail(valid.map((visit) => destination(visit.subject)));
  }, [generation]);
  const scrub = async (g: number, subject: Focus = focus.kind === "event" ? { kind: "world" } : focus) => {
    halt(); setSpanDigest(null); setSettlement(null);
    const point = await onScrub(g);
    if (point && (point.action !== overview.point.action || point.offset !== overview.point.offset || JSON.stringify(subject) !== JSON.stringify(focus))) {
      leavesByCard.current.set(JSON.stringify(focus), leaf);
      setTrail((t) => cardPath([...t.slice(0, -1), destination(focus)], { subject, reading: { telling: overview.telling, point } }));
    }
  };
  const openDialog = (kind: InterventionKind, community = selected, draft?: LawDraft) => {
    halt();
    if (kind === "settlement") {
      settlementOpener.current = document.activeElement instanceof HTMLElement
        ? document.activeElement.closest("details")?.querySelector<HTMLElement>("summary") ?? document.activeElement : null;
      const open = () => {
        setDetent("peek");
        setSettlement({ community, intent: overview.communities[community].lands.length > 1 ? "partition" : "settlers", share: 0.5, destination: null, point: overview.point });
      };
      if (liftedSettlement.closing) { afterLift.current = null; open(); }
      else liftThen(open, document.activeElement instanceof HTMLElement ? document.activeElement : null);
    } else { liftThen(() => onDialog(kind, draft), document.activeElement instanceof HTMLElement ? document.activeElement : null); }
  };
  const reconsider = (annal: Annal) => {
    if (!annal.settlement || !annal.before) return;
    halt();
    settlementOpener.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    liftThen(() => { setDetent("peek"); setSettlement({ ...annal.settlement!.plan.choice, destination: null, point: annal.before! }); });
  };
  const openIndex = () => {
    halt();
    liftThen(() => setIndexOpen(true), document.activeElement instanceof HTMLElement ? document.activeElement : null);
  };
  useEffect(() => {
    if (!playing) return;
    let cancelled = false;
    let pending = false;
    let current = generation;
    let timer = 0;
    const advance = async () => {
      if (cancelled) return;
      const before = performance.now();
      pending = true; advancing.current = true;
      try {
        const advanced = await tick.current();
        pending = false; advancing.current = false;
        if (cancelled) { stop.current(); return; }
        if (!advanced) { setPlaying(false); return; }
        current += 1;
        target.current((current + 1) * YEARS);
        timer = window.setTimeout(() => void advance(), Math.max(0, 1000 / paceRef.current - (performance.now() - before)));
      } catch (error) {
        pending = false; advancing.current = false;
        if (cancelled) stop.current();
        else { setRunError(message(error)); setPlaying(false); }
      }
    };
    timer = window.setTimeout(() => void advance(), 1000 / paceRef.current);
    return () => {
      cancelled = true; window.clearTimeout(timer);
      if (!pending) stop.current();
    };
  }, [playing]);
  // Turning back to an earlier year stops the years passing.
  useEffect(() => {
    if (!atPresent) halt();
  }, [atPresent]);

  // Shortcuts never steal keys from a form, a dialog, or a focused control.
  useEffect(() => {
    if (hidden) return;
    const shortcut = (event: KeyboardEvent) => {
      if (fortunesRef.current) return;
      const target = event.target as HTMLElement;
      if (target.closest("input, select, textarea, [contenteditable=true], dialog[open]")) return;
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
        event.preventDefault(); openIndex();
      } else if (!event.metaKey && !event.ctrlKey && !event.altKey && event.key === "/") {
        event.preventDefault(); openIndex();
      }
    };
    window.addEventListener("keydown", shortcut);
    return () => window.removeEventListener("keydown", shortcut);
  }, [hidden]);

  // What happened in the year in view.
  const fresh = useMemo(
    () => overview.annals.filter((a) => a.generation === overview.generation && a.generation > 0),
    [overview],
  );
  // Something worth stopping for stops the years and opens its card.
  useEffect(() => {
    if (!playing && !stopAtTurn) return;
    const rule: PauseOn = pauseOn === "nothing" && stopAtTurn ? "peoples" : pauseOn;
    const stopper = followed
      ? individualAnnals(fresh).find((a) => concerns(a, followed.subject, overview, map))
      : fresh.find((a) => stops(rule, a));
    if (stopper) {
      const keepLeaf = stopAtTurn && leaf !== null;
      setPlaying(false);
      setStopAtTurn(false);
      setRunning(null);
      if (!keepLeaf) go({ kind: "event", id: stopper.id });
    }
    // Only a new year can bring something to stop for.
  }, [fresh]);

  // The map shows whatever the card or open scholar's desk is inspecting.
  const concept = deskMapPreview?.concept ?? (focus.kind === "word" ? focus.concept : null);
  const focusedEvent = focus.kind === "event" ? findAnnal(overview.annals, focus.id) : undefined;
  const law = deskMapPreview?.law ?? (focus.kind === "law" ? focus.id : focus.kind === "event" ? (focusedEvent?.laws[0] ?? null) : null);
  const words = useAnswer(concept ? engine.wordMap(generation, concept) : null) ?? null;
  const chartGeneration = settlement ? settlementReading.generation : generation;
  // The chart keeps last year's names until this year's arrive; the year on
  // screen is always ready, since the app opens it with these views.
  const climate = useAnswer(engine.climate(chartGeneration), true) ?? use(engine.climate(generation));
  const riverNames = useAnswer(engine.rivers(chartGeneration), true) ?? use(engine.rivers(generation));
  const lakeNames = useAnswer(engine.lakes(chartGeneration), true) ?? use(engine.lakes(generation));
  const tint: Tint = useMemo(() => {
    if (words) return { kind: "words", words };
    if (law) {
      const had = overview.communities.filter((c) => c.ended === null && overview.varieties[c.variety].laws.some((l) => l.id === law));
      return { kind: "change", had: new Set(had.map((c) => c.id)) };
    }
    if (focus.kind === "religion") return { kind: "faiths" };
    if (focus.kind === "craft") return { kind: "crafts", craft: focus.id };
    if (landLayer === "faiths") return { kind: "faiths" };
    if (landLayer === "crafts") return { kind: "crafts", craft };
    if (landLayer === "temper") return { kind: "temper", axis };
    if (landLayer === "weather") return { kind: "weather" };
    return { kind: "peoples" };
  }, [words, law, overview, focus, landLayer, craft, axis]);

  const baseHighlight = useMemo(() => {
    const site = (region: number | undefined) => (region === undefined ? null : map.regions[region].site);
    switch (focus.kind) {
      case "people": {
        const c = overview.communities[focus.id];
        return { chosen: c?.ended === null ? [focus.id] : [], lands: c ? c.lands : [], point: site(c?.region) };
      }
      case "state": {
        const state = overview.states[focus.id];
        const chosen = state?.fell === null ? [state.rulers, ...state.members.filter((m) => m.left === null).map((m) => m.community)] : [];
        return { chosen, lands: state?.lands ?? [], point: site(state?.capital) };
      }
      case "religion": {
        const religion = overview.religions[focus.id];
        const chosen = religion?.followers ?? [];
        return { chosen, lands: chosen.flatMap((id) => overview.communities[id].lands), point: site(religion?.shrine.region ?? religion?.land) };
      }
      case "continent": {
        const view = overview.continents.find((c) => c.landmass === focus.landmass);
        return { chosen: view?.peoples ?? [], lands: map.landmasses[focus.landmass]?.regions ?? [], point: site(map.landmasses[focus.landmass]?.anchor) };
      }
      case "craft": {
        const craft = overview.crafts.find((c) => c.id === focus.id);
        const chosen = craft?.holders ?? [];
        return { chosen, lands: chosen.flatMap((id) => overview.communities[id].lands), point: null };
      }
      case "land": {
        const here = overview.communities.filter((c) => c.ended === null && c.lands.includes(focus.region)).map((c) => c.id);
        return { chosen: here, lands: [focus.region], point: site(focus.region) };
      }
      case "river": {
        const lands = map.rivers[focus.id]?.course ?? [];
        const chosen = overview.communities.filter((c) => c.ended === null && c.lands.some((id) => lands.includes(id))).map((c) => c.id);
        return { chosen, lands, point: site(lands.at(-1)) };
      }
      case "lake": {
        const lands = map.lakes[focus.id]?.regions ?? [];
        const chosen = overview.communities.filter((c) => c.ended === null && c.lands.some((id) => lands.includes(id))).map((c) => c.id);
        return { chosen, lands, point: site(lands[0]) };
      }
      case "zone": {
        const lands = map.climateZones[focus.id]?.regions ?? [];
        return { chosen: [], lands, point: site(lands[Math.floor(lands.length / 2)]) };
      }
      case "language":
      case "word": {
        const here = overview.communities.filter((c) => c.ended === null && c.variety === focus.variety);
        return { chosen: here.map((c) => c.id), lands: [], point: site(here[0]?.region) };
      }
      case "event": {
        const peoples = (focusedEvent?.peoples ?? []).filter((id) => overview.communities[id]);
        const land = focusedEvent?.lands.at(-1) ?? overview.communities[peoples[0]]?.region;
        return { chosen: peoples, lands: focusedEvent?.lands ?? [], point: site(land) };
      }
      default:
        return { chosen: [], lands: [], point: null };
    }
  }, [focus, overview, map, focusedEvent]);
  const highlight = useMemo(() => {
    if (!deskMapPreview || (!deskMapPreview.peoples?.length && !deskMapPreview.lands?.length)) return baseHighlight;
    const peoples = (deskMapPreview.peoples ?? []).filter((id) => overview.communities[id]);
    const lands = deskMapPreview.lands?.length
      ? deskMapPreview.lands
      : peoples.flatMap((id) => overview.communities[id]?.lands ?? []);
    return { chosen: peoples.length ? peoples : baseHighlight.chosen, lands, point: baseHighlight.point };
  }, [baseHighlight, deskMapPreview, overview.communities]);
  // Changes to holdings have their own, recorded motion; no decorative pulse.

  const latestAnnal = overview.annals.at(-1) ?? null;
  const thisYear = latestAnnal ? overview.annals.filter((a) => a.generation === latestAnnal.generation) : [];
  const last = latestTold(overview.annals) ?? null;
  const sameYear = thisYear.length;
  const LastIcon = last ? EVENT_KIND[last.kind].icon : null;
  const tellingName = overview.tellings.find((t) => t.id === overview.telling)?.name;
  // The ruler spans this telling's retained tip, even at an exact past point.
  // Keep its last complete reading while the worker opens that tip.
  const tellingTip = overview.tellings.find((telling) => telling.id === overview.telling)?.tip;
  const retained = useAnswer(!atPresent && tellingTip ? engine.overviewAt(tellingTip) : null, true);
  const timelineOverview = useRef(overview);
  if (atPresent) timelineOverview.current = overview;
  else if (tellingTip && retained?.telling === overview.telling && retained.point.action === tellingTip.action && retained.point.offset === tellingTip.offset) {
    timelineOverview.current = retained;
  }
  const timelineAnnals = timelineOverview.current.telling === overview.telling ? timelineOverview.current.annals : overview.annals;
  const { marks, sounds } = useMemo(() => marksFromAnnals(timelineAnnals), [timelineAnnals]);
  const visitFortune = async (index: number) => {
    const tour = fortunesRef.current;
    if (!tour || fortunesPending.current || !tour.steps[index]) return;
    setFortunesBusy(true); setFortunesError(null);
    const pending = onScrub(tour.steps[index].generation);
    fortunesPending.current = pending;
    try {
      const point = await pending;
      if (fortunesRef.current !== tour) return;
      if (!point) { setFortunesError("This recorded year could not be opened."); return; }
      const next = { ...tour, index };
      fortunesRef.current = next; setFortunes(next);
    } catch (error) {
      if (fortunesRef.current === tour) setFortunesError(message(error));
    } finally {
      if (fortunesPending.current === pending) fortunesPending.current = null;
      setFortunesBusy(false);
    }
  };
  const followFortunes = (people: number) => {
    if (fortunesRef.current || advancing.current || running !== null || playing) return;
    const source = timelineOverview.current.telling === overview.telling ? timelineOverview.current : overview;
    const steps = fortuneSteps(source, people);
    if (!steps.length) return;
    halt(); setSettlement(null); setLeaf(null); setDetent("peek"); setInspection(null);
    const tour: FortunesReading = { name: source.communities.find((c) => c.id === people)?.name ?? "this people", steps, index: 0,
      returnPoint: overview.point, trail, leaf, detent, projection,
      opener: document.activeElement instanceof HTMLElement ? document.activeElement : null };
    fortunesRef.current = tour; setFortunes(tour);
    setFortunesBusy(true); setFortunesError(null);
    const pending = (async () => {
      const recorded = tellingTip ? await engine.overviewAt(tellingTip) : source;
      if (fortunesRef.current !== tour) return null;
      const recordedTour = { ...tour, steps: fortuneSteps(recorded, people) };
      if (!recordedTour.steps.length) throw new Error("No fortunes are recorded for this people.");
      fortunesRef.current = recordedTour; setFortunes(recordedTour);
      return onScrub(recordedTour.steps[0].generation);
    })();
    fortunesPending.current = pending;
    void pending.then((point) => {
      if (!point && fortunesRef.current) setFortunesError("This recorded year could not be opened.");
    }).catch((error) => {
      if (fortunesRef.current) setFortunesError(message(error));
    }).finally(() => {
      if (fortunesPending.current === pending) fortunesPending.current = null;
      setFortunesBusy(false);
    });
  };
  const finishFortunes = async () => {
    const tour = fortunesRef.current;
    if (!tour) return;
    fortunesRef.current = null;
    // A pending scrub must finish before restoring the exact prior reading.
    try { await fortunesPending.current; } catch { /* The prior reading still exists. */ }
    onReadPoint(tour.returnPoint);
    setTrail(tour.trail); setLeaf(tour.leaf); setDetent(tour.detent); setProjection(tour.projection);
    setFortunes(null); setFortunesError(null); setInspection(null);
    requestAnimationFrame(() => tour.opener?.focus({ preventScroll: true }));
  };
  const fortuneStep = fortunes?.steps[fortunes.index];
  const fortuneStory = useMemo(() => {
    if (!fortuneStep) return null;
    const regions = fortuneStep.regions.length ? fortuneStep.regions
      : overview.generation === fortuneStep.generation
        ? [...new Set((fortuneStep.annal?.peoples ?? []).flatMap((id) => overview.communities.find((c) => c.id === id)?.lands ?? []))] : [];
    return { regions, route: fortuneStep.moves.flatMap((move) => move.legs.map((leg) => ({ from: leg.from, to: leg.to, generation: move.generation }))),
      label: `Year ${fortuneStep.generation * YEARS}` };
  }, [fortuneStep, overview]);

  const layerName = tint.kind === "peoples" ? "Language families"
    : tint.kind === "faiths" ? "Faiths" : tint.kind === "crafts" ? catalog.crafts.find((c) => c.id === tint.craft)?.name
    : tint.kind === "temper" ? `${ETHOS_POLES[tint.axis][0]} — ${ETHOS_POLES[tint.axis][1]}`
    : tint.kind === "weather" ? "Weather"
    : tint.kind === "words" ? `Words for “${concept?.replaceAll("_", " ")}”` : "Sound change";

  return (
    <div className="stage workbench" hidden={hidden} inert={hidden} data-detent={detent} data-settlement={desk !== null} data-fortunes={fortunes !== null} data-wide-desk={wideDesk || undefined}
      onClickCapture={(event) => {
        keyboardActivation.current = event.detail === 0;
        if (fortunes && event.target instanceof Element && !event.target.closest(".fortunes-tour, .mapview")) {
          event.preventDefault(); event.stopPropagation();
        }
      }}
      onKeyDownCapture={(event) => {
        if (event.key === "Enter" || event.key === " ") keyboardActivation.current = true;
        if (fortunes && event.target instanceof Element && !event.target.closest(".fortunes-tour, .mapview")) {
          event.preventDefault(); event.stopPropagation();
        }
      }}>
      <div className="stage-notices">{notices}{runError ? <p className="notice error" role="alert">{runError}</p> : null}{followed ? <p className="following-note">Following {followed.label}. Study pauses when this subject appears in the chronicle. <button type="button" className="link" onClick={() => setFollowed(null)}>Stop following</button></p> : null}</div>

      <section ref={mapContainer} className="stage-map" aria-label={projection === "globe" ? "Globe" : "Chart"}>
        <MapView
          map={map}
          projection={projection}
          onProjection={setProjection}
          camera={chartPlace.current.camera}
          globeCamera={chartPlace.current.globeCamera}
          rotation={chartPlace.current.rotation}
          frameOnOpen
          onView={(camera, projection, rotation) => {
            if (settlement) return;
            chartPlace.current = { ...chartPlace.current, [projection === "chart" ? "camera" : "globeCamera"]: camera, projection, rotation };
            onChart(chartPlace.current);
          }}
          viewpointControl={!settlement ? <Popover label="Chart viewpoint" role="dialog" side="bottom" align="end"
            trigger={(props) => <button type="button" className="map-viewpoint" {...props}>
              <span>{viewpointPeople ? `As the ${viewpointPeople.name} knew it` : "The author's names"}</span>
              <ChevronDown size={14} aria-hidden="true" />
            </button>}>
            {() => <div className="viewpoint-menu">
              <label>Viewpoint
                <Select<number | "">
                  label="Viewpoint"
                  value={viewpoint ?? ""}
                  options={[
                    { value: "", label: "The author's names" },
                    ...overview.communities.map((people) => ({
                      value: people.id,
                      label: `As the ${people.name} knew it${people.ended === null ? "" : " · ended"}`,
                    })),
                  ]}
                  onChange={(val) => setViewpoint(val === "" ? null : val)}
                />
              </label>
              <label><input type="checkbox" checked={theirNames} disabled={!viewpointPeople} onChange={(event) => setTheirNames(event.target.checked)} /> Their names</label>
              <label><input type="checkbox" checked={onlyKnown} disabled={!viewpointPeople} onChange={(event) => setOnlyKnown(event.target.checked)} /> Only lands they knew</label>
              <p className="muted small">{viewpointPeople ? `${theirNames ? "Their names" : "The author's names"} · ${onlyKnown ? "their known lands" : "the whole world"}. Opening a card does not change this choice.` : "Choose a people to read their names, their known lands, or both."}</p>
            </div>}
          </Popover> : undefined}
          overview={settlement ? settlementReading : overview}
          generation={settlement ? settlementReading.generation : generation}
          tint={settlement ? { kind: "peoples" } : tint}
          animateChanges={!playing && running === null && !desk}
          motionMemory={mapMotion}
          story={fortuneStory}
          climate={climate}
          riverNames={riverNames}
          lakeNames={lakeNames}
          selectedVariety={settlement ? undefined : namingVariety}
          names={layers.names}
          routes={!settlement && layers.routes}
          contacts={!settlement && layers.contacts}
          states={!settlement && layers.states}
          chosen={new Set(settlement ? [settlement.community] : highlight.chosen)}
          lands={new Set(highlight.lands)}
          focus={settlement ? map.regions[settlement.destination ?? settlementReading.communities[settlement.community].region].site : highlight.point}
          known={settlement ? null : known}
          lens={!settlement && viewpointPeople ? { people: viewpointPeople.id, names: theirNames, known: onlyKnown } : null}
          settlement={settlementPreview.preview}
          zoomable
          onPeople={(id) => settlement ? setSettlement({ ...settlement, destination: settlementReading.communities[id].region }) : go({ kind: "people", id })}
          onLand={(region) => settlement ? setSettlement({ ...settlement, destination: region }) : go({ kind: "land", region })}
          onContinent={settlement ? undefined : (landmass) => go({ kind: "continent", landmass })}
          onState={(id) => go({ kind: "state", id })}
          onReligion={(id) => go({ kind: "religion", id })}
          onCraft={(id) => go({ kind: "craft", id })}
          onRiver={settlement ? undefined : (id) => go({ kind: "river", id })}
          onLake={settlement ? undefined : (id) => go({ kind: "lake", id })}
          onCity={(city) => { const place = overview.cities.find((c) => c.id === city); if (place) go({ kind: "state", id: place.state }); }}
          onInspect={(feature, at) => setInspection(feature ? { feature, at } : null)}
        />
        <MapInspector container={mapContainer} inspection={inspection} map={map}
          overview={settlement ? settlementReading : overview} generation={chartGeneration}
          selectedVariety={settlement ? undefined : namingVariety} riverNames={riverNames} lakeNames={lakeNames} climate={climate}
          known={settlement ? null : known} onOpen={settlement || fortunes ? undefined : go} pinnable={!settlement} />
        {fortunes ? <FortunesTour name={fortunes.name} steps={fortunes.steps} index={fortunes.index}
          busy={fortunesBusy} error={fortunesError} onStep={(index) => void visitFortune(index)} onDone={() => void finishFortunes()} /> : null}
        <div className="cartouche world-cartouche" data-map-furniture>
          <Popover label="This world" role="menu" side="bottom" align="start"
            trigger={(props) => (
              <button type="button" className="cartouche-open" {...props}>
                <span className="cartouche-kicker">{projection === "globe" ? "A globe of" : "A chart of"}</span>
                <span className="cartouche-title">{title}</span>
                <span className="cartouche-note">{tellingName} · year {generation * YEARS}</span>
                <ChevronDown size={14} aria-hidden="true" />
              </button>
            )}>
            {(close) => (<>
              <button type="button" onClick={() => { close(); halt(); go({ kind: "history" }); setLeaf("tellings"); }}>Other tellings</button>
              <button type="button" onClick={() => { close(); halt(); onBook("notes"); }}>Notes</button>
              <button type="button" onClick={() => { close(); halt(); onBook(); }}>The book</button>
              <hr />
              <LightChoice />
              <hr />
              <button type="button" onClick={() => { close(); onShelf(); }}>Back to the chart room</button>
            </>)}
          </Popover>
        </div>
        <div className="map-tools" data-map-furniture>
          <button type="button" className="map-tool" onClick={openIndex} title="Find anything (⌘K or /)"><Search size={15} aria-hidden="true" /><span className="map-tool-label sr-only">Find</span></button>
          <Popover role="dialog" label="What the chart shows" side="bottom" align="end"
            trigger={(props) => <button type="button" className="map-tool" title={layerName} {...props}><Layers size={15} aria-hidden="true" /><span className="map-tool-label sr-only">{layerName}</span><ChevronDown size={12} aria-hidden="true" /></button>}>
            {() => <div className="layers-menu">
          <label>
            Colour lands by
            <Select
              label="Colour lands by"
              value={tint.kind}
              options={[
                { value: "peoples", label: "Language families" },
                { value: "faiths", label: "Faiths" },
                { value: "crafts", label: "Crafts" },
                { value: "temper", label: "Temper" },
                { value: "weather", label: "Weather" },
                ...(tint.kind === "words" ? [{ value: "words", label: "Word roots", disabled: true }] : []),
                ...(tint.kind === "change" ? [{ value: "change", label: "Sound change", disabled: true }] : []),
              ]}
              onChange={(val) => {
                setLandLayer(val as typeof landLayer);
                if (focus.kind === "religion" || focus.kind === "craft" || focus.kind === "word" || law) go({ kind: "world" });
              }}
            />
          </label>
          {tint.kind === "crafts" ? (
            <label>
              Craft
              <Select
                label="Craft"
                value={tint.craft}
                options={catalog.crafts.map((c) => ({ value: c.id as Craft, label: c.name }))}
                onChange={(nextCraft) => {
                  setCraft(nextCraft);
                  setLandLayer("crafts");
                  if (focus.kind === "craft") go({ kind: "craft", id: nextCraft });
                }}
              />
            </label>
          ) : null}
          {tint.kind === "temper" ? (
            <label>
              Leaning
              <Select
                label="Leaning"
                value={tint.axis}
                options={ETHOS_AXES.map((a) => ({ value: a, label: `${ETHOS_POLES[a][0]} or ${ETHOS_POLES[a][1]}` }))}
                onChange={setAxis}
              />
            </label>
          ) : null}
          {tint.kind === "faiths" ? (
            <>
              <p className="muted small">Grey lands keep their own gods. Diamonds mark founding lands.</p>
              <ul className="atlas-legend">
                {overview.religions.map((religion) => (
                  <li key={religion.id}>
                    <span className="swatch" style={{ background: hue(religion.id) }} />
                    <button type="button" className="link word" onClick={() => go({ kind: "religion", id: religion.id })}>{religion.name}</button>
                  </li>
                ))}
              </ul>
            </>
          ) : tint.kind === "crafts" ? (
            <p className="muted small">Orange lands hold this craft. Squares mark inventors at their heart lands.</p>
          ) : tint.kind === "temper" ? (
            <p className="muted small">
              Orange lands lean {ETHOS_POLES[tint.axis][1]}, blue lands {ETHOS_POLES[tint.axis][0]}; the deeper the colour, the stronger the leaning.
            </p>
          ) : tint.kind === "weather" ? (
            <ul className="atlas-legend weather-legend">
              <li><span className="swatch weather-dry" /> Drier</li>
              <li><span className="swatch weather-wet" /> Wetter</li>
              <li><span className="swatch weather-cold" /> Colder</li>
              <li><span className="swatch weather-usual" /> Near usual</li>
            </ul>
          ) : null}
          {(
            [
              ["names", "Names of lands"],
              ["routes", "Roads peoples took"],
              ["contacts", "Rule, and the chosen peoples' dealings"],
              ["states", "States"],
            ] as const
          ).map(([key, label]) => (
            <label key={key}>
              <input
                type="checkbox"
                checked={layers[key]}
                onChange={(e) => setLayers({ ...layers, [key]: e.target.checked })}
              />
              {label}
            </label>
          ))}
            </div>}
          </Popover>
        </div>
        {settlement === null ? <div className="map-caption" data-map-furniture>
          {generation === 0 ? <span className="chronicle-latest muted">Year 0 · {overview.communities.length === 1 ? "One people settles" : `${overview.communities.length} peoples settle`} {overview.continents.find((c) => c.name)?.name?.name ?? title}</span> : last && LastIcon ? (
            <span className="chronicle-latest">
              <button type="button" className="chronicle-entry" title="Open this entry" aria-label={`Open the entry for year ${last.generation * YEARS}`}
                onClick={() => { halt(); go({ kind: "event", id: last.id }); }}>
                <LastIcon size={14} aria-hidden="true" />
                <span className="chronicle-year">{last.generation * YEARS}</span>
              </button>
              <span className="chronicle-text">
                {last.decision !== undefined ? <span className="pen" title="The author's decision"><Feather size={12} aria-hidden="true" /></span> : null}
                <Told text={last.text} names={last.names} go={(subject) => { halt(); go(subject); }} />
              </span>
            </span>
          ) : (
            <span className="chronicle-latest muted">Nothing is written yet.</span>
          )}
          {generation > 0 && last ? <EntryAnnotations annal={last} context={{ overview, go: (next) => { halt(); go(next); } }} /> : null}
          {generation > 0 && sameYear > 1 && last ? <button type="button" className="link chronicle-more" onClick={() => { halt(); go({ kind: "history", generation: last.generation }); }}>and {sameYear - 1} more that year</button> : null}
          <button type="button" className="link chronicle-open" onClick={() => go({ kind: "history" })}>
            <ScrollText size={14} aria-hidden="true" /> Chronicle
          </button>
        </div> : null}
      </section>
      <div className="folio-host" ref={setFolioHost} />

      {desk ? <SettlementDesk draft={desk} closing={liftedSettlement.closing} preview={settlementPreview.preview} error={settlementPreview.error}
        overview={settlementReading} map={map} catalog={catalog} latest={present} onChange={setSettlement}
        onCancel={() => { afterLift.current = null; setDetent("half"); setSettlement(null); }} onCommit={onSettle} returnFocus={settlementOpener.current} /> : null}
      <Sheet detent={detent} onDetent={setDetent} label="Raise or lower the card">
      <Pedia
        hidden={desk !== null && !liftedSettlement.closing}
        cardMotion={cardMotion}
        instantFolio={instantFolio}
        folioFromCard={folioFromCard}
        onFolioLifted={completeLift}
        trail={trail.map((visit) => visit.subject)}
        onReturn={returnTo}
        onIndex={openIndex}
        historyView={historyView}
        onHistoryView={setHistoryView}
        storyView={storyViews[JSON.stringify(focus)] ?? INITIAL_HISTORY}
        onStoryView={(next) => setStoryViews((views) => ({ ...views, [JSON.stringify(focus)]: next }))}
        notes={notes}
        onSaveNote={onSaveNote}
        onRemoveNote={onRemoveNote}
        onReadNote={onReadNote}
        onStartNote={halt}
        onFollow={(subject, label) => { halt(); setFollowed({ subject, label }); }}
        onFortunes={followFortunes}
        dictionaryViews={dictionaryViews}
        onDictionaryView={(variety, view) => setDictionaryViews((views) => ({ ...views, [variety]: view }))}
        engine={engine}
        catalog={catalog}
        version={version}
        generation={generation}
        overview={overview}
        title={title}
        onBook={() => { halt(); onBook(); }}
        running={running}
        onStopRun={() => flushSync(() => { setStopAtTurn(false); setRunning(null); })}
        spanDigest={spanDigest}
        onDismissDigest={() => setSpanDigest(null)}
        map={map}
        words={words}
        go={go}
        onScrub={scrub}
        onVisit={(subject, year) => scrub(year, subject)}
        canUndo={canUndo}
        onUndo={onUndo}
        onRestore={onRestore}
        onRenameTelling={onRenameTelling}
        onPutAwayTelling={onPutAwayTelling}
        onRemoveTelling={onRemoveTelling}
        onCompare={(telling) => {
          comparing.current = true;
          liftThen(() => onCompare(telling), document.querySelector<HTMLElement>(".leaf-title[data-leaf=tellings]"));
        }}
        leaf={leaf}
        onLeaf={showLeaf}
        folioHost={folioHost}
        wideDesk={wideDesk}
        onToggleWideDesk={() => setWideDesk((wide) => !wide)}
        onMapPreview={setDeskMapPreview}
        knownBy={knownBy}
        onKnownBy={(variety) => {
          if (variety === null) { setOnlyKnown(false); return; }
          const people = overview.communities.find((people) => people.variety === variety && people.ended === null)
            ?? overview.communities.find((people) => people.variety === variety);
          if (people) {
            setViewpoint(people.id);
            setOnlyKnown(true);
            setTheirNames(false);
          }
        }}
        onDialog={(kind, community, draft) => {
          onSelect(community);
          openDialog(kind, community, draft);
        }}
        onAct={onAct}
        onReconsider={reconsider}
        onReturnBefore={(point) => { halt(); onReadPoint(point); }}
        onRetell={(annal, change) => { halt(); onRetell(annal, change); }}
      />
      </Sheet>

      <footer className="timebar stage-bar" inert={fortunes !== null}>
        {interruptedRun && running === null && !playing ? <p className="small" style={{ gridColumn: "1 / -1", gridRow: atPresent ? 3 : 4, margin: 0 }} role="status">
          Writing stopped at year {interruptedRun.year} when the page closed.{" "}
          <button type="button" className="link" disabled={!atPresent} onClick={() => startRun(interruptedRun.target)}>Continue to year {interruptedRun.target}</button>{" "}
          <button type="button" className="link" onClick={onDismissRun}>Dismiss</button>
        </p> : null}
        <div className="run-control">
          {running !== null ? <button type="button" className="primary play" onClick={() => flushSync(() => { setStopAtTurn(false); setRunning(null); })}><Square size={14} aria-hidden="true" /> Stop</button>
            : playing ? <button type="button" className="primary play" onClick={() => flushSync(() => setPlaying(false))}><Pause size={15} aria-hidden="true" /> Playing · Pause</button>
            : atPresent ? <>
              <button type="button" className="primary play" disabled={stepping} title="Advance to the next turning point" onClick={startNextTurn}><SkipForward size={15} aria-hidden="true" /> Turning point</button>
              <button type="button" className="step-stride" disabled={stepping} title={`Step ${YEARS} years`} onClick={() => void finishStudy(onTick)}>+{YEARS}y</button>
              <button type="button" className="step-stride step-era" disabled={stepping} title="Run 250 years" onClick={() => startRun((generation + 10) * YEARS)}>+250y</button>
            </> : null}
          {!atPresent ? <Popover key={`${overview.telling}:${overview.point.action}:${overview.point.offset}`} label="Continue in another telling" role="dialog" side="top" align="start"
            onOpenChange={(open) => { if (open) setContinueYear(latest > generation ? latest * YEARS : generation * YEARS + 500); }}
            trigger={(props) => <button type="button" className="continue-telling-open" disabled={continuing} {...props}>Continue in another telling</button>}>
            {(close) => <div className="continue-telling-panel">
              <h3>Continue from year {generation * YEARS}</h3>
              <Pending reading={engine} label="Reading the last decision…"><ContinueReadingPoint engine={engine} generation={generation} /></Pending>
              <p>Your telling is kept</p>
              <p className="small muted">Without a new decision, the years repeat as told. Deciding something in the past also begins a new telling.</p>
              <label>Write through year <input aria-label="Continue to year" type="number" min={(generation + 1) * YEARS} step={YEARS}
                value={Number.isNaN(continueYear) ? "" : continueYear} onChange={(e) => setContinueYear(e.currentTarget.valueAsNumber)} /></label>
              <p className="small muted">{Number.isFinite(continueYear) && continueYear > generation * YEARS ? `${(Math.ceil(continueYear / YEARS) - generation) * YEARS} years to write in the new telling.` : "Choose a year after this reading point."}</p>
              <button type="button" className="primary" disabled={!Number.isFinite(continueYear) || continueYear <= generation * YEARS}
                onClick={() => {
                  close(); halt(); setSpanDigest(null); setContinuing(true);
                  void onContinueTelling(continueYear).finally(() => setContinuing(false));
                }}>Continue and run</button>
            </div>}
          </Popover> : null}
        </div>
        <Popover label="Run or watch the years" role="dialog" side="top" align="start"
          trigger={(props) => <button type="button" className="study-open" disabled={running !== null || stepping} {...props}>Run… <ChevronDown size={13} aria-hidden="true" /></button>}>
          {(close) => <div className="pace-menu study-drawer">
            <form className="run-to-form" onSubmit={(e) => { e.preventDefault(); close(); startRun(); }}>
              <label>To year <input aria-label="Run to year" type="number" min={(generation + 1) * YEARS} step={YEARS} value={Number.isNaN(runYear) ? "" : runYear} disabled={!atPresent}
                onChange={(e) => setRunYear(e.currentTarget.valueAsNumber)} /></label>
              <button type="submit" className="primary" disabled={!atPresent || !Number.isFinite(runYear) || runYear <= generation * YEARS}>Run</button>
            </form>
            <div className="horizon-chips" role="group" aria-label="Era horizons">
              {[250, 500, 1000].map((span) => (
                <button key={span} type="button" disabled={!atPresent} onClick={() => { close(); startRun(generation * YEARS + span); }}>+{span.toLocaleString()}y</button>
              ))}
              {generation * YEARS < 4000 ? <button type="button" disabled={!atPresent} onClick={() => { close(); startRun(4000); }}>Year 4,000</button> : null}
            </div>
            <div className="study-actions">
              <button type="button" disabled={!atPresent} onClick={() => { close(); if (playing) setPlaying(false); else startStudy(); }}>
                {playing ? <Pause size={15} aria-hidden="true" /> : <Play size={15} aria-hidden="true" />}{playing ? "Pause" : "Watch generation by generation"}
              </button>
              <button type="button" disabled={!atPresent || playing} onClick={() => { close(); void finishStudy(onNextEvent); }}><StepForward size={15} aria-hidden="true" /> Next chronicle entry</button>
            </div>
            <fieldset><legend>Pace</legend>{PACES.map(([value, name]) => <label key={value}><input type="radio" name="pace" checked={pace === value} onChange={() => setPace(value)} /> {name}</label>)}</fieldset>
            <fieldset><legend>Pause on</legend>{PAUSE_ON.map(([value, name]) => <label key={value}><input type="radio" name="pause" checked={pauseOn === value} onChange={() => setPauseOn(value)} /> {name}</label>)}</fieldset>
            {followed ? <p className="small">Following {followed.label}. <button type="button" className="link" onClick={() => setFollowed(null)}>Stop following</button></p>
              : <p className="small muted">To follow one subject, open its card and choose “Follow”.</p>}
          </div>}
        </Popover>
        <Timeline marks={marks} sounds={sounds} latest={running ?? latest} viewed={generation}
          onScrub={(g) => scrub(Math.min(g, latest))} onOpen={async (mark) => {
            halt(); setSettlement(null);
            const point = await onScrub(mark.generation);
            if (point) go({ kind: "event", id: mark.annal.id }, point);
          }} />
        <span className={`stage-year${atPresent ? "" : " in-past"}`}>Year {generation * YEARS}{atPresent ? null : <> · <button type="button" className="link" onClick={() => scrub(latest)}>to the present</button></>}</span>
        <Popover key={undoDestination ? JSON.stringify(undoDestination.reading) : "no-return"} label={undoDestination?.label ?? "Return before a decision"} role="dialog" side="top" align="end"
          trigger={(props) => <button type="button" className="icon strike-out" disabled={!canUndo || !undoDestination || running !== null || playing} title={undoDestination?.label} aria-label={undoDestination?.label ?? "Return before a decision"} {...props}><Undo2 size={16} aria-hidden="true" /></button>}>
          {(close) => <div className="strike-confirm">
            <p>{undoDestination?.label}</p>
            <p className="small muted">Your telling is kept; you can return to the present.</p>
            <button type="button" onClick={() => { close(); setSpanDigest(null); onUndo(); }}>Return</button>
          </div>}
        </Popover>
      </footer>
      <AtlasIndex open={indexOpen} overview={overview} map={map} riverNames={riverNames} lakeNames={lakeNames} go={go} onClose={() => setIndexOpen(false)} />
    </div>
  );
}
