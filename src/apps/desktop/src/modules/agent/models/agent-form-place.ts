// SPDX-License-Identifier: AGPL-3.0-or-later

/** Where the new agent form puts its agent, for a form that has a place (0098/FR-002). */
export type AgentFormPlace =
  | { kind: "ceo" }
  | {
      kind: "lead" | "member";
      teamName: string;
      /** The project of the team, which the agent gets too; null for none. */
      projectId: string | null;
    };

export function agentFormPlaceText(place: AgentFormPlace): string {
  switch (place.kind) {
    case "ceo":
      return "CEO of the office";
    case "lead":
      return `Lead of team ${place.teamName}`;
    case "member":
      return `Member of team ${place.teamName}`;
  }
}
