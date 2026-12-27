// SPDX-License-Identifier: AGPL-3.0-or-later

//! Backup module use cases: the export of the office as one text (prepare,
//! chunk, done, cancel), the check and preview of an import file, and the
//! slots that hold a file in memory between requests. The reads, the write,
//! the rules, the action record, and the clock are ports; the host app and the
//! infrastructure crate provide them.

mod error;
mod export_service;
mod import_result;
mod import_service;
mod memory_summary;
mod name_collision;
mod notice;
mod ports;
mod preview;
mod slots;

pub use error::BackupError;
pub use export_service::{ExportChunk, ExportDone, ExportPrepared, ExportService};
pub use import_result::{
    AgentEnvironment, AgentHeld, HeldBy, ImportResult, LinksNotCarried, NotCarriedLink, ScheduleOff,
};
pub use import_service::{CheckedImport, ImportService};
pub use memory_summary::{MemoryLeftOut, MemorySummary};
pub use notice::ExportNotice;
pub use ports::{
    BackupRecorder, OfficeRead, OfficeRules, OfficeSnapshot, OfficeWriter, WriteOutcome,
};
pub use preview::{
    Preview, PreviewAgent, PreviewCounts, PreviewHold, PreviewMemory, PreviewProject,
    PreviewSchedule, PreviewSetting, PreviewTarget, PreviewTemplate,
};
pub use slots::{ImportSlot, ImportSlotContent, SLOT_LIFETIME, SlotClock, SlotHolder};
