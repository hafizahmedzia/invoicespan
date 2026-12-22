/** Every command line in the README's sh blocks. */
export function shellCommands(markdown: string): string[] {
  return [...markdown.matchAll(/^```sh\n([\s\S]*?)^```$/gm)]
    .flatMap(([, block]) => (block ?? "").split("\n"))
    .filter((line) => line.trim() !== "");
}

/** The first README command that starts like this. Fails the build when README no longer has it. */
export function readmeCommand(markdown: string, start: string, contains = ""): string {
  const found = shellCommands(markdown).find(
    (line) => line.startsWith(start) && line.includes(contains),
  );
  if (!found) {
    throw new Error(
      `README.md has no sh command starting "${start}" and containing "${contains}". ` +
        "Update web/src/pages/install.astro to match README.md.",
    );
  }
  return found;
}
