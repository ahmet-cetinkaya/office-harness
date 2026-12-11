// SPDX-License-Identifier: AGPL-3.0-or-later

/** A semantic version without its build metadata, which has no precedence. */
export interface Version {
  major: number;
  minor: number;
  patch: number;
  /** The dot-separated pre-release identifiers; empty for a release. */
  preRelease: readonly string[];
}

// semver.org 2.0.0: three numbers without leading zeros, an optional
// pre-release, an optional build metadata. A leading "v" is the common tag form.
const VERSION_PATTERN =
  /^v?(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/;
const NUMERIC_IDENTIFIER = /^(0|[1-9]\d*)$/;
const LEADING_ZERO_NUMBER = /^0\d+$/;

/** Reads a version or a release tag; null when it is not a semantic version. */
export function parseVersion(text: string): Version | null {
  const match = VERSION_PATTERN.exec(text.trim());
  if (match === null) return null;
  const preRelease = match[4] === undefined ? [] : match[4].split(".");
  if (preRelease.some((identifier) => LEADING_ZERO_NUMBER.test(identifier))) {
    return null;
  }
  return {
    major: Number(match[1]),
    minor: Number(match[2]),
    patch: Number(match[3]),
    preRelease,
  };
}

function compareNumbers(left: number, right: number): number {
  return Math.sign(left - right);
}

/**
 * Numeric identifiers compare as numbers and rank below alphanumeric ones;
 * alphanumeric identifiers compare in ASCII order.
 */
function compareIdentifiers(left: string, right: string): number {
  const isLeftNumeric = NUMERIC_IDENTIFIER.test(left);
  const isRightNumeric = NUMERIC_IDENTIFIER.test(right);
  if (isLeftNumeric && isRightNumeric) {
    return compareNumbers(Number(left), Number(right));
  }
  if (isLeftNumeric !== isRightNumeric) return isLeftNumeric ? -1 : 1;
  if (left === right) return 0;
  return left < right ? -1 : 1;
}

/** A release ranks above its pre-releases; a longer list of equal identifiers ranks above a shorter one. */
function comparePreReleases(
  left: readonly string[],
  right: readonly string[],
): number {
  if (left.length === 0 || right.length === 0) {
    return compareNumbers(right.length, left.length);
  }
  const shared = Math.min(left.length, right.length);
  for (let index = 0; index < shared; index++) {
    const order = compareIdentifiers(left[index], right[index]);
    if (order !== 0) return order;
  }
  return compareNumbers(left.length, right.length);
}

/** Negative when `left` comes before `right`, zero when equal, else positive (semver.org rule 11). */
export function compareVersions(left: Version, right: Version): number {
  return (
    compareNumbers(left.major, right.major) ||
    compareNumbers(left.minor, right.minor) ||
    compareNumbers(left.patch, right.patch) ||
    comparePreReleases(left.preRelease, right.preRelease)
  );
}

/** The version as people read it, without a "v" and without build metadata. */
export function versionText(version: Version): string {
  const core = `${version.major}.${version.minor}.${version.patch}`;
  return version.preRelease.length === 0
    ? core
    : `${core}-${version.preRelease.join(".")}`;
}
