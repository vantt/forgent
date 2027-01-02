//! The work-item events as a release without row text and widens reads them: the three structs that gained fields,
//! copied as they were before, under the same enum. The other payloads did not change and are the crate's own.

use fgos_work_item::model::event::{
    ArtifactClaimReleased, ArtifactClaimSet, ArtifactStatusSet, CeilingSet, Envelope, GoalListSet,
    Imported, Intent, LayerCSet, LinkChange, Links, Origin, StageSet, StatusSet,
};
use fgos_work_item::model::value::ValueFacts;
use serde::{Deserialize, Deserializer, Serialize};

fn nullable<'de, D, T>(d: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(d).map(Some)
}

#[derive(Serialize, Deserialize)]
pub struct Created {
    pub id: String,
    pub title: String,
    pub domain: String,
    #[serde(rename = "workType")]
    pub work_type: String,
    pub priority: String,
    pub area: String,
    pub status: String,
    #[serde(default, rename = "statusB", skip_serializing_if = "Option::is_none")]
    pub status_b: Option<String>,
    #[serde(default, rename = "statusC", skip_serializing_if = "Option::is_none")]
    pub status_c: Option<String>,
    #[serde(rename = "statusCategory")]
    pub status_category: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workflow: Option<String>,
    #[serde(
        default,
        rename = "workflowDigest",
        skip_serializing_if = "Option::is_none"
    )]
    pub workflow_digest: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    #[serde(default, rename = "goalRank", skip_serializing_if = "Option::is_none")]
    pub goal_rank: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceiling: Option<String>,
    #[serde(
        default,
        rename = "parkReason",
        skip_serializing_if = "Option::is_none"
    )]
    pub park_reason: Option<String>,
    #[serde(default, rename = "notBefore", skip_serializing_if = "Option::is_none")]
    pub not_before: Option<String>,
    #[serde(default, rename = "waitingOn", skip_serializing_if = "Option::is_none")]
    pub waiting_on: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<Origin>,
    pub created: String,
    #[serde(default, rename = "createdBy", skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

#[derive(Serialize, Deserialize)]
pub struct FactsSet {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(default, rename = "workType", skip_serializing_if = "Option::is_none")]
    pub work_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    #[serde(
        default,
        rename = "parkReason",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub park_reason: Option<Option<String>>,
    #[serde(
        default,
        rename = "notBefore",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub not_before: Option<Option<String>>,
    #[serde(
        default,
        rename = "waitingOn",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub waiting_on: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Box<ValueFacts>>,
    #[serde(
        default,
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub host: Option<Option<String>>,
    #[serde(
        default,
        rename = "preferHost",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub prefer_host: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub intent: Option<Option<Intent>>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

#[derive(Serialize, Deserialize)]
pub struct ArtifactHostSet {
    #[serde(rename = "ref")]
    pub artifact: String,
    #[serde(
        default,
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub host: Option<Option<String>>,
    #[serde(
        default,
        rename = "preferHost",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub prefer_host: Option<Option<String>>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Event {
    #[serde(rename = "work-item.created")]
    Created(Box<Created>),
    #[serde(rename = "work-item.status-set")]
    StatusSet(StatusSet),
    #[serde(rename = "work-item.stage-set")]
    StageSet(StageSet),
    #[serde(rename = "work-item.layer-c-set")]
    LayerCSet(LayerCSet),
    #[serde(rename = "work-item.link-added")]
    LinkAdded(LinkChange),
    #[serde(rename = "work-item.link-removed")]
    LinkRemoved(LinkChange),
    #[serde(rename = "work-item.goal-list-set")]
    GoalListSet(GoalListSet),
    #[serde(rename = "work-item.ceiling-set")]
    CeilingSet(CeilingSet),
    #[serde(rename = "work-item.facts-set")]
    FactsSet(FactsSet),
    #[serde(rename = "work-item.imported")]
    Imported(Imported),
    #[serde(rename = "work-item.artifact-status-set")]
    ArtifactStatusSet(ArtifactStatusSet),
    #[serde(rename = "work-item.artifact-claim-set")]
    ArtifactClaimSet(ArtifactClaimSet),
    #[serde(rename = "work-item.artifact-claim-released")]
    ArtifactClaimReleased(ArtifactClaimReleased),
    #[serde(rename = "work-item.artifact-host-set")]
    ArtifactHostSet(ArtifactHostSet),
}

/// `event` as the older release holds it: read into its structs, which drop what they do not know.
pub fn downgraded(event: &fgos_work_item::Event) -> fgos_work_item::Event {
    let wire = serde_json::to_value(event).unwrap();
    let old: Event = serde_json::from_value(wire).unwrap();
    serde_json::from_value(serde_json::to_value(old).unwrap()).unwrap()
}
