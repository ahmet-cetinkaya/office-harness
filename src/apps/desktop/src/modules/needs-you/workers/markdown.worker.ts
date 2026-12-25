// SPDX-License-Identifier: AGPL-3.0-or-later

import { markdownReadingDocument } from "../../../shared/preview-document";

self.onmessage = (event: MessageEvent<string>) => {
  self.postMessage(markdownReadingDocument(event.data));
};
