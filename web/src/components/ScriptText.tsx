import type { GlyphView, ScriptDirection } from "../model";

/** Renders one word's encoded vector glyphs in a 0 0 12 16 calligraphic frame. */
export function ScriptGlyphs({
  glyphs,
  direction = "ltr",
  className,
}: {
  glyphs: GlyphView[];
  direction?: ScriptDirection;
  className?: string;
}) {
  if (!glyphs.length) return null;
  return (
    <span
      className={`script-word${className ? ` ${className}` : ""}`}
      dir={direction === "rtl" ? "rtl" : "ltr"}
      aria-hidden="true"
    >
      {glyphs.map((g, i) => (
        <svg key={i} className="script-glyph" viewBox="0 0 12 16" focusable="false">
          <path d={g.base} />
          {g.mark ? <path d={g.mark} className="script-mark" /> : null}
          {g.coda ? <path d={g.coda} className="script-coda" /> : null}
          {g.length ? <path d={g.length} className="script-length" /> : null}
        </svg>
      ))}
    </span>
  );
}

/** Renders a multi-word inscription or utterance in the language's own script. */
export function ScriptText({
  words,
  direction = "ltr",
  large = false,
}: {
  words: GlyphView[][];
  direction?: ScriptDirection;
  large?: boolean;
}) {
  const nonEmpty = words.filter((w) => w.length > 0);
  if (!nonEmpty.length) return null;
  return (
    <div
      className={`script-line${large ? " large" : ""}`}
      dir={direction === "rtl" ? "rtl" : "ltr"}
      aria-label="Written in native script"
    >
      {nonEmpty.map((glyphs, i) => (
        <span key={i} className="script-token">
          {i > 0 ? <span className="script-sep" aria-hidden="true">·</span> : null}
          <ScriptGlyphs glyphs={glyphs} direction={direction} />
        </span>
      ))}
    </div>
  );
}
