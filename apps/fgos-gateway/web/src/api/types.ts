// Types mirrored from docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml (tsk-yo0
// scope: "KHÔNG tự mô tả lại endpoint" -- every shape here traces to a
// specific path in that contract, never invented independently.

export interface Envelope<T> {
  contract: 'fgos.v1'
  generated_at: string
  data_hash: string
  data: T
}

// GET /state/digest -- the one response with no `data` field
// (fgos-gateway-api-v1.yaml:403-429).
export interface DigestEnvelope {
  contract: 'fgos.v1'
  generated_at: string
  data_hash: string
}

// components.schemas.ErrorEnvelope (fgos-gateway-api-v1.yaml:663-689) --
// the closed category taxonomy CTR001 defines. Branch on `category` only,
// never on `message`.
export type ErrorCategory =
  | 'precondition'
  | 'conflict'
  | 'validation'
  | 'corrupt-log'
  | 'lock-timeout'
  | 'session-fail'
  | 'merge-fail'
  | 'busy'
  | 'unexpected'

export interface ErrorEnvelope {
  category: ErrorCategory
  message?: string
  exitCode?: number
}

// components.schemas.WorkItem (fgos-gateway-api-v1.yaml:630-652).
export interface WorkItem {
  id: string
  title: string
  description?: string
  kind: string
  status: string
  workflowStep?: string
  size?: string
  rigor?: string
  risk?: string
  domain?: string
  parent?: string | null
  deps?: string[]
  footprint?: string[]
  verify?: string
  docsRef?: string | null
}

// components.schemas.WorkDetail (fgos-gateway-api-v1.yaml) -- GET
// /work/{id}'s real `data` shape (tsk-4id).
export interface GatesInfo {
  ask?: string
  askHistory?: string[]
  answer?: string
  statusAtAsk?: string
}

export interface Decision {
  text: string
  rationale?: string
  source: string
  id: string
  ts: string
  kind?: string
}

export interface SettlementEntry {
  kind: string
  role: string
  ts: string
  detail: string | null
  id: string
}

export interface Settlement {
  count: number
  recent: SettlementEntry[]
}

// The human gate door's state of the item (`fgos show`'s `gate`), display only:
// each pending gate names the owner question that asks it, each grant its
// source (`policy` or `answer`), the answer's route and when.
export interface GatePending {
  ref: string
  askId: string
}

export interface GateGrant {
  ref: string
  source: string
  askId?: string
  via?: string
  at: string
}

export interface GateState {
  pending: GatePending[]
  granted: GateGrant[]
}

export interface WorkDetail {
  work: WorkItem
  discovery?: unknown[]
  decisions?: Decision[]
  gates?: GatesInfo
  gate?: GateState
  outcome?: unknown
  friction?: unknown
  settlement?: Settlement
  learning?: unknown
}

// GET /work/{id}/docs's own data shape (fgos-gateway-api-v1.yaml, tsk-4id).
export interface WorkDocsData {
  docsRef: string | null
  contextMd: string | null
  planMd: string | null
  narrativeMissing?: boolean
}

// components.schemas.Session (fgos-gateway-api-v1.yaml:654-661).
export interface Session {
  sessionId: string
  worktree: string
  branch: string
  item?: string | null
}

// components.schemas.Page (fgos-gateway-api-v1.yaml:622-628).
export interface Page {
  nextCursor?: string | null
}

// GET /work's own data shape (fgos-gateway-api-v1.yaml:139-146): a map
// keyed by id, NOT an array -- distinct from /ready below.
export interface ListWorkData extends Page {
  work: Record<string, WorkItem>
}

// GET /ready's data (`fgos backlog query ready`): row ids.
export interface ListReadyData {
  ready: string[]
}

// GET /rollup/{id}'s data (`fgos backlog query goal <id>`): row ids.
export interface RollupData {
  scope: string[]
}

// GET /graph's data (`fgos backlog query order`).
export interface GraphData {
  layers: string[][]
  cyclic: boolean
  cycleMembers: string[]
}

// GET /sessions/{sessionId}/slots (fgos-gateway-api-v1.yaml:505-521).
export interface SessionSlotsData {
  lanes: {
    // null when the pool is unarmed and has no ceiling
    ceiling: number | null
    live: number
    free: number | null
    seats: Array<{ k: string; held: boolean }>
  }
}

export interface ListWorkParams {
  status?: string
  step?: string
  all?: boolean
  cursor?: string
  limit?: number
}

// GET /questions (fgos-gateway-api-v1.yaml): the owner-question store's open questions plus the
// Work layer's `fgos ask` items and gates, as `fgos questions --json` lists them.
export interface StoreQuestionRow {
  id: string
  state: string
  headline: string
  blocks: string
  stage: string
  ref: string
  askedAt: string
  age: string
  asker: { handle: string; roles: string[] }
  recommended: string | null
  answerCommand?: string
}

export interface WorkAskRow {
  ref: string
  title?: string
  question: string
  answerDoor: string
}

export interface WorkGateRow {
  ref: string
  question: string
  answerDoor: string
}

export interface QuestionsWork {
  gates?: WorkGateRow[]
  asks?: WorkAskRow[]
  // Set when the Work layer could not be read; the store questions still list.
  unavailable?: string
}

export interface ListQuestionsData {
  needsYou: number
  questions: StoreQuestionRow[]
  work?: QuestionsWork
}

// GET /questions/{id}: one question in full.
export interface QuestionOptionDetail {
  label: string
  does: string
  gain: string
  harm: string
  cost: string
  recommended?: boolean
}

export interface QuestionDetail {
  state: string
  asked: {
    id: string
    headline: string
    blocks: string
    parts: {
      what: string
      cause: string
      options: QuestionOptionDetail[]
      recommendation: string
      scope: { allows: string; forbids: string }
    }
  }
}

export interface GetQuestionData {
  question: QuestionDetail
}

export interface AnswerQuestionBody {
  option?: string
  text?: string
}
