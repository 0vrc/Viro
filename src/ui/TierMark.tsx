import type { Tier } from "../lib/generated/Tier";
import { TIER } from "../lib/words";

/** Every tier has a shape of its own, so the colour only helps. */
export function TierMark({ tier }: { tier: Tier }) {
  return (
    <svg viewBox="0 0 12 12" className="size-3 shrink-0 fill-none" role="img" aria-label={TIER[tier].name}>
      <title>{TIER[tier].name}</title>
      {tier === "recommended" && (
        <>
          <circle cx="6" cy="6" r="6" className="fill-good" />
          <path d="m3.4 6.2 1.8 1.8 3.4-3.9" className="stroke-canvas" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
        </>
      )}
      {tier === "optional" && <circle cx="6" cy="6" r="5.1" className="stroke-control" strokeWidth="1.6" />}
      {tier === "advanced" && (
        <>
          <circle cx="6" cy="6" r="5.1" className="stroke-warn" strokeWidth="1.6" />
          <path d="M6 1a5 5 0 0 1 0 10z" className="fill-warn" />
        </>
      )}
      {tier === "experimental" && (
        <circle cx="6" cy="6" r="5.1" className="stroke-warn" strokeWidth="1.6" strokeDasharray="2.4 1.6" />
      )}
    </svg>
  );
}
