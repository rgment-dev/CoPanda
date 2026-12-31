import { invoke } from "@tauri-apps/api/core";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { useState } from "react";
import { t } from "../locales";
import { Card, Line, whileBusy } from "./Bits";

export default function Report({
  onTrouble,
}: Readonly<{
  onTrouble: (said: string | null) => void;
}>) {
  const [report, setReport] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const saveReport = () => {
    onTrouble(null);
    setSaving(true);
    invoke<string | null>("save_report")
      .then((path) => {
        if (path) setReport(path);
      })
      .catch(() => onTrouble(t("reportRefused")))
      .finally(() => setSaving(false));
  };

  const openLog = () => {
    onTrouble(null);
    invoke("open_log").catch(() => onTrouble(t("logRefused")));
  };

  return (
    <Card says={t("troubleTitle")} note={t("troubleWhat")}>
      <Line
        says={t("reportRow")}
        why={t("troubleNeverSent")}
        more={
          report && (
            <div className="said-plain">
              {t("reportSaved")}{" "}
              <button
                type="button"
                className="welcome-link"
                onClick={() => {
                  revealItemInDir(report).catch(() => onTrouble(t("reportShowRefused")));
                }}
              >
                {t("reportShow")}
              </button>
            </div>
          )
        }
      >
        <button type="button" className="mild" {...whileBusy(saving, saveReport)}>
          {saving ? t("busy") : t("troubleReport")}
        </button>
      </Line>
      <Line says={t("logRow")}>
        <button type="button" className="mild" onClick={openLog}>
          {t("troubleLog")}
        </button>
      </Line>
    </Card>
  );
}
