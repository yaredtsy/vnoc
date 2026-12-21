// How tall the part of the panel that scrolls is, as laid out: from the Brief and Log tabs to the bottom of the panel. The documents viewer is at most this tall (docs/29-tasks/build/06 DOC1): the page's own measure, which the core cannot know.

import { useCallback, useEffect, useRef, useState } from "react";

/** A ref for the element that scrolls, and its height as laid out now (null until it is). */
export function useVisibleHeight(): [(el: HTMLElement | null) => void, number | null] {
  const [height, setHeight] = useState<number | null>(null);
  const watch = useRef<ResizeObserver | null>(null);
  useEffect(() => () => watch.current?.disconnect(), []);
  const ref = useCallback((el: HTMLElement | null) => {
    watch.current?.disconnect();
    watch.current = null;
    if (el === null) return;
    setHeight(el.clientHeight);
    watch.current = new ResizeObserver(() => setHeight(el.clientHeight));
    watch.current.observe(el);
  }, []);
  return [ref, height];
}
