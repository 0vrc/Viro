import type { Profile } from "../../lib/generated/Profile";
import { findTweak, useStore } from "../../lib/store";
import { currentChoice, stageAll } from "../../lib/tweaks";
import { count } from "../../lib/words";
import { Button } from "../../ui/Button";
import { PageHeader } from "../../ui/Page";

export function ProfilesPage() {
  const catalog = useStore((store) => store.catalog);
  return (
    <>
      <PageHeader title="Profiles" />
      <p className="border-b border-rule px-8 pb-4 text-secondary">
        A profile stages a set of choices. You review every one before anything changes.
      </p>
      <div className="min-h-0 flex-1 overflow-y-auto pb-10">
        {catalog?.profiles.map((profile) => <Row key={profile.id} profile={profile} />)}
      </div>
    </>
  );
}

function Row({ profile }: { profile: Profile }) {
  const catalog = useStore((store) => store.catalog);
  const states = useStore((store) => store.states);
  const staged = useStore((store) => store.staged);
  const setStaged = useStore((store) => store.setStaged);
  const open = useStore((store) => store.open);
  if (states === null) {
    return null;
  }
  const usable = profile.choices.filter(([id]) => states[id]?.current.kind !== "unavailable");
  const set = usable.filter(([id, choice]) => currentChoice(states[id]) === choice).length;
  const left = usable.length - set;
  return (
    <section className="border-b border-rule px-8 py-6">
      <div className="flex items-start gap-6">
        <div className="min-w-0 flex-1">
          <h2 className="text-20 font-semibold">{profile.title}</h2>
          <p className="mt-1 max-w-xl">{profile.summary}</p>
          <p className="mt-1 max-w-xl text-secondary">{profile.cost}</p>
        </div>
        <div className="flex flex-col items-end gap-2">
          <Button
            disabled={left === 0}
            onClick={() => {
              setStaged(stageAll(staged, states, profile.choices));
              open("tweaks");
            }}
          >
            {left === 0 ? "In use" : `Stage ${count(left, "change")}`}
          </Button>
          <p className="text-12 text-tertiary">{set} of {usable.length} already set</p>
        </div>
      </div>
      <Meter done={set} total={usable.length} />
      <details className="mt-3">
        <summary className="w-fit cursor-default text-secondary hover:text-active">
          Show {count(profile.choices.length, "setting")}
        </summary>
        <ul className="mt-2 grid grid-cols-[repeat(auto-fill,minmax(280px,1fr))] gap-x-8">
          {profile.choices.map(([id, choice]) => {
            const tweak = findTweak(catalog, id);
            const unavailable = states[id]?.current.kind === "unavailable";
            return (
              <li key={id} className="flex items-baseline gap-2 border-b border-rule py-1.5">
                <span className={`min-w-0 flex-1 truncate ${unavailable ? "text-tertiary" : ""}`}>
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
      </details>
    </section>
  );
}

/** One tick per setting. A full tick is already set. */
function Meter({ done, total }: { done: number; total: number }) {
  return (
    <div aria-hidden className="mt-4 flex items-end gap-1">
      {Array.from({ length: total }, (_, index) => (
        <span
          key={index}
          className={`w-1 ${index < done ? "h-3 bg-active" : "h-2 bg-rule-strong"}`}
        />
      ))}
    </div>
  );
}
