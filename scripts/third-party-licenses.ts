// SPDX-License-Identifier: AGPL-3.0-or-later
// Writes THIRD_PARTY_LICENSES: the license of every crate and JavaScript
// package that the installers ship, with the license texts that those
// packages include. Run it from the repository root after `bun install`:
//
//   bun scripts/third-party-licenses.ts
//
// Shipped Rust crates are the normal (not dev, not build) dependencies of the
// desktop app and the server, for every target platform. Shipped JavaScript
// packages are the `dependencies` of the desktop app, followed through their
// own `dependencies`.
import {
  existsSync,
  readdirSync,
  readFileSync,
  realpathSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";

const OUTPUT_FILE = "THIRD_PARTY_LICENSES";
const SHIPPED_CRATES = ["office-harness-desktop", "office-harnessd"];
const DESKTOP_PACKAGE_DIR = "src/apps/desktop";
const LICENSE_FILE_PATTERN = /^(licen[cs]e|copying|notice)([-._].*)?$/i;
const SEPARATOR = "=".repeat(78);
/** Packages whose package.json names no license, with the license of their LICENSE file. */
const LICENSE_OVERRIDES: Record<string, string> = {
  "svelte-toolbelt": "MIT",
};

interface ShippedPackage {
  ecosystem: "Rust crate" | "JavaScript package";
  name: string;
  version: string;
  license: string;
  directory: string;
}

interface CargoDependency {
  pkg: string;
  dep_kinds: { kind: string | null }[];
}

interface CargoMetadata {
  packages: {
    id: string;
    name: string;
    version: string;
    license: string | null;
    manifest_path: string;
    source: string | null;
  }[];
  resolve: { nodes: { id: string; deps: CargoDependency[] }[] };
}

function readCargoMetadata(): CargoMetadata {
  const cargo = Bun.spawnSync(
    ["cargo", "metadata", "--format-version", "1", "--locked"],
    { stderr: "inherit" },
  );
  if (cargo.exitCode !== 0) throw new Error("cargo metadata failed");
  return JSON.parse(cargo.stdout.toString()) as CargoMetadata;
}

function isNormalDependency(dependency: CargoDependency): boolean {
  return dependency.dep_kinds.some((kind) => kind.kind === null);
}

function shippedCrates(): ShippedPackage[] {
  const metadata = readCargoMetadata();
  const packageById = new Map(
    metadata.packages.map((cargoPackage) => [cargoPackage.id, cargoPackage]),
  );
  const nodeById = new Map(
    metadata.resolve.nodes.map((node) => [node.id, node]),
  );
  const pending = metadata.packages
    .filter((cargoPackage) => SHIPPED_CRATES.includes(cargoPackage.name))
    .map((cargoPackage) => cargoPackage.id);
  const reached = new Set<string>();
  while (pending.length > 0) {
    const id = pending.pop()!;
    if (reached.has(id)) continue;
    reached.add(id);
    for (const dependency of nodeById.get(id)?.deps ?? []) {
      if (isNormalDependency(dependency)) pending.push(dependency.pkg);
    }
  }
  return [...reached]
    .map((id) => packageById.get(id)!)
    .filter((cargoPackage) => cargoPackage.source !== null)
    .map((cargoPackage) => ({
      ecosystem: "Rust crate",
      name: cargoPackage.name,
      version: cargoPackage.version,
      license: cargoPackage.license ?? "UNKNOWN",
      directory: dirname(cargoPackage.manifest_path),
    }));
}

/** Finds a package the way Node does: in `node_modules` of the folder or of a parent folder. */
function findPackageDirectory(fromDirectory: string, name: string): string {
  for (let directory = fromDirectory; ; directory = dirname(directory)) {
    const candidate = join(directory, "node_modules", name);
    if (existsSync(join(candidate, "package.json")))
      return realpathSync(candidate);
    if (dirname(directory) === directory)
      throw new Error(`Package ${name} is not installed; run bun install`);
  }
}

function readPackageJson(directory: string): {
  name: string;
  version: string;
  license?: string;
  dependencies?: Record<string, string>;
} {
  return JSON.parse(readFileSync(join(directory, "package.json"), "utf8"));
}

function shippedJavaScriptPackages(): ShippedPackage[] {
  const desktopDirectory = realpathSync(DESKTOP_PACKAGE_DIR);
  const pending = Object.keys(
    readPackageJson(desktopDirectory).dependencies ?? {},
  ).map((name) => findPackageDirectory(desktopDirectory, name));
  const reached = new Map<string, ShippedPackage>();
  while (pending.length > 0) {
    const directory = pending.pop()!;
    if (reached.has(directory)) continue;
    const packageJson = readPackageJson(directory);
    reached.set(directory, {
      ecosystem: "JavaScript package",
      name: packageJson.name,
      version: packageJson.version,
      license:
        packageJson.license ?? LICENSE_OVERRIDES[packageJson.name] ?? "UNKNOWN",
      directory,
    });
    for (const name of Object.keys(packageJson.dependencies ?? {}))
      pending.push(findPackageDirectory(directory, name));
  }
  return [...reached.values()];
}

function licenseTexts(directory: string): string[] {
  return readdirSync(directory)
    .filter(
      (fileName) =>
        LICENSE_FILE_PATTERN.test(fileName) &&
        statSync(join(directory, fileName)).isFile(),
    )
    .sort()
    .map((fileName) => readLicenseText(join(directory, fileName)));
}

/** Some packages ship Windows line ends; the repository stores LF only. */
function readLicenseText(path: string): string {
  return readFileSync(path, "utf8").replace(/\r\n?/g, "\n").trim();
}

function packageLabel(shippedPackage: ShippedPackage): string {
  return `${shippedPackage.name} ${shippedPackage.version}`;
}

/** Groups packages by identical license text, so each text is written once. */
function groupByLicenseText(
  packages: ShippedPackage[],
): Map<string, ShippedPackage[]> {
  const packagesByText = new Map<string, ShippedPackage[]>();
  for (const shippedPackage of packages) {
    for (const text of licenseTexts(shippedPackage.directory)) {
      packagesByText.set(text, [
        ...(packagesByText.get(text) ?? []),
        shippedPackage,
      ]);
    }
  }
  return packagesByText;
}

function render(packages: ShippedPackage[]): string {
  const withoutText = packages.filter(
    (shippedPackage) => licenseTexts(shippedPackage.directory).length === 0,
  );
  const lines = [
    "Third-party licenses of office-harness",
    "",
    "The office-harness installers include the Rust crates and JavaScript packages",
    "listed below. Each is used under the license named next to it. The second part",
    "of this file has the license texts that these packages include.",
    "Generated by scripts/third-party-licenses.ts.",
    "",
    SEPARATOR,
    "Packages",
    SEPARATOR,
    "",
    ...packages.map(
      (shippedPackage) =>
        `${shippedPackage.ecosystem}: ${packageLabel(shippedPackage)} (${shippedPackage.license})`,
    ),
    "",
  ];
  if (withoutText.length > 0) {
    lines.push(
      "These packages include no license file. Their license is the standard text of",
      "the license identifier named above:",
      ...withoutText.map(
        (shippedPackage) =>
          `  ${packageLabel(shippedPackage)} (${shippedPackage.license})`,
      ),
      "",
    );
  }
  for (const [text, users] of groupByLicenseText(packages)) {
    lines.push(
      SEPARATOR,
      `Used by: ${users.map(packageLabel).join(", ")}`,
      SEPARATOR,
      "",
      text,
      "",
    );
  }
  return lines.join("\n");
}

function byEcosystemAndName(
  left: ShippedPackage,
  right: ShippedPackage,
): number {
  return (
    left.ecosystem.localeCompare(right.ecosystem) ||
    left.name.localeCompare(right.name) ||
    left.version.localeCompare(right.version)
  );
}

const packages = [...shippedCrates(), ...shippedJavaScriptPackages()].sort(
  byEcosystemAndName,
);
writeFileSync(OUTPUT_FILE, render(packages));
console.log(`Wrote ${OUTPUT_FILE} with ${packages.length} packages.`);
