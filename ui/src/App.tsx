import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";
import { CommandPalette } from "./components/CommandPalette";
import { Inspector } from "./components/Inspector";
import { DropOverlay, ExportOverlay, Toasts } from "./components/Overlays";
import { PreviewCanvas } from "./components/PreviewCanvas";
import { Sidebar } from "./components/Sidebar";
import { StatusBar } from "./components/StatusBar";
import { Toolbar } from "./components/Toolbar";
import { isImagePath, isProjectPath } from "./lib/files";
import { useShortcuts } from "./lib/shortcuts";
import { useStore } from "./lib/store";
import { baseName, errMsg } from "./lib/units";

export default function App() {
  const ready = useStore((s) => s.ready);
  const init = useStore((s) => s.init);
  const dirty = useStore((s) => s.dirty);
  const image = useStore((s) => s.image);
  const projectPath = useStore((s) => s.projectPath);
  const [fatal, setFatal] = useState<string | null>(null);
  const [dropping, setDropping] = useState(false);

  useShortcuts();

  useEffect(() => {
    init().catch((e) => setFatal(errMsg(e)));
  }, [init]);

  // Перетаскивание файлов в окно (события приходят от Tauri, а не от браузера).
  useEffect(() => {
    let off: (() => void) | undefined;
    let cancelled = false;
    try {
      void getCurrentWebview()
        .onDragDropEvent((e) => {
          const p = e.payload;
          if (p.type === "enter" || p.type === "over") {
            setDropping(true);
          } else if (p.type === "drop") {
            setDropping(false);
            const st = useStore.getState();
            const path = p.paths.find((x) => isImagePath(x) || isProjectPath(x));
            if (path) void st.openPath(path);
            else st.toast("error", "Неподдерживаемый тип файла. Нужен JPG, PNG, BMP, WEBP, TIFF, GIF или проект .json");
          } else {
            setDropping(false);
          }
        })
        .then((fn) => {
          if (cancelled) fn();
          else off = fn;
        });
    } catch {
      /* запуск вне Tauri (например, в браузере при вёрстке) */
    }
    return () => {
      cancelled = true;
      off?.();
    };
  }, []);

  // Заголовок окна: имя проекта и признак несохранённых изменений.
  useEffect(() => {
    const name = projectPath ? baseName(projectPath) : image?.name;
    const title = `${dirty ? "● " : ""}${name ? `${name} — ` : ""}PosterMaker`;
    document.title = title;
    try {
      void getCurrentWindow().setTitle(title);
    } catch {
      /* вне Tauri */
    }
  }, [dirty, image, projectPath]);

  if (fatal) {
    return (
      <div className="flex h-full items-center justify-center p-8">
        <div className="max-w-md rounded-card bg-panel p-6 shadow-pop">
          <h1 className="text-[15px] font-semibold text-danger">Не удалось запустить PosterMaker</h1>
          <p className="mt-2 break-words text-[13px] text-muted">{fatal}</p>
        </div>
      </div>
    );
  }

  if (!ready) {
    return <div className="flex h-full items-center justify-center text-faint">Загрузка…</div>;
  }

  return (
    <div className="flex h-full flex-col bg-bg">
      <Toolbar />
      <div className="flex min-h-0 flex-1">
        <Sidebar />
        <main className="relative min-w-0 flex-1">
          <PreviewCanvas />
        </main>
        <Inspector />
      </div>
      <StatusBar />
      <Toasts />
      <ExportOverlay />
      <CommandPalette />
      {dropping && <DropOverlay />}
    </div>
  );
}
