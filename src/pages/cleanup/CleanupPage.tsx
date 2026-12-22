import { useEffect, useRef, useState } from "react";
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
import { Group, More } from "../../ui/Group";
import { Icon } from "../../ui/Icon";
import { Alert, Waiting } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";
import { Path } from "../../ui/Path";

type Scan = Partial<Record<Place, Found>>;

const NO_SCAN: Scan = {};
const NO_PLACES: readonly Place[] = [];
const NO_RESULTS: readonly Cleaned[] = [];

export function CleanupPage() {
  const { value, failure: unread } = useReading(ipc.maintenance);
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
      <PageHeader
        title="Cleanup"
        note="VIRO looks first and deletes only what you select. It keeps files that are in use or changed after the scan. Deleted files skip the Recycle Bin."
      >
        <p role="status" className="flex h-control items-center text-secondary">{busy}</p>
        {chosen.length > 0 && busy === null && (
          <Button kind="primary" onClick={() => { setConfirming(true); }}>Delete {bytes(size)}</Button>
        )}
      </PageHeader>
      <div className="page-scroll px-page">
        <div className="grid gap-gap">
          {results.length > 0 && <Results results={results} places={places} />}
          {value === null && <Waiting failure={unread} />}
          {value !== null && [false, true].map((administrator) => (
            <Group
              key={String(administrator)}
              title={administrator ? "Windows" : "Your account"}
              action={
                <Button disabled={busy !== null} onClick={() => void look(administrator)}>
                  {administrator ? "Scan as administrator" : "Scan"}
                </Button>
              }
            >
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
            </Group>
          ))}
        </div>
      </div>
      {confirming && (
        <Dialog
          title={`Delete ${count(files, "file")}?`}
          onClose={() => { setConfirming(false); }}
          footer={
            <>
              <p className="flex-1 text-secondary">This cannot be undone.</p>
              <Button onClick={() => { setConfirming(false); }}>Keep them</Button>
              <Button kind="danger" onClick={() => void clean()}>Delete {bytes(size)}</Button>
            </>
          }
        >
          <ul className="divide-y divide-rule">
            {chosen.map((found) => {
              const info = places.find(({ place }) => place === found.place);
              return (
                <li key={found.place} className="flex min-h-row items-center gap-4 py-2">
                  <div className="min-w-0 flex-1">
                    <p className="font-medium">{info?.title}</p>
                    <p>{info?.cost}</p>
                  </div>
                  <p className="display text-15 font-semibold tabular-nums">{bytes(found.bytes)}</p>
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
    <div className={`transition-colors ${selected ? "bg-selection" : isEmpty ? "" : "has-[label:hover]:bg-hover"}`}>
      <label className="grid min-h-row grid-cols-[1rem_minmax(0,4fr)_minmax(0,3fr)_7rem] items-center gap-4 px-4 py-1.5">
        <Check checked={selected} disabled={isEmpty} onChange={onSelect} />
        <span className="min-w-0">
          <span className="block font-medium">{info.title}</span>
          <span className="block text-12 text-secondary">{info.detail}</span>
        </span>
        <span>{info.cost}</span>
        <span className="text-right tabular-nums">
          {found === undefined ? (
            <span className="text-12 text-tertiary">Not scanned</span>
          ) : found.files === 0 ? (
            <span className="text-12 text-secondary">Nothing to delete</span>
          ) : (
            <>
              <span className="display block text-15 font-semibold">{bytes(found.bytes)}</span>
              <span className="block text-12 text-secondary">{count(found.files, "file")}</span>
            </>
          )}
        </span>
      </label>
      {/* Indented to the title: the padding, the checkbox and the gap. */}
      {found?.notes.map((note) => <p key={note} className="pr-4 pb-1.5 pl-12">{note}</p>)}
      {!isEmpty && (
        <div className="pr-4 pb-1.5 pl-12">
          <More summary="Show what is in it">
            <div className="mt-1 mb-1 rounded-control bg-canvas px-3 py-2 font-mono text-12 wrap-anywhere text-secondary select-text">
              <p className="font-sans text-tertiary">Folders</p>
              {found.folders.map((folder) => <p key={folder}><Path>{folder}</Path></p>)}
              <p className="mt-3 font-sans text-tertiary">
                {found.files > found.largest.length
                  ? `The ${String(found.largest.length)} largest of ${count(found.files, "file")}`
                  : "Files"}
              </p>
              {found.largest.map((file) => (
                <p key={file.path} className="flex gap-4">
                  <span className="w-16 shrink-0 text-right text-primary">{bytes(file.bytes)}</span>
                  <Path>{file.path}</Path>
                </p>
              ))}
            </div>
          </More>
        </div>
      )}
    </div>
  );
}

function Results({ results, places }: { results: readonly Cleaned[]; places: readonly PlaceInfo[] }) {
  const freed = results.reduce((sum, result) => sum + result.bytes, 0);
  const box = useRef<HTMLDivElement>(null);
  // Deleting can end while the list is scrolled down, where this box would go unseen.
  useEffect(() => {
    box.current?.scrollIntoView({ block: "nearest" });
  }, [results]);
  return (
    <div ref={box} role="status" className="flex gap-3 rounded-group border border-rule bg-panel px-4 py-3">
      <Icon name="check" className="mt-0.5 size-4 text-good" />
      <div className="min-w-0 flex-1">
        <p className="font-semibold">Deleted {bytes(freed)}</p>
        {results.map(({ place, files, kept }) => (
          <p key={place} className="text-secondary">
            {places.find((info) => info.place === place)?.title}: {count(files, "file")} deleted
            {kept > 0 && `, ${String(kept)} kept because ${kept === 1 ? "it is" : "they are"} in use or changed`}.
          </p>
        ))}
      </div>
    </div>
  );
}
