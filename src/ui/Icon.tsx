import type { ReactNode } from "react";

/** Drawn on a 16 px grid with one line width, so they read as one set. */
const SHAPES = {
  overview: <path d="M2.5 12.5a6 6 0 1 1 11 0M8 9.5l3-4" />,
  tweaks: <path d="M2 4.5h6M11 4.5h3M2 11.5h3M8 11.5h6M9.5 3v3M6.5 10v3" />,
  windows: <path d="M2.5 2.5h4.75v4.75H2.5zM8.75 2.5h4.75v4.75H8.75zM2.5 8.75h4.75v4.75H2.5zM8.75 8.75h4.75v4.75H8.75z" />,
  registry: <path d="M2.5 2.5h4v4h-4zM4.5 6.5v5.5h5M4.5 8.5h5M9.5 7h4v3h-4zM9.5 11h4v2.5h-4z" />,
  policy: <path d="M3.5 1.5h6l3 3v10h-9zM9.5 1.5v3h3M5.75 9.5l1.75 1.75 3-3.5" />,
  services: <path d="M2.5 2.5h11v4.25h-11zM2.5 9.25h11v4.25h-11zM5 4.6h.01M5 11.4h.01M8 4.6h3M8 11.4h3" />,
  profiles: <path d="M8 1.75 14 5 8 8.25 2 5zM2 8l6 3.25L14 8M2 11l6 3.25L14 11" />,
  games: <path d="M5 4.5h6a3.5 3.5 0 0 1 3.5 3.5v1.5a2 2 0 0 1-3.6 1.2L10.4 10H5.6l-.5.7a2 2 0 0 1-3.6-1.2V8A3.5 3.5 0 0 1 5 4.5zM5.25 6.5v2M4.25 7.5h2M10.5 7.5h.01" />,
  measure: <path d="M1.5 8.5H4l1.75-5.5 3 10.5 2-5h3.75" />,
  startup: <path d="M8 1.75v5.5M4.75 3.75a5.25 5.25 0 1 0 6.5 0" />,
  apps: <path d="M8 1.75 13.5 5v6L8 14.25 2.5 11V5zM2.5 5 8 8.25 13.5 5M8 8.25v6" />,
  cleanup: <path d="M2.5 4h11M6 4V2.25h4V4M3.75 4l.75 9.75h7L12.25 4M6.75 6.75v4.5M9.25 6.75v4.5" />,
  system: <path d="M4 4h8v8H4zM6.5 6.5h3v3h-3zM6 4V1.75M10 4V1.75M6 14.25V12M10 14.25V12M4 6H1.75M4 10H1.75M14.25 6H12M14.25 10H12" />,
  history: <path d="M2.25 8A5.75 5.75 0 1 0 4 3.9L2.25 5.5M2.25 2.5v3h3M8 5v3.25l2.25 1.5" />,
  settings: <path d="M8 1.75 13.4 4.9v6.2L8 14.25 2.6 11.1V4.9zM8 6a2 2 0 1 1 0 4 2 2 0 0 1 0-4z" />,
  open: <path d="M6.5 3.5h-4v10h10v-4M9 2.5h4.5V7M13.5 2.5 7.5 8.5" />,
  close: <path d="m3 3 10 10M13 3 3 13" />,
} satisfies Record<string, ReactNode>;

export type IconName = keyof typeof SHAPES;

export function Icon({ name, className = "size-4" }: { name: IconName; className?: string }) {
  return (
    <svg
      viewBox="0 0 16 16"
      aria-hidden
      strokeWidth="1.2"
      className={`shrink-0 fill-none stroke-current ${className}`}
    >
      {SHAPES[name]}
    </svg>
  );
}
