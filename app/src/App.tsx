import { listen } from "@tauri-apps/api/event";
import { Fragment, useEffect, useLayoutEffect, useRef, useState, type WheelEvent } from "react";
import {
  useChoices,
  useKept,
  useTrouble,
  useWaiting,
  wearFonts,
  whereItLives,
  wornFonts,
} from "./core";
import { panelTroubleSaid, t } from "./locales";
import About from "./ui/About";
import Advanced from "./ui/Advanced";
import Appearance from "./ui/Appearance";
import Backup from "./ui/Backup";
import Chrome from "./ui/Chrome";
import EraseRoom from "./ui/Erasing";
import Filters from "./ui/Filters";
import General from "./ui/General";
import History from "./ui/History";
import { Brush, Clock, Funnel, Gear, Info, Key, Sliders, Vault } from "./ui/Icons";
import Keys from "./ui/Keys";

const WHERE = [
  { key: "general", says: "railGeneral", icon: Gear },
  { key: "look", says: "railLook", icon: Brush },
  { key: "keys", says: "railKeys", icon: Key },
  { key: "filters", says: "railFilters", icon: Funnel },
  { key: "history", says: "railHistory", icon: Clock },
  { key: "backup", says: "railBackup", icon: Vault },
  { key: "advanced", says: "railAdvanced", icon: Sliders },
  { key: "about", says: "railAbout", icon: Info },
] as const;

type Where = (typeof WHERE)[number]["key"];

function named(asked: string): Where | undefined {
  const section = asked === "updates" ? "about" : asked;
  return WHERE.find((one) => one.key === section)?.key;
}

export function landing(hash: string): Where {
  return named(hash.replace(/^#/, "")) ?? "general";
}

export default function App() {
  const [where, setWhere] = useState<Where>(() => landing(window.location.hash));
  const { kept, trouble, change, look } = useKept();
  const choices = useChoices();
  const { text, code } = kept && choices ? wornFonts(kept, choices) : { text: null, code: null };

  useEffect(() => wearFonts({ text, code }), [text, code]);
  const pane = useRef<HTMLElement>(null);
  // biome-ignore lint/correctness/useExhaustiveDependencies: every section opens at its top
  useLayoutEffect(() => {
    if (pane.current) pane.current.scrollTop = 0;
  }, [where]);

  const roll = (event: WheelEvent<HTMLElement>) => {
    const { scrollHeight, clientHeight } = event.currentTarget;
    if (event.ctrlKey || scrollHeight > clientHeight) return;
    pane.current?.scrollBy({ top: event.deltaY });
  };

  const panelTrouble = useTrouble();
  const waiting = useWaiting();
  const newer = waiting?.ready?.version || null;
  const [away, setAway] = useState<string | null>(null);

  useEffect(() => {
    if (kept || !trouble) {
      setAway(null);
      return;
    }
    let current = true;
    whereItLives()
      .then((lives) => {
        if (current && lives.unreachable) {
          setAway(lives.unreachable);
          setWhere("backup");
        }
      })
      .catch(() => {});
    return () => {
      current = false;
    };
  }, [kept, trouble]);

  useEffect(() => {
    const asked = listen<string>("rail", (event) => {
      const section = named(event.payload);
      if (!section) return;
      setWhere(section);
      if (pane.current) pane.current.scrollTop = 0;
    });
    return () => {
      void asked.then((drop) => drop());
    };
  }, []);

  return (
    <>
      <Chrome />
      <div className="shell">
        <nav className="rail" aria-label={t("railSections")} onWheel={roll}>
          {WHERE.map((one) => {
            const Icon = one.icon;
            return (
              <Fragment key={one.key}>
                {one.key === "advanced" && <span className="spacer" />}
                {one.key === "about" && newer && where !== "about" && (
                  <button
                    type="button"
                    className="waiting"
                    aria-label={`${t("railAbout")} · ${t("updateWaiting")}`}
                    onClick={() => setWhere("about")}
                  >
                    <i />
                    <span>{t("updateGoTo", { name: newer })}</span>
                  </button>
                )}
                <button
                  type="button"
                  aria-current={where === one.key}
                  title={t(one.says)}
                  onClick={() => setWhere(one.key)}
                >
                  <Icon />
                  <span>{t(one.says)}</span>
                </button>
              </Fragment>
            );
          })}
        </nav>

        <div className="stage">
          <EraseRoom kept={kept} change={change} section={where}>
            <main className="pane" ref={pane}>
              <div className="sheet">
                {panelTrouble && <p className="alarm">{panelTroubleSaid(panelTrouble)}</p>}
                {trouble && !away && (
                  <p className="alarm">
                    {trouble}
                    <button type="button" className="mild" onClick={look}>
                      {t("tryAgain")}
                    </button>
                  </p>
                )}
                {away && where !== "backup" && (
                  <p className="alarm">
                    {t("whereUnreachable", { path: away })}
                    <button type="button" className="mild" onClick={look}>
                      {t("tryAgain")}
                    </button>
                  </p>
                )}
                {kept && where === "general" && <General kept={kept} change={change} />}
                {kept && where === "look" && (
                  <Appearance kept={kept} change={change} choices={choices} />
                )}
                {kept && where === "keys" && <Keys kept={kept} change={change} />}
                {kept && where === "filters" && <Filters kept={kept} change={change} />}
                {kept && where === "history" && <History kept={kept} change={change} />}
                {where === "backup" && <Backup kept={kept} />}
                {where === "advanced" && <Advanced kept={kept} change={change} />}
                {where === "about" && (
                  <About kept={kept} change={change} onAdvanced={() => setWhere("advanced")} />
                )}
              </div>
            </main>
          </EraseRoom>
        </div>
      </div>
    </>
  );
}
