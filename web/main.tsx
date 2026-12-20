import React, { useState } from "react";
import { createRoot } from "react-dom/client";
import { RadialFillButton as Button } from "@lyco-team/lilyco-ui";
import { DotMatrixLoader } from "@lyco-team/lilyco-ui/openui";
import "@lyco-team/lilyco-ui/styles.css";
import "@lyco-team/lilyco-ui/openui.css";
import "./style.css";
import { parse } from "smol-toml";
import labels from "./labels.toml?raw";
import type { components } from "./api";
type Format = components["schemas"]["Format"];
const dict = parse(labels) as Record<string, Record<string, string>>;
const formats: Format[] = ["docx", "html", "md", "txt"];
function App() {
  const [lang, L] = useState(""),
    [file, F] = useState<File>(),
    [to, T] = useState<Format>("docx"),
    [busy, B] = useState(false),
    [state, S] = useState<"error" | "done" | "">("");
  const t = dict[lang || (navigator.language.startsWith("zh") ? "zh" : "en")];
  function pick(f?: File) {
    if (!f || busy) return;
    F(f);
    S("");
    T(f.name.toLowerCase().endsWith(".docx") ? "md" : "docx");
  }
  async function run() {
    if (!file) return;
    B(true);
    S("");
    try {
      const from = formats.find(
        (v) => v !== "txt" && file.name.toLowerCase().endsWith("." + v),
      );
      if (!from) throw Error();
      const job: components["schemas"]["Job"] = { from, to };
      const r = await fetch("/api/convert?" + new URLSearchParams(job), {
        method: "POST",
        headers: { "Content-Type": "application/octet-stream" },
        body: file,
      });
      if (!r.ok) throw Error();
      const a = document.createElement("a");
      a.href = URL.createObjectURL(await r.blob());
      a.download = file.name.replace(/\.[^.]+$/, "") + "." + to;
      a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 60000);
      S("done");
    } catch {
      S("error");
    } finally {
      B(false);
    }
  }
  return (
    <main>
      <header>
        <b>◍　LILYCO / DOC</b>
        <select
          aria-label="Language"
          value={lang}
          onChange={(e) => L(e.target.value)}
        >
          <option value="">{t.auto}</option>
          <option value="zh">中文</option>
          <option value="en">English</option>
        </select>
      </header>
      <h1>{t.title}</h1>
      <p>{t.subtitle}</p>
      <div className="grid">
        <section>
          <h2>01　{t.source}</h2>
          <label
            onDragOver={(e) => e.preventDefault()}
            onDrop={(e) => {
              e.preventDefault();
              pick(e.dataTransfer.files[0]);
            }}
          >
            <b>{file?.name ?? t.pick}</b>
            <p>MD　/　HTML　/　DOCX</p>
            <input
              type="file"
              disabled={busy}
              accept=".md,.html,.docx"
              onChange={(e) => pick(e.target.files?.[0])}
            />
          </label>
        </section>
        <section aria-live="polite">
          <h2>02　{t.target}</h2>
          <select
            disabled={busy}
            aria-label={t.target}
            value={to}
            onChange={(e) => {
              const v = formats.find((f) => f === e.target.value);
              if (v) T(v);
              S("");
            }}
          >
            {formats.map((f) => (
              <option value={f} key={f}>
                {f.toUpperCase()}
              </option>
            ))}
          </select>
          <footer>
            <Button disabled={busy || !file} onClick={run}>
              {t.run}
            </Button>
            {busy && <DotMatrixLoader />}
          </footer>
          {state && (
            <article>
              <strong>
                {t[state]} {state === "done" && to.toUpperCase()}
              </strong>
            </article>
          )}
        </section>
      </div>
    </main>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
