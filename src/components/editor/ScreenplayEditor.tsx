import { useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  EditorState,
  RangeSetBuilder,
  StateEffect,
  StateField,
} from "@codemirror/state";
import {
  Decoration,
  EditorView,
  ViewPlugin,
  WidgetType,
  keymap,
} from "@codemirror/view";
import type { DecorationSet, ViewUpdate } from "@codemirror/view";
import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { analyze } from "../../utils/analysis";
import { screenplayKeymap } from "../../utils/shortcutMap";
import { useEditorStore } from "../../stores/editorStore";
import type { ElementType } from "../../types/screenplay";

/* ---------- element styling (one class per line) ---------- */

function buildLineClasses(view: EditorView): DecorationSet {
  const doc = view.state.doc;
  const { types } = analyze(doc);
  const builder = new RangeSetBuilder<Decoration>();

  for (let i = 1; i <= doc.lines; i++) {
    const line = doc.line(i);
    builder.add(
      line.from,
      line.from,
      Decoration.line({ class: `sp-${types[i - 1]}` })
    );
  }
  return builder.finish();
}

const fountainPlugin = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = buildLineClasses(view);
    }
    update(update: ViewUpdate) {
      if (update.docChanged) this.decorations = buildLineClasses(update.view);
    }
  },
  { decorations: (plugin) => plugin.decorations }
);

/* ---------- page breaks (computed by the Rust paginator) ---------- */

interface PageStart {
  page: number;
  line: number; // 0-based document line
  offset: number; // wrapped-row index inside that line
}

interface Pagination {
  pageCount: number;
  starts: PageStart[];
}

class PageBreakWidget extends WidgetType {
  readonly page: number;

  constructor(page: number) {
    super();
    this.page = page;
  }
  eq(other: PageBreakWidget) {
    return other.page === this.page;
  }
  toDOM() {
    const el = document.createElement("div");
    el.className = "sp-page-break";
    el.textContent = `${this.page}.`;
    return el;
  }
  ignoreEvent() {
    return true;
  }
}

const setPageStarts = StateEffect.define<PageStart[]>();

function buildPageBreaks(state: EditorState, starts: PageStart[]): DecorationSet {
  const doc = state.doc;
  const ranges = starts.map((s) => {
    // If the page begins partway through a wrapped line, the marker goes
    // after that line, since a marker can't sit inside a line.
    const lineNo = s.line + 1 + (s.offset > 0 ? 1 : 0);
    const atEnd = lineNo > doc.lines;
    const pos = atEnd ? doc.length : doc.line(lineNo).from;
    return Decoration.widget({
      widget: new PageBreakWidget(s.page),
      side: atEnd ? 1 : -1,
      block: true,
    }).range(pos);
  });
  return Decoration.set(ranges, true);
}

const pageBreakField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(value, tr) {
    // Keep existing markers attached to their text while the user types
    value = value.map(tr.changes);
    for (const e of tr.effects) {
      if (e.is(setPageStarts)) value = buildPageBreaks(tr.state, e.value);
    }
    return value;
  },
  provide: (field) => EditorView.decorations.from(field),
});

/* ---------- component ---------- */

function currentElementOf(state: EditorState): ElementType {
  const { types } = analyze(state.doc);
  return types[state.doc.lineAt(state.selection.main.head).number - 1];
}

export default function ScreenplayEditor() {
  const host = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!host.current) return;
    const { setContent, setView, setCurrentElement, setPageCount } =
      useEditorStore.getState();

    let alive = true;
    let timer: number | undefined;

    const view = new EditorView({
      parent: host.current,
      state: EditorState.create({
        doc: useEditorStore.getState().content,
        extensions: [
          history(),
          screenplayKeymap,
          keymap.of([...defaultKeymap, ...historyKeymap]),
          EditorView.lineWrapping,
          fountainPlugin,
          pageBreakField,
          EditorView.updateListener.of((u) => {
            if (u.docChanged) {
              setContent(u.state.doc.toString());
              refreshPages();
            }
            if (u.docChanged || u.selectionSet) {
              setCurrentElement(currentElementOf(u.state));
            }
          }),
        ],
      }),
    });

    /** Debounced call to the Rust paginator */
    function refreshPages() {
      window.clearTimeout(timer);
      timer = window.setTimeout(async () => {
        const doc = view.state.doc;
        try {
          const result = await invoke<Pagination>("paginate_script", {
            contents: doc.toString(),
          });
          // Ignore the answer if the document changed while Rust was working
          if (!alive || view.state.doc !== doc) return;
          view.dispatch({ effects: setPageStarts.of(result.starts) });
          setPageCount(result.pageCount);
        } catch (err) {
          console.error("Pagination failed:", err);
        }
      }, 150);
    }

    setView(view);
    setCurrentElement(currentElementOf(view.state));
    refreshPages();
    view.focus();

    return () => {
      alive = false;
      window.clearTimeout(timer);
      setView(null);
      view.destroy();
    };
  }, []);

  return <div ref={host} className="screenplay-page" />;
}