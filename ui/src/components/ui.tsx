import { ChevronDown } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { fmt } from "../lib/units";

export function cx(...parts: (string | false | null | undefined)[]): string {
  return parts.filter(Boolean).join(" ");
}

// --- Кнопки ---------------------------------------------------------------------------------

interface ButtonProps {
  children?: ReactNode;
  onClick?: () => void;
  variant?: "primary" | "secondary" | "ghost";
  size?: "sm" | "md";
  disabled?: boolean;
  title?: string;
  className?: string;
  active?: boolean;
}

export function Button({ children, onClick, variant = "secondary", size = "md", disabled, title, className, active }: ButtonProps) {
  const base =
    "inline-flex items-center justify-center gap-2 rounded-ctl font-medium transition-colors duration-100 disabled:opacity-40 disabled:pointer-events-none";
  const sizes = size === "sm" ? "h-7 px-2.5 text-[12px]" : "h-8 px-3 text-[13px]";
  const variants = {
    primary: "bg-accent text-white hover:brightness-110",
    secondary: "bg-raised text-fg ring-1 ring-line hover:bg-hover",
    ghost: "text-muted hover:text-fg hover:bg-hover",
  }[variant];
  return (
    <button
      type="button"
      title={title}
      disabled={disabled}
      onClick={onClick}
      className={cx(base, sizes, variants, active && "bg-hover text-fg", className)}
    >
      {children}
    </button>
  );
}

export function IconButton({
  children, onClick, title, disabled, active, className,
}: {
  children: ReactNode;
  onClick?: () => void;
  title: string;
  disabled?: boolean;
  active?: boolean;
  className?: string;
}) {
  return (
    <button
      type="button"
      title={title}
      aria-label={title}
      disabled={disabled}
      onClick={onClick}
      className={cx(
        "inline-flex h-8 w-8 items-center justify-center rounded-ctl text-muted transition-colors duration-100",
        "hover:bg-hover hover:text-fg disabled:opacity-35 disabled:pointer-events-none",
        active && "bg-accent-soft text-accent hover:text-accent",
        className,
      )}
    >
      {children}
    </button>
  );
}

export function Kbd({ children }: { children: ReactNode }) {
  return (
    <kbd className="rounded-[5px] bg-raised px-1.5 py-px font-mono text-[10.5px] text-faint ring-1 ring-line">
      {children}
    </kbd>
  );
}

// --- Секции и поля --------------------------------------------------------------------------

export function Section({
  title, children, defaultOpen = true, right,
}: {
  title: string;
  children: ReactNode;
  defaultOpen?: boolean;
  right?: ReactNode;
}) {
  const [open, setOpen] = useState(defaultOpen);
  return (
    <section className="border-b border-line">
      <div className="flex h-10 items-center justify-between px-4">
        <button
          type="button"
          onClick={() => setOpen(!open)}
          className="flex flex-1 items-center gap-1.5 text-left text-[12px] font-semibold tracking-wide text-muted hover:text-fg"
        >
          <ChevronDown size={14} className={cx("transition-transform duration-150", !open && "-rotate-90")} />
          {title}
        </button>
        {right}
      </div>
      {open && <div className="space-y-2.5 px-4 pb-4">{children}</div>}
    </section>
  );
}

export function Field({ label, children, hint }: { label: string; children: ReactNode; hint?: string }) {
  return (
    <div className="flex items-center justify-between gap-3" title={hint}>
      <span className="shrink-0 text-[12px] text-muted">{label}</span>
      <div className="flex min-w-0 flex-1 justify-end">{children}</div>
    </div>
  );
}

const controlBase =
  "h-8 w-full rounded-ctl bg-raised px-2.5 text-[13px] text-fg ring-1 ring-line placeholder:text-faint " +
  "transition-shadow focus:outline-none focus:ring-2 focus:ring-accent disabled:opacity-40";

export function NumberInput({
  value, onCommit, min, max, step = 1, decimals = 2, suffix, disabled, width = "w-[112px]",
}: {
  value: number;
  /** Вызывается сразу при вводе допустимого числа — предпросмотр обновляется в реальном времени. */
  onCommit: (v: number) => void;
  min?: number;
  max?: number;
  step?: number;
  decimals?: number;
  suffix?: string;
  disabled?: boolean;
  width?: string;
}) {
  const [text, setText] = useState(fmt(value, decimals));
  const [focused, setFocused] = useState(false);
  const [bad, setBad] = useState(false);

  useEffect(() => {
    if (!focused) {
      setText(fmt(value, decimals));
      setBad(false);
    }
  }, [value, decimals, focused]);

  const parse = (t: string): number | null => {
    const n = parseFloat(t.replace(",", "."));
    if (!Number.isFinite(n)) return null;
    if (min !== undefined && n < min) return null;
    if (max !== undefined && n > max) return null;
    return n;
  };

  const change = (t: string) => {
    setText(t);
    const n = parse(t);
    setBad(n === null && t.trim() !== "");
    if (n !== null && Math.abs(n - value) > 1e-9) onCommit(n);
  };

  const nudge = (dir: 1 | -1, big: boolean) => {
    const cur = parse(text) ?? value;
    let n = cur + dir * step * (big ? 10 : 1);
    if (min !== undefined) n = Math.max(min, n);
    if (max !== undefined) n = Math.min(max, n);
    setText(fmt(n, decimals));
    setBad(false);
    onCommit(n);
  };

  return (
    <div className={cx("relative", width)}>
      <input
        type="text"
        inputMode="decimal"
        disabled={disabled}
        value={text}
        aria-invalid={bad}
        onFocus={(e) => {
          setFocused(true);
          e.currentTarget.select();
        }}
        onBlur={() => setFocused(false)}
        onChange={(e) => change(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "ArrowUp" || e.key === "ArrowDown") {
            e.preventDefault();
            nudge(e.key === "ArrowUp" ? 1 : -1, e.shiftKey);
          } else if (e.key === "Enter") {
            e.currentTarget.blur();
          } else if (e.key === "Escape") {
            setText(fmt(value, decimals));
            e.currentTarget.blur();
          }
        }}
        className={cx(controlBase, "font-mono tabular-nums", suffix && "pr-8", bad && "ring-2 ring-danger focus:ring-danger")}
      />
      {suffix && (
        <span className="pointer-events-none absolute right-2.5 top-1/2 -translate-y-1/2 text-[11px] text-faint">
          {suffix}
        </span>
      )}
    </div>
  );
}

export function Select<T extends string>({
  value, onChange, options, width = "w-full",
}: {
  value: T;
  onChange: (v: T) => void;
  options: { value: T; label: string }[];
  width?: string;
}) {
  return (
    <div className={cx("relative", width)}>
      <select
        value={value}
        onChange={(e) => onChange(e.target.value as T)}
        className={cx(controlBase, "appearance-none pr-8")}
      >
        {options.map((o) => (
          <option key={o.value} value={o.value} className="bg-panel text-fg">
            {o.label}
          </option>
        ))}
      </select>
      <ChevronDown size={14} className="pointer-events-none absolute right-2.5 top-1/2 -translate-y-1/2 text-faint" />
    </div>
  );
}

export function Segmented<T extends string | number>({
  value, onChange, options, className,
}: {
  value: T;
  onChange: (v: T) => void;
  options: { value: T; label: ReactNode; title?: string }[];
  className?: string;
}) {
  return (
    <div className={cx("flex w-full gap-0.5 rounded-ctl bg-raised p-0.5 ring-1 ring-line", className)}>
      {options.map((o) => (
        <button
          key={String(o.value)}
          type="button"
          title={o.title}
          onClick={() => onChange(o.value)}
          className={cx(
            "flex h-7 flex-1 items-center justify-center gap-1.5 rounded-[6px] px-2 text-[12px] font-medium transition-colors",
            o.value === value ? "bg-hover text-fg shadow-sm ring-1 ring-line" : "text-muted hover:text-fg",
          )}
        >
          {o.label}
        </button>
      ))}
    </div>
  );
}

export function Switch({ checked, onChange, label }: { checked: boolean; onChange: (v: boolean) => void; label?: string }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
      className={cx(
        "relative h-5 w-9 shrink-0 rounded-full transition-colors duration-150",
        checked ? "bg-accent" : "bg-hover ring-1 ring-line",
      )}
    >
      <span
        className={cx(
          "absolute top-0.5 h-4 w-4 rounded-full bg-white shadow transition-all duration-150",
          checked ? "left-[18px]" : "left-0.5",
        )}
      />
    </button>
  );
}

/** Заголовок подгруппы с переключателем (линии разреза, метки, нумерация…). */
export function ToggleRow({
  label, checked, onChange, children,
}: {
  label: string;
  checked: boolean;
  onChange: (v: boolean) => void;
  children?: ReactNode;
}) {
  return (
    <div className="rounded-card bg-raised/60 p-2.5 ring-1 ring-line">
      <div className="flex items-center justify-between">
        <span className="text-[12.5px] font-medium">{label}</span>
        <Switch checked={checked} onChange={onChange} label={label} />
      </div>
      {checked && children && <div className="mt-2.5 space-y-2.5">{children}</div>}
    </div>
  );
}

const HEX = /^#([0-9a-fA-F]{6})$/;

export function ColorInput({ value, onChange, disabled }: { value: string; onChange: (v: string) => void; disabled?: boolean }) {
  const [text, setText] = useState(value);
  useEffect(() => setText(value), [value]);
  const valid = HEX.test(text);
  return (
    <div className={cx("flex w-[132px] items-center gap-2", disabled && "pointer-events-none opacity-40")}>
      <label className="relative h-8 w-8 shrink-0 cursor-pointer overflow-hidden rounded-ctl ring-1 ring-line">
        <span className="absolute inset-0" style={{ background: HEX.test(value) ? value : "#000" }} />
        <input
          type="color"
          value={HEX.test(value) ? value : "#000000"}
          onChange={(e) => onChange(e.target.value.toUpperCase())}
          className="absolute inset-0 h-full w-full cursor-pointer opacity-0"
        />
      </label>
      <input
        value={text}
        spellCheck={false}
        onChange={(e) => {
          let t = e.target.value.trim();
          if (t && !t.startsWith("#")) t = "#" + t;
          setText(t);
          if (HEX.test(t)) onChange(t.toUpperCase());
        }}
        onBlur={() => setText(value)}
        className={cx(controlBase, "px-2 font-mono text-[12px] uppercase", !valid && "ring-2 ring-danger")}
      />
    </div>
  );
}

export function Slider({
  value, onChange, min, max, step = 1, format,
}: {
  value: number;
  onChange: (v: number) => void;
  min: number;
  max: number;
  step?: number;
  format?: (v: number) => string;
}) {
  return (
    <div className="flex w-full items-center gap-2.5">
      <input
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        onChange={(e) => onChange(parseFloat(e.target.value))}
        className="h-1 flex-1 cursor-pointer"
      />
      <span className="w-11 text-right font-mono text-[11.5px] tabular-nums text-muted">
        {format ? format(value) : value}
      </span>
    </div>
  );
}

export function Chip({ children, onClick, active }: { children: ReactNode; onClick?: () => void; active?: boolean }) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={cx(
        "h-6 rounded-full px-2.5 text-[11.5px] font-medium ring-1 transition-colors",
        active ? "bg-accent-soft text-accent ring-accent/40" : "bg-raised text-muted ring-line hover:bg-hover hover:text-fg",
      )}
    >
      {children}
    </button>
  );
}
