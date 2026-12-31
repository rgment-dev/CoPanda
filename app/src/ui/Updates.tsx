import {
  asksToUpdateItself,
  type Coming,
  featureLine,
  type Kept,
  type Looked,
  releases,
  type Underway,
  useUpdate,
} from "../core";
import { useReplacesItself, useRoute, useVersion } from "../installed";
import { SHELF, useLinks } from "../links";
import { type Said, t } from "../locales";
import { Knob, Line, whileBusy } from "./Bits";
import { Check, Newer, Warn } from "./Icons";

const WAITS: Record<Coming, Said> = {
  queued: "updateComingWhy",
  paused: "updatePausedWhy",
  notYet: "updateNotYetWhy",
};

function headline(seen: Looked | null, looked: boolean): string {
  const store = seen?.route === "store";
  const ready = seen?.ready;
  if (ready?.version) return t("updateThere", { version: ready.version });
  if (ready)
    return t(ready.installs || ready.coming === "paused" ? "updateStoreHas" : "updateStoreBrings");
  if (seen?.notSold) return t("updateStoreNotHere");
  if (store) return t(looked ? "updateNoneStore" : "updateStore");
  return t(looked ? "updateNone" : "updateLook");
}

function howItGoes(seen: Looked | null, looksAlone: boolean): string {
  const store = seen?.route === "store";
  const ready = seen?.ready;
  if (ready && store) {
    if (ready.installs) return t("updateStoreTakes");
    return t(ready.coming ? WAITS[ready.coming] : "updateLanded");
  }
  if (ready) return t(ready.installs ? "updateTake" : "updateMove");
  if (store) return t(seen?.notSold ? "updateNotSold" : "updateStoreWhy");
  return t(looksAlone ? "updateWhen" : "updateWhenAsked");
}

function underway(seen: Looked | null, busy: boolean, step: Underway | null): string | null {
  const store = seen?.route === "store";
  if (step?.stage === "installing") {
    return t(store ? "updateInstallingStore" : "updateInstalling");
  }
  if (step) {
    const name = seen?.ready?.version;
    const progress = `${step.far} %`;
    return name ? t("updateGettingThis", { name, progress }) : t("updateGettingFar", { progress });
  }
  return busy && seen?.ready?.installs ? t("updateStarting") : null;
}

type Mood = "good" | "fresh" | "bad" | "unknown";

const DRAWN = { good: Check, fresh: Newer, bad: Warn, unknown: Newer };

function moodOf(fresh: boolean, trouble: string | null, looked: boolean): Mood {
  if (trouble) return "bad";
  if (fresh) return "fresh";
  return looked ? "good" : "unknown";
}

function AsksItself({
  offered,
  change,
}: Readonly<{
  offered: string;
  change: (what: Partial<Kept>) => Promise<void>;
}>) {
  return (
    <span className="asks">
      {t("itselfAsk")}
      <span className="answers">
        <button
          type="button"
          className="welcome-link"
          onClick={() => change({ "updates-itself": true })}
        >
          {t("itselfYes")}
        </button>
        <i aria-hidden="true">·</i>
        <button
          type="button"
          className="welcome-link"
          onClick={() => change({ "updates-itself-put-off": featureLine(offered) })}
        >
          {t("itselfLater")}
        </button>
        <i aria-hidden="true">·</i>
        <button
          type="button"
          className="welcome-link"
          onClick={() => change({ "updates-itself": false })}
        >
          {t("itselfNever")}
        </button>
      </span>
    </span>
  );
}

function Status({
  seen,
  looksAlone,
  trouble,
  stranded,
  onWeb,
}: Readonly<{
  seen: Looked | null;
  looksAlone: boolean;
  trouble: string | null;
  stranded: boolean;
  onWeb: () => void;
}>) {
  if (!trouble) return <span>{howItGoes(seen, looksAlone)}</span>;
  return (
    <>
      <span>{trouble}</span>
      {stranded && (
        <span className="asks">
          <button type="button" className="welcome-link" onClick={onWeb}>
            {t("updateFromWeb")}
          </button>
        </span>
      )}
    </>
  );
}

function Action({
  seen,
  busy,
  onInstall,
  onLook,
  onShelf,
}: Readonly<{
  seen: Looked | null;
  busy: boolean;
  onInstall: () => void;
  onLook: () => void;
  onShelf: () => void;
}>) {
  const ready = seen?.ready ?? null;
  if (ready?.installs) {
    return (
      <button type="button" className="strong" {...whileBusy(busy, onInstall)}>
        {busy ? t("updateGetting") : t("updateDo")}
      </button>
    );
  }
  if (ready?.coming) {
    return (
      <button type="button" className="mild" onClick={onShelf}>
        {t("updateOpenShop")}
      </button>
    );
  }
  if ((ready && seen?.route === "store") || seen?.notSold) return null;
  return (
    <button type="button" className="strong" {...whileBusy(busy, onLook)}>
      {busy ? t("busy") : t("updateLook")}
    </button>
  );
}

export function candidate(version: string | null): boolean {
  return /^\d+\.\d+\.\d+-/.test(version ?? "");
}

export default function Updates({
  kept,
  change,
  onAdvanced,
}: Readonly<{
  kept: Kept | null;
  change: (what: Partial<Kept>) => Promise<void>;
  onAdvanced: () => void;
}>) {
  const here = useVersion();
  const route = useRoute();
  const replacesItself = useReplacesItself();
  const { trouble: refused, go } = useLinks();
  const { seen, busy, trouble, stranded, step, look, install } = useUpdate();
  const ready = seen?.ready ?? null;
  const looked = !trouble && (seen?.looked ?? false);
  const itself = kept?.["updates-itself"] === true;
  const candidates = kept?.candidates ?? candidate(here);
  const looksAlone = kept?.["looks-for-updates"] !== false;
  const asks = ready && !busy && !step && asksToUpdateItself(seen, kept, here);

  const going = trouble ? null : underway(seen, busy, step);
  const mood = moodOf(Boolean(ready || going), trouble, looked && !seen?.notSold);
  const Drawn = DRAWN[mood];
  const replaces = kept && replacesItself;
  const offersCandidates = kept && here && route === "download";

  return (
    <>
      <h1>{t("railUpdates")}</h1>
      {refused && <p className="alarm">{refused}</p>}
      <div className="card">
        <div className={ready || going ? "line hero newer" : "line hero"}>
          <span className={`orb ${mood}`}>
            <Drawn />
          </span>
          <div className="what" aria-live="polite">
            <b>{going ?? headline(seen, looked)}</b>
            {going ? (
              step?.stage === "getting" && (
                <progress className="bar" aria-label={t("updateDo")} value={step.far} max={100} />
              )
            ) : (
              <>
                {here && <span>{t("updateHere", { version: here })}</span>}
                <Status
                  seen={seen}
                  looksAlone={looksAlone}
                  trouble={trouble}
                  stranded={stranded}
                  onWeb={() => go(releases())}
                />
              </>
            )}
            {asks && <AsksItself offered={ready.version} change={change} />}
          </div>
          <div className="does">
            <Action
              seen={seen}
              busy={busy}
              onInstall={install}
              onLook={() => look(true)}
              onShelf={() => go(SHELF)}
            />
          </div>
        </div>
      </div>
      {(replaces || offersCandidates) && (
        <div className="card">
          {replaces && (
            <Line
              says={t("itself")}
              why={t("itselfWhy")}
              more={
                itself &&
                !looksAlone && (
                  <div className="said-plain">
                    {t("itselfAsleep")}{" "}
                    <button type="button" className="welcome-link" onClick={onAdvanced}>
                      {t("itselfWake")}
                    </button>
                  </div>
                )
              }
            >
              <Knob
                on={itself}
                says={t("itself")}
                onPress={() => change({ "updates-itself": !itself })}
              />
            </Line>
          )}
          {offersCandidates && (
            <Line says={t("candidates")} why={t("candidatesWhy")}>
              <Knob
                on={candidates}
                says={t("candidates")}
                onPress={() => {
                  void change({ candidates: !candidates }).then(() => look(true));
                }}
              />
            </Line>
          )}
        </div>
      )}
    </>
  );
}
