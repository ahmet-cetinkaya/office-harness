// SPDX-License-Identifier: AGPL-3.0-or-later

export {
  createNeedsYouController,
  INITIAL_NEEDS_YOU,
  type AnswerOutcome,
  type ConfirmOutcome,
  type DismissFailure,
  type NeedsYouController,
  type NeedsYouSnapshot,
} from "./state/needs-you-controller";
export {
  confirmationRowOf,
  PROJECT_FOLDER_ACTION,
  mergeEntries,
  readConfirmations,
  type ConfirmationEntry,
  type ConfirmationRow,
  type NeedsYouEntry,
} from "./models/confirmation";
export {
  ANSWER_RULE_HINT,
  EMPTY_TEXT,
  NO_ANSWER,
  answerHint,
  answerStateText,
  eventText,
  groupRows,
  readAnswer,
  rowOf,
  waitText,
  type AnswerHint,
  type AnswerRow,
  type ItemAnswer,
  type NeedsYouGroup,
  type NeedsYouItem,
  type NeedsYouRow,
} from "./models/needs-you";
export { default as NeedsYouList } from "./components/needs-you-list.svelte";
export { default as NeedsYouDetail } from "./components/needs-you-detail.svelte";
export {
  createNeedsYouScreen,
  type NeedsYouScreen,
} from "./state/needs-you-screen.svelte";
export { viewEntries, type ViewEntry } from "./models/needs-you-view";
export {
  readDocumentPart,
  type DocumentFormat,
  type DocumentPart,
  type ItemDocument,
} from "./models/item-document";
