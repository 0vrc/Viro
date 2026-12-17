import type { Tier } from "../lib/generated/Tier";
import { TIER } from "../lib/words";

/** Shape carries the meaning, because VIRO has no colours. */
export function TierMark({ tier }: { tier: Tier }) {
  return (
    <svg viewBox="0 0 10 10" className="size-2.5 shrink-0" role="img" aria-label={TIER[tier].name}>
      <title>{TIER[tier].name}</title>
      {tier === "recommended" && <path d="M0 0H10V10H0Z" className="fill-primary" />}
      {tier === "optional" && (
        <path d="M.75.75H9.25V9.25H.75Z" className="fill-none stroke-secondary" strokeWidth="1.5" />
      )}
      {tier === "advanced" && (
        <>
          <path d="M.75.75H9.25V9.25H.75Z" className="fill-none stroke-secondary" strokeWidth="1.5" />
          <path d="M0 10 10 0V10Z" className="fill-secondary" />
        </>
      )}
      {tier === "experimental" && (
        <path
          d="M.75.75H9.25V9.25H.75Z"
          className="fill-none stroke-secondary"
          strokeWidth="1.5"
          strokeDasharray="2 1.4"
        />
      )}
    </svg>
  );
}
