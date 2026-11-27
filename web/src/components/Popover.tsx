import { useCallback, useId, useLayoutEffect, useRef, useState, type CSSProperties, type ReactNode, type RefObject } from "react";
import { createPortal } from "react-dom";

export type PopoverSide = "bottom" | "top";
export type PopoverAlign = "start" | "end";

/** Spread these props onto the focusable trigger. */
export interface TriggerProps<T extends HTMLElement = HTMLButtonElement> {
  ref: RefObject<T | null>;
  onClick: () => void;
  "aria-expanded": boolean;
  "aria-haspopup": "menu" | "dialog";
  "aria-controls": string;
}

interface OpenEntry {
  panel: RefObject<HTMLDivElement | null>;
  close: () => void;
}

const openStack: OpenEntry[] = [];

function focusables(panel: HTMLElement): HTMLElement[] {
  return Array.from(panel.querySelectorAll<HTMLElement>("button, input, select, textarea, a[href], [tabindex]"))
    .filter((element) => element.tabIndex >= 0 && !element.matches(":disabled")
      && !element.closest("[inert]") && element.getClientRects().length > 0
      && getComputedStyle(element).visibility !== "hidden");
}

export function Popover<T extends HTMLElement = HTMLButtonElement>({
  label,
  role = "menu",
  side = "bottom",
  align = "start",
  className,
  trigger,
  children,
  onOpenChange,
}: {
  label: string;
  role?: "menu" | "dialog";
  side?: PopoverSide;
  align?: PopoverAlign;
  className?: string;
  trigger: (props: TriggerProps<T>, open: boolean) => ReactNode;
  children: (close: () => void) => ReactNode;
  onOpenChange?: (open: boolean) => void;
}): ReactNode {
  const id = useId();
  const triggerRef = useRef<T>(null);
  const panelRef = useRef<HTMLDivElement>(null);
  const openRef = useRef(false);
  const onOpenChangeRef = useRef(onOpenChange);
  const [open, setOpen] = useState(false);
  const [position, setPosition] = useState<{ top: number; left: number; side: PopoverSide; maxHeight: number | undefined; anchorWidth: number }>({
    top: 0,
    left: 0,
    side,
    maxHeight: undefined,
    anchorWidth: 0,
  });

  useLayoutEffect(() => {
    onOpenChangeRef.current = onOpenChange;
  }, [onOpenChange]);

  const close = useCallback((): void => {
    if (!openRef.current) return;
    const idx = openStack.findIndex((entry) => entry.close === close);
    if (idx >= 0) {
      while (openStack.length > idx + 1) openStack.pop()!.close();
      openStack.splice(idx, 1);
    }
    openRef.current = false;
    if (panelRef.current?.contains(document.activeElement)) {
      triggerRef.current?.focus({ preventScroll: true });
    }
    setOpen(false);
    onOpenChangeRef.current?.(false);
  }, []);

  const toggle = useCallback(() => {
    if (openRef.current) {
      close();
      return;
    }
    const triggerEl = triggerRef.current;
    while (openStack.length > 0 && (!triggerEl || !openStack.at(-1)!.panel.current?.contains(triggerEl))) {
      openStack.at(-1)!.close();
    }
    openStack.push({ panel: panelRef, close });
    openRef.current = true;
    setOpen(true);
    onOpenChangeRef.current?.(true);
  }, [close]);

  useLayoutEffect(() => () => {
    const idx = openStack.findIndex((entry) => entry.close === close);
    if (idx >= 0) openStack.splice(idx, 1);
    openRef.current = false;
  }, [close]);

  useLayoutEffect(() => {
    if (!open) return;
    const measure = () => {
      const button = triggerRef.current;
      const panel = panelRef.current;
      if (!button || !panel) return;
      const anchor = button.getBoundingClientRect();
      const dialog = button.closest("dialog");
      const transformed = dialog ? getComputedStyle(dialog).transform !== "none" : false;
      const origin = dialog && transformed ? dialog.getBoundingClientRect() : { top: 0, left: 0 };
      // Measure the panel at its natural height, not a height clamped before.
      panel.style.maxHeight = "";
      const { width, height } = panel.getBoundingClientRect();
      const below = window.innerHeight - anchor.bottom - 4 - 8;
      const above = anchor.top - 4 - 8;
      const room = { bottom: below, top: above };
      const other: PopoverSide = side === "bottom" ? "top" : "bottom";
      // The preferred side if it fits, else the other if it fits, else
      // whichever has more room, with the panel shortened to that room.
      const actualSide = room[side] >= height ? side : room[other] >= height ? other : room[side] >= room[other] ? side : other;
      const maxHeight = Math.min(height, Math.max(room[actualSide], 80));
      const top = (actualSide === "bottom" ? anchor.bottom + 4 : Math.max(8, anchor.top - maxHeight - 4)) - origin.top;
      const alignedLeft = align === "start" ? anchor.left : anchor.right - width;
      const left = Math.max(8, Math.min(alignedLeft, window.innerWidth - width - 8)) - origin.left;
      const anchorWidth = Math.round(anchor.width);
      setPosition((current) => current.top === top && current.left === left && current.side === actualSide && current.maxHeight === maxHeight && current.anchorWidth === anchorWidth
        ? current : { top, left, side: actualSide, maxHeight, anchorWidth });
    };
    measure();
    window.addEventListener("resize", measure);
    window.addEventListener("scroll", measure, true);
    return () => {
      window.removeEventListener("resize", measure);
      window.removeEventListener("scroll", measure, true);
    };
  }, [open, side, align]);

  useLayoutEffect(() => {
    if (!open) return;
    const panel = panelRef.current;
    if (panel) {
      const checked = panel.querySelector<HTMLElement>('[aria-checked="true"]:not(:disabled)');
      const first = checked ?? focusables(panel)[0];
      first?.focus({ preventScroll: true });
      checked?.scrollIntoView({ block: "nearest" });
    }

    const outsidePointerDown = (event: PointerEvent) => {
      const target = event.target;
      if (!(target instanceof Node)) return;
      const idx = openStack.findIndex((entry) => entry.close === close);
      const inChild = idx >= 0 && openStack.slice(idx + 1).some((child) => child.panel.current?.contains(target));
      if (!inChild && !panelRef.current?.contains(target) && !triggerRef.current?.contains(target)) {
        close();
      }
    };
    const escape = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || openStack.at(-1)?.close !== close) return;
      event.preventDefault();
      event.stopPropagation();
      close();
      triggerRef.current?.focus({ preventScroll: true });
    };
    document.addEventListener("pointerdown", outsidePointerDown, true);
    document.addEventListener("keydown", escape, true);
    return () => {
      document.removeEventListener("pointerdown", outsidePointerDown, true);
      document.removeEventListener("keydown", escape, true);
    };
  }, [open, close]);

  const depth = Math.max(0, openStack.findIndex((entry) => entry.close === close));
  const host = typeof document !== "undefined" ? (triggerRef.current?.closest("dialog") ?? document.body) : null;

  return (
    <>
      {trigger({
        ref: triggerRef,
        onClick: toggle,
        "aria-expanded": open,
        "aria-haspopup": role,
        "aria-controls": id,
      }, open)}
      {open && host && createPortal(
        <div
          ref={panelRef}
          className={className ? `popover-panel ${className}` : "popover-panel"}
          role={role}
          aria-label={label}
          id={id}
          data-side={position.side}
          data-align={align}
          style={{
            top: position.top,
            left: position.left,
            maxHeight: position.maxHeight,
            zIndex: 40 + depth,
            ["--popover-anchor-width" as string]: `${position.anchorWidth}px`,
          } as CSSProperties}
          onKeyDown={(event) => {
            if (role !== "menu" || !["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) return;
            const items = focusables(event.currentTarget);
            if (!items.length) return;
            event.preventDefault();
            const current = items.indexOf(document.activeElement as HTMLElement);
            const next = event.key === "Home" ? 0 : event.key === "End" ? items.length - 1
              : event.key === "ArrowDown" ? (current + 1) % items.length
                : (current - 1 + items.length) % items.length;
            items[next]?.focus({ preventScroll: true });
            items[next]?.scrollIntoView({ block: "nearest" });
          }}
        >
          {children(close)}
        </div>,
        host,
      )}
    </>
  );
}
