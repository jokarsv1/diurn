/** Platform-aware shortcut formatting (⌘ on macOS, Ctrl on Windows/Linux). */

export function isMacPlatform(): boolean {
  if (typeof navigator === 'undefined') return true;
  return /mac|iphone|ipad/i.test(navigator.platform || navigator.userAgent);
}

export function modKeyLabel(): string {
  return isMacPlatform() ? '⌘' : 'Ctrl+';
}

export function formatShortcut(combo: string): string {
  const mod = modKeyLabel();
  return combo
    .replace('Mod+Shift+', isMacPlatform() ? '⌘⇧' : 'Ctrl+Shift+')
    .replace('Mod+', mod);
}
