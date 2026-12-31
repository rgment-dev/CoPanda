import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import {
  asksToUpdateItself,
  CHANGELOG,
  CHANGELOG_ES,
  changelog,
  featureLine,
  type Kept,
  type Looked,
  RELEASES,
  RELEASES_ES,
  releases,
  updateBase,
} from "../core";
import { adopt } from "../locales";
import Advanced from "../ui/Advanced";
import Updates, { candidate } from "../ui/Updates";

type Invoke = (what: string, args?: never) => Promise<unknown>;
type Heard = (event: { payload: unknown }) => void;

const nothing = () => Promise.resolve();

const take = { version: "3.6.0", installs: true };

function looked(over: Partial<Looked>): Looked {
  return { route: "download", looked: true, ready: null, ...over };
}

async function scenario(
  seen: Looked,
  install: () => Promise<unknown> = () => Promise.resolve(),
  replaces = false,
) {
  const { invoke } = await import("@tauri-apps/api/core");
  const { listen } = await import("@tauri-apps/api/event");
  const realInvoke = vi.mocked(invoke).getMockImplementation() as Invoke;
  const realListen = vi.mocked(listen).getMockImplementation();
  const kept: Record<string, unknown>[] = [];
  const asked: string[] = [];
  const heard: Record<string, Heard> = {};
  vi.mocked(invoke).mockImplementation(((what: string, args?: never) => {
    if (what === "update_ready") {
      asked.push(what);
      return Promise.resolve(seen);
    }
    if (what === "update_install") {
      asked.push(what);
      return install();
    }
    if (what === "install_route") return Promise.resolve(seen.route);
    if (what === "replaces_itself") {
      asked.push(what);
      return Promise.resolve(replaces);
    }
    if (what === "keep") {
      kept.push((args as unknown as { config: Record<string, unknown> }).config);
    }
    return realInvoke(what, args);
  }) as never);
  vi.mocked(listen).mockImplementation(((name: string, handler: Heard) => {
    heard[name] = handler;
    return Promise.resolve(() => {});
  }) as never);
  return {
    kept,
    asked,
    say: (name: string, payload: unknown) => act(() => heard[name]({ payload })),
    undo: () => {
      vi.mocked(invoke).mockImplementation(realInvoke as never);
      vi.mocked(listen).mockImplementation(realListen as never);
    },
  };
}

const sent: Partial<Kept>[] = [];

function Holder({ start }: { start: Kept }) {
  const [kept, setKept] = useState<Kept>(start);
  return (
    <Updates
      kept={kept}
      change={(what) => {
        sent.push(what);
        setKept((was) => ({ ...was, ...what }));
        return Promise.resolve();
      }}
      onAdvanced={() => {}}
    />
  );
}

describe("updates", () => {
  const undo: (() => void)[] = [];

  beforeEach(() => adopt("es"));

  afterEach(() => {
    while (undo.length > 0) {
      undo.pop()?.();
    }
  });

  async function given(seen: Looked, install?: () => Promise<unknown>, replaces?: boolean) {
    const one = await scenario(seen, install, replaces);
    undo.push(one.undo);
    return one;
  }

  describe("the question about updating itself", () => {
    const question = "¿Quieres que CoPanda se actualice sola de ahora en adelante?";

    async function asked(here: string, offered: string, start: Partial<Kept> = {}, over = {}) {
      const { getVersion } = await import("@tauri-apps/api/app");
      vi.mocked(getVersion).mockResolvedValue(here);
      sent.length = 0;
      await given(looked({ ready: { version: offered, installs: true }, ...over }));
      render(<Holder start={start as Kept} />);
      await screen.findByText(`Versión ${here}`);
      await screen.findByText(`La versión ${offered} ya está disponible`);
    }

    afterEach(async () => {
      const { getVersion } = await import("@tauri-apps/api/app");
      vi.mocked(getVersion).mockResolvedValue("3.0.0");
    });

    it("is asked inside the notice when the first or second number changes", async () => {
      await asked("3.5.1", "3.6.0");
      expect(screen.getByText(question, { exact: false })).toBeInTheDocument();
      expect(screen.getByRole("button", { name: "Sí" })).toBeInTheDocument();
      expect(screen.getByRole("button", { name: "Ahora no" })).toBeInTheDocument();
      expect(screen.getByRole("button", { name: "No volver a preguntar" })).toBeInTheDocument();
    });

    it("is asked when the first number changes", async () => {
      await asked("3.6.0", "4.0.0");
      expect(screen.getByText(question, { exact: false })).toBeInTheDocument();
    });

    it("lays the three answers on a line of their own under the question", async () => {
      await asked("3.5.1", "3.6.0");
      const answers = document.body.querySelector(".answers") as HTMLElement;
      expect(answers).not.toBeNull();
      for (const name of ["Sí", "Ahora no", "No volver a preguntar"]) {
        const button = screen.getByRole("button", { name });
        expect(answers.contains(button)).toBe(true);
      }
    });

    it("is not asked for a fix", async () => {
      await asked("3.5.1", "3.5.2");
      expect(screen.queryByText(question, { exact: false })).toBeNull();
    });

    it("keeps yes as updates-itself true and the line goes", async () => {
      const who = userEvent.setup();
      await asked("3.5.1", "3.6.0");
      await who.click(screen.getByRole("button", { name: "Sí" }));
      expect(sent).toEqual([{ "updates-itself": true }]);
      await waitFor(() => expect(screen.queryByText(question, { exact: false })).toBeNull());
    });

    it("keeps never ask again as updates-itself false and the line goes", async () => {
      const who = userEvent.setup();
      await asked("3.5.1", "3.6.0");
      await who.click(screen.getByRole("button", { name: "No volver a preguntar" }));
      expect(sent).toEqual([{ "updates-itself": false }]);
      await waitFor(() => expect(screen.queryByText(question, { exact: false })).toBeNull());
    });

    it("keeps not now as the feature line offered and the line goes", async () => {
      const who = userEvent.setup();
      await asked("3.5.1", "3.6.0");
      await who.click(screen.getByRole("button", { name: "Ahora no" }));
      expect(sent).toEqual([{ "updates-itself-put-off": "3.6" }]);
      await waitFor(() => expect(screen.queryByText(question, { exact: false })).toBeNull());
    });

    it("does not come back for a later fix of what was put off", async () => {
      await asked("3.5.1", "3.6.1", { "updates-itself-put-off": "3.6" });
      expect(screen.queryByText(question, { exact: false })).toBeNull();
    });

    it("comes back for the next feature line after not now", async () => {
      await asked("3.5.1", "3.7.0", { "updates-itself-put-off": "3.6" });
      expect(screen.getByText(question, { exact: false })).toBeInTheDocument();
    });

    it("is not asked once answered either way", async () => {
      await asked("3.5.1", "3.6.0", { "updates-itself": true });
      expect(screen.queryByText(question, { exact: false })).toBeNull();
      cleanup();
      await asked("3.5.1", "3.6.0", { "updates-itself": false });
      expect(screen.queryByText(question, { exact: false })).toBeNull();
    });

    it("is not asked for a copy the Store updates", async () => {
      await asked("3.5.1", "3.6.0", {}, { route: "store" });
      expect(screen.queryByText(question, { exact: false })).toBeNull();
    });

    it("is not asked when what waits cannot be installed from here", async () => {
      const { getVersion } = await import("@tauri-apps/api/app");
      vi.mocked(getVersion).mockResolvedValue("3.5.1");
      await given(looked({ ready: { version: "3.6.0", installs: false } }));
      render(<Updates kept={{} as Kept} change={nothing} onAdvanced={nothing} />);
      await screen.findByText("La versión 3.6.0 ya está disponible");
      expect(screen.queryByText(question, { exact: false })).toBeNull();
    });

    it("decides from the numbers alone", () => {
      const seen = looked({ ready: take });
      const none = {} as Kept;
      expect(asksToUpdateItself(seen, none, "3.5.1")).toBe(true);
      expect(asksToUpdateItself(seen, none, "3.6.0")).toBe(false);
      expect(asksToUpdateItself(seen, { "updates-itself": null } as Kept, "3.5.1")).toBe(true);
      expect(asksToUpdateItself(seen, { "updates-itself": true } as Kept, "3.5.1")).toBe(false);
      expect(asksToUpdateItself(seen, { "updates-itself": false } as Kept, "3.5.1")).toBe(false);
      expect(asksToUpdateItself(seen, { "updates-itself-put-off": "3.6" } as Kept, "3.5.1")).toBe(
        false,
      );
      expect(asksToUpdateItself(seen, null, "3.5.1")).toBe(false);
      expect(asksToUpdateItself(null, none, "3.5.1")).toBe(false);
      expect(asksToUpdateItself(looked({ route: "store", ready: take }), none, "3.5.1")).toBe(
        false,
      );
    });

    it("reads the feature line out of a version", () => {
      expect(featureLine("3.6.0")).toBe("3.6");
      expect(featureLine("3.6.0-rc1")).toBe("3.6");
      expect(featureLine("10.02.1")).toBe("10.2");
      expect(featureLine("nonsense")).toBeNull();
      expect(featureLine("3")).toBeNull();
    });
  });

  describe("the circle beside the state", () => {
    const circle = (container: HTMLElement) => container.querySelector(".orb");
    const shown = () =>
      render(<Updates kept={{} as Kept} change={nothing} onAdvanced={() => {}} />).container;

    it.each([
      ["good", "nothing newer was found", looked({})],
      ["fresh", "a version waits", looked({ ready: take })],
      ["unknown", "nobody has looked", looked({ looked: false })],
      ["unknown", "the Store does not sell this copy", looked({ route: "store", notSold: true })],
    ])("is %s when %s", async (mood, _, seen) => {
      await given(seen);
      const container = shown();
      await waitFor(() => expect(circle(container)).toHaveClass(mood));
      await screen.findByText(/^Versión/);
      expect(circle(container)).toHaveClass(mood);
    });

    it("is bad when the look failed", async () => {
      const { invoke } = await import("@tauri-apps/api/core");
      await given(looked({}));
      const answers = vi.mocked(invoke).getMockImplementation() as Invoke;
      vi.mocked(invoke).mockImplementation(((what: string, args?: never) =>
        what === "update_ready" ? Promise.reject("offline") : answers(what, args)) as never);
      const container = shown();
      await waitFor(() => expect(circle(container)).toHaveClass("bad"));
    });
  });

  describe("the switch that updates on its own", () => {
    it("shows the state kept and flips it", async () => {
      const who = userEvent.setup();
      await given(looked({}), undefined, true);
      const change = vi.fn(nothing);
      render(
        <Updates kept={{ "updates-itself": false } as Kept} change={change} onAdvanced={nothing} />,
      );
      const knob = await screen.findByRole("switch", { name: "Actualizar automáticamente" });
      expect(knob).toHaveAttribute("aria-checked", "false");
      await who.click(knob);
      expect(change).toHaveBeenCalledWith({ "updates-itself": true });
    });

    it("turns it off when it was on", async () => {
      const who = userEvent.setup();
      await given(looked({}), undefined, true);
      const change = vi.fn(nothing);
      render(
        <Updates kept={{ "updates-itself": true } as Kept} change={change} onAdvanced={nothing} />,
      );
      const knob = await screen.findByRole("switch", { name: "Actualizar automáticamente" });
      expect(knob).toHaveAttribute("aria-checked", "true");
      await who.click(knob);
      expect(change).toHaveBeenCalledWith({ "updates-itself": false });
    });

    it("says it sleeps while the daily check is off, and leads to where it is turned on", async () => {
      const who = userEvent.setup();
      await given(looked({}), undefined, true);
      const asleep = "Con la revisión diaria apagada, no se actualiza sola.";
      const off = { "updates-itself": true, "looks-for-updates": false } as Kept;
      const onAdvanced = vi.fn();
      const { rerender } = render(<Updates kept={off} change={nothing} onAdvanced={onAdvanced} />);
      expect(await screen.findByText(asleep)).toBeInTheDocument();
      expect(screen.getByText("Solo se mira cuando tú lo pides")).toBeInTheDocument();
      await who.click(screen.getByRole("button", { name: "Enciéndela en Avanzado" }));
      expect(onAdvanced).toHaveBeenCalled();
      rerender(
        <Updates
          kept={{ ...off, "looks-for-updates": true }}
          change={nothing}
          onAdvanced={onAdvanced}
        />,
      );
      expect(screen.queryByText(asleep)).toBeNull();
    });

    it("is not there when the copy cannot replace itself", async () => {
      const said = await given(looked({}));
      render(<Updates kept={{} as Kept} change={nothing} onAdvanced={nothing} />);
      await waitFor(() => expect(said.asked).toContain("replaces_itself"));
      await screen.findByRole("button", { name: "Buscar ahora" });
      expect(screen.queryByText("Actualizar automáticamente")).toBeNull();
    });

    it("stays when there is no network to look with", async () => {
      const { invoke } = await import("@tauri-apps/api/core");
      await given(looked({}), undefined, true);
      const answers = vi.mocked(invoke).getMockImplementation() as Invoke;
      vi.mocked(invoke).mockImplementation(((what: string, args?: never) =>
        what === "update_ready" ? Promise.reject("offline") : answers(what, args)) as never);
      render(<Updates kept={{} as Kept} change={nothing} onAdvanced={nothing} />);
      expect(await screen.findByText(/Revisa tu conexión/)).toBeInTheDocument();
      expect(
        await screen.findByRole("switch", { name: "Actualizar automáticamente" }),
      ).toBeInTheDocument();
    });
  });

  describe("a copy the Store updates", () => {
    const store = (over: Partial<Looked>) => looked({ route: "store", ...over });

    it("is offered an update with its number", async () => {
      await given(store({ ready: take }));
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      expect(await screen.findByText("La versión 3.6.0 ya está disponible")).toBeInTheDocument();
      expect(
        screen.getByText("La instala la Microsoft Store, sin salir de aquí"),
      ).toBeInTheDocument();
      expect(screen.getByRole("button", { name: "Actualizar" })).toBeInTheDocument();
    });

    it("is offered an update without a number", async () => {
      await given(store({ ready: { version: "", installs: true } }));
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      expect(
        await screen.findByText("La Microsoft Store tiene una versión nueva"),
      ).toBeInTheDocument();
      expect(screen.getByRole("button", { name: "Actualizar" })).toBeInTheDocument();
    });

    it.each([
      ["queued", /la trae por su cuenta/],
      ["paused", /Ábrela para reanudarla/],
      ["notYet", /todavía no se la ofrece/],
    ] as const)("tells why a %s update waits and offers to open the Store", async (coming, why) => {
      await given(store({ ready: { version: "3.6.0", installs: false, coming } }));
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      expect(
        await screen.findByRole("button", { name: "Abrir Microsoft Store" }),
      ).toBeInTheDocument();
      expect(screen.getByText(why)).toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Actualizar" })).toBeNull();
    });

    it("opens the Store on its updates shelf", async () => {
      const who = userEvent.setup();
      await given(store({ ready: { version: "3.6.0", installs: false, coming: "paused" } }));
      const { openUrl } = await import("@tauri-apps/plugin-opener");
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      await who.click(await screen.findByRole("button", { name: "Abrir Microsoft Store" }));
      expect(vi.mocked(openUrl)).toHaveBeenCalledWith("ms-windows-store://downloadsandupdates");
    });

    it("what landed has no button to press", async () => {
      await given(store({ ready: { version: "3.6.0", installs: false } }));
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      expect(
        await screen.findByText("Ya está en este equipo y entra cuando CoPanda se cierre"),
      ).toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Actualizar" })).toBeNull();
      expect(screen.queryByRole("button", { name: "Abrir Microsoft Store" })).toBeNull();
      expect(screen.queryByRole("button", { name: "Buscar ahora" })).toBeNull();
    });

    it("a copy the Store did not sell has no button to look now", async () => {
      await given(store({ looked: false, notSold: true }));
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      expect(
        await screen.findByText("La Microsoft Store no actualiza esta copia"),
      ).toBeInTheDocument();
      expect(screen.getByText(/no vino de la Microsoft Store/)).toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Buscar ahora" })).toBeNull();
    });

    it("shows the download as a bar that fills with what the Store reports", async () => {
      const who = userEvent.setup();
      const said = await given(store({ ready: take }), () => new Promise(() => {}));
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      await who.click(await screen.findByRole("button", { name: "Actualizar" }));
      await said.say("updating", { stage: "getting", far: 40 });
      const bar = await screen.findByRole("progressbar");
      expect(bar).toHaveAttribute("value", "40");
      expect(screen.getByText("Descargando la 3.6.0… 40 %")).toBeInTheDocument();
      expect(screen.queryByText("La versión 3.6.0 ya está disponible")).toBeNull();
    });

    it("says the Store is installing once the download is done", async () => {
      const who = userEvent.setup();
      const said = await given(store({ ready: take }), () => new Promise(() => {}));
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      await who.click(await screen.findByRole("button", { name: "Actualizar" }));
      await said.say("updating", { stage: "installing", far: 100 });
      expect(
        await screen.findByText("La Microsoft Store está instalando la actualización…"),
      ).toBeInTheDocument();
      expect(screen.queryByRole("progressbar")).toBeNull();
    });

    it("says the update was stopped when the person canceled it in the Store", async () => {
      const who = userEvent.setup();
      await given(store({ ready: take }), () => Promise.reject("stopped"));
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      await who.click(await screen.findByRole("button", { name: "Actualizar" }));
      expect(await screen.findByText("La actualización se detuvo.")).toBeInTheDocument();
    });

    it("says the Store did not answer", async () => {
      const who = userEvent.setup();
      await given(store({ ready: take }), () => Promise.reject("unanswered"));
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      await who.click(await screen.findByRole("button", { name: "Actualizar" }));
      expect(
        await screen.findByText("La Microsoft Store no respondió. Vuelve a intentarlo en un rato."),
      ).toBeInTheDocument();
    });
  });

  describe("outside the Store", () => {
    it("a copy with something it cannot install goes back to offering to look now", async () => {
      await given(looked({ ready: { version: "3.6.0", installs: false } }));
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      expect(await screen.findByRole("button", { name: "Buscar ahora" })).toBeInTheDocument();
    });

    it("after installing, looks again only when the Store did it", async () => {
      const who = userEvent.setup();
      const said = await given(looked({ ready: take }));
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      await who.click(await screen.findByRole("button", { name: "Actualizar" }));
      await waitFor(() => expect(said.asked).toContain("update_install"));
      expect(said.asked.filter((one) => one === "update_ready")).toHaveLength(1);
    });

    it("after the Store installs, looks again", async () => {
      const who = userEvent.setup();
      const said = await given({ ...looked({ ready: take }), route: "store" });
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      await who.click(await screen.findByRole("button", { name: "Actualizar" }));
      await waitFor(() =>
        expect(said.asked.filter((one) => one === "update_ready")).toHaveLength(2),
      );
    });

    it("shows the bar for the download and installing for the rest", async () => {
      const who = userEvent.setup();
      const said = await given(looked({ ready: take }), () => new Promise(() => {}));
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      await who.click(await screen.findByRole("button", { name: "Actualizar" }));
      await said.say("updating", { stage: "getting", far: 10 });
      expect(await screen.findByRole("progressbar")).toHaveAttribute("value", "10");
      await said.say("updating", { stage: "installing", far: 100 });
      expect(await screen.findByText("Instalando…")).toBeInTheDocument();
    });
  });

  describe("the chip on the rail", () => {
    it("names the version waiting", async () => {
      await given(looked({ ready: take }));
      render(<App />);
      expect(await screen.findByText("Ver la 3.6.0 disponible")).toBeInTheDocument();
    });

    it("is not drawn when the version comes empty", async () => {
      const said = await given(looked({ ready: { version: "", installs: true } }));
      render(<App />);
      await screen.findByRole("heading", { level: 1 });
      await waitFor(() => expect(said.asked).toContain("update_ready"));
      expect(screen.queryByText(/Ver la .* disponible/)).toBeNull();
    });
  });

  describe("the way out when the update cannot be taken", () => {
    const web = "Descargar desde la web";
    const releases = "https://www.copanda.app/es/#download";

    async function failing(why: string, over: Partial<Looked> = {}) {
      const who = userEvent.setup();
      await given(looked({ ready: take, ...over }), () => Promise.reject(why));
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      await who.click(await screen.findByRole("button", { name: "Actualizar" }));
      return who;
    }

    it.each(["failed", "foreign", "boom"])("offers the website after %s", async (why) => {
      const who = await failing(why);
      const { invoke } = await import("@tauri-apps/api/core");
      const link = await screen.findByRole("button", { name: web });
      expect(link.closest(".asks")).not.toBeNull();
      await who.click(link);
      expect(vi.mocked(invoke)).toHaveBeenCalledWith("open_web", { url: releases });
    });

    it.each(["gone", "busy", "publishing", "nothing"])("does not after %s", async (why) => {
      await failing(why);
      await new Promise((done) => setTimeout(done, 50));
      expect(screen.queryByRole("button", { name: web })).toBeNull();
    });

    it("does not for a copy the Store updates", async () => {
      await failing("failed", { route: "store" });
      await new Promise((done) => setTimeout(done, 50));
      expect(screen.queryByRole("button", { name: web })).toBeNull();
    });

    it("goes away when the update is tried again", async () => {
      const who = userEvent.setup();
      let tries = 0;
      await given(looked({ ready: take }), () => {
        tries += 1;
        return tries === 1 ? Promise.reject("failed") : new Promise(() => {});
      });
      render(<Updates kept={null} change={nothing} onAdvanced={nothing} />);
      await who.click(await screen.findByRole("button", { name: "Actualizar" }));
      await screen.findByRole("button", { name: web });
      await who.click(screen.getByRole("button", { name: "Actualizar" }));
      await waitFor(() => expect(screen.queryByRole("button", { name: web })).toBeNull());
    });
  });

  describe("the page of releases", () => {
    it("is the English one for English and the Spanish one for any Spanish", () => {
      expect(releases("en")).toBe(RELEASES);
      expect(releases("en-US")).toBe(RELEASES);
      expect(releases("es")).toBe(RELEASES_ES);
      expect(releases("es-CL")).toBe(RELEASES_ES);
      expect(RELEASES).toBe("https://www.copanda.app/#download");
      expect(RELEASES_ES).toBe("https://www.copanda.app/es/#download");
    });
  });

  describe("the page of news", () => {
    it("is the English one for English and the Spanish one for any Spanish", () => {
      expect(changelog("en")).toBe(CHANGELOG);
      expect(changelog("es-CL")).toBe(CHANGELOG_ES);
      expect(CHANGELOG).toBe("https://www.copanda.app/changelog/");
      expect(CHANGELOG_ES).toBe("https://www.copanda.app/es/novedades/");
    });
  });

  describe("the address of an own source", () => {
    it("is cleared when empty and gets its closing slash otherwise", () => {
      expect(updateBase("")).toBeNull();
      expect(updateBase("   ")).toBeNull();
      expect(updateBase("https://mirror.example.org/copanda")).toBe(
        "https://mirror.example.org/copanda/",
      );
      expect(updateBase("  https://mirror.example.org/copanda/ ")).toBe(
        "https://mirror.example.org/copanda/",
      );
      expect(updateBase("https://mirror.example.org")).toBe("https://mirror.example.org/");
    });

    it.each([
      "http://mirror.example.org/",
      "https://user@mirror.example.org/",
      "https://user:pw@mirror.example.org/",
      "https://mirror.example.org:8443/",
      "https://mirror.example.org/?a=1",
      "https://mirror.example.org/#top",
      "mirror.example.org",
      "not a url",
      `https://example.org/${"a".repeat(300)}`,
    ])("is refused for %s", (said) => {
      expect(updateBase(said)).toBeUndefined();
    });
  });

  describe("the own source and the looking alone in Advanced", () => {
    const alone = "Revisar si hay versiones nuevas";
    const own = "Tu propia fuente de actualizaciones";
    const setUp = () => screen.findByRole("button", { name: "Configurar" });

    it("shows looking alone as on unless it was turned off, and flips it", async () => {
      const who = userEvent.setup();
      await given(looked({}));
      const change = vi.fn(nothing);
      render(<Advanced kept={{} as Kept} change={change} />);
      const knob = await screen.findByRole("switch", { name: alone });
      expect(knob).toHaveAttribute("aria-checked", "true");
      await who.click(knob);
      expect(change).toHaveBeenCalledWith({ "looks-for-updates": false });
    });

    it("turns looking alone back on when it was off", async () => {
      const who = userEvent.setup();
      await given(looked({}));
      const change = vi.fn(nothing);
      render(<Advanced kept={{ "looks-for-updates": false } as Kept} change={change} />);
      const knob = await screen.findByRole("switch", { name: alone });
      expect(knob).toHaveAttribute("aria-checked", "false");
      await who.click(knob);
      expect(change).toHaveBeenCalledWith({ "looks-for-updates": true });
    });

    it("is not there for a copy the Store updates", async () => {
      await given(looked({ route: "store" }));
      render(<Advanced kept={{} as Kept} change={nothing} />);
      const { invoke } = await import("@tauri-apps/api/core");
      await waitFor(() => expect(vi.mocked(invoke)).toHaveBeenCalledWith("install_route"));
      expect(screen.queryByRole("switch", { name: alone })).toBeNull();
      expect(screen.queryByLabelText(own)).toBeNull();
    });

    it("keeps the own source folded until it is set up", async () => {
      const who = userEvent.setup();
      await given(looked({}));
      render(<Advanced kept={{} as Kept} change={nothing} />);
      const button = await setUp();
      expect(button).toHaveAttribute("aria-expanded", "false");
      expect(screen.queryByLabelText(own)).toBeNull();
      await who.click(button);
      expect(button).toHaveAttribute("aria-expanded", "true");
      expect(screen.getByLabelText(own)).toHaveValue("");
    });

    it("warns of an address it would refuse and sends nothing", async () => {
      const who = userEvent.setup();
      await given(looked({}));
      const change = vi.fn(nothing);
      render(<Advanced kept={{} as Kept} change={change} />);
      await who.click(await setUp());
      const field = await screen.findByLabelText(own);
      await who.type(field, "http://mirror.example.org/");
      await who.click(screen.getByRole("button", { name: "Guardar" }));
      expect(await screen.findByRole("alert")).toHaveTextContent(/https/);
      expect(change).not.toHaveBeenCalled();
    });

    it("sends the address with its closing slash and looks again", async () => {
      const who = userEvent.setup();
      const { invoke } = await import("@tauri-apps/api/core");
      await given(looked({}));
      const change = vi.fn(nothing);
      render(<Advanced kept={{} as Kept} change={change} />);
      await who.click(await setUp());
      const field = await screen.findByLabelText(own);
      vi.mocked(invoke).mockClear();
      await who.type(field, "https://mirror.example.org/copanda");
      await who.click(screen.getByRole("button", { name: "Guardar" }));
      expect(change).toHaveBeenCalledWith({
        "update-source": "https://mirror.example.org/copanda/",
      });
      await waitFor(() =>
        expect(vi.mocked(invoke)).toHaveBeenCalledWith("update_ready", { nowPlease: true }),
      );
      expect(screen.queryByRole("alert")).toBeNull();
    });

    it("clears the source when saved empty and does nothing when nothing changed", async () => {
      const who = userEvent.setup();
      await given(looked({}));
      const change = vi.fn(nothing);
      const { rerender } = render(
        <Advanced kept={{ "update-source": "https://a.example.org/" } as Kept} change={change} />,
      );
      const field = await screen.findByLabelText(own);
      expect(field).toHaveValue("https://a.example.org/");
      await who.click(screen.getByRole("button", { name: "Guardar" }));
      expect(change).not.toHaveBeenCalled();
      await who.clear(field);
      await who.click(screen.getByRole("button", { name: "Guardar" }));
      expect(change).toHaveBeenCalledWith({ "update-source": null });
      rerender(
        <Advanced kept={{ "update-source": "https://b.example.org/" } as Kept} change={change} />,
      );
      await waitFor(() => expect(field).toHaveValue("https://b.example.org/"));
    });

    it("tells when the look after saving the source fails", async () => {
      const who = userEvent.setup();
      const { invoke } = await import("@tauri-apps/api/core");
      await given(looked({}));
      render(<Advanced kept={{} as Kept} change={nothing} />);
      await who.click(await setUp());
      vi.mocked(invoke).mockRejectedValueOnce("offline");
      await who.type(await screen.findByLabelText(own), "https://mirror.example.org/{Enter}");
      expect(await screen.findByText(/^No se pudo comprobar ahora/)).toBeInTheDocument();
    });

    it("saves with Enter too", async () => {
      const who = userEvent.setup();
      await given(looked({}));
      const change = vi.fn(nothing);
      render(<Advanced kept={{} as Kept} change={change} />);
      await who.click(await setUp());
      const field = await screen.findByLabelText(own);
      await who.type(field, "https://mirror.example.org/{Enter}");
      expect(change).toHaveBeenCalledWith({ "update-source": "https://mirror.example.org/" });
    });
  });

  describe("the candidates line", () => {
    const name = "Recibir versiones candidatas";

    async function shown(here: string, seen: Partial<Looked>, start: Partial<Kept> = {}) {
      const { getVersion } = await import("@tauri-apps/api/app");
      vi.mocked(getVersion).mockResolvedValue(here);
      sent.length = 0;
      const said = await given(looked(seen));
      render(<Holder start={start as Kept} />);
      await screen.findByText(`Versión ${here}`);
      return said;
    }

    afterEach(async () => {
      const { getVersion } = await import("@tauri-apps/api/app");
      vi.mocked(getVersion).mockResolvedValue("3.0.0");
    });

    it("is there for a copy that downloads its updates", async () => {
      await shown("3.5.1", { route: "download" });
      expect(await screen.findByRole("switch", { name })).toBeInTheDocument();
    });

    it("is not there for a copy the Store updates", async () => {
      const said = await shown("3.5.1", { route: "store" });
      await waitFor(() => expect(said.asked).toContain("update_ready"));
      expect(screen.queryByRole("switch", { name })).toBeNull();
    });

    it("is on by default for a candidate", async () => {
      await shown("3.14.1-rc2", {});
      expect(await screen.findByRole("switch", { name })).toHaveAttribute("aria-checked", "true");
    });

    it("is off by default for a stable release", async () => {
      await shown("3.14.0", {});
      expect(await screen.findByRole("switch", { name })).toHaveAttribute("aria-checked", "false");
    });

    it("keeps what was chosen over what the version says", async () => {
      await shown("3.14.1-rc2", {}, { candidates: false });
      expect(await screen.findByRole("switch", { name })).toHaveAttribute("aria-checked", "false");
      cleanup();
      await shown("3.14.0", {}, { candidates: true });
      expect(await screen.findByRole("switch", { name })).toHaveAttribute("aria-checked", "true");
    });

    it("sends the change and then looks again right away when pressed", async () => {
      const who = userEvent.setup();
      const { invoke } = await import("@tauri-apps/api/core");
      await shown("3.14.0", {});
      const knob = await screen.findByRole("switch", { name });
      vi.mocked(invoke).mockClear();
      await who.click(knob);
      expect(sent).toEqual([{ candidates: true }]);
      await waitFor(() =>
        expect(vi.mocked(invoke)).toHaveBeenCalledWith("update_ready", {
          nowPlease: true,
        }),
      );
      await waitFor(() => expect(knob).toHaveAttribute("aria-checked", "true"));
    });

    it("reads a candidate out of a version", () => {
      expect(candidate("3.14.1-rc2")).toBe(true);
      expect(candidate("3.14.0")).toBe(false);
      expect(candidate("dev")).toBe(false);
      expect(candidate(null)).toBe(false);
    });
  });
});
