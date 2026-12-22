import { readmeTag } from "./readme.ts";
import { readRepoFile } from "./repo.ts";

export const REPO = "https://github.com/hafizahmedzia/invoicespan";
/** The form warns against real invoice data. Its file is .github/ISSUE_TEMPLATE/problem.yml. */
export const NEW_ISSUE = `${REPO}/issues/new?template=problem.yml`;

/** The ready-made programs, in the version that the install command names. */
export const RELEASE = `${REPO}/releases/tag/${readmeTag(readRepoFile("README.md"))}`;

/**
 * A file or folder on GitHub, in the version that the install command names. The default branch
 * does not have every file, and its files change.
 */
export function repoFile(path: string): string {
  return `${REPO}/${path.includes(".") || path === "LICENSE" ? "blob" : "tree"}/${readmeTag(readRepoFile("README.md"))}/${path}`;
}
