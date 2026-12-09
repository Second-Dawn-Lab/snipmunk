// Portable mode, as far as the pages need it: whether this copy is one, and where its data is.
import { useEffect, useState } from "react";
import { ipc, type PortableInfo } from "./ipc";

const NOT_PORTABLE: PortableInfo = { active: false, dataDir: null };

let cached: Promise<PortableInfo> | null = null;

/** Asked once (it cannot change while Snipmunk runs); "not portable" when the call fails. */
export function portableInfo(): Promise<PortableInfo> {
  cached ??= ipc.portableInfo().catch(() => NOT_PORTABLE);
  return cached;
}

/** For components: the answer, "not portable" until it is known. */
export function usePortable(): PortableInfo {
  const [info, setInfo] = useState(NOT_PORTABLE);
  useEffect(() => {
    let alive = true;
    void portableInfo().then((i) => alive && setInfo(i));
    return () => {
      alive = false;
    };
  }, []);
  return info;
}
