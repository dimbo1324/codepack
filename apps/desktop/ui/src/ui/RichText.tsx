import { Fragment } from "react";

/** Renders dictionary prose: paragraphs are separated by a blank line, and a paragraph
 * whose lines all start with "- " is a bulleted list. */
export function RichText({ text }: { text: string }) {
  return (
    <>
      {text.split("\n\n").map((block, index) => {
        const lines = block.split("\n");
        const isList = lines.every((line) => line.startsWith("- "));
        return (
          <Fragment key={index}>
            {isList ? (
              <ul className="list-disc space-y-1 pl-5">
                {lines.map((line) => (
                  <li key={line}>{line.slice(2)}</li>
                ))}
              </ul>
            ) : (
              <p>{block}</p>
            )}
          </Fragment>
        );
      })}
    </>
  );
}
