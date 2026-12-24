Plan: check which of 17 funcs exist in cobol/, add missing ones with tests; start by reading AGENTS.md and cobol/ layout.
Found: cobol/ calls C directly; replay.cob replays tests/fixtures only. Plan: new cobol/test/replay_extra.cob replaying tests/data/*.tsv for the 17 funcs + README/docs/CHANGELOG.
replay_data.cob passes except 2 embedded error rows; investigating
replay_data.cob green (66396 values). committed. next: lattice_criterion, cbc, discrepancies
cbc+criterion replay green (45s). next discrepancy sets
