// Copy the repository's LICENSE and NOTICE into the package before `npm pack` / `npm publish`.
import { copyFileSync } from "node:fs";
for (const f of ["LICENSE", "NOTICE"]) copyFileSync(new URL(`../../../${f}`, import.meta.url), new URL(`../${f}`, import.meta.url));
