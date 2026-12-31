import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useState } from "react";
import { t } from "./locales";

export const SHELF = "ms-windows-store://downloadsandupdates";

export function useLinks() {
  const [trouble, setTrouble] = useState<string | null>(null);

  const go = (where: string) => {
    setTrouble(null);
    const asked =
      where.startsWith("http://") || where.startsWith("https://")
        ? invoke("open_web", { url: where })
        : openUrl(where);
    asked.catch(() => setTrouble(t("linkRefused", { url: where })));
  };

  return { trouble, setTrouble, go };
}
