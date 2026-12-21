import type { Text } from "@codemirror/state";
import type { ElementType } from "../types/screenplay";
import { classifyLines } from "./fountainParser";

export interface Analysis {
  lines: string[];
  types: ElementType[];
}

const cache = new WeakMap<Text, Analysis>();

export function analyze(doc: Text): Analysis {
  let result = cache.get(doc);
  if (!result) {
    const lines = doc.toString().split("\n");
    result = { lines, types: classifyLines(lines) };
    cache.set(doc, result);
  }
  return result;
}