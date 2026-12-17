import { describe, expect, it } from "vitest";
import { withoutRestorePoint } from "./errors";

describe("withoutRestorePoint", () => {
  it("says nothing was changed when the user declines permission", () => {
    expect(withoutRestorePoint({ kind: "elevationDeclined" })).toBe(
      "Administrator access was declined. Nothing was changed.",
    );
  });

  it("says how to continue when Windows cannot make a restore point", () => {
    expect(
      withoutRestorePoint({ kind: "windows", action: "make a restore point", code: 5, message: "Access is denied." }),
    ).toBe(
      'Windows could not make a restore point. Access is denied. (0x00000005) There is no restore point, so VIRO changed nothing. To continue without one, review again and clear "Create a restore point first".',
    );
  });
});
