import {
  Command, Eye, EyeOff, FileText, FolderOpen, Hand, Images, Move, Moon, Redo2, Save, Sun, Undo2,
} from "lucide-react";
import { useStore } from "../lib/store";
import { baseName } from "../lib/units";
import { IconButton, Button, Kbd } from "./ui";

function Divider() {
  return <div className="mx-1.5 h-5 w-px bg-line" />;
}

export function Toolbar() {
  const image = useStore((s) => s.image);
  const projectPath = useStore((s) => s.projectPath);
  const dirty = useStore((s) => s.dirty);
  const canUndo = useStore((s) => s.past.length > 0);
  const canRedo = useStore((s) => s.future.length > 0);
  const showMarkup = useStore((s) => s.showMarkup);
  const tool = useStore((s) => s.tool);
  const theme = useStore((s) => s.theme);
  const exporting = useStore((s) => s.exporting);
  const st = useStore.getState;

  const name = projectPath ? baseName(projectPath) : image ? image.name : "Без названия";

  return (
    <header className="flex h-12 shrink-0 items-center border-b border-line bg-panel px-3">
      {/* Логотип и имя проекта */}
      <div className="flex min-w-0 items-center gap-2.5 pr-3">
        <div className="grid h-6 w-6 shrink-0 grid-cols-2 gap-[2px] rounded-[7px] bg-raised p-[3px] ring-1 ring-line">
          <span className="rounded-[2px] bg-hover" />
          <span className="rounded-[2px] bg-accent" />
          <span className="rounded-[2px] bg-hover" />
          <span className="rounded-[2px] bg-hover" />
        </div>
        <span className="text-[13px] font-semibold tracking-tight">PosterMaker</span>
        <span className="text-faint">/</span>
        <span className="max-w-[260px] truncate text-[13px] text-muted" title={projectPath ?? image?.path ?? ""}>
          {name}
        </span>
        {dirty && <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-accent" title="Есть несохранённые изменения" />}
      </div>

      <Divider />

      <IconButton title="Открыть изображение (Ctrl+O)" onClick={() => void st().pickAndOpenImage()}>
        <FolderOpen size={16} />
      </IconButton>
      <IconButton title="Сохранить проект (Ctrl+S)" onClick={() => void st().saveProject()} disabled={!image}>
        <Save size={16} />
      </IconButton>

      <Divider />

      <IconButton title="Отменить (Ctrl+Z)" onClick={() => st().undo()} disabled={!canUndo}>
        <Undo2 size={16} />
      </IconButton>
      <IconButton title="Повторить (Ctrl+Shift+Z)" onClick={() => st().redo()} disabled={!canRedo}>
        <Redo2 size={16} />
      </IconButton>

      <Divider />

      <IconButton title="Перемещение вида (пробел — временно)" active={tool === "pan"} onClick={() => st().setTool("pan")}>
        <Hand size={16} />
      </IconButton>
      <IconButton
        title="Двигать изображение внутри постера"
        active={tool === "image"}
        disabled={!image}
        onClick={() => st().setTool("image")}
      >
        <Move size={16} />
      </IconButton>
      <IconButton
        title={showMarkup ? "Просмотр без разметки (Ctrl+M)" : "Показать разметку (Ctrl+M)"}
        active={!showMarkup}
        onClick={() => st().toggleMarkup()}
        disabled={!image}
      >
        {showMarkup ? <Eye size={16} /> : <EyeOff size={16} />}
      </IconButton>

      <div className="flex-1" />

      <button
        type="button"
        onClick={() => st().setPalette(true)}
        className="mr-2 flex h-8 w-[220px] items-center gap-2 rounded-ctl bg-raised px-2.5 text-[12.5px] text-faint ring-1 ring-line transition-colors hover:bg-hover hover:text-muted"
      >
        <Command size={14} />
        <span className="flex-1 text-left">Команды…</span>
        <Kbd>Ctrl K</Kbd>
      </button>

      <IconButton
        title={theme === "dark" ? "Светлая тема" : "Тёмная тема"}
        onClick={() => st().setTheme(theme === "dark" ? "light" : "dark")}
      >
        {theme === "dark" ? <Sun size={16} /> : <Moon size={16} />}
      </IconButton>

      <Divider />

      <Button size="sm" disabled={!image || !!exporting} onClick={() => void st().exportPng()} title="Каждый лист отдельным PNG">
        <Images size={14} /> PNG
      </Button>
      <Button
        size="sm" variant="primary" className="ml-1.5" disabled={!image || !!exporting}
        onClick={() => void st().exportPdf()} title="Экспорт в PDF (Ctrl+E)"
      >
        <FileText size={14} /> PDF
      </Button>
    </header>
  );
}
