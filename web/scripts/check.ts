// Runs every check: the independent ones side by side, then the ones that need the built site.
import { spawn } from "node:child_process";

function run(script: string): Promise<boolean> {
  const start = Date.now();
  return new Promise((resolve) => {
    const child = spawn("npm", ["run", "--silent", script]);
    let output = "";
    child.stdout.on("data", (chunk) => (output += chunk));
    child.stderr.on("data", (chunk) => (output += chunk));
    child.on("close", (code) => {
      const seconds = ((Date.now() - start) / 1000).toFixed(1);
      console.log(`${code === 0 ? "PASS" : "FAIL"} ${script} (${seconds}s)`);
      if (code !== 0) console.log(output);
      resolve(code === 0);
    });
  });
}

const first = await Promise.all(
  ["check:format", "check:types", "check:unit", "check:audit", "build"].map(run),
);
// Without a fresh build the remaining checks would test an old site.
const second = first.at(-1) ? await Promise.all(["check:dist", "check:browser"].map(run)) : [false];
process.exitCode = [...first, ...second].every(Boolean) ? 0 : 1;
