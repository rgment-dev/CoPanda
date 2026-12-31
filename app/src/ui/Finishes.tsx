import { useId } from "react";
import { FINISHES, type Finish, useGlass } from "../core";
import { t } from "../locales";
import { Band } from "./Bits";

const SAYS = { glass: "finishGlass", solid: "finishSolid" } as const satisfies Record<
  Finish,
  string
>;

const WHY = { glass: "finishGlassWhy", solid: "finishSolidWhy" } as const satisfies Record<
  Finish,
  string
>;

export default function Finishes({
  chosen,
  contrast,
  pick,
}: {
  chosen: Finish | undefined;
  contrast: boolean;
  pick: (one: Finish) => void;
}) {
  const named = useId();
  const able = useGlass();
  const worn = able ? chosen : "solid";
  const stop = worn ?? FINISHES[0];
  const note = able ? (contrast ? "finishContrastWins" : "finishNote") : "finishNoGlass";
  return (
    <section>
      <Band says={t("finish")} named={named} />
      <div
        className="finishes"
        role="radiogroup"
        aria-labelledby={named}
        aria-describedby={`${named}-note`}
      >
        {FINISHES.map((one) => (
          <label key={one} className="finish">
            <input
              type="radio"
              name="finish"
              value={one}
              checked={one === worn}
              disabled={one === "glass" && !able}
              tabIndex={one === stop ? 0 : -1}
              aria-label={t(SAYS[one])}
              aria-describedby={`${named}-${one}`}
              onChange={() => pick(one)}
            />
            <span className={`finish-sample ${one}`} aria-hidden>
              <i />
            </span>
            <b>{t(SAYS[one])}</b>
            <small id={`${named}-${one}`}>{t(WHY[one])}</small>
          </label>
        ))}
      </div>
      <p className="note" id={`${named}-note`} role="status">
        {t(note)}
      </p>
    </section>
  );
}
