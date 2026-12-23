# 0107: Data model

## Kept document

| Field | Type | Rule |
|---|---|---|
| `id` | UUID v4 | name of the file under `private/documents/`; read only through a row that names it |
| `name` | text | last part of the named path, secrets replaced, visible form |
| `format` | `markdown` or `html` | from the ending |
| `size` | integer | bytes of the kept copy |
| `copied_at` | time | when the office read the file |
| `fingerprint` | hex SHA-256 | of the kept copy |

One owner per document: a report of a needs-you item, or a confirmation item.

## Changes

- Needs-you item: the report gets `document` (nullable) and `choices` (list, 0 to 4, each 1 to 80 characters).
- Confirmation item: gets `document` (nullable).
- Migration `0009_needs_you_documents.sql` in the notification module adds the columns; old rows read as no document and no choice.

## Life

A change of a secret rewrites the file, the name, and the choices, and sets `size` and `fingerprint` again. A document is removed when its item leaves by any route, when a newer report for the person replaces its report, and at the start when no row names it. The office total is the sum of `size` of the rows.
