import { Fragment, type ReactNode } from "react";
import { ChevronDown } from "lucide-react";
import { Popover, type PopoverAlign } from "./Popover";

export interface Choice {
  /// Stable key; "" is allowed (the default/unset choice).
  key: string;
  /// The phrase as it reads in the sentence.
  text: string;
  /// Choices with the same group sit together in first-seen order.
  group?: string;
  /// Optional tooltip for the menu row.
  title?: string;
}

export interface SelectOption<V extends string | number = string> {
  value: V;
  label: ReactNode;
  /// Shown in the closed button when different from `label`.
  summary?: ReactNode;
  /// Secondary note shown beneath or beside the label in the menu.
  detail?: ReactNode;
  group?: string;
  disabled?: boolean;
  title?: string;
}

/// A choice set as an inline phrase; native buttons cannot wrap with prose.
export function Phrase({ label, value, choices, onChange }: {
  label: string;
  value: string;
  choices: Choice[];
  onChange: (key: string) => void;
}): ReactNode {
  const selected = choices.find((choice) => choice.key === value) ?? choices[0];
  const groups = new Map<string | undefined, Choice[]>();
  for (const choice of choices) {
    const group = groups.get(choice.group);
    if (group) group.push(choice);
    else groups.set(choice.group, [choice]);
  }

  return (
    <Popover<HTMLSpanElement>
      label={label}
      role="menu"
      side="bottom"
      align="start"
      trigger={(props) => (
        <span
          role="button"
          tabIndex={0}
          className="phrase"
          aria-label={label}
          {...props}
          onKeyDown={(event) => {
            if (event.key === "Enter" || event.key === " ") {
              event.preventDefault();
              props.onClick();
            }
          }}
        >
          {selected?.text}
        </span>
      )}
    >
      {(close) => Array.from(groups, ([group, entries]) => (
        <Fragment key={group === undefined ? "ungrouped" : `group:${group}`}>
          {group !== undefined ? <small className="phrase-group">{group}</small> : null}
          {entries.map((choice) => (
            <button
              key={choice.key}
              type="button"
              className="phrase-choice"
              role="menuitemradio"
              aria-checked={choice.key === selected?.key}
              title={choice.title}
              onClick={() => {
                onChange(choice.key);
                close();
              }}
            >
              {choice.text}
            </button>
          ))}
        </Fragment>
      ))}
    </Popover>
  );
}

/// A manuscript-styled dropdown field backed by `Popover` rather than OS chrome.
export function Select<V extends string | number = string>({
  id,
  label,
  ariaLabel,
  value,
  options = [],
  summary,
  disabled = false,
  className,
  align = "start",
  onChange,
  children,
}: {
  id?: string;
  label: string;
  ariaLabel?: string;
  value: V;
  options?: SelectOption<V>[];
  summary?: ReactNode;
  disabled?: boolean;
  className?: string;
  align?: PopoverAlign;
  onChange?: (value: V) => void;
  children?: (close: () => void) => ReactNode;
}): ReactNode {
  const selected = options.find((opt) => opt.value === value) ?? options[0];
  const shown = summary !== undefined ? summary : (selected?.summary ?? selected?.label ?? "");
  const groups = new Map<string | undefined, SelectOption<V>[]>();
  for (const opt of options) {
    const bucket = groups.get(opt.group);
    if (bucket) bucket.push(opt);
    else groups.set(opt.group, [opt]);
  }

  return (
    <Popover
      label={label}
      role="menu"
      side="bottom"
      align={align}
      className="select-panel"
      trigger={(props, open) => (
        <button
          id={id}
          type="button"
          className={className ? `select-button ${className}` : "select-button"}
          aria-label={ariaLabel}
          disabled={disabled}
          {...props}
          onKeyDown={(event) => {
            if (!disabled && (event.key === "ArrowDown" || event.key === "ArrowUp")) {
              event.preventDefault();
              if (!open) props.onClick();
            }
          }}
        >
          <span className="select-value">{shown}</span>
          <ChevronDown size={14} aria-hidden="true" className="select-caret" />
        </button>
      )}
    >
      {(close) => children ? children(close) : Array.from(groups, ([group, entries]) => (
        <Fragment key={group === undefined ? "ungrouped" : `group:${group}`}>
          {group !== undefined ? <small className="phrase-group">{group}</small> : null}
          {entries.map((opt) => (
            <button
              key={String(opt.value)}
              type="button"
              className="select-option"
              role="menuitemradio"
              aria-checked={opt.value === value}
              disabled={opt.disabled}
              title={opt.title}
              onClick={() => {
                onChange?.(opt.value);
                close();
              }}
            >
              <span className="select-option-body">
                <span>{opt.label}</span>
                {opt.detail ? <small>{opt.detail}</small> : null}
              </span>
            </button>
          ))}
        </Fragment>
      ))}
    </Popover>
  );
}
