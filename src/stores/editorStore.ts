import { create } from "zustand";
import type { EditorView } from "@codemirror/view";
import type { ElementType } from "../types/screenplay";

const SAMPLE = `INT. COFFEE SHOP - DAY

Rain taps the window. A WRITER hunches over a laptop, a cold cup beside her.

WRITER
(muttering)
Just one more scene.

BARISTA
You said that three hours ago.

CUT TO:

EXT. STREET - CONTINUOUS

She steps outside and looks up at the clouds.
`;

interface EditorStoreState {
  content: string;
  setContent: (content: string) => void;
  view: EditorView | null;
  setView: (view: EditorView | null) => void;
  currentElement: ElementType;
  setCurrentElement: (el: ElementType) => void;
  filePath: string | null;
  savedContent: string;
  setSaved: (filePath: string | null, text: string) => void;
  pageCount: number;
  setPageCount: (n: number) => void;
}

export const useEditorStore = create<EditorStoreState>((set) => ({
  content: SAMPLE,
  setContent: (content) => set({ content }),
  view: null,
  setView: (view) => set({ view }),
  currentElement: "action",
  setCurrentElement: (currentElement) => set({ currentElement }),
  filePath: null,
  savedContent: SAMPLE,
  setSaved: (filePath, text) => set({ filePath, savedContent: text }),
  pageCount: 1,
  setPageCount: (pageCount) => set({ pageCount }),
}));