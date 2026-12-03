import { CircleAlert, CircleCheck, FileDown, Info, LoaderCircle, X } from "lucide-react";
import { useStore } from "../lib/store";
import { Button, cx } from "./ui";

export function Toasts() {
  const toasts = useStore((s) => s.toasts);
  const dismiss = useStore((s) => s.dismissToast);
  return (
    <div className="pointer-events-none fixed bottom-10 right-4 z-40 flex w-[340px] flex-col gap-2">
      {toasts.map((t) => {
        const Icon = t.kind === "success" ? CircleCheck : t.kind === "error" ? CircleAlert : Info;
        return (
          <div
            key={t.id}
            className="pop-in pointer-events-auto flex items-start gap-2.5 rounded-card bg-panel p-3 text-[12.5px] shadow-pop"
          >
            <Icon
              size={16}
              className={cx(
                "mt-px shrink-0",
                t.kind === "success" && "text-ok",
                t.kind === "error" && "text-danger",
                t.kind === "info" && "text-accent",
              )}
            />
            <span className="min-w-0 flex-1 break-words leading-snug">{t.text}</span>
            <button
              type="button"
              aria-label="Закрыть"
              onClick={() => dismiss(t.id)}
              className="rounded p-0.5 text-faint hover:text-fg"
            >
              <X size={13} />
            </button>
          </div>
        );
      })}
    </div>
  );
}

export function ExportOverlay() {
  const exporting = useStore((s) => s.exporting);
  const cancel = useStore((s) => s.cancelExport);
  if (!exporting) return null;
  const pct = exporting.total > 0 ? Math.round((exporting.done / exporting.total) * 100) : 0;
  return (
    <div className="pop-in fixed bottom-12 left-1/2 z-40 w-[380px] -translate-x-1/2 rounded-card bg-panel p-4 shadow-pop">
      <div className="mb-2.5 flex items-center gap-2 text-[13px] font-medium">
        <LoaderCircle size={15} className="animate-spin text-accent" />
        Экспорт в {exporting.kind === "pdf" ? "PDF" : "PNG"}
        <span className="ml-auto font-mono text-[12px] tabular-nums text-muted">
          {exporting.done}/{exporting.total}
        </span>
      </div>
      <div className="h-1.5 overflow-hidden rounded-full bg-raised">
        <div className="h-full rounded-full bg-accent transition-[width] duration-150" style={{ width: `${pct}%` }} />
      </div>
      <div className="mt-3 flex justify-end">
        <Button size="sm" variant="ghost" onClick={cancel}>Отмена</Button>
      </div>
    </div>
  );
}

export function DropOverlay() {
  return (
    <div className="pointer-events-none fixed inset-0 z-50 flex items-center justify-center bg-bg/70 backdrop-blur-sm">
      <div className="flex flex-col items-center gap-3 rounded-[20px] border-2 border-dashed border-accent bg-panel px-14 py-10">
        <FileDown size={30} className="text-accent" />
        <div className="text-[15px] font-semibold">Отпустите, чтобы открыть</div>
        <div className="text-[12.5px] text-muted">Изображение или файл проекта .json</div>
      </div>
    </div>
  );
}
