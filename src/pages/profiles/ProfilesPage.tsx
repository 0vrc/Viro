import { useState } from "react";
import { describeError } from "../../lib/errors";
import type { Catalog } from "../../lib/generated/Catalog";
import { ipc } from "../../lib/ipc";
import { findTweak, usePreferences, useStore } from "../../lib/store";
import { currentChoice, stageAll, wantedChoice } from "../../lib/tweaks";
import { count } from "../../lib/words";
import { Button } from "../../ui/Button";
import { Dialog } from "../../ui/Dialog";
import { Group, More } from "../../ui/Group";
import { Alert, Waiting } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";
import { TextField } from "../../ui/TextField";

type Choices = [string, string][];

export function ProfilesPage() {
  const catalog = useStore((store) => store.catalog);
  const isRead = useStore((store) => store.states !== null) && catalog !== null;
  const own = usePreferences((preferences) => preferences.profiles);
  const saveProfile = usePreferences((preferences) => preferences.saveProfile);
  const [saving, setSaving] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);

  const bringIn = async () => {
    setNotice(null);
    try {
      const imported = await ipc.importProfile();
      if (imported === null) {
        return;
      }
      const { choices, unknown } = imported;
      if (choices.length === 0) {
        setNotice("That profile has no setting this version of VIRO knows.");
        return;
      }
      const taken = new Set(own.map(({ name }) => name));
      let name = imported.name;
      for (let number = 2; taken.has(name); number += 1) {
        name = `${imported.name} ${String(number)}`;
      }
      saveProfile({ name, choices });
      if (unknown.length > 0) {
        setNotice(`${count(unknown.length, "setting is", "settings are")} unknown to this version of VIRO and left out: ${unknown.join(", ")}`);
      }
    } catch (error) {
      setNotice(describeError(error));
    }
  };

  return (
    <>
      {notice !== null && <Alert>{notice}</Alert>}
      <PageHeader
        title="Profiles"
        note="A profile stages a set of choices. You review every one before anything changes."
      >
        <Button onClick={() => void bringIn()}>Import</Button>
        <Button onClick={() => { setSaving(true); }}>Save current settings</Button>
      </PageHeader>
      <div className="page-scroll px-page">
        {isRead ? (
          <div className="grid gap-gap">
            {own.length > 0 && (
              <Group title="Yours">
                {own.map((profile) => (
                  <Row key={`own ${profile.name}`} title={profile.name} choices={profile.choices}>
                    <OwnActions {...profile} onFailure={setNotice} />
                  </Row>
                ))}
              </Group>
            )}
            <Group title="Made by VIRO">
              {catalog.profiles.map(({ id, title, summary, cost, choices }) => (
                <Row key={id} title={title} choices={choices}>
                  <p className="max-w-prose">{summary}</p>
                  <p className="max-w-prose text-secondary">{cost}</p>
                </Row>
              ))}
            </Group>
          </div>
        ) : (
          <Waiting failure={null} />
        )}
      </div>
      {saving && catalog && <Save catalog={catalog} onClose={() => { setSaving(false); }} />}
    </>
  );
}

function OwnActions(props: { name: string; choices: Choices; onFailure: (message: string) => void }) {
  const { name, choices, onFailure } = props;
  const deleteProfile = usePreferences((preferences) => preferences.deleteProfile);
  const [confirming, setConfirming] = useState(false);
  const exportFile = async () => {
    try {
      await ipc.exportProfile(name, choices);
    } catch (error) {
      onFailure(describeError(error));
    }
  };
  return (
    <div className="mt-1 -ml-2 flex gap-1">
      <Button kind="quiet" onClick={() => void exportFile()}>Export</Button>
      <Button kind="quiet" onClick={() => { setConfirming(true); }}>Delete</Button>
      {confirming && (
        <Dialog
          title={`Delete ${name}?`}
          onClose={() => { setConfirming(false); }}
          footer={
            <>
              <p className="flex-1" />
              <Button onClick={() => { setConfirming(false); }}>Keep it</Button>
              <Button kind="danger" onClick={() => { deleteProfile(name); }}>Delete profile</Button>
            </>
          }
        >
          <p className="py-4">Your Windows settings stay as they are. Only the saved list is deleted.</p>
        </Dialog>
      )}
    </div>
  );
}

/** Saves what is set now, with staged choices taking their place. */
function Save({ catalog, onClose }: { catalog: Catalog; onClose: () => void }) {
  const states = useStore((store) => store.states);
  const staged = useStore((store) => store.staged);
  const own = usePreferences((preferences) => preferences.profiles);
  const saveProfile = usePreferences((preferences) => preferences.saveProfile);
  const [name, setName] = useState("My settings");
  const choices = catalog.tweaks.flatMap(({ id, windowsDefault }): Choices => {
    const choice = wantedChoice(staged, id, states?.[id]);
    return choice === null || choice === windowsDefault ? [] : [[id, choice]];
  });
  const title = name.trim();
  const replaces = own.some((profile) => profile.name === title);
  return (
    <Dialog
      title="Save current settings"
      onClose={onClose}
      footer={
        <>
          <Button className="ml-auto" onClick={onClose}>Cancel</Button>
          <Button type="submit" form="save-profile" kind="primary" disabled={title === "" || choices.length === 0}>
            {replaces ? "Replace profile" : "Save profile"}
          </Button>
        </>
      }
    >
      <form
        id="save-profile"
        className="py-1"
        onSubmit={(event) => {
          event.preventDefault();
          saveProfile({ name: title, choices });
          onClose();
        }}
      >
        <p>
          {choices.length === 0
            ? "Every setting has its Windows default, so there is nothing to save yet."
            : `${count(choices.length, "setting differs", "settings differ")} from the Windows default, with staged changes included.`}
        </p>
        <label className="mt-4 block">
          Name
          <TextField
            type="text"
            value={name}
            maxLength={60}
            onChange={(event) => { setName(event.target.value); }}
            className="mt-1 block w-full"
          />
        </label>
      </form>
    </Dialog>
  );
}

function Row({ title, choices, children }: { title: string; choices: Choices; children: React.ReactNode }) {
  const catalog = useStore((store) => store.catalog);
  const states = useStore((store) => store.states);
  const staged = useStore((store) => store.staged);
  const setStaged = useStore((store) => store.setStaged);
  const open = useStore((store) => store.open);
  if (states === null) {
    return null;
  }
  const usable = choices.filter(([id]) => states[id] !== undefined && states[id].current.kind !== "unavailable");
  const set = usable.filter(([id, choice]) => currentChoice(states[id]) === choice).length;
  const left = usable.length - set;
  return (
    <div className="px-4 py-3">
      <div className="flex items-start gap-5">
        <div className="min-w-0 flex-1">
          <h3 className="truncate text-15 font-semibold" title={title}>{title}</h3>
          {children}
        </div>
        <div className="flex flex-col items-end gap-1">
          <Button
            disabled={left === 0}
            onClick={() => {
              setStaged(stageAll(staged, states, choices));
              open("tweaks");
            }}
          >
            {left === 0 ? "In use" : `Stage ${count(left, "change")}`}
          </Button>
          <p className="text-12 text-secondary tabular-nums">{set} of {usable.length} already set</p>
        </div>
      </div>
      <Meter done={set} total={usable.length} />
      <More summary={`Show ${count(choices.length, "setting")}`}>
        <ul className="grid grid-cols-[repeat(auto-fill,minmax(17rem,1fr))] gap-x-8 pt-1">
          {choices.map(([id, choice]) => {
            const tweak = findTweak(catalog, id);
            const unavailable = states[id] === undefined || states[id].current.kind === "unavailable";
            return (
              <li key={id} className="flex items-baseline gap-3 border-t border-rule py-1.5">
                <span
                  className={`min-w-0 flex-1 truncate ${unavailable ? "text-tertiary" : ""}`}
                  title={tweak?.title ?? id}
                >
                  {tweak?.title ?? id}
                </span>
                <span className="text-12 text-secondary">
                  {unavailable
                    ? "Not available here"
                    : tweak?.choices.find((option) => option.id === choice)?.label}
                </span>
              </li>
            );
          })}
        </ul>
      </More>
    </div>
  );
}

/** One mark per setting. A tall mark is already set. The marks narrow to fit. */
function Meter({ done, total }: { done: number; total: number }) {
  return (
    <div aria-hidden className={`mt-2.5 mb-1 flex h-3 items-end ${total > 60 ? "gap-px" : "gap-0.5"}`}>
      {Array.from({ length: total }, (_, index) => (
        <span
          key={index}
          className={`w-1 min-w-0 rounded-full ${index < done ? "h-3 bg-active" : "h-2 bg-rule-strong"}`}
        />
      ))}
    </div>
  );
}
