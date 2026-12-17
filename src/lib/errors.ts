import type { ViroError } from "./generated/ViroError";

function isViroError(error: unknown): error is ViroError {
  if (typeof error !== "object" || error === null || !("kind" in error)) {
    return false;
  }
  switch (error.kind) {
    case "elevationDeclined":
      return true;
    case "workerUnavailable":
      return "reason" in error && typeof error.reason === "string";
    case "windows":
      return (
        "action" in error &&
        typeof error.action === "string" &&
        "code" in error &&
        typeof error.code === "number" &&
        "message" in error &&
        typeof error.message === "string"
      );
    default:
      return false;
  }
}

/** Turns anything a command can reject with into what happened and what to do. */
export function describeError(error: unknown): string {
  if (!isViroError(error)) {
    return `Something unexpected failed: ${String(error)}`;
  }
  switch (error.kind) {
    case "elevationDeclined":
      return "Administrator access was declined. Nothing was changed.";
    case "workerUnavailable":
      return `The administrator process is not available: ${error.reason}. Try again.`;
    case "windows": {
      const code = (error.code >>> 0).toString(16).padStart(8, "0");
      return `Windows could not ${error.action}. ${error.message} (0x${code})`;
    }
    default: {
      const unhandled: never = error;
      return unhandled;
    }
  }
}
