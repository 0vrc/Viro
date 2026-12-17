import { useState } from "react";
import { describeError } from "../../lib/errors";
import type { Cleaned } from "../../lib/generated/Cleaned";
import type { Found } from "../../lib/generated/Found";
import type { Place } from "../../lib/generated/Place";
import type { PlaceInfo } from "../../lib/generated/PlaceInfo";
import { ipc } from "../../lib/ipc";
import { useKeptState } from "../../lib/useKeptState";
import { useReading } from "../../lib/useReading";
import { bytes, count } from "../../lib/words";
import { Button } from "../../ui/Button";
import { Check } from "../../ui/Check";
import { Dialog } from "../../ui/Dialog";
import { Alert } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";

type Scan = Partial<Record<Place, Found>>;

const NO_SCAN: Scan = {};
const NO_PLACES: readonly Place[] = [];
const NO_RESULTS: readonly Cleaned[] = [];

export function CleanupPage() {
  const { value } = useReading(ipc.maintenance);
  const places = value?.places ?? [];
  const [scan, setScan] = useKeptState<Scan>("cleanup.scan", NO_SCAN);
  const [selected, setSelected] = useKeptState("cleanup.selected", NO_PLACES);
  const [results, setResults] = useKeptState("cleanup.results", NO_RESULTS);
  const [busy, setBusy] = useKeptState<string | null>("cleanup.busy", null);
  const [failure, setFailure] = useKeptState<string | null>("cleanup.failure", null);
  const [confirming, setConfirming] = useState(false);

  const look = async (administrator: boolean) => {
    const wanted = places.filter((place) => place.administrator === administrator);
    setBusy("Looking for files");
    setFailure(null);
    try {
      const found = await ipc.scan(wanted.map(({ place }) => place));
      setScan((scan) => ({ ...scan, ...Object.fromEntries(found.map((one) => [one.place, one])) }));
      const suggested = wanted.filter(
        ({ place, suggested }) => suggested && found.some((one) => one.place === place && one.files > 0),
      );
      setSelected((selected) => [...new Set([...selected, ...suggested.map(({ place }) => place)])]);
      setResults([]);
    } catch (error) {
      setFailure(describeError(error));
    }
    setBusy(null);
  };

  const clean = async () => {
    setConfirming(false);
    setBusy("Deleting");
    setFailure(null);
    try {
      setResults(await ipc.clean([...selected]));
    } catch (error) {
      setFailure(describeError(error));
    }
    // What was found is used up, so the numbers must be read again.
    setScan({});
    setSelected([]);
    setBusy(null);
  };

  const chosen = selected.flatMap((place) => scan[place] ?? []);
  const size = chosen.reduce((sum, found) => sum + found.bytes, 0);
  const files = chosen.reduce((sum, found) => sum + found.files, 0);
  return (
    <>
      {failure !== null && <Alert>{failure}</Alert>}
      <PageHeader title="Cleanup">
        <p role="status" className="text-secondary">{busy}</p>
        {chosen.length > 0 && busy === null && (
          <Button kind="primary" onClick={() => { setConfirming(true); }}>Delete {bytes(size)}</Button>
        )}
      </PageHeader>
      <p className="max-w-4xl px-8 pb-4 text-secondary">
        VIRO looks first and deletes only what you select. Files in use, and files that changed after the scan, are
        kept. Deleted files do not go to the Recycle Bin.
      </p>
      {results.length > 0 && <Results results={results} places={places} />}
      <div className="relative min-h-0 flex-1 overflow-y-auto pb-10">
        {[false, true].map((administrator) => (
          <section key={String(administrator)}>
            <div className="flex h-12 items-center border-y border-rule px-8">
              <h2 className="flex-1 font-medium">{administrator ? "Windows" : "Your account"}</h2>
              <Button disabled={busy !== null} onClick={() => void look(administrator)}>
                {administrator ? "Scan as administrator" : "Scan"}
              </Button>
            </div>
            {places
              .filter((place) => place.administrator === administrator)
              .map((info) => (
                <Row
                  key={info.place}
                  info={info}
                  found={scan[info.place]}
                  selected={selected.includes(info.place)}
                  onSelect={(on) => {
                    setSelected(
                      on ? [...selected, info.place] : selected.filter((place) => place !== info.place),
                    );
                  }}
                />
              ))}
          </section>
        ))}
      </div>
      {confirming && (
        <Dialog
          title={`Delete ${count(files, "file")}?`}
          onClose={() => { setConfirming(false); }}
          footer={
            <>
              <p className="flex-1 text-secondary">This cannot be undone.</p>
              <Button onClick={() => { setConfirming(false); }}>Keep them</Button>
              <Button kind="primary" onClick={() => void clean()}>Delete {bytes(size)}</Button>
            </>
          }
        >
          <ul>
            {chosen.map((found) => {
              const info = places.find(({ place }) => place === found.place);
              return (
                <li key={found.place} className="flex gap-4 border-b border-rule py-3 last:border-b-0">
                  <div className="min-w-0 flex-1">
                    <p className="text-15 font-medium">{info?.title}</p>
                    <p className="text-secondary">{info?.cost}</p>
                  </div>
                  <p className="text-15">{bytes(found.bytes)}</p>
                </li>
              );
            })}
          </ul>
        </Dialog>
      )}
    </>
  );
}

function Row(props: { info: PlaceInfo; found: Found | undefined; selected: boolean; onSelect: (on: boolean) => void }) {
  const { info, found, selected, onSelect } = props;
  const isEmpty = found === undefined || found.files === 0;
  return (
    <div className="border-b border-rule px-8 py-3">
      <label className="grid grid-cols-[16px_minmax(0,720px)_minmax(96px,1fr)] items-center gap-5">
        <Check checked={selected} disabled={isEmpty} onChange={onSelect} />
        <span className="min-w-0">
          <span className="block text-15 font-medium">{info.title}</span>
          <span className="block">{info.detail}</span>
          <span className="block text-secondary">{info.cost}</span>
        </span>
        <span className="text-right tabular-nums">
          {found === undefined ? (
            <span className="text-tertiary">Not scanned</span>
          ) : found.files === 0 ? (
            <span className="text-secondary">Nothing to delete</span>
          ) : (
            <>
              <span className="block text-20 font-semibold">{bytes(found.bytes)}</span>
              <span className="text-secondary">{count(found.files, "file")}</span>
            </>
          )}
        </span>
      </label>
      {found?.notes.map((note) => <p key={note} className="mt-1 pl-9">{note}</p>)}
      {!isEmpty && (
        <details className="mt-1 pl-9">
          <summary className="w-fit text-secondary hover:text-active">Show what is in it</summary>
          <div className="mt-2 font-mono text-12 wrap-anywhere text-secondary select-text">
            <p className="font-sans text-tertiary">Folders</p>
            {found.folders.map((folder) => <p key={folder}>{folder}</p>)}
            <p className="mt-3 font-sans text-tertiary">
              {found.files > found.largest.length
                ? `The ${String(found.largest.length)} largest of ${count(found.files, "file")}`
                : "Files"}
            </p>
            {found.largest.map((file) => (
              <p key={file.path} className="flex gap-4">
                <span className="w-16 shrink-0 text-right text-primary">{bytes(file.bytes)}</span>
                {file.path}
              </p>
            ))}
          </div>
        </details>
      )}
    </div>
  );
}

function Results({ results, places }: { results: readonly Cleaned[]; places: readonly PlaceInfo[] }) {
  const freed = results.reduce((sum, result) => sum + result.bytes, 0);
  return (
    <div role="status" className="border-t border-control bg-raised px-8 py-4">
      <p className="text-15 font-medium">Deleted {bytes(freed)}</p>
      {results.map(({ place, files, kept }) => (
        <p key={place} className="text-secondary">
          {places.find((info) => info.place === place)?.title}: {count(files, "file")} deleted
          {kept > 0 && `, ${String(kept)} kept because they are in use or changed`}.
        </p>
      ))}
    </div>
  );
}
