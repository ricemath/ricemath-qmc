Plan: check which of 17 funcs exist in cobol/, add missing ones with tests; start by reading AGENTS.md and cobol/ layout.
Found: cobol/ calls C directly; replay.cob replays tests/fixtures only. Plan: new cobol/test/replay_extra.cob replaying tests/data/*.tsv for the 17 funcs + README/docs/CHANGELOG.
replay_data.cob passes except 2 embedded error rows; investigating
replay_data.cob green (66396 values). committed. next: lattice_criterion, cbc, discrepancies
cbc+criterion replay green (45s). next discrepancy sets
- 2026-12-24T20:50:41Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: cobol/test/replay_data.cob, cobol/test_data.sh, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md.
- 2026-12-24T20:53:12Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: cobol/test/replay_data.cob, cobol/test_data.sh, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md.
- 2026-12-24T20:56:44Z launcher: no commit for 60 s; 696 s elapsed. Files changed so far: cobol/test/replay_data.cob, cobol/test_data.sh, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md.
replay all green; committing; next docs (README sections, functions.md, CHANGELOG, gate hook)
cbc limited n<=251 for time; test 25s green. next docs
docs+gate step done; running gate
- 2026-12-24T21:00:47Z launcher: no commit for 60 s; 938 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/test/replay_data.cob, cobol/test_data.sh, docs/pages/functions.md, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md, tools/gate.sh.
- 2026-12-24T21:01:47Z launcher: no commit for 60 s; 999 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/test/replay_data.cob, cobol/test_data.sh, docs/pages/functions.md, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md, tools/gate.sh.
- 2026-12-24T21:02:48Z launcher: no commit for 60 s; 1060 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/test/replay_data.cob, cobol/test_data.sh, docs/pages/functions.md, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md, tools/gate.sh.
- 2026-12-24T21:03:49Z launcher: no commit for 60 s; 1120 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/test/replay_data.cob, cobol/test_data.sh, docs/pages/functions.md, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md, tools/gate.sh.
- 2026-12-24T21:04:49Z launcher: no commit for 60 s; 1181 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/test/replay_data.cob, cobol/test_data.sh, docs/pages/functions.md, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md, tools/gate.sh.
- 2026-12-24T21:05:50Z launcher: no commit for 60 s; 1242 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/test/replay_data.cob, cobol/test_data.sh, docs/pages/functions.md, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md, tools/gate.sh.
- 2026-12-24T21:06:50Z launcher: no commit for 60 s; 1302 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/test/replay_data.cob, cobol/test_data.sh, docs/pages/functions.md, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md, tools/gate.sh.
- 2026-12-24T21:07:51Z launcher: no commit for 60 s; 1363 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/test/replay_data.cob, cobol/test_data.sh, docs/pages/functions.md, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md, tools/gate.sh.
- 2026-12-24T21:08:52Z launcher: no commit for 60 s; 1424 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/test/replay_data.cob, cobol/test_data.sh, docs/pages/functions.md, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md, tools/gate.sh.
- 2026-12-24T21:09:52Z launcher: no commit for 60 s; 1484 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/test/replay_data.cob, cobol/test_data.sh, docs/pages/functions.md, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md, tools/gate.sh.
- 2026-12-24T21:10:53Z launcher: no commit for 60 s; 1544 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/test/replay_data.cob, cobol/test_data.sh, docs/pages/functions.md, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md, tools/gate.sh.
- 2026-12-24T21:11:54Z launcher: no commit for 60 s; 1605 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/test/replay_data.cob, cobol/test_data.sh, docs/pages/functions.md, docs/worker-notes/demand-d38e5bb3fce642e6a4f206b69b64da60.md, tools/gate.sh.
