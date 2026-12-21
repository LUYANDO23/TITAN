import { useEffect } from "react";
import { exportPdf, newScript, openScript, saveScript } from "../utils/fileActions";

export function useFileShortcuts() {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey)) return;
      const key = e.key.toLowerCase();

      if (key === "s") {
        e.preventDefault();
        void saveScript(e.shiftKey); // Ctrl+Shift+S = Save As
      } else if (key === "o") {
        e.preventDefault();
        void openScript();
      } else if (key === "n") {
        e.preventDefault();
        void newScript();
      } else if (key === "e") {
        e.preventDefault();
        void exportPdf();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
}