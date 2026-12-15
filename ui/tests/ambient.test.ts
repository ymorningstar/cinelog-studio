import { describe, expect, it } from "vitest";
import { CHANNEL_LABELS } from "../src/ambient";
describe("ambient channels", () => {
  it("exposes the five procedural channels", () => { expect(Object.keys(CHANNEL_LABELS)).toEqual(["projector","rain","vinyl","cafe","noise"]); });
});
