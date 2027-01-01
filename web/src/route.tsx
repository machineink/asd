import { Anchor, type AnchorProps } from "@mantine/core";
import { type MouseEvent, type ReactNode, useSyncExternalStore } from "react";

const MOVED = "asd:moved";

export function go(to: string) {
  history.pushState(null, "", to);
  window.dispatchEvent(new Event(MOVED));
  window.scrollTo(0, 0);
}
/** The address, without its `#` part. */
export function usePath(): string {
  return useSyncExternalStore(
    (f) => {
      window.addEventListener("popstate", f);
      window.addEventListener(MOVED, f);
      return () => {
        window.removeEventListener("popstate", f);
        window.removeEventListener(MOVED, f);
      };
    },
    () => location.pathname,
  );
}
/** A link inside the web view. Every address comes from `path()` or is written here. */
export function To({ to, children, ...rest }: { to: string; children: ReactNode; className?: string; "aria-current"?: "page" } & AnchorProps) {
  const click = (e: MouseEvent) => {
    // A new tab or window is the browser's business.
    if (e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || to.startsWith("#")) return;
    e.preventDefault();
    go(to);
  };
  return (
    <Anchor inherit href={to} onClick={click} {...rest}>
      {children}
    </Anchor>
  );
}
