import type { components } from "./api";
import { marked } from "marked";
import clean from "dompurify";
import Turndown from "turndown";
import { parse } from "smol-toml";
import raw from "../settings.toml?raw";
export async function convert(
  file: File,
  { from, to }: components["schemas"]["Job"],
) {
  if (!file.size || file.size > Number(parse(raw).max_bytes))
    throw Error("E_SIZE");
  const html =
    from === "docx"
      ? (
          await (
            await import("mammoth")
          ).convertToHtml({ arrayBuffer: await file.arrayBuffer() })
        ).value
      : from === "md"
        ? await marked.parse(await file.text())
        : await file.text();
  const safe = clean.sanitize(html, {
    ALLOWED_TAGS: [
      "p",
      "br",
      "em",
      "strong",
      "b",
      "i",
      "u",
      "ul",
      "ol",
      "li",
      "h1",
      "h2",
      "h3",
      "h4",
      "h5",
      "h6",
      "table",
      "thead",
      "tbody",
      "tr",
      "th",
      "td",
      "code",
      "pre",
      "blockquote",
      "a",
      "hr",
      "div",
      "span",
    ],
    ALLOWED_ATTR: ["href"],
  });
  if (to === "html")
    return new Blob(['<!doctype html><meta charset="utf-8">', safe], {
      type: "text/html",
    });
  if (to === "md")
    return new Blob([new Turndown({ headingStyle: "atx" }).turndown(safe)]);
  const doc = new DOMParser().parseFromString(safe, "text/html");
  doc
    .querySelectorAll("br,li,p,h1,h2,h3,h4,h5,h6,tr,div,pre")
    .forEach((n) => n.after("\n"));
  const text = doc.body.textContent?.trim();
  if (!text) throw Error("E_TEXT");
  if (to === "txt") return new Blob([text]);
  const { Packer, Document, Paragraph } = await import("docx");
  return Packer.toBlob(
    new Document({
      sections: [
        { children: text.split("\n").map((line) => new Paragraph(line)) },
      ],
    }),
  );
}
