import { useCallback, useEffect, useState } from "react";
import { describeError } from "./errors";

export interface Reading<T> {
  /** The last good value. It stays while a new one is read. */
  value: T | null;
  failure: string | null;
  reload: () => void;
}

/** Reads something when a page opens, and again whenever `version` changes. */
export function useReading<T>(read: () => Promise<T>, version: unknown = 0): Reading<T> {
  const [value, setValue] = useState<T | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let current = true;
    read().then(
      (value) => {
        if (current) {
          setValue(value);
          setFailure(null);
        }
      },
      (error: unknown) => {
        if (current) {
          setFailure(describeError(error));
        }
      },
    );
    return () => { current = false; };
  }, [read, version, attempt]);

  const reload = useCallback(() => { setAttempt((attempt) => attempt + 1); }, []);
  return { value, failure, reload };
}
