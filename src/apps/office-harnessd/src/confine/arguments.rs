// SPDX-License-Identifier: AGPL-3.0-or-later

//! The command lines of the shim and of its first process. Neither is in
//! `--help` or in the agent API: only the server starts them (0080 D3).

use std::ffi::OsString;
use std::path::PathBuf;

pub const ONLY_HIDDEN_FLAG: &str = "--only-hidden";
/// Names the one instructions file that the session reads (0106/FR-002).
pub const INSTRUCTIONS_FILE_FLAG: &str = "--instructions-file";
const PROBE_FLAG: &str = "--probe";
const PRINT_PROFILE_FLAG: &str = "--print-profile";
const DATA_FOLDER_FLAG: &str = "--data-folder";
const PID_FILE_FLAG: &str = "--pid-file";
const STATUS_SOCKET_FLAG: &str = "--status-socket";
const VERDICT_FD_FLAG: &str = "--verdict-fd";
const SYNC_FD_FLAG: &str = "--sync-fd";
const REPORT_FD_FLAG: &str = "--report-fd";
const USER_FLAG: &str = "--user";
const GROUP_FLAG: &str = "--group";
const PROGRAM_SEPARATOR: &str = "--";

/// `confine [--probe | --print-profile] --data-folder <d> [--pid-file <f>]
/// [--status-socket <s>] [--instructions-file <f>] [-- <program> <arguments>]`. `--print-profile` prints
/// the macOS sandbox profile of the data folder, for the smoke run of D4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShimArguments {
    pub is_probe: bool,
    pub prints_profile: bool,
    /// A program that must run hidden or not at all.
    pub only_hidden: bool,
    pub data_folder: PathBuf,
    pub pid_file: Option<PathBuf>,
    /// Where the shim tells the server how the session started.
    pub status_address: Option<OsString>,
    /// The instructions file of this session; the session sees no other.
    pub instructions_file: Option<PathBuf>,
    /// The pipe end on which the stage tells the shim its verdict.
    pub verdict_fd: Option<i32>,
    pub program: Vec<OsString>,
}

/// The first process inside the namespaces: how it talks to the shim and the
/// user it maps back for the program. The paths that it checks come on the
/// release pipe, not here: the command line of the first process is
/// readable inside the session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitArguments {
    pub is_probe: bool,
    pub sync_fd: i32,
    pub report_fd: i32,
    pub user: u32,
    pub group: u32,
    pub program: Vec<OsString>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ArgumentError {
    #[error("unknown argument {0}")]
    Unknown(String),
    #[error("{0} needs a value")]
    MissingValue(&'static str),
    #[error("{0} is not a number")]
    NotANumber(&'static str),
    #[error("{0} is required")]
    Required(&'static str),
    #[error("a session needs a program after --")]
    NoProgram,
}

impl ShimArguments {
    /// # Errors
    /// An unknown or incomplete argument, or a session without a program.
    pub fn parse(arguments: &[OsString]) -> Result<Self, ArgumentError> {
        let (options, program) = split_program(arguments);
        let mut parsed = Self {
            is_probe: false,
            prints_profile: false,
            only_hidden: false,
            data_folder: PathBuf::new(),
            pid_file: None,
            status_address: None,
            instructions_file: None,
            verdict_fd: None,
            program,
        };
        let mut options = options.iter();
        while let Some(option) = options.next() {
            match option.to_str() {
                Some(PROBE_FLAG) => parsed.is_probe = true,
                Some(ONLY_HIDDEN_FLAG) => parsed.only_hidden = true,
                Some(PRINT_PROFILE_FLAG) => parsed.prints_profile = true,
                Some(DATA_FOLDER_FLAG) => {
                    parsed.data_folder = value_of(&mut options, DATA_FOLDER_FLAG)?.into();
                }
                Some(PID_FILE_FLAG) => {
                    parsed.pid_file = Some(value_of(&mut options, PID_FILE_FLAG)?.into());
                }
                Some(STATUS_SOCKET_FLAG) => {
                    parsed.status_address = Some(value_of(&mut options, STATUS_SOCKET_FLAG)?);
                }
                Some(INSTRUCTIONS_FILE_FLAG) => {
                    parsed.instructions_file =
                        Some(value_of(&mut options, INSTRUCTIONS_FILE_FLAG)?.into());
                }
                Some(VERDICT_FD_FLAG) => {
                    parsed.verdict_fd = Some(number_of(&mut options, VERDICT_FD_FLAG)?);
                }
                _ => return Err(unknown(option)),
            }
        }
        if parsed.data_folder.as_os_str().is_empty() {
            return Err(ArgumentError::Required(DATA_FOLDER_FLAG));
        }
        let starts_a_session = !parsed.is_probe && !parsed.prints_profile;
        if starts_a_session && parsed.program.is_empty() {
            return Err(ArgumentError::NoProgram);
        }
        Ok(parsed)
    }
}

impl ShimArguments {
    /// The command line that `parse` reads back, without the subcommand.
    #[must_use]
    pub fn to_arguments(&self) -> Vec<OsString> {
        let mut arguments = Vec::new();
        if self.is_probe {
            arguments.push(PROBE_FLAG.into());
        }
        if self.only_hidden {
            arguments.push(ONLY_HIDDEN_FLAG.into());
        }
        arguments.push(DATA_FOLDER_FLAG.into());
        arguments.push(self.data_folder.clone().into_os_string());
        if let Some(path) = &self.pid_file {
            arguments.push(PID_FILE_FLAG.into());
            arguments.push(path.clone().into_os_string());
        }
        if let Some(address) = &self.status_address {
            arguments.push(STATUS_SOCKET_FLAG.into());
            arguments.push(address.clone());
        }
        if let Some(path) = &self.instructions_file {
            arguments.push(INSTRUCTIONS_FILE_FLAG.into());
            arguments.push(path.clone().into_os_string());
        }
        if let Some(descriptor) = self.verdict_fd {
            arguments.push(VERDICT_FD_FLAG.into());
            arguments.push(descriptor.to_string().into());
        }
        arguments.push(PROGRAM_SEPARATOR.into());
        arguments.extend(self.program.iter().cloned());
        arguments
    }
}

impl InitArguments {
    /// The command line that `parse` reads back, without the subcommand.
    #[must_use]
    pub fn to_arguments(&self) -> Vec<OsString> {
        let mut arguments = Vec::new();
        if self.is_probe {
            arguments.push(PROBE_FLAG.into());
        }
        for (flag, number) in [
            (SYNC_FD_FLAG, i64::from(self.sync_fd)),
            (REPORT_FD_FLAG, i64::from(self.report_fd)),
            (USER_FLAG, i64::from(self.user)),
            (GROUP_FLAG, i64::from(self.group)),
        ] {
            arguments.push(flag.into());
            arguments.push(number.to_string().into());
        }
        arguments.push(PROGRAM_SEPARATOR.into());
        arguments.extend(self.program.iter().cloned());
        arguments
    }

    /// # Errors
    /// An unknown, incomplete, or non-numeric argument.
    pub fn parse(arguments: &[OsString]) -> Result<Self, ArgumentError> {
        let (options, program) = split_program(arguments);
        let mut is_probe = false;
        let (mut sync_fd, mut report_fd, mut user, mut group) = (None, None, None, None);
        let mut options = options.iter();
        while let Some(option) = options.next() {
            match option.to_str() {
                Some(PROBE_FLAG) => is_probe = true,
                Some(SYNC_FD_FLAG) => sync_fd = Some(number_of(&mut options, SYNC_FD_FLAG)?),
                Some(REPORT_FD_FLAG) => {
                    report_fd = Some(number_of(&mut options, REPORT_FD_FLAG)?);
                }
                Some(USER_FLAG) => user = Some(number_of(&mut options, USER_FLAG)?),
                Some(GROUP_FLAG) => group = Some(number_of(&mut options, GROUP_FLAG)?),
                _ => return Err(unknown(option)),
            }
        }
        Ok(Self {
            is_probe,
            sync_fd: sync_fd.ok_or(ArgumentError::Required(SYNC_FD_FLAG))?,
            report_fd: report_fd.ok_or(ArgumentError::Required(REPORT_FD_FLAG))?,
            user: user.ok_or(ArgumentError::Required(USER_FLAG))?,
            group: group.ok_or(ArgumentError::Required(GROUP_FLAG))?,
            program,
        })
    }
}

/// The options before `--` and the program after it.
fn split_program(arguments: &[OsString]) -> (&[OsString], Vec<OsString>) {
    match arguments
        .iter()
        .position(|argument| argument == PROGRAM_SEPARATOR)
    {
        Some(at) => (&arguments[..at], arguments[at + 1..].to_vec()),
        None => (arguments, Vec::new()),
    }
}

fn value_of<'a>(
    options: &mut impl Iterator<Item = &'a OsString>,
    flag: &'static str,
) -> Result<OsString, ArgumentError> {
    options
        .next()
        .cloned()
        .ok_or(ArgumentError::MissingValue(flag))
}

fn number_of<'a, T: std::str::FromStr>(
    options: &mut impl Iterator<Item = &'a OsString>,
    flag: &'static str,
) -> Result<T, ArgumentError> {
    value_of(options, flag)?
        .to_str()
        .and_then(|text| text.parse().ok())
        .ok_or(ArgumentError::NotANumber(flag))
}

fn unknown(option: &OsString) -> ArgumentError {
    ArgumentError::Unknown(option.to_string_lossy().into_owned())
}

#[cfg(test)]
#[path = "arguments.tests.rs"]
mod tests;
