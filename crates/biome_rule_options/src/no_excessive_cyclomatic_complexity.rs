use biome_deserialize_macros::{Deserializable, Merge};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Deserializable, Merge, Eq, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct NoExcessiveCyclomaticComplexityOptions {
    /// The maximum cyclomatic complexity that is allowed.
    #[serde(skip_serializing_if = "Option::<_>::is_none")]
    pub max_allowed_complexity: Option<u32>,

    /// The cyclomatic complexity variant used to score `switch` statements.
    #[serde(skip_serializing_if = "Option::<_>::is_none")]
    pub variant: Option<CyclomaticComplexityVariant>,
}

impl NoExcessiveCyclomaticComplexityOptions {
    pub const DEFAULT_MAX_ALLOWED_COMPLEXITY: u32 = 20;

    /// Returns [`Self::max_allowed_complexity`] if it is set.
    /// Otherwise, returns [`Self::DEFAULT_MAX_ALLOWED_COMPLEXITY`].
    ///
    /// A maximum of `0` is meaningful and reports every scope, because the
    /// lowest possible cyclomatic complexity is `1`.
    pub fn max_allowed_complexity(&self) -> u32 {
        self.max_allowed_complexity
            .unwrap_or(Self::DEFAULT_MAX_ALLOWED_COMPLEXITY)
    }

    /// Returns [`Self::variant`] if it is set.
    /// Otherwise, returns [`CyclomaticComplexityVariant::default`].
    pub fn variant(&self) -> CyclomaticComplexityVariant {
        self.variant.unwrap_or_default()
    }
}

/// Selects how a `switch` statement contributes to cyclomatic complexity.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Deserializable, Merge, Eq, PartialEq, Serialize,
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum CyclomaticComplexityVariant {
    /// McCabe-style cyclomatic complexity: every `case` clause other than
    /// `default` adds one, matching ESLint's `"classic"` variant.
    #[default]
    Classic,
    /// The whole `switch` adds one, matching ESLint's `"modified"` variant.
    /// This counts fewer branches for a large `switch` than classic scoring.
    Modified,
}
