// SPDX-License-Identifier: AGPL-3.0-or-later

import { resolve } from "node:path";

// Cargo writes to CARGO_TARGET_DIR when it is set, relative to the folder it
// runs in, and to <workspace>/target otherwise.
export function cargoTargetFolder(
  repositoryRoot: string,
  environment: Record<string, string | undefined>,
): string {
  const configuredFolder = environment.CARGO_TARGET_DIR;
  if (!configuredFolder) {
    return resolve(repositoryRoot, "target");
  }
  return resolve(repositoryRoot, configuredFolder);
}
