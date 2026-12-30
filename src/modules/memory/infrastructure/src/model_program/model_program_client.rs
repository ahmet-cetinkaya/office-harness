// SPDX-License-Identifier: AGPL-3.0-or-later

use memory_domain::{MeaningVector, ModelAddress, ModelProgram, Offer, Reach};
use serde_json::{Value, json};

use super::answers::{
    can_embed, lm_studio_models, ollama_models, other_models, runs_elsewhere, vectors,
};
use super::connection::{Answer, ProgramFault, Resolver, ask};

const OLLAMA_MODELS: &str = "/api/tags";
const OLLAMA_MODEL: &str = "/api/show";
const LM_STUDIO_MODELS: &str = "/api/v1/models";
const OTHER_MODELS: &str = "/v1/models";
const EMBEDDINGS: &str = "/v1/embeddings";

/// Texts for one model.
pub struct VectorRequest<'request> {
    pub address: &'request ModelAddress,
    /// What the person confirmed. No text goes farther.
    pub confirmed: Reach,
    pub model: &'request str,
    pub texts: &'request [String],
    /// The length of the vectors that the office has.
    pub kept_length: Option<usize>,
}

/// Talks to model programs. The caller sets the time limit of a request; a
/// drop of the future ends it.
#[derive(Clone)]
pub struct ModelProgramClient {
    resolver: Resolver,
}

impl ModelProgramClient {
    #[must_use]
    pub fn new(resolver: Resolver) -> Self {
        Self { resolver }
    }

    /// The program at the address and its models that can embed. No text of
    /// the office goes out.
    ///
    /// # Errors
    /// The address, or `Unreachable` when no model program answers.
    pub async fn offer(
        &self,
        address: &ModelAddress,
        confirmed: Option<Reach>,
    ) -> Result<Offer, ProgramFault> {
        let target = (address, confirmed);
        let answer = self.get(target, OLLAMA_MODELS).await?;
        let reach = answer.reach;
        let offer = |program, models| Offer {
            program,
            reach,
            models,
        };
        if let Some(listed) = readable(&answer).and_then(ollama_models) {
            let mut models = Vec::new();
            for listed in listed {
                let is_offered = match listed.can_embed {
                    Some(can_embed) => can_embed,
                    None => self.can_embed(target, &listed.model.name).await?,
                };
                if is_offered {
                    models.push(listed.model);
                }
            }
            return Ok(offer(ModelProgram::Ollama, models));
        }
        let answer = self.get(target, LM_STUDIO_MODELS).await?;
        if let Some(models) = readable(&answer).and_then(lm_studio_models) {
            return Ok(offer(ModelProgram::LmStudio, models));
        }
        let answer = self.get(target, OTHER_MODELS).await?;
        readable(&answer)
            .and_then(other_models)
            .map(|models| offer(ModelProgram::Other, models))
            .ok_or(ProgramFault::Unreachable)
    }

    /// A vector for each text, in their order; none for a text that the model
    /// could not place while it placed others.
    ///
    /// # Errors
    /// Why the office uses nothing of the answer.
    pub async fn vectors(
        &self,
        request: &VectorRequest<'_>,
    ) -> Result<Vec<Option<MeaningVector>>, ProgramFault> {
        let body = json!({"model": request.model, "input": request.texts});
        let target = (request.address, Some(request.confirmed));
        let answer = ask(&self.resolver, target, EMBEDDINGS, Some(&body)).await?;
        let body = readable(&answer).ok_or(ProgramFault::Unusable)?;
        vectors(body, request.texts.len(), request.kept_length)
    }

    async fn get(
        &self,
        target: (&ModelAddress, Option<Reach>),
        path: &str,
    ) -> Result<Answer, ProgramFault> {
        ask(&self.resolver, target, path, None).await
    }

    /// Asks an older Ollama about one model.
    async fn can_embed(
        &self,
        target: (&ModelAddress, Option<Reach>),
        model: &str,
    ) -> Result<bool, ProgramFault> {
        let body = json!({"model": model});
        let answer = ask(&self.resolver, target, OLLAMA_MODEL, Some(&body)).await?;
        Ok(readable(&answer)
            .is_some_and(|shown| can_embed(shown) == Some(true) && !runs_elsewhere(shown)))
    }
}

fn readable(answer: &Answer) -> Option<&Value> {
    answer.body.as_ref().filter(|_| answer.is_ok)
}
