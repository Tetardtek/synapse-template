import { describe, it, expect } from "vitest";
import { DEFAULT_PROFILES, type BrainProfile } from "./profiles";

describe("profiles", () => {
  it("has a demo profile by default", () => {
    expect(DEFAULT_PROFILES.length).toBe(1);
    expect(DEFAULT_PROFILES[0].type).toBe("demo");
    expect(DEFAULT_PROFILES[0].id).toBe("demo");
  });

  it("demo profile has MCP endpoint", () => {
    expect(DEFAULT_PROFILES[0].endpoint).toContain("brain.tetardtek.com");
  });

  it("profile interface has required fields", () => {
    const profile: BrainProfile = {
      id: "test",
      name: "Test Brain",
      type: "local",
      endpoint: "http://localhost:8080/mcp/",
      brainPath: "/home/user/Dev/Brain",
      autoConnect: true,
      color: "#c9a0ff",
    };
    expect(profile.id).toBe("test");
    expect(profile.type).toBe("local");
    expect(profile.brainPath).toBeDefined();
  });
});
