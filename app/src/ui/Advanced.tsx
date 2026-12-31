import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { type Kept, troubleSaid } from "../core";
import { useRoute } from "../installed";
import { t } from "../locales";
import { Card, Knob, Line } from "./Bits";
import OwnSource from "./OwnSource";
import Report from "./Report";

export default function Advanced({
  kept,
  change,
}: Readonly<{
  kept: Kept | null;
  change: (what: Partial<Kept>) => Promise<void>;
}>) {
  const [trouble, setTrouble] = useState<string | null>(null);
  const route = useRoute();
  const looksAlone = kept?.["looks-for-updates"] !== false;

  return (
    <>
      <h1>{t("railAdvanced")}</h1>
      <p className="note">{t("advancedWhat")}</p>
      {trouble && <p className="alarm">{trouble}</p>}
      <Report onTrouble={setTrouble} />
      {kept && route === "download" && (
        <Card says={t("networkTitle")}>
          <Line says={t("looksAlone")} why={t("looksAloneWhy")}>
            <Knob
              on={looksAlone}
              says={t("looksAlone")}
              onPress={() => change({ "looks-for-updates": !looksAlone })}
            />
          </Line>
          <OwnSource
            saved={kept["update-source"] ?? ""}
            change={change}
            onSaved={() => {
              setTrouble(null);
              invoke("update_ready", { nowPlease: true }).catch((why) =>
                setTrouble(troubleSaid(why)),
              );
            }}
          />
        </Card>
      )}
    </>
  );
}
