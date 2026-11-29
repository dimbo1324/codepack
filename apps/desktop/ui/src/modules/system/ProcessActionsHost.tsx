import { ProcessDialog } from "./ProcessDialog";
import { ProcessMenu } from "./ProcessMenu";

/** Mounted once at the workspace root, so a dialog raised later — "it is still running" —
 * appears even if the user has moved to another slide meanwhile. */
export function ProcessActionsHost() {
  return (
    <>
      <ProcessMenu />
      <ProcessDialog />
    </>
  );
}
