import { FolderOpen, ImagePlus, Maximize, Minus, Plus } from "lucide-react";
import { memo, useCallback, useEffect, useRef, useState, type PointerEvent as RPointerEvent } from "react";
import { useStore } from "../lib/store";
import type { Bundle } from "../lib/types";
import { clamp, fmt } from "../lib/units";
import { Button, IconButton, Kbd } from "./ui";

/** Экранные пиксели на мм при масштабе 100% (96 DPI). */
const PX_PER_MM_100 = 96 / 25.4;
const MIN_SCALE = 0.02;
const MAX_SCALE = 40;

interface View {
  /** экранных пикселей на мм */
  scale: number;
  tx: number;
  ty: number;
}

/** Событие зума для горячих клавиш и палитры: detail = множитель, 0 = вписать в окно. */
export function dispatchZoom(factor: number) {
  window.dispatchEvent(new CustomEvent<number>("pm:zoom", { detail: factor }));
}

// --- Слой листов: сетка, зоны перекрытия, разметка ------------------------------------------
// Вынесен в memo: при панорамировании меняется только transform родителя, а сотни листов
// с примитивами не перерисовываются.

const SheetsLayer = memo(function SheetsLayer({
  bundle, qScale,
}: {
  bundle: Bundle;
  qScale: number;
}) {
  const minW = 1 / qScale; // линия не тоньше одного экранного пикселя
  return (
    <g>
      {bundle.layout.sheets.map((sh) => (
        <g key={`o${sh.index}`}>
          <rect
            x={sh.window.x} y={sh.window.y} width={sh.window.w} height={sh.window.h}
            fill="none" stroke="#000" strokeOpacity={0.45} strokeWidth={1.5} vectorEffect="non-scaling-stroke"
          />
          <rect
            x={sh.window.x} y={sh.window.y} width={sh.window.w} height={sh.window.h}
            fill="none" stroke="#fff" strokeOpacity={0.85} strokeWidth={0.75} vectorEffect="non-scaling-stroke"
          />
        </g>
      ))}
      {bundle.layout.sheets.map((sh, i) => {
        const m = bundle.sheets[i];
        // Разметка задана в координатах бумаги: переносим начало печатной области на окно листа.
        const ox = sh.window.x - sh.paperRect.x;
        const oy = sh.window.y - sh.paperRect.y;
        return (
          <g key={`m${sh.index}`} transform={`translate(${ox} ${oy})`}>
            {m.overlapZones.map((z, k) => (
              <rect key={k} x={z.x} y={z.y} width={z.w} height={z.h} fill="var(--accent)" fillOpacity={0.16} />
            ))}
            {m.primitives.map((p, k) =>
              p.kind === "line" ? (
                <line
                  key={k} x1={p.x1} y1={p.y1} x2={p.x2} y2={p.y2}
                  stroke={p.color} strokeWidth={Math.max(p.width, minW)}
                  strokeDasharray={p.dash ? `${p.dash[0]} ${p.dash[1]}` : undefined}
                />
              ) : (
                <circle
                  key={k} cx={p.cx} cy={p.cy} r={p.r}
                  stroke={p.color} strokeWidth={Math.max(p.width, minW)} fill={p.fill ? p.color : "none"}
                />
              ),
            )}
          </g>
        );
      })}
    </g>
  );
});

function hitSheet(bundle: Bundle, mx: number, my: number): number | null {
  let best: number | null = null;
  let bestD = Infinity;
  for (const sh of bundle.layout.sheets) {
    const w = sh.window;
    if (mx < w.x || my < w.y || mx > w.x + w.w || my > w.y + w.h) continue;
    // в зоне перекрытия выбираем лист, чей центр ближе
    const d = Math.hypot(mx - (w.x + w.w / 2), my - (w.y + w.h / 2));
    if (d < bestD) {
      bestD = d;
      best = sh.index;
    }
  }
  return best;
}

export function PreviewCanvas() {
  const image = useStore((s) => s.image);
  const bundle = useStore((s) => s.bundle);
  const settings = useStore((s) => s.settings);
  const showMarkup = useStore((s) => s.showMarkup);
  const tool = useStore((s) => s.tool);
  const hoverSheet = useStore((s) => s.hoverSheet);
  const fitNonce = useStore((s) => s.fitNonce);
  const recent = useStore((s) => s.recent);
  const setHover = useStore((s) => s.setHover);
  const update = useStore((s) => s.update);
  const pickAndOpenImage = useStore((s) => s.pickAndOpenImage);
  const openPath = useStore((s) => s.openPath);

  const wrap = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState({ w: 0, h: 0 });
  const [view, setView] = useState<View>({ scale: 1, tx: 0, ty: 0 });
  const viewRef = useRef(view);
  viewRef.current = view;
  const autoFit = useRef(true);
  const lastNonce = useRef(-1);
  const [spaceDown, setSpaceDown] = useState(false);
  const [grabbing, setGrabbing] = useState(false);
  const drag = useRef<null | {
    mode: "pan" | "image";
    sx: number; sy: number; vx: number; vy: number; ox: number; oy: number;
  }>(null);

  // Размер области
  useEffect(() => {
    const el = wrap.current;
    if (!el) return;
    const ro = new ResizeObserver(() => setSize({ w: el.clientWidth, h: el.clientHeight }));
    ro.observe(el);
    setSize({ w: el.clientWidth, h: el.clientHeight });
    return () => ro.disconnect();
  }, []);

  const fit = useCallback(() => {
    const b = useStore.getState().bundle;
    const el = wrap.current;
    if (!b || !el) return;
    const cw = el.clientWidth;
    const ch = el.clientHeight;
    const pw = b.layout.posterWidthMm;
    const ph = b.layout.posterHeightMm;
    const pad = 64;
    const scale = clamp(Math.min((cw - pad * 2) / pw, (ch - pad * 2) / ph), MIN_SCALE, MAX_SCALE);
    autoFit.current = true;
    setView({ scale, tx: (cw - pw * scale) / 2, ty: (ch - ph * scale) / 2 });
  }, []);

  const pw = bundle?.layout.posterWidthMm ?? 0;
  const ph = bundle?.layout.posterHeightMm ?? 0;

  // Вписываем при загрузке и пока пользователь сам не двигал вид.
  useEffect(() => {
    if (lastNonce.current !== fitNonce) {
      lastNonce.current = fitNonce;
      autoFit.current = true;
    }
    if (autoFit.current && pw > 0 && size.w > 0) fit();
  }, [fitNonce, pw, ph, size.w, size.h, fit]);

  const zoomAt = useCallback((cx: number, cy: number, factor: number) => {
    autoFit.current = false;
    setView((v) => {
      const scale = clamp(v.scale * factor, MIN_SCALE, MAX_SCALE);
      const k = scale / v.scale;
      return { scale, tx: cx - (cx - v.tx) * k, ty: cy - (cy - v.ty) * k };
    });
  }, []);

  // Колесо мыши: нативный слушатель, чтобы можно было вызвать preventDefault.
  useEffect(() => {
    const el = wrap.current;
    if (!el) return;
    const onWheel = (e: WheelEvent) => {
      if (!useStore.getState().image) return;
      e.preventDefault();
      const r = el.getBoundingClientRect();
      zoomAt(e.clientX - r.left, e.clientY - r.top, Math.exp(-e.deltaY * 0.0016));
    };
    el.addEventListener("wheel", onWheel, { passive: false });
    return () => el.removeEventListener("wheel", onWheel);
  }, [zoomAt]);

  // Зум из горячих клавиш / палитры / кнопок
  useEffect(() => {
    const onZoom = (e: Event) => {
      const f = (e as CustomEvent<number>).detail;
      if (f === 0) fit();
      else {
        const el = wrap.current;
        if (el) zoomAt(el.clientWidth / 2, el.clientHeight / 2, f);
      }
    };
    window.addEventListener("pm:zoom", onZoom);
    return () => window.removeEventListener("pm:zoom", onZoom);
  }, [fit, zoomAt]);

  // Пробел = временное панорамирование
  useEffect(() => {
    const typing = (t: EventTarget | null) =>
      t instanceof HTMLElement && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT");
    const down = (e: KeyboardEvent) => {
      if (e.code === "Space" && !typing(e.target)) {
        if (e.target === document.body) e.preventDefault();
        setSpaceDown(true);
      }
    };
    const up = (e: KeyboardEvent) => {
      if (e.code === "Space") setSpaceDown(false);
    };
    const blur = () => setSpaceDown(false);
    window.addEventListener("keydown", down);
    window.addEventListener("keyup", up);
    window.addEventListener("blur", blur);
    return () => {
      window.removeEventListener("keydown", down);
      window.removeEventListener("keyup", up);
      window.removeEventListener("blur", blur);
    };
  }, []);

  const onPointerDown = (e: RPointerEvent<HTMLDivElement>) => {
    if (!image) return;
    const middle = e.button === 1;
    if (e.button !== 0 && !middle) return;
    const mode = middle || spaceDown || tool === "pan" ? "pan" : "image";
    e.currentTarget.setPointerCapture(e.pointerId);
    drag.current = {
      mode,
      sx: e.clientX, sy: e.clientY,
      vx: view.tx, vy: view.ty,
      ox: settings.imageOffsetXMm, oy: settings.imageOffsetYMm,
    };
    setGrabbing(true);
    e.preventDefault();
  };

  const onPointerMove = (e: RPointerEvent<HTMLDivElement>) => {
    const d = drag.current;
    if (d) {
      const dx = e.clientX - d.sx;
      const dy = e.clientY - d.sy;
      if (d.mode === "pan") {
        autoFit.current = false;
        setView((v) => ({ ...v, tx: d.vx + dx, ty: d.vy + dy }));
      } else {
        const k = viewRef.current.scale;
        update({ imageOffsetXMm: d.ox + dx / k, imageOffsetYMm: d.oy + dy / k }, "image-offset");
      }
      return;
    }
    if (!bundle || !showMarkup || !wrap.current) {
      setHover(null);
      return;
    }
    const r = wrap.current.getBoundingClientRect();
    const v = viewRef.current;
    setHover(hitSheet(bundle, (e.clientX - r.left - v.tx) / v.scale, (e.clientY - r.top - v.ty) / v.scale));
  };

  const endDrag = (e: RPointerEvent<HTMLDivElement>) => {
    if (e.currentTarget.hasPointerCapture(e.pointerId)) e.currentTarget.releasePointerCapture(e.pointerId);
    drag.current = null;
    setGrabbing(false);
  };

  const cursor = !image
    ? "cursor-default"
    : grabbing
      ? "cursor-grabbing"
      : tool === "pan" || spaceDown
        ? "cursor-grab"
        : "cursor-move";

  const qScale = Math.pow(2, Math.round(Math.log2(view.scale) * 2) / 2);
  const hovered = hoverSheet && bundle ? bundle.layout.sheets[hoverSheet - 1] : null;
  const imgRect = bundle?.layout.imageRect;
  const zoomPct = Math.round((view.scale / PX_PER_MM_100) * 100);

  return (
    <div
      ref={wrap}
      className={`relative h-full w-full overflow-hidden bg-canvas ${cursor}`}
      style={{
        backgroundImage: "radial-gradient(var(--line) 1px, transparent 1px)",
        backgroundSize: "22px 22px",
      }}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={endDrag}
      onPointerCancel={endDrag}
      onPointerLeave={() => !drag.current && setHover(null)}
      onDoubleClick={() => image && fit()}
    >
      {image && bundle && imgRect ? (
        <>
          <svg className="absolute inset-0 h-full w-full" width={size.w} height={size.h}>
            <defs>
              <clipPath id="pm-poster-clip">
                <rect x={0} y={0} width={bundle.layout.posterWidthMm} height={bundle.layout.posterHeightMm} />
              </clipPath>
            </defs>
            <g transform={`translate(${view.tx} ${view.ty}) scale(${view.scale})`}>
              {/* Тень и фон постера */}
              <rect
                x={0} y={0} width={bundle.layout.posterWidthMm} height={bundle.layout.posterHeightMm}
                fill={settings.backgroundColor}
                style={{ filter: "drop-shadow(0 8px 24px rgb(0 0 0 / 0.45))" }}
              />
              <image
                href={image.preview}
                x={imgRect.x} y={imgRect.y} width={imgRect.w} height={imgRect.h}
                preserveAspectRatio="none"
                clipPath="url(#pm-poster-clip)"
              />
              {showMarkup && <SheetsLayer bundle={bundle} qScale={qScale} />}
              {showMarkup && hovered && (
                <rect
                  x={hovered.window.x} y={hovered.window.y} width={hovered.window.w} height={hovered.window.h}
                  fill="var(--accent)" fillOpacity={0.14}
                  stroke="var(--accent)" strokeWidth={2} vectorEffect="non-scaling-stroke"
                  pointerEvents="none"
                />
              )}
            </g>
          </svg>

          {/* Подсказка по листу под курсором */}
          {showMarkup && hovered && (
            <div className="pop-in pointer-events-none absolute left-4 top-4 rounded-ctl bg-panel/90 px-3 py-1.5 text-[12px] ring-1 ring-line backdrop-blur">
              <span className="font-semibold">Лист {hovered.index}</span>
              <span className="text-muted"> · ряд {hovered.row + 1}, столбец {hovered.col + 1}</span>
              <span className="ml-2 font-mono text-[11px] text-faint">
                {fmt(hovered.window.w, 0)}×{fmt(hovered.window.h, 0)} мм
              </span>
            </div>
          )}

          {/* Панель зума */}
          <div
            className="absolute bottom-4 left-1/2 flex -translate-x-1/2 items-center gap-0.5 rounded-card bg-panel/90 p-1 shadow-pop backdrop-blur"
            onPointerDown={(e) => e.stopPropagation()}
            onDoubleClick={(e) => e.stopPropagation()}
          >
            <IconButton title="Уменьшить (Ctrl + −)" onClick={() => dispatchZoom(1 / 1.25)}>
              <Minus size={15} />
            </IconButton>
            <button
              type="button"
              title="Сбросить до 100%"
              onClick={() => dispatchZoom(PX_PER_MM_100 / viewRef.current.scale)}
              className="w-14 rounded-ctl py-1 text-center font-mono text-[12px] tabular-nums text-muted hover:bg-hover hover:text-fg"
            >
              {zoomPct}%
            </button>
            <IconButton title="Увеличить (Ctrl + =)" onClick={() => dispatchZoom(1.25)}>
              <Plus size={15} />
            </IconButton>
            <div className="mx-1 h-4 w-px bg-line" />
            <IconButton title="Вписать в окно (Ctrl + 0)" onClick={() => dispatchZoom(0)}>
              <Maximize size={15} />
            </IconButton>
          </div>
        </>
      ) : (
        <EmptyState
          hasLayoutPending={!!image}
          recent={recent.filter((r) => r.kind === "image").slice(0, 4)}
          onOpen={() => void pickAndOpenImage()}
          onOpenRecent={(p) => void openPath(p)}
        />
      )}
    </div>
  );
}

function EmptyState({
  hasLayoutPending, recent, onOpen, onOpenRecent,
}: {
  hasLayoutPending: boolean;
  recent: { path: string; name: string }[];
  onOpen: () => void;
  onOpenRecent: (path: string) => void;
}) {
  if (hasLayoutPending) {
    return (
      <div className="absolute inset-0 flex items-center justify-center text-faint">Расчёт раскладки…</div>
    );
  }
  return (
    <div className="absolute inset-0 flex items-center justify-center p-8">
      <div className="pop-in flex w-[420px] max-w-full flex-col items-center rounded-[18px] border border-dashed border-line bg-panel/60 px-8 py-10 text-center">
        <div className="mb-4 flex h-12 w-12 items-center justify-center rounded-card bg-accent-soft text-accent">
          <ImagePlus size={24} />
        </div>
        <h1 className="text-[16px] font-semibold">Начните с изображения</h1>
        <p className="mt-1.5 text-[13px] leading-relaxed text-muted">
          Перетащите файл в окно или откройте его вручную. Поддерживаются JPG, PNG, BMP, WEBP, TIFF и GIF.
        </p>
        <div className="mt-5 flex items-center gap-2">
          <Button variant="primary" onClick={onOpen}>
            <FolderOpen size={15} /> Открыть изображение
          </Button>
          <Kbd>Ctrl+O</Kbd>
        </div>
        {recent.length > 0 && (
          <div className="mt-6 w-full border-t border-line pt-4 text-left">
            <div className="mb-1.5 text-[11px] font-semibold uppercase tracking-wide text-faint">Недавние</div>
            {recent.map((r) => (
              <button
                key={r.path}
                type="button"
                title={r.path}
                onClick={() => onOpenRecent(r.path)}
                className="block w-full truncate rounded-ctl px-2 py-1.5 text-left text-[12.5px] text-muted hover:bg-hover hover:text-fg"
              >
                {r.name}
              </button>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
