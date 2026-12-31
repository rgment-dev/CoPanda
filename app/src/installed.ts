import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { Route } from "./core";

export function useVersion(): string | null {
  const [version, setVersion] = useState<string | null>(null);
  useEffect(() => {
    getVersion()
      .then(setVersion)
      .catch(() => setVersion(null));
  }, []);
  return version;
}

export function useRoute(): Route | null {
  const [route, setRoute] = useState<Route | null>(null);
  useEffect(() => {
    invoke<Route>("install_route")
      .then(setRoute)
      .catch(() => setRoute(null));
  }, []);
  return route;
}

export function useReplacesItself(): boolean {
  const [replaces, setReplaces] = useState(false);
  useEffect(() => {
    invoke<boolean>("replaces_itself")
      .then(setReplaces)
      .catch(() => setReplaces(false));
  }, []);
  return replaces;
}
