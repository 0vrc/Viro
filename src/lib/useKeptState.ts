import { useCallback } from "react";
import { create } from "zustand";

const useKept = create<Record<string, unknown>>(() => ({}));

/**
 * Like `useState`, but the value outlives the page. Long work continues when
 * someone looks at another page, and its result must be there when they return.
 */
export function useKeptState<T>(key: string, initial: T): [T, (next: T | ((now: T) => T)) => void] {
  const value = useKept((kept) => (key in kept ? (kept[key] as T) : initial));
  const setValue = useCallback(
    (next: T | ((now: T) => T)) => {
      useKept.setState((kept) => {
        const now = key in kept ? (kept[key] as T) : initial;
        return { [key]: next instanceof Function ? next(now) : next };
      });
    },
    [key, initial],
  );
  return [value, setValue];
}
