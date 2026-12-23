// SPDX-License-Identifier: AGPL-3.0-or-later

import { markdownPreviewDocument } from "../../../shared/preview-document";

self.onmessage = (event: MessageEvent<string>) => {
  self.postMessage(markdownPreviewDocument(event.data));
};
