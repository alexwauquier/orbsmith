import { describe, expect, it } from "vitest";
import { afterSuccess, errorMessage } from "$lib/errors";

describe("errorMessage", () => {
  it("passes backend messages through", () => {
    expect(errorMessage("Hades is already running")).toBe("Hades is already running");
  });

  it("reads JavaScript errors and anything else", () => {
    expect(errorMessage(new Error("boom"))).toBe("boom");
    expect(errorMessage(42)).toBe("42");
  });
});

describe("afterSuccess", () => {
  const failed = { source: "refresh", message: "offline" };

  it("clears the error of the action that succeeded", () => {
    expect(afterSuccess(failed, "refresh")).toBeNull();
  });

  it("keeps the error of another action", () => {
    expect(afterSuccess(failed, "reload-queue")).toBe(failed);
  });

  it("leaves no error as none", () => {
    expect(afterSuccess(null, "refresh")).toBeNull();
  });
});
