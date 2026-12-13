// studio-ui's components for React. Each mirrors the Rust component of the same name in
// crates/ui/src/components and reads only the tokens in generated/tokens.css.
import { forwardRef } from "react";
import type { ButtonHTMLAttributes, CSSProperties, InputHTMLAttributes, ReactNode } from "react";
import { ICONS, type IconName } from "../generated/icons";

const on = (b: boolean | undefined) => (b ? "" : undefined);

/** Carbon scaled so its simplest shapes (plus, cross, chevron) read the same size as the rest. */
const BALANCE: Partial<Record<IconName, number>> = { add: 1.25, subtract: 1.25, close: 1.25, "chevron-down": 1.2 };

/** An icon from the named set (icons.rs), 16 by default, in the current ink. */
export function Icon({ name, size = 16, style }: { name: IconName; size?: number; style?: CSSProperties }) {
  const b = BALANCE[name];
  return (
    <span
      className="st-icon"
      aria-hidden
      data-balance={b ? "" : undefined}
      style={{ width: size, height: size, ...(b ? { ["--balance" as string]: b } : {}), ...style }}
      dangerouslySetInnerHTML={{ __html: `<svg viewBox="0 0 32 32" fill="currentColor">${ICONS[name]}</svg>` }}
    />
  );
}

export type ButtonKind = "primary" | "secondary" | "ghost";

/** button.rs: Primary is the one main action in view; Secondary a normal one; Ghost sits in a toolbar or list. */
export const Button = forwardRef<
  HTMLButtonElement,
  ButtonHTMLAttributes<HTMLButtonElement> & { kind?: ButtonKind; icon?: IconName; iconOnly?: boolean; hint?: string; small?: boolean; muted?: boolean }
>(function Button({ kind = "secondary", icon, iconOnly, hint, small, muted, children, className, ...rest }, ref) {
  return (
    <button
      ref={ref}
      type="button"
      className={`st-button st-button--${kind} ${className ?? ""}`}
      data-icon={on(!!icon)}
      data-icon-only={on(iconOnly)}
      data-small={on(small)}
      data-muted={on(muted)}
      aria-label={iconOnly && typeof children === "string" ? children : rest["aria-label"]}
      {...rest}
    >
      {icon && <Icon name={icon} size={small ? 14 : 16} />}
      {!iconOnly && children}
      {!iconOnly && hint && <span className="st-hint">{hint}</span>}
    </button>
  );
});

/** segmented.rs: a few options side by side, one chosen. Ink stands on its own; Line sits among others.
 *  The option type comes from `value`, so a state of a string union keeps its type. */
export function Segmented<T extends string>({
  options, value, onChange, look = "ink", fill, label,
}: { options: readonly NoInfer<T>[] | readonly { value: NoInfer<T>; label: ReactNode }[]; value: T; onChange: (v: T) => void; look?: "ink" | "line"; fill?: boolean; label?: string }) {
  const opts = options.map((o) => (typeof o === "string" ? { value: o as T, label: o as ReactNode } : o));
  return (
    <div role="radiogroup" aria-label={label} className={`st-segmented st-segmented--${look}`} data-fill={on(fill)}>
      {opts.map((o) => (
        <button key={o.value} type="button" role="radio" aria-checked={o.value === value} className="st-segment" onClick={() => onChange(o.value)}>
          {o.label}
        </button>
      ))}
    </div>
  );
}

/** chip.rs: a value you press to change, quiet until the pointer is on it. `pressed` marks one that is on. */
export function Chip({ icon, muted, pressed, children, ...rest }: ButtonHTMLAttributes<HTMLButtonElement> & { icon?: IconName; muted?: boolean; pressed?: boolean }) {
  return (
    <button type="button" className="st-chip" data-muted={on(muted)} aria-pressed={pressed} {...rest}>
      {icon && <Icon name={icon} />}
      {children}
    </button>
  );
}

/** card.rs: a surface one step above the page, with a hairline edge. */
export function Card({ children, className, style }: { children: ReactNode; className?: string; style?: CSSProperties }) {
  return <div className={`st-card ${className ?? ""}`} style={style}>{children}</div>;
}

/** choice_row.rs: one option in a list the person picks from, with the key that picks it. */
export function ChoiceRow({
  label, detail, tag, hint, picked, lit, disabled, onClick, children,
}: { label: ReactNode; detail?: ReactNode; tag?: string; hint?: string; picked?: boolean; lit?: boolean; disabled?: boolean; onClick?: () => void; children?: ReactNode }) {
  return (
    <button type="button" className="st-choice" aria-checked={!!picked} data-lit={on(lit)} disabled={disabled} onClick={onClick}>
      <span className="st-choice__mark"><i /></span>
      <span className="st-choice__lines">
        <span className="st-choice__first">{label}{tag && <span className="st-tag">{tag}</span>}</span>
        {detail && <span className="st-choice__detail">{detail}</span>}
        {children}
      </span>
      {hint && <span className="st-choice__hint">{hint}</span>}
    </button>
  );
}

/** A tag on a wash of the accent's brighter step ("Suggested"), as a choice row carries it. */
export function Tag({ children }: { children: ReactNode }) {
  return <span className="st-tag">{children}</span>;
}

/** input.rs: one line, the height of a button. Sunk by default; Flat where it should stay quiet. */
export const Input = forwardRef<HTMLInputElement, InputHTMLAttributes<HTMLInputElement> & { look?: "sunk" | "flat"; wrapStyle?: CSSProperties }>(
  function Input({ look = "sunk", wrapStyle, className, ...rest }, ref) {
    return (
      <label className={`st-input st-input--${look} ${className ?? ""}`} style={wrapStyle}>
        <input ref={ref} {...rest} />
      </label>
    );
  },
);

/** switch.rs: on or off, applied at once. */
export function Switch({ checked, onChange, label }: { checked: boolean; onChange: (v: boolean) => void; label: string }) {
  return <button type="button" role="switch" aria-checked={checked} aria-label={label} className="st-switch" onClick={() => onChange(!checked)} />;
}

/** list_row.rs: a glyph, a name, one quiet fact, words at the end, a dot while unseen. */
export function ListRow({
  name, lead, fact, endWords, end, quiet, unseen, current, onClick,
}: { name: ReactNode; lead?: ReactNode; fact?: ReactNode; endWords?: ReactNode; end?: ReactNode; quiet?: boolean; unseen?: boolean; current?: boolean; onClick?: () => void }) {
  return (
    <button type="button" className="st-list-row" data-quiet={on(quiet)} data-unseen={on(unseen)} aria-current={current || undefined} onClick={onClick}>
      {lead && <span className="st-list-row__lead">{lead}</span>}
      <span className="st-list-row__name">{name}</span>
      <span className="st-list-row__fact">{fact}</span>
      {endWords && <span className="st-list-row__end">{endWords}</span>}
      {end}
      <span className="st-list-row__dot" />
    </button>
  );
}

/** list_row.rs `list_heading`: a list's name (in the accent when it wants the person) and how many. */
export function ListHeading({ children, count, hot }: { children: ReactNode; count?: number; hot?: boolean }) {
  return <div className="st-list-heading" data-hot={on(hot)}>{children}{count != null && <span>{count}</span>}</div>;
}

/** pick.rs: a choice made inside a sentence, as small as the words around it. */
export function Pick({ value, open, label, onClick }: { value: ReactNode; open?: boolean; label: string; onClick?: () => void }) {
  return (
    <button type="button" className="st-pick" aria-label={label} aria-expanded={!!open} onClick={onClick}>
      {value}<Icon name="chevron-down" size={12} />
    </button>
  );
}

/** meter.rs `clock`: `spent` (0..1) as the arc; `through` as a tick across the ring. `hot` inks a budget ahead of pace. */
export function Clock({ spent, through, hot, size = 18 }: { spent: number; through?: number; hot?: string; size?: number }) {
  const r = 7, m = 9;
  const at = (f: number) => [m + r * Math.sin(2 * Math.PI * f), m - r * Math.cos(2 * Math.PI * f)];
  const s = Math.max(0, Math.min(1, spent));
  const [x1, y1] = at(Math.min(s, 0.999));
  let tick: ReactNode = null;
  if (through != null) {
    const [x, y] = at(Math.max(0, Math.min(1, through)));
    const along = (k: number) => [m + (x - m) * k, m + (y - m) * k];
    const [a, b] = [along(0.55), along(1.25)];
    tick = <path d={`M${a[0]} ${a[1]} L${b[0]} ${b[1]}`} stroke="var(--text)" strokeWidth={1.25} strokeLinecap="round" />;
  }
  return (
    <svg width={size} height={size} viewBox="0 0 18 18" fill="none" style={{ flex: "none" }}>
      <circle cx={m} cy={m} r={r} stroke="var(--border)" strokeWidth={2} />
      {s > 0 && <path d={`M${m} ${m - r} A${r} ${r} 0 ${s > 0.5 ? 1 : 0} 1 ${x1} ${y1}`} stroke={hot ?? "var(--text-muted)"} strokeWidth={2} strokeLinecap="round" />}
      {tick}
    </svg>
  );
}

/** meter.rs `trace`: samples 0..1 as a line. */
export function Trace({ samples }: { samples: number[] }) {
  const h = 18, w = 44;
  const pts = samples.length < 2 ? [0, 0] : samples;
  const step = w / (pts.length - 1);
  const d = pts.map((v, i) => `${i ? "L" : "M"}${i * step} ${h - 2 - Math.max(0, Math.min(1, v)) * (h - 4)}`).join(" ");
  return <svg width={w} height={h} viewBox={`0 0 ${w} ${h}`} fill="none"><path d={d} stroke="var(--text-muted)" strokeWidth={1.25} strokeLinecap="round" /></svg>;
}

/** meter.rs `reading`: a meter with its figure and its name after it, "42% Context". */
export function Reading({ meter, value, name, hot }: { meter: ReactNode; value: ReactNode; name: ReactNode; hot?: string }) {
  return (
    <span className="st-reading">
      {meter}
      <span className="st-reading__value" style={hot ? { color: hot } : undefined}>{value}</span>
      <span className="st-reading__name">{name}</span>
    </span>
  );
}
