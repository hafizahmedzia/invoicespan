import { readFileSync, readdirSync } from "node:fs";
import { join, relative, resolve } from "node:path";

// Every script runs with web/ as the working directory, one level below the repository root.
const ROOT = resolve(process.cwd(), "..");

export interface SourceFile {
  name: string;
  text: string;
}

export function readRepoFile(name: string): string {
  return readFileSync(join(ROOT, name), "utf8");
}

/** Every file in a folder and its subfolders. Throws on a file that would otherwise be ignored. */
export function readRepoFolder(folder: string, extension: string): SourceFile[] {
  return readdirSync(join(ROOT, folder), { recursive: true, withFileTypes: true })
    .filter((item) => !item.isDirectory() && !item.name.startsWith("."))
    .map((item) => relative(ROOT, join(item.parentPath, item.name)))
    .sort()
    .map((name) => {
      if (!name.endsWith(extension)) throw new Error(`${name} is not a ${extension} file`);
      return { name, text: readRepoFile(name) };
    });
}
