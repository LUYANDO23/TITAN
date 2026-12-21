import type { ElementType } from "../types/screenplay";

const SCENE_RE = /^(?:INT|EXT|EST|INT\.?\/EXT|I\/E)[.\s]/i;

const isUpper = (s: string) => s === s.toUpperCase() && /[A-Z]/.test(s);

/** Classify every line of a Fountain document. Returns one type per line. */
export function classifyLines(lines: string[]): ElementType[] {
  const out: ElementType[] = [];

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i].trim();
    const prev: ElementType = i > 0 ? out[i - 1] : "blank";
    const next = (lines[i + 1] ?? "").trim();
    const afterBlank = prev === "blank";

    if (line === "") {
      out.push("blank");
    } else if (
      prev === "character" ||
      prev === "dialogue" ||
      prev === "parenthetical"
    ) {
      // Dialogue block continues until the next blank line
      out.push(/^\(.*\)$/.test(line) ? "parenthetical" : "dialogue");
    } else if (afterBlank && (SCENE_RE.test(line) || /^\.(?!\.)/.test(line))) {
      out.push("scene-heading");
    } else if (line.startsWith(">") && line.endsWith("<")) {
      out.push("centered");
    } else if (
      afterBlank &&
      (line.startsWith(">") || (isUpper(line) && /TO:$/.test(line)))
    ) {
      out.push("transition");
        } else if (
      afterBlank &&
      (line.startsWith("@") || (next !== "" && isUpper(line)))
    ) {
      out.push("character");
    } else {
      out.push("action");
    }
  }
  return out;
} 