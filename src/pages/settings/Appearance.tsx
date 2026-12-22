import { type ReactNode, useId } from "react";
import { type Appearance as Look, OPTIONS, parseAppearance, RANGES, useAppearance } from "../../lib/appearance";
import { useMedia } from "../../lib/useMedia";
import { Button } from "../../ui/Button";
import { Group, Row } from "../../ui/Group";
import { Icon } from "../../ui/Icon";

type Names<Key extends keyof typeof OPTIONS> = Record<Look[Key], string>;

const THEME: Names<"theme"> = { system: "Follow Windows", light: "Light", dark: "Dark" };
const ACCENT: Names<"accent"> = {
  violet: "Violet",
  indigo: "Indigo",
  blue: "Blue",
  teal: "Teal",
  green: "Green",
  amber: "Amber",
  orange: "Orange",
  red: "Red",
  pink: "Pink",
  graphite: "Graphite",
};
const GLASS: Names<"glass"> = { full: "Full", subtle: "Subtle", solid: "Off" };
const MOTION: Names<"motion"> = { full: "Full", reduced: "Reduced", off: "Off" };
const DENSITY: Names<"density"> = { compact: "Compact", comfortable: "Comfortable", spacious: "Spacious" };
const FONT: Names<"font"> = { inter: "Inter", segoe: "Segoe UI", archivo: "Archivo" };

export function Appearance() {
  const look = useAppearance();
  const { change, reset } = look;
  const isOpaque = useMedia("(prefers-reduced-transparency: reduce)");
  const isStill = useMedia("(prefers-reduced-motion: reduce)");
  const isDefault = Object.entries(parseAppearance(null)).every(([key, value]) => look[key as keyof Look] === value);
  return (
    <Group
      title="Appearance"
      note="How VIRO looks. Changes show at once, and nothing here touches Windows."
      action={<Button kind="quiet" disabled={isDefault} onClick={reset}>Reset</Button>}
    >
      <Row title="Theme">
        <Picks label="Theme" names={THEME} value={look.theme} onPick={(theme) => { change({ theme }); }} className="gap-4">
          {(theme) => <Preview theme={theme} />}
        </Picks>
      </Row>
      <Row title="Accent colour" note={ACCENT[look.accent]}>
        <Picks label="Accent colour" names={ACCENT} value={look.accent} onPick={(accent) => { change({ accent }); }} className="gap-2.5">
          {(accent, isPicked) => (
            <span
              data-accent={accent}
              className="grid size-6 place-items-center rounded-full accent-fill outline-offset-2 outline-active group-has-checked:outline-2"
            >
              {isPicked && <Icon name="check" className="size-4 stroke-2" />}
            </span>
          )}
        </Picks>
      </Row>
      <Row
        title="Transparency"
        note={
          isOpaque
            ? "Transparency effects are off in Windows, so VIRO is solid too."
            : window.__VIRO_GLASS__ === true
              ? "How much of the wallpaper shows through the window, and how clear its menus are."
              : "How clear menus and dialogs are. The window itself is see-through on Windows 11 only."
        }
      >
        <Segments label="Transparency" names={GLASS} value={look.glass} onPick={(glass) => { change({ glass }); }} />
      </Row>
      <Row
        title="Blur"
        note={look.glass === "solid" ? "Needs transparency." : "How soft the page looks behind menus and dialogs."}
      >
        <Slider
          label="Blur"
          range={RANGES.blur}
          value={look.blur}
          text={look.blur === 0 ? "Off" : `${String(look.blur)} px`}
          disabled={look.glass === "solid" || isOpaque}
          onChange={(blur) => { change({ blur }); }}
        />
      </Row>
      <Row
        title="Animations"
        note={
          isStill
            ? "Animation effects are off in Windows, so VIRO stands still too."
            : "Reduced keeps the fades and leaves out everything that moves."
        }
      >
        <Segments label="Animations" names={MOTION} value={look.motion} onPick={(motion) => { change({ motion }); }} />
      </Row>
      <Row title="Density" note="How much room rows and buttons take.">
        <Segments label="Density" names={DENSITY} value={look.density} onPick={(density) => { change({ density }); }} />
      </Row>
      <Row title="Font" note="Exact values always use JetBrains Mono.">
        <Segments label="Font" names={FONT} value={look.font} onPick={(font) => { change({ font }); }} attribute="data-font" />
      </Row>
      <Row title="Text size" note="Everything in VIRO grows with it, on top of the scaling of Windows.">
        <Slider
          label="Text size"
          range={RANGES.text}
          value={look.text}
          text={`${String(look.text)}%`}
          onChange={(text) => { change({ text }); }}
        />
      </Row>
    </Group>
  );
}

interface PicksProps<T extends string> {
  label: string;
  names: Record<T, string>;
  value: T;
  onPick: (value: T) => void;
  className: string;
  children: (value: T, isPicked: boolean) => ReactNode;
}

/** Radio buttons that look like what they stand for. */
function Picks<T extends string>({ label, names, value, onPick, className, children }: PicksProps<T>) {
  const name = useId();
  return (
    <div role="radiogroup" aria-label={label} className={`flex shrink-0 ${className}`}>
      {(Object.keys(names) as T[]).map((id) => (
        <label key={id} title={names[id]} className="group relative rounded-control outline-offset-4 outline-primary has-focus-visible:outline-2">
          <input
            type="radio"
            name={name}
            aria-label={names[id]}
            checked={value === id}
            onChange={() => { onPick(id); }}
            className="sr-only"
          />
          <span aria-hidden>{children(id, value === id)}</span>
        </label>
      ))}
    </div>
  );
}

function Segments<T extends string>({ attribute, ...props }: Omit<PicksProps<T>, "className" | "children"> & { attribute?: string }) {
  return (
    <Picks {...props} className="rounded-control bg-control/15 p-0.5">
      {(id) => (
        <span className="block h-[calc(var(--control)-0.25rem)] rounded-[0.3125rem] border border-transparent px-3 leading-[calc(var(--control)-0.25rem-2px)] text-secondary group-hover:text-primary group-has-checked:border-rule-strong group-has-checked:bg-raised group-has-checked:font-medium group-has-checked:text-primary group-has-checked:shadow-control">
          {/* The names of the fonts share one baseline, because the line around them has the font in use. */}
          <span {...(attribute === undefined ? {} : { [attribute]: id })} className="font-sans leading-none">
            {props.names[id]}
          </span>
        </span>
      )}
    </Picks>
  );
}

function Preview({ theme }: { theme: Look["theme"] }) {
  return (
    <span className="block w-24 text-center text-12 text-secondary group-has-checked:font-medium group-has-checked:text-primary">
      <span className="relative mb-1.5 block h-15 overflow-hidden rounded-control outline-offset-2 outline-active group-has-checked:outline-2">
        <Scene theme={theme === "system" ? "light" : theme} />
        {theme === "system" && <Scene theme="dark" className="[clip-path:polygon(58%_0,100%_0,100%_100%,42%_100%)]" />}
      </span>
      {THEME[theme]}
    </span>
  );
}

function Scene({ theme, className = "" }: { theme: "light" | "dark"; className?: string }) {
  const accent = useAppearance((look) => look.accent);
  return (
    <span
      data-theme={theme}
      data-accent={accent}
      className={`absolute inset-0 flex rounded-control border border-rule-strong bg-[color-mix(in_srgb,var(--c-chrome),var(--c-accent)_22%)] p-1 ${className}`}
    >
      <span className="grid w-6 content-start gap-1 p-0.5">
        <span className="h-1 rounded-full bg-active" />
        <span className="h-1 rounded-full bg-control" />
        <span className="h-1 rounded-full bg-control" />
      </span>
      <span className="grid flex-1 content-start gap-1 rounded-mark bg-canvas p-1.5">
        <span className="h-1 w-6 rounded-full bg-primary" />
        <span className="h-1 rounded-full bg-control" />
        <span className="h-1 w-10 rounded-full bg-control" />
        <span className="mt-0.5 h-2 w-5 justify-self-end rounded-mark accent-fill" />
      </span>
    </span>
  );
}

interface SliderProps {
  label: string;
  range: { min: number; max: number; step: number };
  value: number;
  /** The value in words. */
  text: string;
  disabled?: boolean;
  onChange: (value: number) => void;
}

function Slider({ label, range: { min, max, step }, value, text, disabled, onChange }: SliderProps) {
  return (
    <div className="flex w-64 shrink-0 items-center gap-3">
      <span aria-hidden className="w-12 text-right text-12 text-secondary tabular-nums">{text}</span>
      <input
        type="range"
        aria-label={label}
        aria-valuetext={text}
        min={min}
        max={max}
        step={step}
        value={value}
        disabled={disabled}
        onChange={(event) => { onChange(Number(event.target.value)); }}
        className="min-w-0 flex-1 slider rounded-full"
        style={{ "--fill": `${String(((value - min) / (max - min)) * 100)}%` } as React.CSSProperties}
      />
    </div>
  );
}
