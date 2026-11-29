import { Loader2, OctagonAlert } from "lucide-react";
import { useEffect, useState } from "react";

import { useT } from "@/i18n/useT";
import { needsConsent } from "@/lib/consent";
import { Workspace } from "@/shell/Workspace";
import { usePreferences } from "@/store/preferences";
import { Toasts } from "@/ui/Toasts";

import { boot, type BootResult } from "./boot";
import { ConsentGate } from "./ConsentGate";
import { useAppearance } from "./useAppearance";
import { useBackendEvents } from "./useBackendEvents";
import { useWindowZoom } from "./useWindowZoom";

export function App() {
  const t = useT();
  const theme = useAppearance();
  const consentVersion = usePreferences((state) => state.consentVersion);
  const [status, setStatus] = useState<BootResult | null>(null);

  useEffect(() => {
    let live = true;
    void boot().then((result) => live && setStatus(result));
    return () => {
      live = false;
    };
  }, []);

  const ready = status?.ok === true;
  const gated = needsConsent(consentVersion);
  useBackendEvents(ready && !gated);
  useWindowZoom(ready);

  if (gated) return <ConsentGate theme={theme} />;

  if (status && !status.ok) {
    return (
      <div className="grid h-full place-items-center p-8">
        <div role="alert" className="panel flex max-w-xl items-start gap-3 p-5">
          <OctagonAlert className="size-5 shrink-0 text-danger" aria-hidden />
          <div>
            <p className="font-semibold">{t("app.startupFailed")}</p>
            <p className="selectable mt-1 text-[length:var(--text-sm)] text-fg-2">{status.error}</p>
          </div>
        </div>
      </div>
    );
  }

  if (!ready) {
    return (
      <div className="grid h-full place-items-center" aria-busy="true">
        <Loader2 className="spin size-6 text-accent" aria-hidden />
      </div>
    );
  }

  return (
    <>
      <Workspace resolvedTheme={theme} />
      <Toasts />
    </>
  );
}
