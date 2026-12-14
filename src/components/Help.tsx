// Help: About GitPilot and the changelog of this build. Opened from the "?" button (repository
// toolbar and home screen), with F1, and on macOS from the menu bar.
import { CircleHelp, Info, ScrollText } from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import * as A from "../actions";
import { api, errorText } from "../api";
import { lang, useT } from "../i18n";
import { useStore, type ModalKind } from "../store";
import { Logo } from "./icons";
import { Modal } from "./Overlays";

const show = (modal: ModalKind) => useStore.getState().set({ modal });
const close = () => show(null);

/** Open a link of the help dialogs in the browser: the webview never navigates. */
function follow(e: React.MouseEvent) {
  const a = (e.target as HTMLElement).closest("a");
  if (!a) return;
  e.preventDefault();
  const href = a.getAttribute("href") ?? "";
  if (/^https?:/i.test(href)) A.openExternal(href);
}

export function HelpButton() {
  const t = useT();
  return (
    <button
      className="icon-btn"
      title={t("help.button")}
      aria-haspopup="menu"
      onClick={(e) =>
        A.showMenu(e, [
          { label: t("help.about"), icon: <Info size={14} />, hint: "F1", action: () => show("about") },
          { label: t("help.changelog"), icon: <ScrollText size={14} />, action: () => show("changelog") },
        ])
      }
    >
      <CircleHelp size={17} />
    </button>
  );
}

export function AboutDialog() {
  const t = useT();
  const info = useStore((s) => s.info);
  const authors = info?.authors ?? [];
  const repo = info?.repository ?? "";
  return (
    <Modal
      title={t("help.about")}
      onClose={close}
      width={480}
      footer={
        <>
          <button className="btn" onClick={() => show("changelog")}>
            <ScrollText size={14} /> {t("help.changelog")}
          </button>
          <button className="btn btn-primary" onClick={close}>
            {t("common.close")}
          </button>
        </>
      }
    >
      <div className="about" onClick={follow}>
        <div className="about-hero">
          <Logo size={56} />
          <div>
            <h3>GitPilot</h3>
            <p className="muted">{t("help.about.tagline")}</p>
          </div>
        </div>
        <dl className="about-facts">
          <dt>{t("help.about.version")}</dt>
          <dd className="mono selectable">{info?.version}</dd>
          <dt>{t("help.about.git")}</dt>
          <dd className="mono selectable">{info?.gitVersion.replace(/^git version /, "")}</dd>
          <dt>{t("help.about.author", { count: authors.length })}</dt>
          <dd>{authors.join(", ")}</dd>
          <dt>{t("help.about.license")}</dt>
          <dd>{repo ? <a href={`${repo}/blob/main/LICENSE`}>{info?.license}</a> : info?.license}</dd>
          <dt>{t("help.about.repository")}</dt>
          <dd>{repo && <a href={repo}>{repo.replace(/^https?:\/\//, "")}</a>}</dd>
        </dl>
      </div>
    </Modal>
  );
}

const escapeRe = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const escapeHtml = (s: string) => s.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);

export function ChangelogDialog() {
  const t = useT();
  const version = useStore((s) => s.info?.version);
  const [html, setHtml] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const body = useRef<HTMLDivElement>(null);

  useEffect(() => {
    api.changelog().then(setHtml, (e) => setErr(errorText(e)));
  }, []);

  // Sections start with "## [0.4.0] - 2026-11-17": mark the installed version.
  const marked = useMemo(() => {
    if (!html || !version) return html;
    const head = new RegExp(`<h2>(\\[${escapeRe(version)}\\][^<]*)</h2>`);
    return html.replace(head, (_, text: string) => `<h2 class="current">${text} <span class="badge badge-accent">${escapeHtml(t("help.changelog.current"))}</span></h2>`);
  }, [html, version, t, lang()]);

  // Open on the installed version when newer sections come before it.
  useEffect(() => {
    const h = body.current?.querySelector("h2.current");
    if (h && h !== body.current?.querySelector("h2")) h.scrollIntoView({ block: "start" });
  }, [marked]);

  return (
    <Modal
      title={t("help.changelog")}
      onClose={close}
      width={780}
      footer={
        <button className="btn btn-primary" onClick={close}>
          {t("common.close")}
        </button>
      }
    >
      {lang() !== "it" && <p className="muted small changelog-note">{t("help.changelog.onlyItalian")}</p>}
      {err ? (
        <p className="error-text">{err}</p>
      ) : marked === null ? (
        <p className="muted">{t("help.changelog.loading")}</p>
      ) : (
        <div ref={body} className="md selectable changelog" onClick={follow} dangerouslySetInnerHTML={{ __html: marked }} />
      )}
    </Modal>
  );
}
