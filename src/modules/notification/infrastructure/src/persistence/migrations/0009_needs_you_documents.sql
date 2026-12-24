-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The choices and the document of a report, and the document of a request
-- (0107). The choices are a JSON list of texts. The document columns hold the
-- description of the kept copy; the copy itself is a file with the name of
-- the id. NULL when there is none, as in every row written before this
-- script.
ALTER TABLE notification_needs_you ADD COLUMN report_choices TEXT;
ALTER TABLE notification_needs_you ADD COLUMN document_id TEXT;
ALTER TABLE notification_needs_you ADD COLUMN document_name TEXT;
ALTER TABLE notification_needs_you ADD COLUMN document_format TEXT;
ALTER TABLE notification_needs_you ADD COLUMN document_size INTEGER;
ALTER TABLE notification_needs_you ADD COLUMN document_copied_at INTEGER;
ALTER TABLE notification_needs_you ADD COLUMN document_fingerprint TEXT;

ALTER TABLE notification_confirmations ADD COLUMN document_id TEXT;
ALTER TABLE notification_confirmations ADD COLUMN document_name TEXT;
ALTER TABLE notification_confirmations ADD COLUMN document_format TEXT;
ALTER TABLE notification_confirmations ADD COLUMN document_size INTEGER;
ALTER TABLE notification_confirmations ADD COLUMN document_copied_at INTEGER;
ALTER TABLE notification_confirmations ADD COLUMN document_fingerprint TEXT;
