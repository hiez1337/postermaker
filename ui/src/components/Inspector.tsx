import {
  ArrowDownLeft, ArrowDownRight, ArrowUpLeft, ArrowUpRight, FileText, Images, ImagePlus,
  RectangleHorizontal, RectangleVertical, RotateCcw, TriangleAlert,
} from "lucide-react";
import { useStore } from "../lib/store";
import { DPI_PRESETS, PAPER_OPTIONS, SIZE_TEMPLATES } from "../lib/presets";
import type { MarkKind, NumberPosition, Settings, Unit } from "../lib/types";
import { UNIT_LABEL, decimalsFor, fmt, fromMm, pxDpi, toMm } from "../lib/units";
import {
  Button, Chip, ColorInput, Field, NumberInput, Section, Segmented, Select, Slider, ToggleRow, Switch,
} from "./ui";

const UNITS: Unit[] = ["cm", "mm", "in", "px"];
const UNIT_STEP: Record<Unit, number> = { mm: 5, cm: 0.5, in: 0.5, px: 10 };

export function Inspector() {
  const s = useStore((st) => st.settings);
  const image = useStore((st) => st.image);
  const bundle = useStore((st) => st.bundle);
  const update = useStore((st) => st.update);
  const setPosterSize = useStore((st) => st.setPosterSize);
  const pickAndOpenImage = useStore((st) => st.pickAndOpenImage);
  const exportPdf = useStore((st) => st.exportPdf);
  const exportPng = useStore((st) => st.exportPng);
  const resetSettings = useStore((st) => st.resetSettings);
  const exporting = useStore((st) => st.exporting);

  const unit = s.displayUnit;
  const dpi = pxDpi(s);
  const dec = decimalsFor(unit);
  const minSize = unit === "px" ? 1 : 0.1;
  const set = (patch: Partial<Settings>, key?: string) => update(patch, key);

  const applyTemplate = (wMm: number, hMm: number) => {
    // Альбомное изображение — альбомный постер.
    const landscape = image ? image.width > image.height : false;
    const [w, h] = landscape ? [Math.max(wMm, hMm), Math.min(wMm, hMm)] : [Math.min(wMm, hMm), Math.max(wMm, hMm)];
    set({ posterWidthMm: w, posterHeightMm: h, keepAspect: false, imageOffsetXMm: 0, imageOffsetYMm: 0 });
  };

  const turnAspect = (on: boolean) => {
    if (on && image) {
      set({ keepAspect: true, posterHeightMm: (s.posterWidthMm * image.height) / image.width });
    } else {
      set({ keepAspect: on });
    }
  };

  const dpiWarn = bundle && bundle.effectiveDpi < 100;
  const moved = Math.abs(s.imageOffsetXMm) > 0.01 || Math.abs(s.imageOffsetYMm) > 0.01 || Math.abs(s.imageZoom - 1) > 0.001;

  return (
    <aside className="flex h-full w-[320px] shrink-0 flex-col border-l border-line bg-panel">
      <div className="flex-1 overflow-y-auto">
        {/* Исходное изображение */}
        <Section title="Изображение">
          {image ? (
            <>
              <div className="rounded-card bg-raised/60 p-2.5 ring-1 ring-line">
                <div className="truncate text-[13px] font-medium" title={image.name}>{image.name}</div>
                <div className="mt-0.5 truncate text-[11.5px] text-faint" title={image.path}>{image.path}</div>
                <div className="mt-1.5 flex items-center gap-3 font-mono text-[11.5px] text-muted">
                  <span>{image.width}×{image.height} px</span>
                  {bundle && (
                    <span className={dpiWarn ? "text-warn" : ""}>
                      ≈ {fmt(bundle.effectiveDpi, 0)} DPI
                    </span>
                  )}
                </div>
              </div>
              {dpiWarn && (
                <div className="flex gap-2 rounded-ctl bg-warn/10 p-2 text-[12px] leading-snug text-warn">
                  <TriangleAlert size={14} className="mt-px shrink-0" />
                  Разрешение при печати ниже 100 DPI — изображение может выглядеть размытым.
                </div>
              )}
              <Button onClick={() => void pickAndOpenImage()} className="w-full">
                <ImagePlus size={14} /> Заменить изображение
              </Button>
            </>
          ) : (
            <Button variant="primary" onClick={() => void pickAndOpenImage()} className="w-full">
              <ImagePlus size={14} /> Открыть изображение
            </Button>
          )}
        </Section>

        {/* Бумага */}
        <Section title="Формат бумаги">
          <Select
            value={s.paper}
            onChange={(v) => set({ paper: v })}
            options={PAPER_OPTIONS}
          />
          {s.paper === "custom" && (
            <>
              <Field label="Ширина листа">
                <NumberInput value={s.customPaperWidthMm} min={20} max={5000} step={5} suffix="мм"
                  onCommit={(v) => set({ customPaperWidthMm: v }, "custom-w")} />
              </Field>
              <Field label="Высота листа">
                <NumberInput value={s.customPaperHeightMm} min={20} max={5000} step={5} suffix="мм"
                  onCommit={(v) => set({ customPaperHeightMm: v }, "custom-h")} />
              </Field>
            </>
          )}
          <Segmented
            value={s.orientation}
            onChange={(v) => set({ orientation: v })}
            options={[
              { value: "portrait", label: <><RectangleVertical size={13} /> Книжная</> },
              { value: "landscape", label: <><RectangleHorizontal size={13} /> Альбомная</> },
            ]}
          />
        </Section>

        {/* Размер постера */}
        <Section title="Размер постера">
          <Segmented
            value={unit}
            onChange={(v) => set({ displayUnit: v })}
            options={UNITS.map((u) => ({ value: u, label: UNIT_LABEL[u] }))}
          />
          <Field label="Ширина">
            <NumberInput
              value={fromMm(s.posterWidthMm, unit, dpi)} min={minSize} step={UNIT_STEP[unit]} decimals={dec}
              suffix={UNIT_LABEL[unit]} onCommit={(v) => setPosterSize("w", toMm(v, unit, dpi))}
            />
          </Field>
          <Field label="Высота">
            <NumberInput
              value={fromMm(s.posterHeightMm, unit, dpi)} min={minSize} step={UNIT_STEP[unit]} decimals={dec}
              suffix={UNIT_LABEL[unit]} onCommit={(v) => setPosterSize("h", toMm(v, unit, dpi))}
            />
          </Field>
          <Field label="Сохранять пропорции">
            <Switch checked={s.keepAspect} onChange={turnAspect} label="Сохранять пропорции" />
          </Field>

          <div className="flex flex-wrap gap-1.5 pt-0.5">
            {SIZE_TEMPLATES.map((t) => (
              <Chip key={t.label} onClick={() => applyTemplate(t.wMm, t.hMm)}>{t.label}</Chip>
            ))}
          </div>

          {bundle && (
            <div className="flex items-baseline justify-between rounded-card bg-accent-soft px-3 py-2">
              <span className="text-[12px] text-muted">Листов</span>
              <span className="font-mono text-[15px] font-semibold tabular-nums text-accent">
                {bundle.layout.cols} × {bundle.layout.rows} = {bundle.layout.sheets.length}
              </span>
            </div>
          )}

          <div className="space-y-2.5 border-t border-line pt-2.5">
            <Segmented
              value={s.scaleMode}
              onChange={(v) => set({ scaleMode: v, imageOffsetXMm: 0, imageOffsetYMm: 0 })}
              options={[
                { value: "fit", label: "Вписать", title: "Изображение целиком, возможны пустые поля" },
                { value: "fill", label: "Заполнить", title: "Изображение закрывает весь постер, края обрезаются" },
                { value: "stretch", label: "Растянуть", title: "Подгонка под размер без сохранения пропорций" },
              ]}
            />
            <Field label="Масштаб">
              <Slider
                value={s.imageZoom} min={0.5} max={3} step={0.01}
                onChange={(v) => set({ imageZoom: v }, "image-zoom")}
                format={(v) => `${Math.round(v * 100)}%`}
              />
            </Field>
            {moved && (
              <Button size="sm" variant="ghost" className="w-full"
                onClick={() => set({ imageZoom: 1, imageOffsetXMm: 0, imageOffsetYMm: 0 })}>
                <RotateCcw size={13} /> Сбросить положение изображения
              </Button>
            )}
            <Field label="Цвет фона">
              <ColorInput value={s.backgroundColor} onChange={(v) => set({ backgroundColor: v }, "bg-color")} />
            </Field>
          </div>
        </Section>

        {/* Склейка */}
        <Section title="Поля для склейки">
          <Field label="Поле листа" hint="Непечатаемая зона по краю листа">
            <NumberInput value={s.marginMm} min={0} max={100} step={1} suffix="мм"
              onCommit={(v) => set({ marginMm: v }, "margin")} />
          </Field>
          <Field label="Перекрытие" hint="На сколько соседние листы заходят друг на друга">
            <NumberInput value={s.overlapMm} min={0} max={100} step={1} suffix="мм"
              onCommit={(v) => set({ overlapMm: v }, "overlap")} />
          </Field>
          {bundle && (
            <div className="font-mono text-[11.5px] text-faint">
              Печатная область: {fmt(bundle.layout.printable.w, 1)}×{fmt(bundle.layout.printable.h, 1)} мм
            </div>
          )}
        </Section>

        {/* Разметка */}
        <Section title="Разметка">
          <ToggleRow label="Единый цвет" checked={s.unifyColors} onChange={(v) => set({ unifyColors: v })}>
            <Field label="Цвет всей разметки">
              <ColorInput value={s.commonColor} onChange={(v) => set({ commonColor: v }, "common-color")} />
            </Field>
          </ToggleRow>

          <ToggleRow label="Линии разреза" checked={s.cutLines} onChange={(v) => set({ cutLines: v })}>
            <Field label="Толщина">
              <NumberInput value={s.cutLineWidthMm} min={0.05} max={5} step={0.05} decimals={2} suffix="мм"
                onCommit={(v) => set({ cutLineWidthMm: v }, "cut-width")} />
            </Field>
            <Field label="Цвет">
              <ColorInput value={s.cutLineColor} disabled={s.unifyColors}
                onChange={(v) => set({ cutLineColor: v }, "cut-color")} />
            </Field>
          </ToggleRow>

          <ToggleRow
            label="Метки совмещения"
            checked={s.marks !== "none"}
            onChange={(v) => set({ marks: v ? "cross" : "none" })}
          >
            <Select<Exclude<MarkKind, "none">>
              value={s.marks === "none" ? "cross" : s.marks}
              onChange={(v) => set({ marks: v })}
              options={[
                { value: "cross", label: "Кресты" },
                { value: "corner", label: "Угловые" },
                { value: "circle", label: "Круги" },
              ]}
            />
            <Field label="Размер">
              <NumberInput value={s.markSizeMm} min={1} max={50} step={1} suffix="мм"
                onCommit={(v) => set({ markSizeMm: v }, "mark-size")} />
            </Field>
            <Field label="Цвет">
              <ColorInput value={s.markColor} disabled={s.unifyColors}
                onChange={(v) => set({ markColor: v }, "mark-color")} />
            </Field>
          </ToggleRow>

          <ToggleRow label="Нумерация листов" checked={s.numbers} onChange={(v) => set({ numbers: v })}>
            <Field label="Размер шрифта">
              <NumberInput value={s.numberSizeMm} min={2} max={40} step={1} suffix="мм"
                onCommit={(v) => set({ numberSizeMm: v }, "num-size")} />
            </Field>
            <Field label="Цвет">
              <ColorInput value={s.numberColor} disabled={s.unifyColors}
                onChange={(v) => set({ numberColor: v }, "num-color")} />
            </Field>
            <Segmented<NumberPosition>
              value={s.numberPosition}
              onChange={(v) => set({ numberPosition: v })}
              options={[
                { value: "topLeft", label: <ArrowUpLeft size={14} />, title: "Левый верхний угол" },
                { value: "topRight", label: <ArrowUpRight size={14} />, title: "Правый верхний угол" },
                { value: "bottomLeft", label: <ArrowDownLeft size={14} />, title: "Левый нижний угол" },
                { value: "bottomRight", label: <ArrowDownRight size={14} />, title: "Правый нижний угол" },
              ]}
            />
          </ToggleRow>
        </Section>

        {/* Экспорт */}
        <Section title="Качество экспорта">
          <Segmented
            value={s.exportDpi}
            onChange={(v) => set({ exportDpi: v })}
            options={DPI_PRESETS.map((p) => ({ value: p.value, label: p.label }))}
          />
          {s.exportDpi !== 0 && (
            <Field label="DPI">
              <NumberInput value={s.exportDpi} min={30} max={1200} step={10} decimals={0}
                onCommit={(v) => set({ exportDpi: Math.round(v) }, "dpi")} />
            </Field>
          )}
          <Field label="Качество JPEG (PDF)">
            <Slider value={s.jpegQuality} min={10} max={100} step={1}
              onChange={(v) => set({ jpegQuality: v }, "jpeg")} />
          </Field>
        </Section>
      </div>

      {/* Нижняя панель действий */}
      <div className="space-y-2 border-t border-line p-3">
        <div className="flex gap-2">
          <Button variant="primary" className="flex-1" disabled={!image || !!exporting} onClick={() => void exportPdf()}>
            <FileText size={14} /> Экспорт PDF
          </Button>
          <Button className="flex-1" disabled={!image || !!exporting} onClick={() => void exportPng()}>
            <Images size={14} /> Экспорт PNG
          </Button>
        </div>
        <Button size="sm" variant="ghost" className="w-full" onClick={() => void resetSettings()}>
          <RotateCcw size={13} /> Сбросить настройки
        </Button>
      </div>
    </aside>
  );
}
