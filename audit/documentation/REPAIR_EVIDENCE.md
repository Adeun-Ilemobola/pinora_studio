# Repair evidence

Authorized by user section 0; Phase 0 recorded before product modifications.
Source baseline 94631d5991f55f411e51d29b274c9e94d03ae3f0; uncommitted changes,
Studio 0.1.0, no release candidate. Canonical statuses: ISSUE_REGISTER.md.

| Issue → requirement | Implementation | Actual verification |
| --- | --- | --- |
| ISS-0001 → REQ-0001 | discovery registry_path/read_registry/load_at; child environment inherited | corrupt/missing registry tests; native isolated registry view |
| ISS-0002 → REQ-0003/4 | worker handshake, Windows Job Object, concurrent bounded stream drain, receipt sequencing, store summaries, cross-instance runner lease; workspace listener scope | Rust exit-after-Finished, no terminal event, spawn error, >550kB stderr, late lines, duplicate starts/lease and descendant stop; real native 259-line creation and export |
| ISS-0003 → REQ-0001/6/7 | local metadata ancestor discovery, UUID verification, normalized location key, capability/source inspection and copy warnings | moved/absolute/missing/incomplete/invalid/duplicate UUID/name/generic tests; native architecture |
| ISS-0004 → REQ-0004 | shared name rules at both boundaries; native path existence; source/ref exclusion; canceled dialog preserves form | 3-character/boundary/reserved naming tests; argument tests; UI cancellation; actual native local creation |
| ISS-0005 → REQ-0003/4 | Zod nullable/omitted detail; unknown total indeterminate; clamped known value; malformed stdout remains log | Rust/TS progress tests, UI unknown total, real native events |
| ISS-0006 → REQ-0006/7 | native executable resolution and argv; scoped project opening; shell removed | source/argument inspection and verified-path tests; live editor launch not executed |
| ISS-0007 → REQ-0006/8/11 | real typed workflows, diagnostics and accurate README; unsupported flash omitted | allowlist tests, native current-CLI diagnostics/create; UI supported states; no fake hardware or health controls |

Feature trace: REQ-0002 atomic backup/recovery tested in Rust; REQ-0005 portfolio,
command/search and theme layouts tested in UI; REQ-0009 notes/tasks/collections
persisted independently in Rust and frontend reload tests; REQ-0010 visual and
keyboard evidence under test/runs; REQ-0011 version parity script passes.

Final gate: verify-d8aa5bd141974e9c94bdf7bcafd90c3f (11 Rust tests, 5 frontend tests,
production frontend/native, fmt, strict Clippy, version parity). UI suite: 21 checks,
no page errors. Native execution/screenshot/export evidence is separate from the
labeled browser synthetic fixture. All remaining limits are in TEST_REPORT.md.
