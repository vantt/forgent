//! Adapters of two ports onto the agent context engine: the compiled rule set read and verified by its reader, and
//! its when-keys registry with the live values of a `ValueSource`. Both are pure: the host passes the bytes and the
//! value source.

use crate::ports::{FactRegistry, OutsideLoad, Rule, RuleOrigin, RuleSet, ShippedMerge, ValueType};
use crate::request::{Refusal, RefusalCode};
use fgos_agent_context_engine::outside::Load;
use fgos_agent_context_engine::rule::Kind;
use fgos_agent_context_engine::set::EffectiveSet;
use fgos_agent_context_engine::when_keys::{registry, KeySource, ValueSource};

/// The effective rule set, verified by the agent context engine's reader (versions, shape, digest).
pub struct AceRules {
    digest: String,
    rules: Vec<Rule>,
    shipped: Option<ShippedMerge>,
}

impl AceRules {
    /// Reads `.fgos/instructions/effective/rules.json` bytes; a set the reader refuses is `start-rule-set-invalid`.
    pub fn read(bytes: &[u8]) -> Result<AceRules, Refusal> {
        let set = EffectiveSet::read(bytes).map_err(|refusal| {
            Refusal::new(
                RefusalCode::StartRuleSetInvalid,
                &format!("{}: {}", refusal.code.as_str(), refusal.message),
            )
        })?;
        let rules = set
            .rules
            .into_iter()
            .map(|r| Rule {
                id: r.id,
                owner: r.owner,
                kind: r.kind,
                body: r.body,
                when: r.when,
                origin: r.origin.map(|o| RuleOrigin {
                    tool: o.tool,
                    version: o.version,
                    digest: o.digest,
                    load: match o.load {
                        Load::Inline => OutsideLoad::Inline,
                        Load::Skill => OutsideLoad::Skill,
                        Load::Off => OutsideLoad::Off,
                    },
                    job: o.job,
                    held_path: o.held_path,
                    requires_tool: o.requires_tool,
                }),
            })
            .collect();
        Ok(AceRules {
            digest: set.digest,
            rules,
            shipped: None,
        })
    }

    /// The set of a project that compiled none: no rules, the digest of the empty set.
    pub fn empty() -> AceRules {
        AceRules {
            digest: EffectiveSet::new(Vec::new()).digest,
            rules: Vec::new(),
            shipped: None,
        }
    }

    /// The release's shipped core set merged under this project set. An id in one set only is kept. An id in both
    /// follows the engine's replacement rule: the project's copy replaces the shipped one only as the platform's own
    /// (owner `core`, not outside text) with the same kind and `when:`, so no narrower owner, weaker kind or
    /// narrower `when:` ever drops a shipped rule; otherwise the shipped rule stays and the project's is left out.
    /// Both cases are listed for the record. The result is in kind order, each kind keeping the project's order.
    pub fn with_shipped(mut self, shipped: AceRules) -> AceRules {
        let mut merge = ShippedMerge {
            digest: shipped.digest,
            ..ShippedMerge::default()
        };
        for rule in shipped.rules {
            match self.rules.iter_mut().find(|own| own.id == rule.id) {
                None => self.rules.push(rule),
                Some(own) if *own == rule => {}
                Some(own)
                    if own.owner == "core"
                        && own.origin.is_none()
                        && own.kind == rule.kind
                        && own.when == rule.when =>
                {
                    merge.replaced.push(rule.id);
                }
                Some(own) => {
                    merge.refused.push(rule.id.clone());
                    *own = rule;
                }
            }
        }
        self.rules
            .sort_by_key(|rule| Kind::parse(&rule.kind).map(Kind::rank));
        self.shipped = Some(merge);
        self
    }
}

impl RuleSet for AceRules {
    fn digest(&self) -> &str {
        &self.digest
    }
    fn rules(&self) -> &[Rule] {
        &self.rules
    }
    fn shipped(&self) -> Option<&ShippedMerge> {
        self.shipped.as_ref()
    }
}

/// The when-keys registry: a key's value type and static values from the registry, its live values from `live`.
pub struct AceFacts<'a> {
    live: &'a dyn ValueSource,
}

impl<'a> AceFacts<'a> {
    pub fn new(live: &'a dyn ValueSource) -> AceFacts<'a> {
        AceFacts { live }
    }
}

impl FactRegistry for AceFacts<'_> {
    fn value_type(&self, key: &str) -> Option<ValueType> {
        registry().get(key).map(|k| {
            if k.value_type == "enum" {
                ValueType::Enum
            } else {
                ValueType::String
            }
        })
    }
    fn allowed(&self, key: &str) -> Option<Vec<String>> {
        match &registry().get(key)?.source {
            KeySource::Static(values) => Some(values.clone()),
            KeySource::Live(_) => self.live.values(key),
        }
    }
}
