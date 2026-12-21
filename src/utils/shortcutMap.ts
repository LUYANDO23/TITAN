import { EditorSelection, Prec } from "@codemirror/state";
import type { Extension } from "@codemirror/state";
import { keymap } from "@codemirror/view";
import type { Command, EditorView } from "@codemirror/view";
import { classifyLines } from "./fountainParser";
import type { ElementType } from "../types/screenplay";

/** Elements that need a blank line after them before the next element starts */
const BREAKS_AFTER: ElementType[] = [
  "scene-heading",
  "dialogue",
  "transition",
  "centered",
];

/** Enter at the end of a line jumps to the logical next element */
const smartEnter: Command = (view) => {
  const { state } = view;
  const sel = state.selection.main;
  if (!sel.empty) return false;

  const line = state.doc.lineAt(sel.head);
  if (sel.head !== line.to || line.text.trim() === "") return false;

  const types = classifyLines(state.doc.toString().split("\n"));
  if (!BREAKS_AFTER.includes(types[line.number - 1])) return false;

  view.dispatch({
    changes: { from: sel.head, insert: "\n\n" },
    selection: EditorSelection.cursor(sel.head + 2),
    userEvent: "input",
  });
  return true;
};

/**
 * Tab cycles the current line through Fountain's "forced" element markers:
 * action (none) -> scene heading (.) -> character (@) -> transition (>) -> action
 */
const MARKERS = ["", ".", "@", ">"];

function markerIndex(text: string): number {
  if (text.startsWith("..")) return 0; // an ellipsis, not a marker
  return Math.max(MARKERS.indexOf(text[0] ?? ""), 0);
}

const cycleElement: Command = (view) => {
  const { state } = view;
  const line = state.doc.lineAt(state.selection.main.head);
  const idx = markerIndex(line.text);
  const body = idx > 0 ? line.text.slice(1) : line.text;
  const insert = MARKERS[(idx + 1) % MARKERS.length] + body;

  view.dispatch({
    changes: { from: line.from, to: line.to, insert },
    selection: EditorSelection.cursor(line.from + insert.length),
  });
  return true;
};

export const screenplayKeymap: Extension = Prec.high(
  keymap.of([
    { key: "Enter", run: smartEnter },
    { key: "Tab", run: cycleElement },
  ])
);export type ForcedType = "action" | "scene-heading" | "character" | "transition";

const MARKER_FOR: Record<ForcedType, string> = {
  action: "",
  "scene-heading": ".",
  character: "@",
  transition: ">",
};

function stripMarker(text: string): string {
  if (text.startsWith("..")) return text; // ellipsis, not a marker
  if (text.startsWith(">") && text.endsWith("<")) return text; // centered text
  return /^[.@>]/.test(text) ? text.slice(1) : text;
}

/** Convert the line under the cursor to the given element type. */
export function setLineElement(view: EditorView, type: ForcedType) {
  const line = view.state.doc.lineAt(view.state.selection.main.head);
  const insert = MARKER_FOR[type] + stripMarker(line.text);

  view.dispatch({
    changes: { from: line.from, to: line.to, insert },
    selection: { anchor: line.from + insert.length },
  });
  view.focus();
}