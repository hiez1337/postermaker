import { CircleAlert, LoaderCircle, TriangleAlert } from "lucide-react";
import { useStore } from "../lib/store";
import { fmt } from "../lib/units";

export function StatusBar() {
  const status = useStore((s) => s.status);
  const busy = useStore((s) => s.busy);
  const bundle = useStore((s) => s.bundle);
  const settings = useStore((s) => s.settings);
  const layoutError = useStore((s) => s.layoutError);

  const paper = settings.paper === "custom" ? "Свой" : settings.paper.toUpperCase();
  const warning = bundle?.warnings[0];

  return (
    <footer className="flex h-7 shrink-0 items-center gap-4 border-t border-line bg-panel px-3 text-[11.5px] text-muted">
      <div className="flex min-w-0 flex-1 items-center gap-2">
        {busy && <LoaderCircle size={12} className="shrink-0 animate-spin text-accent" />}
        {layoutError ? (
          <span className="flex min-w-0 items-center gap-1.5 text-danger" title={layoutError}>
            <CircleAlert size={12} className="shrink-0" />
            <span className="truncate">{layoutError}</span>
          </span>
        ) : (
          <span className="truncate">{status}</span>
        )}
      </div>

      {warning && !layoutError && (
        <span className="flex max-w-[420px] items-center gap-1.5 text-warn" title={warning}>
          <TriangleAlert size={12} className="shrink-0" />
          <span className="truncate">{warning}</span>
        </span>
      )}

      {bundle && (
        <div className="flex shrink-0 items-center gap-3 font-mono tabular-nums text-faint">
          <span>{paper} · {settings.orientation === "portrait" ? "книжная" : "альбомная"}</span>
          <span>
            {bundle.layout.cols} × {bundle.layout.rows} = <span className="text-fg">{bundle.layout.sheets.length}</span> л.
          </span>
          <span>{fmt(bundle.layout.posterWidthMm / 10, 1)}×{fmt(bundle.layout.posterHeightMm / 10, 1)} см</span>
        </div>
      )}
    </footer>
  );
}
