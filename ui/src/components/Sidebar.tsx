import { Bookmark, Download, FileJson, History, Image as ImageIcon, Plus, Upload, X } from "lucide-react";
import { useState } from "react";
import { useStore } from "../lib/store";
import { Section, cx } from "./ui";

export function Sidebar() {
  const recent = useStore((s) => s.recent);
  const presets = useStore((s) => s.presets);
  const image = useStore((s) => s.image);
  const projectPath = useStore((s) => s.projectPath);
  const openPath = useStore((s) => s.openPath);
  const savePreset = useStore((s) => s.savePreset);
  const applyPreset = useStore((s) => s.applyPreset);
  const deletePreset = useStore((s) => s.deletePreset);
  const importPresetFile = useStore((s) => s.importPresetFile);
  const exportPresetFile = useStore((s) => s.exportPresetFile);
  const openProject = useStore((s) => s.openProject);
  const [name, setName] = useState("");

  const submit = () => {
    if (!name.trim()) return;
    savePreset(name);
    setName("");
  };

  return (
    <aside className="flex h-full w-[232px] shrink-0 flex-col border-r border-line bg-panel">
      <div className="flex-1 overflow-y-auto">
        <Section
          title="Недавние"
          right={
            <button
              type="button"
              title="Открыть проект…"
              onClick={() => void openProject()}
              className="rounded-ctl p-1 text-faint hover:bg-hover hover:text-fg"
            >
              <FileJson size={14} />
            </button>
          }
        >
          {recent.length === 0 ? (
            <p className="flex items-center gap-2 text-[12px] text-faint">
              <History size={13} /> Пока пусто
            </p>
          ) : (
            <ul className="-mx-1.5 space-y-0.5">
              {recent.map((r) => {
                const active = r.path === image?.path || r.path === projectPath;
                return (
                  <li key={r.path}>
                    <button
                      type="button"
                      title={r.path}
                      onClick={() => void openPath(r.path)}
                      className={cx(
                        "flex w-full items-center gap-2 rounded-ctl px-1.5 py-1.5 text-left text-[12.5px] transition-colors",
                        active ? "bg-accent-soft text-fg" : "text-muted hover:bg-hover hover:text-fg",
                      )}
                    >
                      {r.kind === "project" ? (
                        <FileJson size={14} className="shrink-0 text-faint" />
                      ) : (
                        <ImageIcon size={14} className="shrink-0 text-faint" />
                      )}
                      <span className="truncate">{r.name}</span>
                    </button>
                  </li>
                );
              })}
            </ul>
          )}
        </Section>

        <Section
          title="Пресеты"
          right={
            <div className="flex gap-0.5">
              <button type="button" title="Загрузить пресет из файла" onClick={() => void importPresetFile()}
                className="rounded-ctl p-1 text-faint hover:bg-hover hover:text-fg">
                <Upload size={14} />
              </button>
              <button type="button" title="Сохранить настройки в файл" onClick={() => void exportPresetFile()}
                className="rounded-ctl p-1 text-faint hover:bg-hover hover:text-fg">
                <Download size={14} />
              </button>
            </div>
          }
        >
          <div className="flex gap-1.5">
            <input
              value={name}
              onChange={(e) => setName(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && submit()}
              placeholder="Название пресета"
              className="h-8 min-w-0 flex-1 rounded-ctl bg-raised px-2.5 text-[12.5px] ring-1 ring-line placeholder:text-faint focus:outline-none focus:ring-2 focus:ring-accent"
            />
            <button
              type="button"
              title="Сохранить текущие настройки как пресет"
              onClick={submit}
              disabled={!name.trim()}
              className="flex h-8 w-8 shrink-0 items-center justify-center rounded-ctl bg-raised text-muted ring-1 ring-line hover:bg-hover hover:text-fg disabled:opacity-40"
            >
              <Plus size={15} />
            </button>
          </div>
          {presets.length > 0 && (
            <ul className="-mx-1.5 space-y-0.5">
              {presets.map((p) => (
                <li key={p.name} className="group flex items-center">
                  <button
                    type="button"
                    onClick={() => applyPreset(p.name)}
                    title="Применить пресет"
                    className="flex min-w-0 flex-1 items-center gap-2 rounded-ctl px-1.5 py-1.5 text-left text-[12.5px] text-muted hover:bg-hover hover:text-fg"
                  >
                    <Bookmark size={14} className="shrink-0 text-faint" />
                    <span className="truncate">{p.name}</span>
                  </button>
                  <button
                    type="button"
                    title="Удалить пресет"
                    onClick={() => deletePreset(p.name)}
                    className="mr-0.5 rounded-ctl p-1 text-faint opacity-0 hover:bg-hover hover:text-danger group-hover:opacity-100"
                  >
                    <X size={13} />
                  </button>
                </li>
              ))}
            </ul>
          )}
        </Section>
      </div>

      <div className="border-t border-line px-4 py-3 text-[11.5px] leading-relaxed text-faint">
        <div><span className="text-muted">Колесо</span> — масштаб</div>
        <div><span className="text-muted">Пробел + мышь</span> — сдвиг</div>
        <div><span className="text-muted">Двойной клик</span> — вписать</div>
      </div>
    </aside>
  );
}
