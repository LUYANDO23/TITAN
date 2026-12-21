import { invoke } from "@tauri-apps/api/core";
import { ask, message, open, save } from "@tauri-apps/plugin-dialog";
import { Transaction } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { useEditorStore } from "../stores/editorStore";


const FILTERS = [
  { name: "Fountain screenplay", extensions: ["fountain", "txt"] },
];

/** Swap the whole document without adding it to the undo history. */
function replaceDocument(view: EditorView, text: string) {
  view.dispatch({
    changes: { from: 0, to: view.state.doc.length, insert: text },
    selection: { anchor: 0 },
    annotations: Transaction.addToHistory.of(false),
  });
  view.focus();
}

async function confirmDiscard(): Promise<boolean> {
  const { content, savedContent } = useEditorStore.getState();
  if (content === savedContent) return true;
  return ask("You have unsaved changes. Discard them?", {
    title: "TITAN",
    kind: "warning",
  });
}

export async function newScript() {
  if (!(await confirmDiscard())) return;
  const { view, setSaved } = useEditorStore.getState();
  if (!view) return;
  replaceDocument(view, "");
  setSaved(null, "");
}

export async function openScript() {
  if (!(await confirmDiscard())) return;
  const path = await open({ multiple: false, filters: FILTERS });
  if (typeof path !== "string") return;

  try {
    const text = await invoke<string>("read_script", { path });
    const { view, setSaved } = useEditorStore.getState();
    if (!view) return;
    replaceDocument(view, text);
    setSaved(path, text);
  } catch (err) {
    await ask(String(err), { title: "Could not open file", kind: "error" });
  }
}

export async function saveScript(forceDialog = false) {
  const { content, filePath, setSaved } = useEditorStore.getState();
  let path = filePath;

  if (!path || forceDialog) {
    const chosen = await save({
      filters: FILTERS,
      defaultPath: filePath ?? "Untitled.fountain",
    });
    if (!chosen) return;
    path = chosen;
  }

  try {
    await invoke("write_script", { path, contents: content });
    setSaved(path, content);
  } catch (err) {
    await ask(String(err), { title: "Could not save file", kind: "error" });
  }
}
export async function exportPdf() {
  const { content, filePath } = useEditorStore.getState();
  const base = filePath ? filePath.replace(/\.[^.\\/]+$/, "") : "Untitled";

  const path = await save({
    filters: [{ name: "PDF", extensions: ["pdf"] }],
    defaultPath: `${base}.pdf`,
  });
  if (!path) return;

  try {
    await invoke("export_pdf", { contents: content, path });
  } catch (err) {
    await message(String(err), { title: "Could not export PDF", kind: "error" });
  }
}