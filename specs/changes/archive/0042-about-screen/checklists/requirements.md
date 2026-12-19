# Requirements checklist: 0042-about-screen

Spec: `specs/changes/0042-about-screen/SPEC.md` · Status: draft · Shape: lean · Date: 2026-12-11 · Result: 9 of 9 items pass. No `[NEEDS CLARIFICATION]` marker. No person was available to answer questions, so the open points are recorded as Assumptions A1 to A5.

## Checklist

- [x] Every `FR-###` states one observable behavior that a test can check (12 requirements).
- [x] Every `SC-###` names its test and its expected result (6 criteria).
- [x] No vague words: the timeout (10 seconds), the allowed addresses, the version order, and the update states are exact.
- [x] No implementation leakage beyond what the brief fixes: the spec names the release address, the allowed link prefix, and the build-set version, and names no file, framework, or window security setting.
- [x] Edge cases cover repeated input, a close during a check, a newer local build, and a refused address.
- [x] Privacy is bounded: one request, one address, no token, no telemetry, no background check (FR-012).
- [x] Changes to existing behavior are named: 0031/FR-001 and 0031/SC-001 (Deviations).
- [x] Scope is bounded by explicit out-of-scope entries.
- [x] Terminology is consistent: "About view", "update check", "release link", and "desktop core" mean one thing each.

## Notes

- **Hostile-reader pass:** done once. Fixed in place: the no-release and newer-build cases now map to "Up to date" (FR-006), the release link is under the same address rule as the other links (FR-011, A4), and a second press during a check sends no second request (FR-003).
