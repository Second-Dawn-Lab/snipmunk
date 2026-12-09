import { describe, expect, it } from "vitest";
import type { UpdatePhase, UpdateView } from "./ipc";
import { en } from "./locales/en";
import { DOWNLOAD_PAGE, dismissKey, quitWording, showsNotice, updateButton, updateMessage } from "./update";

const view = (phase: UpdatePhase, supported = true): UpdateView => ({ supported, portable: false, offer: "nothing", phase });

describe("the update notice", () => {
  it("stays away unless there is a version to tell about", () => {
    for (const kind of ["idle", "checking", "upToDate", "offline", "noRelease"] as const) {
      expect(showsNotice(view({ kind }), null)).toBe(false);
    }
    expect(showsNotice(view({ kind: "available", version: "0.1.1" }), null)).toBe(true);
    expect(showsNotice(view({ kind: "available", version: "0.1.1" }, false), null)).toBe(false);
  });

  it("is put away by Later until something else happens", () => {
    const found: UpdatePhase = { kind: "available", version: "0.1.1" };
    const later = dismissKey(found);
    expect(showsNotice(view(found), later)).toBe(false);
    expect(showsNotice(view({ kind: "available", version: "0.1.2" }), later)).toBe(true);
    expect(showsNotice(view({ kind: "downloading", version: "0.1.1", percent: 5 }), later)).toBe(true);
    expect(showsNotice(view({ kind: "ready", version: "0.1.1" }), later)).toBe(true);
  });

  it("offers the installer's update, or, in a portable copy, only the download page", () => {
    const found: UpdatePhase = { kind: "available", version: "0.2.0" };
    expect(updateButton({ ...view(found), offer: "install" })).toEqual({ label: "update.install", action: "install" });
    const portable = updateButton({ ...view(found), portable: true, offer: "downloadPage" });
    expect(portable).toEqual({ label: "update.openPage", action: "page" });
    expect(en["update.openPage"]).toBe("Open download page");
    expect(en["update.available"]).toBe("Snipmunk {version} is available");
    expect(updateButton(view(found))).toBeNull();
    expect(DOWNLOAD_PAGE).toBe("https://github.com/Second-Dawn-Lab/snipmunk/releases/latest");
    // The notice itself is the same for both: a portable copy shows it when a version is there, never for "up to date".
    expect(showsNotice({ ...view(found), portable: true, offer: "downloadPage" }, null)).toBe(true);
    expect(showsNotice({ ...view({ kind: "upToDate" }), portable: true }, null)).toBe(false);
  });

  it("asks about unsaved work in its own words, not as Quit does", () => {
    const quit = quitWording(false);
    const update = quitWording(true);
    expect(en[update.title]).toBe("Update now?");
    expect(en[update.cancel]).toBe("Later");
    expect(en[update.discard]).toBe("Update without saving");
    expect(en[quit.title]).toBe("Quit without saving?");
    for (const k of ["title", "body", "cancel", "discard"] as const) expect(update[k]).not.toBe(quit[k]);
  });

  it("has a sentence for every phase", () => {
    expect(updateMessage({ kind: "idle" })).toBeNull();
    expect(updateMessage({ kind: "upToDate" })).toEqual({ key: "update.upToDate" });
    expect(updateMessage({ kind: "downloading", version: "1", percent: null })?.key).toBe("update.preparing");
    expect(updateMessage({ kind: "downloading", version: "1", percent: 0 })).toEqual({ key: "update.downloading", vars: { version: "1", percent: 0 } });
    expect(updateMessage({ kind: "failed", version: "1" })).toEqual({ key: "update.failed", vars: { version: "1" } });
  });
});
