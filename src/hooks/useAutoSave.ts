import { useEffect } from "react";
import { useEditorStore } from "../stores/editorStore";
import { saveScript } from "../utils/fileActions";

const DELAY_MS = 2000;

export function useAutoSave() {
  useEffect(() => {
    let timer: number | undefined;

    const unsubscribe = useEditorStore.subscribe((state, prev) => {
      if (state.content === prev.content) return;
      window.clearTimeout(timer);

      timer = window.setTimeout(() => {
        // Re-check at fire time: opening or creating a file changes these
        const s = useEditorStore.getState();
        if (s.filePath && s.content !== s.savedContent) void saveScript();
      }, DELAY_MS);
    });

    return () => {
      window.clearTimeout(timer);
      unsubscribe();
    };
  }, []);
}