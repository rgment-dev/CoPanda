import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useEffect, useRef, useState } from "react";
import {
  CHANGELOG,
  CHANGELOG_ES,
  type Kept,
  licences,
  notices,
  RELEASES,
  RELEASES_ES,
  type Route,
  releases,
} from "../core";
import { t } from "../locales";
import { composed } from "../markdown";
import panda from "../panda.svg";
import tabear from "../tabear.svg";
import tisty from "../tisty.svg";
import { Band } from "./Bits";
import Report from "./Report";
import Updates from "./Updates";

const STARS = "https://github.com/rgment-dev/CoPanda";
const SPONSOR = "https://github.com/sponsors/rgment-dev";
const COFFEE = "https://buymeacoffee.com/rgdevment";
const ALTERNATIVE = "https://alternativeto.net/software/copypaste/about/";
const RATING = "ms-windows-store://review/?ProductId=9NBJRZF3K856";
const PRIVACY = "https://github.com/rgment-dev/CoPanda/blob/main/PRIVACY.md";

const SHELF = "ms-windows-store://downloadsandupdates";

const TOOLS = [
  {
    name: "Tisty",
    icon: tisty,
    says: "toolTisty",
    at: "https://www.tisty.app/",
  },
  {
    name: "TaBear",
    icon: tabear,
    says: "toolTaBear",
    at: "https://www.tabear.app/",
  },
];

function Notices({
  text,
  label,
  onLink,
}: {
  text: string;
  label: string;
  onLink: (url: string) => void;
}) {
  const box = useRef<HTMLElement>(null);
  const follow = useRef(onLink);
  follow.current = onLink;

  useEffect(() => {
    const holder = box.current;
    if (!holder) return;
    holder.innerHTML = composed(text);
    const clicked = (event: Event) => {
      const link = (event.target as HTMLElement).closest("a");
      if (!link) return;
      event.preventDefault();
      follow.current(link.href);
    };
    holder.addEventListener("click", clicked);
    return () => holder.removeEventListener("click", clicked);
  }, [text]);

  return <section ref={box} className="notices" aria-label={label} />;
}

export const LINKS = [
  STARS,
  SPONSOR,
  COFFEE,
  ALTERNATIVE,
  RATING,
  PRIVACY,
  SHELF,
  RELEASES,
  RELEASES_ES,
  CHANGELOG,
  CHANGELOG_ES,
];

export default function About({
  kept,
  change,
}: {
  kept: Kept | null;
  change: (what: Partial<Kept>) => Promise<void>;
}) {
  const [trouble, setTrouble] = useState<string | null>(null);
  const [version, setVersion] = useState<string | null>(null);
  const [unbound, setUnbound] = useState(false);
  const [route, setRoute] = useState<Route | null>(null);
  const fromStore = route === "store";
  const [said, setSaid] = useState<string | null>(null);
  const [texts, setTexts] = useState<string | null>(null);

  useEffect(() => {
    getVersion()
      .then(setVersion)
      .catch(() => setVersion(null));
  }, []);

  useEffect(() => {
    invoke<Route>("install_route")
      .then(setRoute)
      .catch(() => setRoute(null));
  }, []);

  useEffect(() => {
    invoke<boolean>("linkunbound_here")
      .then(setUnbound)
      .catch(() => setUnbound(false));
  }, []);

  const go = (where: string) => {
    setTrouble(null);
    const asked =
      where.startsWith("http://") || where.startsWith("https://")
        ? invoke("open_web", { url: where })
        : openUrl(where);
    asked.catch(() => setTrouble(t("linkRefused", { url: where })));
  };

  return (
    <>
      {trouble && <p className="alarm">{trouble}</p>}

      <div className="brow">
        <img className="mark" src={panda} alt="" />
        <div className="who">
          <h1>
            CoPanda{" "}
            <span className="total">
              <span>{version ?? "—"}</span> · GPL-3.0
            </span>
          </h1>
          <p>{t("aboutWhat")}</p>
          <p className="badges">
            {(["badgeLocal", "badgeOpen", "badgeFree", "badgeQuiet"] as const).map((one) => (
              <span key={one}>{t(one)}</span>
            ))}
          </p>
        </div>
        <button
          type="button"
          className="mild"
          onClick={() => {
            invoke("tour").catch(() => {});
          }}
        >
          {t("welcomeShowAgain")}
        </button>
      </div>

      <Updates
        kept={kept}
        here={version}
        route={route}
        change={change}
        onShelf={() => go(SHELF)}
        onWeb={() => go(releases())}
      />

      <Report onTrouble={setTrouble} />

      <Band says={t("supportTitle")} />
      <div className="gives">
        <button type="button" className="give" onClick={() => go(STARS)}>
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path
              fill="#e3b341"
              d="M8 1.2l2.1 4.3 4.7.7-3.4 3.3.8 4.7L8 12l-4.2 2.2.8-4.7L1.2 6.2l4.7-.7L8 1.2z"
            />
          </svg>
          <span>
            <b>{t("supportStar")}</b>
          </span>
        </button>
        {fromStore && (
          <button type="button" className="give" onClick={() => go(RATING)}>
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <path
                fill="#0078d4"
                d="M2 3h12a1 1 0 0 1 1 1v7a1 1 0 0 1-1 1H6l-4 3V4a1 1 0 0 1 1-1Z"
              />
            </svg>
            <span>
              <b>{t("supportRate")}</b>
            </span>
          </button>
        )}
        <button type="button" className="give" onClick={() => go(SPONSOR)}>
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path
              fill="#db61a2"
              d="M8 14.25 6.84 13.2C2.72 9.47 0 7.01 0 4.5 0 2.42 1.57 1 3.5 1c1.1 0 2.16.51 2.84 1.32h1.32C8.34 1.51 9.4 1 10.5 1 12.43 1 14 2.42 14 4.5c0 2.51-2.72 4.97-6.84 8.7L8 14.25Z"
            />
          </svg>
          <span>
            <b>{t("supportSponsor")}</b>
          </span>
        </button>
        <button type="button" className="give" onClick={() => go(COFFEE)}>
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path
              fill="#c8892a"
              d="M2 5h9v5a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3V5Zm10 0h1.5A2.5 2.5 0 0 1 16 7.5 2.5 2.5 0 0 1 13.5 10H12V5ZM2 14h9v1H2v-1Z"
            />
          </svg>
          <span>
            <b>{t("supportCoffee")}</b>
          </span>
        </button>
      </div>

      <Band says={t("otherTools")} />
      <div className="tools">
        {TOOLS.map((tool) => (
          <button key={tool.name} type="button" className="tool" onClick={() => go(tool.at)}>
            <img className="ico" src={tool.icon} alt="" />
            <span style={{ flex: 1, minWidth: 0 }}>
              <b>{tool.name}</b>
              <span>
                {unbound && tool.name === "TaBear"
                  ? t("toolTaBearHere")
                  : t(tool.says as "toolTisty")}
              </span>
            </span>
          </button>
        ))}
      </div>

      <p className="note about-end">{t("aboutPrivacy")}</p>

      <div className="links">
        <button type="button" onClick={() => go(STARS)}>
          {t("aboutRepo")}
        </button>
        <button type="button" onClick={() => go(ALTERNATIVE)}>
          AlternativeTo
        </button>
        <button type="button" onClick={() => go(PRIVACY)}>
          {t("aboutPrivacyLink")}
        </button>
        <button
          type="button"
          aria-expanded={said !== null}
          onClick={() => {
            if (said !== null) return setSaid(null);
            setTrouble(null);
            notices()
              .then(setSaid)
              .catch(() => setTrouble(t("noticesRefused")));
          }}
        >
          {t("aboutNotices")}
        </button>
        <button
          type="button"
          aria-expanded={texts !== null}
          onClick={() => {
            if (texts !== null) return setTexts(null);
            setTrouble(null);
            licences()
              .then(setTexts)
              .catch(() => setTrouble(t("licencesRefused")));
          }}
        >
          {t("aboutLicences")}
        </button>
      </div>
      {said !== null && <Notices text={said} label={t("aboutNotices")} onLink={go} />}
      {texts !== null && <Notices text={texts} label={t("aboutLicences")} onLink={go} />}
    </>
  );
}
