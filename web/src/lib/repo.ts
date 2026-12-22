import { readFileSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";

// Every script runs with web/ as the working directory, one level below the repository root.
const ROOT = resolve(process.cwd(), "..");

export interface SourceFile {
  name: string;
  text: string;
}

export function readRepoFile(name: string): string {
  return readFileSync(join(ROOT, name), "utf8");
}

export function readRepoFolder(folder: string, extension: string): SourceFile[] {
  return readdirSync(join(ROOT, folder))
    .filter((file) => file.endsWith(extension))
    .sort()
    .map((file) => ({ name: `${folder}/${file}`, text: readRepoFile(join(folder, file)) }));
}
