import { Fragment } from "react";

/** A path that breaks after a backslash, so a line ends inside a name only when it has to. */
export function Path({ children }: { children: string }) {
  return <span>{children.split(/(?<=\\)/).map((part, index) => <Fragment key={index}>{part}<wbr /></Fragment>)}</span>;
}
