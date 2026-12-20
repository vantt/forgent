---
strategicThemes:
  - {id: GA, rank: 1, status: active, review: 2027-03-20, title: "thông + nhanh"}
  - {id: GB, rank: 2, status: active, review: 2027-03-20, title: "ổn định"}
  - {id: GC, rank: 3, status: active, review: 2027-03-20, title: "tự chủ"}
  - {id: GD, rank: 4, status: active, review: 2027-03-20, title: "ranh giới component"}
  - {id: GF, rank: 5, status: active, review: 2027-03-20, title: "phục vụ project khác"}
  - {id: GE, rank: 6, status: active, review: 2027-03-20, title: "đa nền tảng"}
---

# Strategic themes of fgOS

The directions that rank every goal of this project, in the owner's order. The list above is read by machines
(`fgos backlog set <goal> --strategic-theme <id>` accepts only an id on it); the sections below keep the owner's
words with their date and source. Format and rules: `docs/platform/project-direction/spec.md`. This file holds no
operational order; operating orders live in `plans/standing-orders.md`.

Who writes: whichever session the owner is speaking to, only the owner's words, with date and source. A change of
order or status is the owner's, and moves the review date.

## GA: thông + nhanh (rank 1)

Land, merge slot, release, gate, disk and RAM flow without blockage, and work is fast. Owner order of 2026-12-07
10:40 (`plans/standing-orders.md`): "cứ một cái làm xong là thêm một thứ về tắt nghẽn được giải tỏa, sự ổn định và
tốc độ được tăng thêm, tính năng có thể đợi sau." Settled as theme 1 in `ds-paus4buons` (D2), 2026-12-20.

## GB: ổn định (rank 2)

The running system stays stable: seats, accounts, sessions and heads do not fail for platform reasons. Owner order
of 2026-12-06 07:27 (`plans/standing-orders.md`): "ưu tiên giảm nghẽn, ổn định và cải thiện tốc độ trước." Settled
in `ds-paus4buons` (D2), 2026-12-20.

## GC: tự chủ (rank 3)

Lead, head, Miu and supervisor act on their own, with less bureaucracy and less asking. Owner's words in round 3 of
`ds-h3mryszto4`; settled in `ds-paus4buons` (D2), 2026-12-20.

## GD: ranh giới component (rank 4)

Component boundaries are clear, core hardcodes no domain, the harness keeps stability and correctness, and
deterministic tools come with a mechanism to fill in doctrine. Owner order of 2026-12-05 18:50
(`plans/standing-orders.md`) and round 3 of `ds-h3mryszto4`; settled in `ds-paus4buons` (D2), 2026-12-20.

## GF: phục vụ project khác (rank 5)

fgOS exists to build other projects and run business workflows (D-ADR0035 (fgOS serves other projects and business workflows, not itself)). Owner order of 2026-12-04 12:20
(`plans/standing-orders.md`, step 3, "Back to other projects"); settled in `ds-paus4buons` (D2), 2026-12-20.

## GE: đa nền tảng (rank 6)

fgOS runs across platforms. Owner's words in round 3 of `ds-h3mryszto4`; settled in `ds-paus4buons` (D2),
2026-12-20.
