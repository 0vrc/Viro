import type { ViroError } from "./generated/ViroError";

type Describe = {
  [Kind in ViroError["kind"]]: (error: Extract<ViroError, { kind: Kind }>) => string;
};

/** What happened and what to do next, for every error the backend can send. */
const DESCRIBE: Describe = {
  elevationDeclined: () => "Administrator access was declined. Nothing was changed.",
  workerUnavailable: ({ reason }) =>
    `The administrator process is not available: ${reason}. Try again.`,
  windows: ({ action, code, message }) =>
    `Windows could not ${action}. ${message} (0x${(code >>> 0).toString(16).padStart(8, "0")})`,
  unknown: ({ id }) => `This version of VIRO does not know "${id}".`,
  unsupported: ({ reason }) => `${reason}.`,
  changedSinceReview: () =>
    "Something else changed this setting after you reviewed it. Nothing was changed. Review it again.",
  verifyFailed: ({ location }) => `Windows did not keep the new value of ${location}.`,
  history: ({ reason }) =>
    `The history file could not be used: ${reason}. VIRO changes nothing without it.`,
};

function isViroError(error: unknown): error is ViroError {
  return (
    typeof error === "object" &&
    error !== null &&
    "kind" in error &&
    typeof error.kind === "string" &&
    Object.hasOwn(DESCRIBE, error.kind)
  );
}

export function describeError(error: unknown): string {
  if (!isViroError(error)) {
    return `Something unexpected failed: ${String(error)}`;
  }
  // The table is keyed by kind, so each function receives its own error.
  return (DESCRIBE[error.kind] as (error: ViroError) => string)(error);
}

/** The user asked for a restore point first, so without one nothing is applied. */
export function withoutRestorePoint(error: unknown): string {
  if (isViroError(error) && error.kind === "elevationDeclined") {
    return describeError(error);
  }
  return `${describeError(error)} There is no restore point, so VIRO changed nothing. To continue without one, review again and clear "Create a restore point first".`;
}
