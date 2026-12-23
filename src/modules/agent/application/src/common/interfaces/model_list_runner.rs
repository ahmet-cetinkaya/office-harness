// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::common::models::{ListedModel, ModelListFailure, ModelListProgram};

/// Asks a program for its models with its fixed list command, in the home
/// folder of the person, without input and without the office's credentials
/// (0103/FR-007). The output stays inside the runner.
pub trait ModelListRunner: Send + Sync {
    /// `variables` are added to the login environment.
    ///
    /// # Errors
    /// Why the program gave no list.
    fn run(
        &self,
        program: ModelListProgram,
        variables: &[(String, String)],
    ) -> Result<Vec<ListedModel>, ModelListFailure>;
}
