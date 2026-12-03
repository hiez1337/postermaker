import { Command } from "cmdk";
import {
  Bookmark, Eye, FileJson, FileText, FolderOpen, Hand, Images, Maximize, Moon, Palette, Printer,
  RectangleHorizontal, RectangleVertical, Redo2, RotateCcw, Ruler, Save, Sun, Undo2, Image as ImageIcon,
} from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { PAPER_OPTIONS, SIZE_TEMPLATES } from "../lib/presets";
import { useStore } from "../lib/store";
import type { Accent, MarkKind, ScaleMode } from "../lib/types";
import { fmt, parseSizeText } from "../lib/units";
import { dispatchZoom } from "./PreviewCanvas";
import { Kbd } from "./ui";

const ACCENTS: { id: Accent; label: string }[] = [
  { id: "purple", label: "Фиолетовый" },
  { id: "blue", label: "Синий" },
  { id: "rose", label: "Розовый" },
  { id: "green", label: "Зелёный" },
];

const MODES: { id: ScaleMode; label: string }[] = [
  { id: "fit", label: "Вписать" },
  { id: "fill", label: "Заполнить" },
  { id: "stretch", label: "Растянуть" },
];

const MARKS: { id: MarkKind; label: string }[] = [
  { id: "cross", label: "Кресты" },
  { id: "corner", label: "Угловые" },
  { id: "circle", label: "Круги" },
  { id: "none", label: "Без меток" },
];

function Item({
  icon, label, hint, onSelect, keywords, value, forceMount,
}: {
  icon: ReactNode;
  label: string;
  hint?: string;
  onSelect: () => void;
  keywords?: string[];
  value?: string;
  forceMount?: boolean;
}) {
  return (
    <Command.Item value={value ?? label} keywords={keywords} onSelect={onSelect} forceMount={forceMount}>
      <span className="text-faint">{icon}</span>
      <span className="flex-1 truncate">{label}</span>
      {hint && <Kbd>{hint}</Kbd>}
    </Command.Item>
  );
}

export function CommandPalette() {
  const open = useStore((s) => s.paletteOpen);
  const setPalette = useStore((s) => s.setPalette);
  const theme = useStore((s) => s.theme);
  const recent = useStore((s) => s.recent);
  const presets = useStore((s) => s.presets);
  const showMarkup = useStore((s) => s.showMarkup);
  const [q, setQ] = useState("");

  useEffect(() => {
    if (open) setQ("");
  }, [open]);

  if (!open) return null;

  const st = useStore.getState;
  const close = () => setPalette(false);
  const run = (fn: () => void) => () => {
    close();
    fn();
  };

  const custom = parseSizeText(q);
  const setSize = (wMm: number, hMm: number) => {
    const img = st().image;
    const landscape = img ? img.width > img.height : false;
    const [w, h] = landscape ? [Math.max(wMm, hMm), Math.min(wMm, hMm)] : [Math.min(wMm, hMm), Math.max(wMm, hMm)];
    st().update({ posterWidthMm: w, posterHeightMm: h, keepAspect: false, imageOffsetXMm: 0, imageOffsetYMm: 0 });
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-start justify-center bg-black/55 pt-[14vh] backdrop-blur-[2px]"
      onMouseDown={(e) => e.target === e.currentTarget && close()}
      onKeyDown={(e) => e.key === "Escape" && close()}
    >
      <div className="pop-in">
        <Command label="Команды" loop>
          <Command.Input autoFocus value={q} onValueChange={setQ} placeholder="Команда или размер постера, например 60x90…" />
          <Command.List>
            <Command.Empty>Ничего не найдено</Command.Empty>

            {custom && (
              <Command.Group heading="Размер">
                <Item
                  forceMount value={`размер ${q}`}
                  icon={<Ruler size={15} />}
                  label={`Задать размер постера ${fmt(custom.wMm / 10, 1)}×${fmt(custom.hMm / 10, 1)} см`}
                  onSelect={run(() => setSize(custom.wMm, custom.hMm))}
                />
              </Command.Group>
            )}

            <Command.Group heading="Файл">
              <Item icon={<FolderOpen size={15} />} label="Открыть изображение" hint="Ctrl+O"
                onSelect={run(() => void st().pickAndOpenImage())} keywords={["open", "загрузить"]} />
              <Item icon={<FileJson size={15} />} label="Открыть проект…"
                onSelect={run(() => void st().openProject())} keywords={["project"]} />
              <Item icon={<Save size={15} />} label="Сохранить проект" hint="Ctrl+S"
                onSelect={run(() => void st().saveProject())} keywords={["save"]} />
              <Item icon={<Save size={15} />} label="Сохранить проект как…" hint="Ctrl+Shift+S"
                onSelect={run(() => void st().saveProject(true))} />
              <Item icon={<FileText size={15} />} label="Экспорт в PDF" hint="Ctrl+E"
                onSelect={run(() => void st().exportPdf())} keywords={["export", "печать"]} />
              <Item icon={<Images size={15} />} label="Экспорт листов в PNG" hint="Ctrl+Shift+E"
                onSelect={run(() => void st().exportPng())} keywords={["export", "png"]} />
            </Command.Group>

            <Command.Group heading="Правка">
              <Item icon={<Undo2 size={15} />} label="Отменить" hint="Ctrl+Z" onSelect={run(() => st().undo())} keywords={["undo"]} />
              <Item icon={<Redo2 size={15} />} label="Повторить" hint="Ctrl+Shift+Z" onSelect={run(() => st().redo())} keywords={["redo"]} />
              <Item icon={<RotateCcw size={15} />} label="Сбросить настройки" onSelect={run(() => void st().resetSettings())} />
            </Command.Group>

            <Command.Group heading="Вид">
              <Item icon={<Eye size={15} />} label={showMarkup ? "Просмотр без разметки" : "Показать разметку"} hint="Ctrl+M"
                onSelect={run(() => st().toggleMarkup())} keywords={["разметка", "markup"]} />
              <Item icon={<Maximize size={15} />} label="Вписать в окно" hint="Ctrl+0" onSelect={run(() => dispatchZoom(0))} keywords={["fit", "zoom"]} />
              <Item icon={<Hand size={15} />} label="Инструмент: перемещение вида" onSelect={run(() => st().setTool("pan"))} />
              <Item icon={<ImageIcon size={15} />} label="Инструмент: двигать изображение" onSelect={run(() => st().setTool("image"))} />
              <Item icon={theme === "dark" ? <Sun size={15} /> : <Moon size={15} />}
                label={theme === "dark" ? "Светлая тема" : "Тёмная тема"}
                onSelect={run(() => st().setTheme(theme === "dark" ? "light" : "dark"))} keywords={["theme"]} />
              {ACCENTS.map((a) => (
                <Item key={a.id} icon={<Palette size={15} />} label={`Акцент: ${a.label}`}
                  onSelect={run(() => st().setAccent(a.id))} keywords={["цвет", "accent"]} />
              ))}
            </Command.Group>

            <Command.Group heading="Бумага">
              {PAPER_OPTIONS.filter((p) => p.value !== "custom").map((p) => (
                <Item key={p.value} icon={<Printer size={15} />} label={`Формат ${p.label}`}
                  onSelect={run(() => st().update({ paper: p.value }))} keywords={["paper", "бумага"]} />
              ))}
              <Item icon={<RectangleVertical size={15} />} label="Ориентация: книжная"
                onSelect={run(() => st().update({ orientation: "portrait" }))} />
              <Item icon={<RectangleHorizontal size={15} />} label="Ориентация: альбомная"
                onSelect={run(() => st().update({ orientation: "landscape" }))} />
            </Command.Group>

            <Command.Group heading="Размер постера">
              {SIZE_TEMPLATES.map((t) => (
                <Item key={t.label} icon={<Ruler size={15} />} label={`Постер ${t.label}`}
                  onSelect={run(() => setSize(t.wMm, t.hMm))} keywords={["размер", "шаблон"]} />
              ))}
              {MODES.map((m) => (
                <Item key={m.id} icon={<Maximize size={15} />} label={`Масштабирование: ${m.label}`}
                  onSelect={run(() => st().update({ scaleMode: m.id, imageOffsetXMm: 0, imageOffsetYMm: 0 }))}
                  keywords={["fit", "fill", "stretch"]} />
              ))}
            </Command.Group>

            <Command.Group heading="Разметка">
              {MARKS.map((m) => (
                <Item key={m.id} icon={<Eye size={15} />} label={`Метки: ${m.label}`}
                  onSelect={run(() => st().update({ marks: m.id }))} />
              ))}
              <Item icon={<Eye size={15} />} label="Линии разреза: вкл/выкл"
                onSelect={run(() => st().update({ cutLines: !st().settings.cutLines }))} />
              <Item icon={<Eye size={15} />} label="Нумерация листов: вкл/выкл"
                onSelect={run(() => st().update({ numbers: !st().settings.numbers }))} />
            </Command.Group>

            {recent.length > 0 && (
              <Command.Group heading="Недавние">
                {recent.map((r) => (
                  <Item key={r.path} icon={r.kind === "project" ? <FileJson size={15} /> : <ImageIcon size={15} />}
                    label={r.name} value={`недавние ${r.name} ${r.path}`}
                    onSelect={run(() => void st().openPath(r.path))} />
                ))}
              </Command.Group>
            )}

            {presets.length > 0 && (
              <Command.Group heading="Пресеты">
                {presets.map((p) => (
                  <Item key={p.name} icon={<Bookmark size={15} />} label={`Пресет: ${p.name}`}
                    onSelect={run(() => st().applyPreset(p.name))} />
                ))}
              </Command.Group>
            )}
          </Command.List>
        </Command>
      </div>
    </div>
  );
}
