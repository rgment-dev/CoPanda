import { useEffect, useState } from "react";
import { type Kept, updateBase } from "../core";
import { t } from "../locales";
import { Line } from "./Bits";

export default function OwnSource({
  saved,
  change,
  onSaved,
}: Readonly<{
  saved: string;
  change: (what: Partial<Kept>) => Promise<void>;
  onSaved: () => void;
}>) {
  const [said, setSaid] = useState(saved);
  const [bad, setBad] = useState(false);
  const [open, setOpen] = useState(saved !== "");
  useEffect(() => setSaid(saved), [saved]);

  const save = () => {
    const base = updateBase(said);
    if (base === undefined) {
      setBad(true);
      return;
    }
    setBad(false);
    setSaid(base ?? "");
    if ((base ?? "") === saved) return;
    void change({ "update-source": base }).then(onSaved);
  };

  return (
    <>
      <Line says={t("ownSource")}>
        <button type="button" className="mild" aria-expanded={open} onClick={() => setOpen(!open)}>
          {t("ownSourceOpen")}
        </button>
      </Line>
      {open && (
        <div className="unfolded secret">
          <p className="note">{t("ownSourceWhy")}</p>
          <input
            type="url"
            inputMode="url"
            spellCheck={false}
            autoComplete="off"
            aria-label={t("ownSource")}
            aria-invalid={bad}
            placeholder="https://"
            value={said}
            onChange={(event) => {
              setSaid(event.target.value);
              setBad(false);
            }}
            onKeyDown={(event) => {
              if (event.key === "Enter") save();
            }}
          />
          {bad && (
            <p className="alarm" role="alert">
              {t("ownSourceBad")}
            </p>
          )}
          <div className="secret-does">
            <button type="button" className="mild" onClick={save}>
              {t("ownSourceSave")}
            </button>
          </div>
        </div>
      )}
    </>
  );
}
