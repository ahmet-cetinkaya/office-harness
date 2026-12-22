// SPDX-License-Identifier: AGPL-3.0-or-later

import { SETUP_STEPS, type SetupState, type SetupStep } from "./setup-state";

const COUNTED_STEPS = SETUP_STEPS.length - 1;

/** The place of a step in the count: the CLI step is 1, the welcome is 0. */
function stepNumber(step: SetupStep): number {
  return SETUP_STEPS.indexOf(step);
}

/** "Step n of 5" from the CLI step on; the welcome has no count (FR-002). */
export function stepCountText(step: SetupStep): string | null {
  return step === "welcome"
    ? null
    : `Step ${stepNumber(step)} of ${COUNTED_STEPS}`;
}

export function nextStep(step: SetupStep): SetupStep {
  return SETUP_STEPS[Math.min(stepNumber(step) + 1, COUNTED_STEPS)];
}

export function previousStep(step: SetupStep): SetupStep {
  return SETUP_STEPS[Math.max(stepNumber(step) - 1, 0)];
}

/**
 * The step that "Continue setup" opens: the step reached, or the CEO step when
 * the setup is past it and no CEO is known (0078 D10).
 */
export function firstUnfinishedStep({ step, made }: SetupState): SetupStep {
  const isPastCeo = stepNumber(step) > stepNumber("ceo");
  return isPastCeo && made.ceoId === null ? "ceo" : step;
}

/** The state of the setup, as the Setup guide card says it (FR-010). */
export function setupStateText({ status, step }: SetupState): string {
  switch (status) {
    case "not_started":
      return "Not started";
    case "skipped":
      return "Skipped";
    case "done":
      return "Done";
    case "in_progress":
      return step === "welcome"
        ? "In progress at the welcome"
        : `In progress at step ${stepNumber(step)}`;
  }
}
