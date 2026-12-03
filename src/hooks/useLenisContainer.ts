import { useEffect } from "react";
import Lenis from "lenis";

interface UseLenisContainerOptions {
  wrapperRef: React.RefObject<HTMLDivElement | null>;
  contentRef: React.RefObject<HTMLDivElement | null>;
  suspended: boolean;
}

export function useLenisContainer({
  wrapperRef,
  contentRef,
  suspended,
}: UseLenisContainerOptions): void {
  useEffect(() => {
    const wrapper = wrapperRef.current;
    const content = contentRef.current;
    if (!wrapper || !content) {
      return;
    }

    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (reducedMotion || suspended) {
      return;
    }

    const lenis = new Lenis({
      wrapper,
      content,
      autoRaf: false,
      lerp: 0.14,
      smoothWheel: true,
    });

    let rafId = 0;
    const raf = (time: number) => {
      lenis.raf(time);
      rafId = window.requestAnimationFrame(raf);
    };
    rafId = window.requestAnimationFrame(raf);

    return () => {
      window.cancelAnimationFrame(rafId);
      lenis.destroy();
    };
  }, [wrapperRef, contentRef, suspended]);
}
