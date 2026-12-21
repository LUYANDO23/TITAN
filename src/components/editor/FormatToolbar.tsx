import { useEditorStore } from "../../stores/editorStore";
import { setLineElement } from "../../utils/shortcutMap";
import type { ForcedType } from "../../utils/shortcutMap";
import { exportPdf, newScript, openScript, saveScript } from "../../utils/fileActions";
import type { ElementType } from "../../types/screenplay";

const BUTTONS: { type: ForcedType; label: string }[] = [
  { type: "scene-heading", label: "Scene Heading" },
  { type: "action", label: "Action" },
  { type: "character", label: "Character" },
  { type: "transition", label: "Transition" },
];

const LABELS: Record<ElementType, string> = {
  "scene-heading": "Scene Heading",
  action: "Action",
  character: "Character",
  dialogue: "Dialogue",
  parenthetical: "Parenthetical",
  transition: "Transition",
  centered: "Centered",
  blank: "Blank line",
};

export default function FormatToolbar() {
  const view = useEditorStore((s) => s.view);
  const current = useEditorStore((s) => s.currentElement);
  const filePath = useEditorStore((s) => s.filePath);
  const dirty = useEditorStore((s) => s.content !== s.savedContent);
  const name = filePath ? filePath.split(/[\\/]/).pop() : "Untitled";
  const pageCount = useEditorStore((s) => s.pageCount);
  
  return (
    <div className="format-toolbar">
      <button onClick={() => void newScript()}>New</button>
      <button onClick={() => void openScript()}>Open</button>
      <button onClick={() => void saveScript()}>Save</button>
      <button onClick={() => void exportPdf()}>Export PDF</button>
      <span className="divider" />

      {BUTTONS.map(({ type, label }) => (
        <button
          key={type}
          className={current === type ? "active" : ""}
          disabled={!view}
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => {
            if (view && current !== type) setLineElement(view, type);
          }}
        >
          {label}
        </button>
      ))}

            <span className="element-label">
        {name}
        {dirty ? " •" : ""} · {LABELS[current]} · {pageCount}{" "}
        {pageCount === 1 ? "page" : "pages"}
      </span>
    </div>
  );
}