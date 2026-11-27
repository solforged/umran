import type { GrammarRendering } from "../model";
import { ScriptText } from "./ScriptText";
import "./sample.css";

const GLOSS_TAG = /(OBJ|ERG|GEN|PL|PAST|FUT|PROG|NEG|LOC)/;

/** Lay out the facade's script, words, sounds, and glosses without deriving forms. */
export function Sample({ rendering, label }: { rendering: GrammarRendering; label: string }) {
  const words = rendering.text.split(/\s+/).filter(Boolean);
  const sounds = rendering.ipa.split(/\s+/).filter(Boolean);
  return <div className="grammar-sample" role="group" aria-label={label}>
    <div className="sample-label">{label}</div>
    {rendering.scriptWords?.length ? (
      <ScriptText words={rendering.scriptWords} direction={rendering.scriptDirection} />
    ) : null}
    <div className="sample-columns">
      {words.map((word, i) => <div className="sample-column" key={i}>
        <span className="word">{word}</span>
        <span className="ipa">{sounds[i]}</span>
        <span className="sample-gloss">{rendering.gloss[i]?.split(GLOSS_TAG).map((part, j) =>
          GLOSS_TAG.test(part) ? <span className="sample-category" key={j}>{part.toLowerCase()}</span> : part
        )}</span>
      </div>)}
    </div>
    <p className="sample-translation">{rendering.translation}</p>
  </div>;
}
