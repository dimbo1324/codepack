// The DOM clipboard needs no Tauri permission, unlike the clipboard plugin, so the
// webview's capability set stays as narrow as it is. The selection fallback covers a
// webview that treats the custom protocol as an insecure context.
export async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return copyViaSelection(text);
  }
}

function copyViaSelection(text: string): boolean {
  const carrier = document.createElement("textarea");
  carrier.value = text;
  carrier.setAttribute("readonly", "");
  carrier.className = "clipboard-carrier";
  document.body.appendChild(carrier);
  try {
    carrier.select();
    return document.execCommand("copy");
  } catch {
    return false;
  } finally {
    carrier.remove();
  }
}
