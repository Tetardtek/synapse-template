import { describe, it, expect } from "vitest";
import { renderMarkdown } from "./markdown";

describe("renderMarkdown", () => {
  it("renders basic markdown to HTML", async () => {
    const result = await renderMarkdown("# Hello");
    expect(result).toContain("<h1>");
    expect(result).toContain("Hello");
  });

  it("renders bold text", async () => {
    const result = await renderMarkdown("**bold**");
    expect(result).toContain("<strong>bold</strong>");
  });

  it("renders code blocks with syntax highlighting", async () => {
    const result = await renderMarkdown("```bash\necho hello\n```");
    expect(result).toContain("<pre><code");
    expect(result).toContain("hljs");
  });

  it("renders inline code", async () => {
    const result = await renderMarkdown("`inline`");
    expect(result).toContain("<code>inline</code>");
  });

  it("renders GFM tables", async () => {
    const md = "| A | B |\n|---|---|\n| 1 | 2 |";
    const result = await renderMarkdown(md);
    expect(result).toContain("<table>");
    expect(result).toContain("<td>");
  });

  it("handles empty input", async () => {
    const result = await renderMarkdown("");
    expect(result).toBe("");
  });

  it("renders line breaks (GFM breaks: true)", async () => {
    const result = await renderMarkdown("line1\nline2");
    expect(result).toContain("<br>");
  });
});
