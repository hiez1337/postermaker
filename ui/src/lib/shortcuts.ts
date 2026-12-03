import { useEffect } from "react";
import { dispatchZoom } from "../components/PreviewCanvas";
import { useStore } from "./store";

function isTextTarget(t: EventTarget | null): boolean {
  return t instanceof HTMLElement && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT");
}

/** Глобальные горячие клавиши. Ctrl или ⌘ — одинаково. */
export function useShortcuts() {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const st = useStore.getState();
      const mod = e.ctrlKey || e.metaKey;
      if (!mod) return;
      const k = e.key.toLowerCase();
      const typing = isTextTarget(e.target);

      const act = (fn: () => void) => {
        e.preventDefault();
        fn();
      };

      switch (k) {
        case "k": return act(() => st.setPalette(!st.paletteOpen));
        case "o": return act(() => void st.pickAndOpenImage());
        case "s": return act(() => void st.saveProject(e.shiftKey));
        case "e": return act(() => void (e.shiftKey ? st.exportPng() : st.exportPdf()));
        case "m": return act(() => st.toggleMarkup());
        case "0": return act(() => dispatchZoom(0));
        case "=":
        case "+": return act(() => dispatchZoom(1.25));
        case "-": return act(() => dispatchZoom(1 / 1.25));
        // В полях ввода оставляем нативную отмену текста.
        case "z": if (!typing) act(() => (e.shiftKey ? st.redo() : st.undo())); return;
        case "y": if (!typing) act(() => st.redo()); return;
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
}
