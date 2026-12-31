# Performance results

Rows are added by `scripts/perf.sh` before every release (see [README.md](README.md)). Times in milliseconds; compare rows of the
same machine and of the same test project (its SHA-256).

| Day | Program | Measure | ms | What | Machine | Project |
|-----|---------|---------|----|------|---------|---------|
| 2026-11-27 | LightCreator v1.0.0 (+ preview on the work area) | open | 59 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | LightCreator v1.0.0 (+ preview on the work area) | gcode | 1033233 | 6 faces, 98415 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | LightCreator v1.0.0 (+ preview on the work area) | preview | 53471 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | MillCreator v1.0.0 (+ preview on the work area) | open | 62 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | MillCreator v1.0.0 (+ preview on the work area) | gcode | 236369 | 6 faces, 66012 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | MillCreator v1.0.0 (+ preview on the work area) | preview | 52504 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | PenCreator v1.0.0 (+ preview on the work area) | open | 33 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | PenCreator v1.0.0 (+ preview on the work area) | gcode | 236 | 1 faces, 3327 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | PenCreator v1.0.0 (+ preview on the work area) | preview | 6 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | LightCreator v1.0.0 + only the work area in the G-code, base v2.9.6 | open | 82 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | LightCreator v1.0.0 + only the work area in the G-code, base v2.9.6 | gcode | 494 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | LightCreator v1.0.0 + only the work area in the G-code, base v2.9.6 | preview | 3479 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | MillCreator v1.0.0 + only the work area in the G-code, base v2.9.6 | open | 84 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | MillCreator v1.0.0 + only the work area in the G-code, base v2.9.6 | gcode | 619 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | MillCreator v1.0.0 + only the work area in the G-code, base v2.9.6 | preview | 3846 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | PenCreator v1.0.0 + only the work area in the G-code, base v2.9.6 | open | 44 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | PenCreator v1.0.0 + only the work area in the G-code, base v2.9.6 | gcode | 20 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | PenCreator v1.0.0 + only the work area in the G-code, base v2.9.6 | preview | 6 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | LightCreator v1.1.0 (release, base v2.9.7) | open | 76 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | LightCreator v1.1.0 (release, base v2.9.7) | gcode | 467 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | LightCreator v1.1.0 (release, base v2.9.7) | preview | 3306 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | MillCreator v1.1.0 (release, base v2.9.7) | open | 75 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | MillCreator v1.1.0 (release, base v2.9.7) | gcode | 645 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | MillCreator v1.1.0 (release, base v2.9.7) | preview | 3823 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | PenCreator v1.1.0 (release, base v2.9.7) | open | 44 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | PenCreator v1.1.0 (release, base v2.9.7) | gcode | 20 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-27 | PenCreator v1.1.0 (release, base v2.9.7) | preview | 6 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-28 | LightCreator v1.1.1 (release, base v2.9.9) | open | 69 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-28 | LightCreator v1.1.1 (release, base v2.9.9) | gcode | 528 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-28 | LightCreator v1.1.1 (release, base v2.9.9) | preview | 3760 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-28 | MillCreator v1.1.1 (release, base v2.9.9) | open | 72 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-28 | MillCreator v1.1.1 (release, base v2.9.9) | gcode | 686 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-28 | MillCreator v1.1.1 (release, base v2.9.9) | preview | 4311 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-28 | PenCreator v1.1.1 (release, base v2.9.9) | open | 64 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-28 | PenCreator v1.1.1 (release, base v2.9.9) | gcode | 21 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-28 | PenCreator v1.1.1 (release, base v2.9.9) | preview | 6 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | LightCreator v1.1.2 | open | 72 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | LightCreator v1.1.2 | gcode | 471 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | LightCreator v1.1.2 | preview | 3335 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | MillCreator v1.1.2 | open | 81 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | MillCreator v1.1.2 | gcode | 625 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | MillCreator v1.1.2 | preview | 3835 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | PenCreator v1.1.2 | open | 52 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | PenCreator v1.1.2 | gcode | 21 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | PenCreator v1.1.2 | preview | 6 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | LightCreator v1.1.3 | open | 73 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | LightCreator v1.1.3 | gcode | 537 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | LightCreator v1.1.3 | preview | 3300 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | MillCreator v1.1.3 | open | 86 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | MillCreator v1.1.3 | gcode | 642 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | MillCreator v1.1.3 | preview | 3924 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | PenCreator v1.1.3 | open | 53 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | PenCreator v1.1.3 | gcode | 20 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-29 | PenCreator v1.1.3 | preview | 7 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-30 | MillCreator v1.1.4 | open | 80 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-30 | MillCreator v1.1.4 | gcode | 633 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-30 | MillCreator v1.1.4 | preview | 3911 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-30 | LightCreator v1.1.4 | open | 76 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-30 | LightCreator v1.1.4 | gcode | 457 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-30 | LightCreator v1.1.4 | preview | 3236 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-30 | MillCreator v1.1.5 | open | 81 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-30 | MillCreator v1.1.5 | gcode | 622 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-30 | MillCreator v1.1.5 | preview | 3830 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-11-30 | PenCreator v1.1.4 | open | 56 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-11-30 | PenCreator v1.1.4 | gcode | 20 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-11-30 | PenCreator v1.1.4 | preview | 7 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | LightCreator v1.1.5 | open | 88 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | LightCreator v1.1.5 | gcode | 564 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | LightCreator v1.1.5 | preview | 3413 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | MillCreator v1.1.6 | open | 83 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | MillCreator v1.1.6 | gcode | 656 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | MillCreator v1.1.6 | preview | 3956 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | PenCreator v1.1.5 | open | 44 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | PenCreator v1.1.5 | gcode | 31 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | PenCreator v1.1.5 | preview | 7 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | LightCreator v1.1.6 | open | 80 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | LightCreator v1.1.6 | gcode | 473 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | LightCreator v1.1.6 | preview | 3361 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | MillCreator v1.1.7 | open | 84 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | MillCreator v1.1.7 | gcode | 631 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | MillCreator v1.1.7 | preview | 3899 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | PenCreator v1.1.6 | open | 55 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | PenCreator v1.1.6 | gcode | 24 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-01 | PenCreator v1.1.6 | preview | 8 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | LightCreator v1.1.6 | open | 73 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | LightCreator v1.1.6 | gcode | 519 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | LightCreator v1.1.6 | preview | 657 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | MillCreator v1.1.7 | open | 75 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | MillCreator v1.1.7 | gcode | 624 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | MillCreator v1.1.7 | preview | 993 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | PenCreator v1.1.6 | open | 45 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | PenCreator v1.1.6 | gcode | 21 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | PenCreator v1.1.6 | preview | 7 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | LightCreator v1.2.1 | open | 72 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | LightCreator v1.2.1 | gcode | 557 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | LightCreator v1.2.1 | preview | 659 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | MillCreator v1.2.1 | open | 74 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | MillCreator v1.2.1 | gcode | 632 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | MillCreator v1.2.1 | preview | 996 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | PenCreator v1.2.1 | open | 44 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | PenCreator v1.2.1 | gcode | 21 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-02 | PenCreator v1.2.1 | preview | 8 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-04 | LightCreator v1.2.2 | open | 77 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-04 | LightCreator v1.2.2 | gcode | 479 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-04 | LightCreator v1.2.2 | preview | 660 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-04 | MillCreator v1.2.2 | open | 77 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-04 | MillCreator v1.2.2 | gcode | 661 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-04 | MillCreator v1.2.2 | preview | 1002 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-04 | PenCreator v1.2.2 | open | 39 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-04 | PenCreator v1.2.2 | gcode | 58 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-04 | PenCreator v1.2.2 | preview | 7 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-05 | LightCreator v1.2.4 | open | 72 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-05 | LightCreator v1.2.4 | gcode | 450 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-05 | LightCreator v1.2.4 | preview | 631 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-05 | MillCreator v1.2.3 | open | 74 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-05 | MillCreator v1.2.3 | gcode | 601 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-05 | MillCreator v1.2.3 | preview | 947 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-05 | PenCreator v1.2.3 | open | 44 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-05 | PenCreator v1.2.3 | gcode | 31 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-05 | PenCreator v1.2.3 | preview | 6 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | LightCreator v1.2.5 | open | 73 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | LightCreator v1.2.5 | gcode | 554 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | LightCreator v1.2.5 | preview | 657 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | MillCreator v1.2.4 | open | 76 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | MillCreator v1.2.4 | gcode | 638 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | MillCreator v1.2.4 | preview | 986 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | PenCreator v1.2.4 | open | 46 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | PenCreator v1.2.4 | gcode | 21 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | PenCreator v1.2.4 | preview | 7 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | LightCreator v1.2.6 | open | 70 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | LightCreator v1.2.6 | gcode | 454 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | LightCreator v1.2.6 | preview | 637 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | MillCreator v1.2.5 | open | 70 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | MillCreator v1.2.5 | gcode | 623 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | MillCreator v1.2.5 | preview | 965 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | PenCreator v1.2.5 | open | 45 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | PenCreator v1.2.5 | gcode | 40 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-06 | PenCreator v1.2.5 | preview | 6 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | LightCreator v1.2.7 | open | 80 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | LightCreator v1.2.7 | gcode | 548 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | LightCreator v1.2.7 | preview | 650 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | MillCreator v1.2.6 | open | 82 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | MillCreator v1.2.6 | gcode | 634 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | MillCreator v1.2.6 | preview | 994 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | PenCreator v1.2.6 | open | 45 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | PenCreator v1.2.6 | gcode | 21 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | PenCreator v1.2.6 | preview | 7 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | LightCreator v1.2.8 | open | 78 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | LightCreator v1.2.8 | gcode | 551 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | LightCreator v1.2.8 | preview | 664 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | MillCreator v1.2.7 | open | 76 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | MillCreator v1.2.7 | gcode | 636 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | MillCreator v1.2.7 | preview | 999 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | PenCreator v1.2.7 | open | 54 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | PenCreator v1.2.7 | gcode | 21 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-07 | PenCreator v1.2.7 | preview | 7 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | LightCreator v1.2.9 | open | 67 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | LightCreator v1.2.9 | gcode | 483 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | LightCreator v1.2.9 | preview | 668 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | MillCreator v1.2.8 | open | 67 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | MillCreator v1.2.8 | gcode | 654 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | MillCreator v1.2.8 | preview | 1016 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | PenCreator v1.2.8 | open | 37 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | PenCreator v1.2.8 | gcode | 20 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | PenCreator v1.2.8 | preview | 7 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | LightCreator v1.3.0 | open | 75 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | LightCreator v1.3.0 | gcode | 533 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | LightCreator v1.3.0 | preview | 654 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | MillCreator v1.2.9 | open | 86 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | MillCreator v1.2.9 | gcode | 645 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | MillCreator v1.2.9 | preview | 1001 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | PenCreator v1.2.9 | open | 53 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | PenCreator v1.2.9 | gcode | 24 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-08 | PenCreator v1.2.9 | preview | 8 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-10 | LightCreator v1.4.0 | open | 74 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-10 | LightCreator v1.4.0 | gcode | 474 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-10 | LightCreator v1.4.0 | preview | 653 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-10 | MillCreator v1.3.0 | open | 77 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-10 | MillCreator v1.3.0 | gcode | 641 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-10 | MillCreator v1.3.0 | preview | 998 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-10 | PenCreator v1.3.0 | open | 50 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-10 | PenCreator v1.3.0 | gcode | 31 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-10 | PenCreator v1.3.0 | preview | 7 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-11 | LightCreator v1.4.1 | open | 91 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-11 | LightCreator v1.4.1 | gcode | 535 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-11 | LightCreator v1.4.1 | preview | 673 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-11 | MillCreator v1.3.1 | open | 88 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-11 | MillCreator v1.3.1 | gcode | 649 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-11 | MillCreator v1.3.1 | preview | 1030 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-11 | PenCreator v1.3.1 | open | 56 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-11 | PenCreator v1.3.1 | gcode | 23 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-11 | PenCreator v1.3.1 | preview | 7 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-14 | LightCreator v1.4.2 | open | 81 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-14 | LightCreator v1.4.2 | gcode | 541 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-14 | LightCreator v1.4.2 | preview | 650 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-14 | MillCreator v1.3.2 | open | 82 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-14 | MillCreator v1.3.2 | gcode | 628 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-14 | MillCreator v1.3.2 | preview | 1007 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-14 | PenCreator v1.3.2 | open | 53 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-14 | PenCreator v1.3.2 | gcode | 20 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-14 | PenCreator v1.3.2 | preview | 7 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-16 | LightCreator v1.4.3 | open | 76 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-16 | LightCreator v1.4.3 | gcode | 452 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-16 | LightCreator v1.4.3 | preview | 630 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-16 | MillCreator v1.3.3 | open | 81 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-16 | MillCreator v1.3.3 | gcode | 635 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-16 | MillCreator v1.3.3 | preview | 970 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-16 | PenCreator v1.3.3 | open | 54 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-16 | PenCreator v1.3.3 | gcode | 55 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-16 | PenCreator v1.3.3 | preview | 6 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-18 | LightCreator v1.4.4 | open | 73 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-18 | LightCreator v1.4.4 | gcode | 453 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-18 | LightCreator v1.4.4 | preview | 636 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-18 | MillCreator v1.3.4 | open | 75 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-18 | MillCreator v1.3.4 | gcode | 604 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-18 | MillCreator v1.3.4 | preview | 974 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-18 | PenCreator v1.3.4 | open | 46 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-18 | PenCreator v1.3.4 | gcode | 22 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-18 | PenCreator v1.3.4 | preview | 7 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | LightCreator v1.4.5 | open | 66 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | LightCreator v1.4.5 | gcode | 489 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | LightCreator v1.4.5 | preview | 327 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | MillCreator v1.3.5 | open | 64 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | MillCreator v1.3.5 | gcode | 651 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | MillCreator v1.3.5 | preview | 429 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | PenCreator v1.3.5 | open | 33 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | PenCreator v1.3.5 | gcode | 20 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | PenCreator v1.3.5 | preview | 7 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | LightCreator v1.4.6 | open | 69 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | LightCreator v1.4.6 | gcode | 493 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | LightCreator v1.4.6 | preview | 334 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | MillCreator v1.3.6 | open | 69 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | MillCreator v1.3.6 | gcode | 670 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | MillCreator v1.3.6 | preview | 426 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | PenCreator v1.3.6 | open | 38 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | PenCreator v1.3.6 | gcode | 50 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-19 | PenCreator v1.3.6 | preview | 8 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | LightCreator v1.4.7 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.4, grab 4.8, let go 4.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | LightCreator v1.4.7 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 5.1, grab 4.4, let go 4.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | LightCreator v1.4.7 | drag | 8 | block: 944 shapes; a frame, without the painting 5.2, 95 % under 7.8, grab 8.0, let go 7.6 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | LightCreator v1.4.7 | turn | 8 | block: 944 shapes; a frame, without the painting 5.4, 95 % under 7.9, grab 7.8, let go 7.6 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | LightCreator v1.4.7 | open | 59 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | LightCreator v1.4.7 | gcode | 479 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | LightCreator v1.4.7 | preview | 314 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | MillCreator v1.3.7 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.3, grab 4.6, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | MillCreator v1.3.7 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 4.5, grab 4.3, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | MillCreator v1.3.7 | drag | 7 | block: 944 shapes; a frame, without the painting 5.2, 95 % under 7.8, grab 7.7, let go 7.5 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | MillCreator v1.3.7 | turn | 8 | block: 944 shapes; a frame, without the painting 5.3, 95 % under 7.9, grab 7.6, let go 7.5 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | MillCreator v1.3.7 | open | 57 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | MillCreator v1.3.7 | gcode | 620 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | MillCreator v1.3.7 | preview | 422 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | PenCreator v1.3.7 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.5, 95 % under 4.3, grab 4.7, let go 4.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | PenCreator v1.3.7 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.7, grab 4.3, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | PenCreator v1.3.7 | drag | 2 | block: 944 shapes; a frame, without the painting 1.6, 95 % under 2.2, grab 2.3, let go 1.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | PenCreator v1.3.7 | turn | 2 | block: 944 shapes; a frame, without the painting 1.7, 95 % under 2.1, grab 2.2, let go 2.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | PenCreator v1.3.7 | open | 29 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | PenCreator v1.3.7 | gcode | 5 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | PenCreator v1.3.7 | preview | 5 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | LightCreator v1.4.8 | drag | 5 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 5.1, grab 5.1, let go 4.8 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | LightCreator v1.4.8 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.9, 95 % under 5.7, grab 4.8, let go 4.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | LightCreator v1.4.8 | drag | 8 | block: 944 shapes; a frame, without the painting 5.6, 95 % under 9.0, grab 8.9, let go 8.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | LightCreator v1.4.8 | turn | 9 | block: 944 shapes; a frame, without the painting 5.9, 95 % under 9.0, grab 8.8, let go 8.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | LightCreator v1.4.8 | open | 64 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | LightCreator v1.4.8 | gcode | 490 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | LightCreator v1.4.8 | preview | 322 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | MillCreator v1.3.8 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.9, grab 5.2, let go 4.6 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | MillCreator v1.3.8 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 5.3, grab 4.9, let go 4.7 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | MillCreator v1.3.8 | drag | 8 | block: 944 shapes; a frame, without the painting 5.6, 95 % under 8.5, grab 8.5, let go 8.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | MillCreator v1.3.8 | turn | 8 | block: 944 shapes; a frame, without the painting 5.5, 95 % under 8.6, grab 8.3, let go 8.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | MillCreator v1.3.8 | open | 65 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | MillCreator v1.3.8 | gcode | 661 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | MillCreator v1.3.8 | preview | 441 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | PenCreator v1.3.8 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.8, grab 4.8, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | PenCreator v1.3.8 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 5.3, grab 4.7, let go 4.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | PenCreator v1.3.8 | drag | 2 | block: 944 shapes; a frame, without the painting 1.6, 95 % under 2.4, grab 2.6, let go 2.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | PenCreator v1.3.8 | turn | 2 | block: 944 shapes; a frame, without the painting 1.8, 95 % under 2.4, grab 2.3, let go 2.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | PenCreator v1.3.8 | open | 31 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | PenCreator v1.3.8 | gcode | 5 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-20 | PenCreator v1.3.8 | preview | 5 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | LightCreator v1.4.9 | drag | 5 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 5.2, grab 5.7, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | LightCreator v1.4.9 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.9, 95 % under 5.3, grab 5.0, let go 4.6 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | LightCreator v1.4.9 | drag | 9 | block: 944 shapes; a frame, without the painting 5.7, 95 % under 9.2, grab 9.9, let go 8.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | LightCreator v1.4.9 | turn | 9 | block: 944 shapes; a frame, without the painting 5.7, 95 % under 9.5, grab 9.1, let go 7.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | LightCreator v1.4.9 | open | 59 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | LightCreator v1.4.9 | gcode | 485 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | LightCreator v1.4.9 | preview | 318 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | MillCreator v1.3.9 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.9, grab 5.0, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | MillCreator v1.3.9 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 5.3, grab 4.6, let go 4.7 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | MillCreator v1.3.9 | drag | 8 | block: 944 shapes; a frame, without the painting 5.5, 95 % under 8.5, grab 8.2, let go 8.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | MillCreator v1.3.9 | turn | 8 | block: 944 shapes; a frame, without the painting 5.6, 95 % under 8.7, grab 8.7, let go 7.7 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | MillCreator v1.3.9 | open | 61 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | MillCreator v1.3.9 | gcode | 615 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | MillCreator v1.3.9 | preview | 439 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | PenCreator v1.3.9 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 4.8, grab 5.3, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | PenCreator v1.3.9 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.9, 95 % under 5.1, grab 4.8, let go 4.6 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | PenCreator v1.3.9 | drag | 2 | block: 944 shapes; a frame, without the painting 1.7, 95 % under 2.3, grab 2.7, let go 2.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | PenCreator v1.3.9 | turn | 2 | block: 944 shapes; a frame, without the painting 1.7, 95 % under 2.3, grab 2.3, let go 2.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | PenCreator v1.3.9 | open | 29 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | PenCreator v1.3.9 | gcode | 5 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | PenCreator v1.3.9 | preview | 5 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | LightCreator v1.5.0 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 5.2, grab 5.1, let go 4.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | LightCreator v1.5.0 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.7, grab 4.4, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | LightCreator v1.5.0 | drag | 8 | block: 944 shapes; a frame, without the painting 5.2, 95 % under 8.0, grab 8.0, let go 7.8 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | LightCreator v1.5.0 | turn | 8 | block: 944 shapes; a frame, without the painting 5.3, 95 % under 8.0, grab 8.1, let go 7.8 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | LightCreator v1.5.0 | open | 59 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | LightCreator v1.5.0 | gcode | 471 | 6 faces, 4597 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | LightCreator v1.5.0 | preview | 308 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | MillCreator v1.4.0 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.4, grab 4.9, let go 4.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | MillCreator v1.4.0 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.7, grab 4.5, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | MillCreator v1.4.0 | drag | 7 | block: 944 shapes; a frame, without the painting 5.1, 95 % under 7.6, grab 7.9, let go 7.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | MillCreator v1.4.0 | turn | 8 | block: 944 shapes; a frame, without the painting 5.2, 95 % under 7.8, grab 7.8, let go 7.5 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | MillCreator v1.4.0 | open | 60 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | MillCreator v1.4.0 | gcode | 604 | 6 faces, 7825 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | MillCreator v1.4.0 | preview | 413 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | PenCreator v1.4.0 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.5, 95 % under 4.3, grab 4.8, let go 4.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | PenCreator v1.4.0 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.6, grab 4.5, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | PenCreator v1.4.0 | drag | 2 | block: 944 shapes; a frame, without the painting 1.6, 95 % under 2.0, grab 2.5, let go 1.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | PenCreator v1.4.0 | turn | 2 | block: 944 shapes; a frame, without the painting 1.7, 95 % under 2.2, grab 2.3, let go 2.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | PenCreator v1.4.0 | open | 29 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | PenCreator v1.4.0 | gcode | 5 | 1 faces, 196 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-21 | PenCreator v1.4.0 | preview | 5 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | LightCreator v1.5.1 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.3, grab 5.4, let go 4.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | LightCreator v1.5.1 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.7, grab 4.6, let go 4.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | LightCreator v1.5.1 | drag | 8 | block: 944 shapes; a frame, without the painting 5.4, 95 % under 8.5, grab 8.2, let go 8.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | LightCreator v1.5.1 | turn | 8 | block: 944 shapes; a frame, without the painting 5.6, 95 % under 9.2, grab 8.5, let go 8.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | LightCreator v1.5.1 | open | 64 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | LightCreator v1.5.1 | gcode | 472 | 6 faces, 5242 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | LightCreator v1.5.1 | preview | 309 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | MillCreator v1.4.1 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.5, 95 % under 4.7, grab 4.9, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | MillCreator v1.4.1 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 4.9, grab 4.7, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | MillCreator v1.4.1 | drag | 8 | block: 944 shapes; a frame, without the painting 5.5, 95 % under 8.1, grab 8.6, let go 7.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | MillCreator v1.4.1 | turn | 8 | block: 944 shapes; a frame, without the painting 5.4, 95 % under 8.2, grab 8.0, let go 8.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | MillCreator v1.4.1 | open | 59 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | MillCreator v1.4.1 | gcode | 643 | 6 faces, 9476 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | MillCreator v1.4.1 | preview | 424 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | PenCreator v1.4.1 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.5, grab 4.9, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | PenCreator v1.4.1 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.9, grab 4.7, let go 4.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | PenCreator v1.4.1 | drag | 2 | block: 944 shapes; a frame, without the painting 1.6, 95 % under 2.4, grab 2.5, let go 2.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | PenCreator v1.4.1 | turn | 2 | block: 944 shapes; a frame, without the painting 1.8, 95 % under 2.3, grab 2.3, let go 2.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | PenCreator v1.4.1 | open | 29 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | PenCreator v1.4.1 | gcode | 6 | 1 faces, 230 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-22 | PenCreator v1.4.1 | preview | 5 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | LightCreator v1.5.2 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 5.5, grab 4.9, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | LightCreator v1.5.2 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 5.3, grab 4.7, let go 4.5 | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | LightCreator v1.5.2 | drag | 8 | block: 944 shapes; a frame, without the painting 5.4, 95 % under 8.4, grab 9.1, let go 8.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | LightCreator v1.5.2 | turn | 8 | block: 944 shapes; a frame, without the painting 5.6, 95 % under 8.8, grab 8.5, let go 8.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | LightCreator v1.5.2 | open | 60 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | LightCreator v1.5.2 | gcode | 491 | 6 faces, 5242 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | LightCreator v1.5.2 | preview | 317 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | MillCreator v1.4.2 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.4, grab 4.9, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | MillCreator v1.4.2 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.8, grab 4.6, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | MillCreator v1.4.2 | drag | 8 | block: 944 shapes; a frame, without the painting 5.2, 95 % under 8.1, grab 8.2, let go 8.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | MillCreator v1.4.2 | turn | 8 | block: 944 shapes; a frame, without the painting 5.3, 95 % under 8.3, grab 8.2, let go 7.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | MillCreator v1.4.2 | open | 64 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | MillCreator v1.4.2 | gcode | 654 | 6 faces, 9476 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | MillCreator v1.4.2 | preview | 436 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | PenCreator v1.4.2 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 5.1, grab 5.4, let go 4.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | PenCreator v1.4.2 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.9, grab 5.0, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | PenCreator v1.4.2 | drag | 2 | block: 944 shapes; a frame, without the painting 1.7, 95 % under 2.1, grab 2.5, let go 2.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | PenCreator v1.4.2 | turn | 2 | block: 944 shapes; a frame, without the painting 1.8, 95 % under 2.4, grab 2.4, let go 2.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | PenCreator v1.4.2 | open | 30 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | PenCreator v1.4.2 | gcode | 5 | 1 faces, 230 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-25 | PenCreator v1.4.2 | preview | 5 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | LightCreator v1.5.3 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.8, grab 4.9, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | LightCreator v1.5.3 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 5.2, grab 4.5, let go 4.8 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | LightCreator v1.5.3 | drag | 8 | block: 944 shapes; a frame, without the painting 5.7, 95 % under 8.4, grab 8.6, let go 8.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | LightCreator v1.5.3 | turn | 8 | block: 944 shapes; a frame, without the painting 5.8, 95 % under 8.7, grab 8.3, let go 8.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | LightCreator v1.5.3 | open | 59 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | LightCreator v1.5.3 | gcode | 491 | 6 faces, 5242 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | LightCreator v1.5.3 | preview | 323 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | MillCreator v1.4.3 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.6, grab 5.1, let go 4.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | MillCreator v1.4.3 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 5.2, grab 4.7, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | MillCreator v1.4.3 | drag | 8 | block: 944 shapes; a frame, without the painting 5.5, 95 % under 8.2, grab 8.7, let go 8.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | MillCreator v1.4.3 | turn | 8 | block: 944 shapes; a frame, without the painting 5.6, 95 % under 8.6, grab 8.2, let go 8.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | MillCreator v1.4.3 | open | 63 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | MillCreator v1.4.3 | gcode | 654 | 6 faces, 9476 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | MillCreator v1.4.3 | preview | 433 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | PenCreator v1.4.3 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.8, grab 4.9, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | PenCreator v1.4.3 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 5.5, grab 4.7, let go 4.7 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | PenCreator v1.4.3 | drag | 2 | block: 944 shapes; a frame, without the painting 1.8, 95 % under 2.3, grab 2.9, let go 2.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | PenCreator v1.4.3 | turn | 2 | block: 944 shapes; a frame, without the painting 1.9, 95 % under 2.4, grab 2.6, let go 2.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | PenCreator v1.4.3 | open | 30 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | PenCreator v1.4.3 | gcode | 5 | 1 faces, 230 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | PenCreator v1.4.3 | preview | 6 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | LightCreator v1.5.4 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 5.3, grab 6.0, let go 4.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | LightCreator v1.5.4 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 5.0, grab 5.1, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | LightCreator v1.5.4 | drag | 8 | block: 944 shapes; a frame, without the painting 5.5, 95 % under 8.3, grab 8.3, let go 8.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | LightCreator v1.5.4 | turn | 9 | block: 944 shapes; a frame, without the painting 6.3, 95 % under 10.2, grab 8.2, let go 9.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | LightCreator v1.5.4 | open | 71 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | LightCreator v1.5.4 | gcode | 498 | 6 faces, 5242 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | LightCreator v1.5.4 | preview | 317 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | MillCreator v1.4.4 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.5, 95 % under 4.7, grab 4.9, let go 4.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | MillCreator v1.4.4 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 6.0, grab 4.7, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | MillCreator v1.4.4 | drag | 8 | block: 944 shapes; a frame, without the painting 5.4, 95 % under 7.9, grab 8.3, let go 7.7 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | MillCreator v1.4.4 | turn | 8 | block: 944 shapes; a frame, without the painting 5.5, 95 % under 9.0, grab 8.3, let go 8.5 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | MillCreator v1.4.4 | open | 63 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | MillCreator v1.4.4 | gcode | 668 | 6 faces, 9476 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | MillCreator v1.4.4 | preview | 457 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | PenCreator v1.4.4 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.5, 95 % under 4.5, grab 5.1, let go 4.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | PenCreator v1.4.4 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.9, grab 4.5, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | PenCreator v1.4.4 | drag | 2 | block: 944 shapes; a frame, without the painting 1.8, 95 % under 2.2, grab 2.7, let go 2.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | PenCreator v1.4.4 | turn | 2 | block: 944 shapes; a frame, without the painting 1.9, 95 % under 2.3, grab 2.5, let go 2.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | PenCreator v1.4.4 | open | 28 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | PenCreator v1.4.4 | gcode | 5 | 1 faces, 230 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-27 | PenCreator v1.4.4 | preview | 5 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | LightCreator v1.5.5 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.6, grab 5.3, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | LightCreator v1.5.5 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 4.7, grab 4.6, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | LightCreator v1.5.5 | drag | 8 | block: 944 shapes; a frame, without the painting 5.5, 95 % under 8.2, grab 8.3, let go 7.7 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | LightCreator v1.5.5 | turn | 8 | block: 944 shapes; a frame, without the painting 5.6, 95 % under 9.0, grab 8.1, let go 7.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | LightCreator v1.5.5 | open | 58 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | LightCreator v1.5.5 | gcode | 489 | 6 faces, 5242 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | LightCreator v1.5.5 | preview | 321 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | MillCreator v1.4.5 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.4, grab 4.8, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | MillCreator v1.4.5 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.9, 95 % under 4.6, grab 4.5, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | MillCreator v1.4.5 | drag | 8 | block: 944 shapes; a frame, without the painting 5.4, 95 % under 7.9, grab 8.1, let go 7.7 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | MillCreator v1.4.5 | turn | 8 | block: 944 shapes; a frame, without the painting 5.6, 95 % under 8.1, grab 8.1, let go 7.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | MillCreator v1.4.5 | open | 60 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | MillCreator v1.4.5 | gcode | 654 | 6 faces, 9476 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | MillCreator v1.4.5 | preview | 437 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | PenCreator v1.4.5 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.5, 95 % under 4.4, grab 4.9, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | PenCreator v1.4.5 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.6, grab 4.4, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | PenCreator v1.4.5 | drag | 2 | block: 944 shapes; a frame, without the painting 1.8, 95 % under 2.2, grab 2.7, let go 2.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | PenCreator v1.4.5 | turn | 2 | block: 944 shapes; a frame, without the painting 1.9, 95 % under 2.4, grab 2.4, let go 2.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | PenCreator v1.4.5 | open | 28 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | PenCreator v1.4.5 | gcode | 5 | 1 faces, 230 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | PenCreator v1.4.5 | preview | 5 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | LightCreator v1.5.6 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.7, grab 5.2, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | LightCreator v1.5.6 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 5.0, grab 4.6, let go 4.5 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | LightCreator v1.5.6 | drag | 8 | block: 944 shapes; a frame, without the painting 5.5, 95 % under 8.8, grab 8.4, let go 8.7 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | LightCreator v1.5.6 | turn | 9 | block: 944 shapes; a frame, without the painting 6.1, 95 % under 9.9, grab 8.8, let go 9.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | LightCreator v1.5.6 | open | 66 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | LightCreator v1.5.6 | gcode | 508 | 6 faces, 5242 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | LightCreator v1.5.6 | preview | 320 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | MillCreator v1.4.6 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 5.0, grab 5.1, let go 4.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | MillCreator v1.4.6 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.9, 95 % under 5.3, grab 4.5, let go 4.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | MillCreator v1.4.6 | drag | 8 | block: 944 shapes; a frame, without the painting 5.5, 95 % under 8.7, grab 10.5, let go 8.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | MillCreator v1.4.6 | turn | 9 | block: 944 shapes; a frame, without the painting 6.0, 95 % under 9.1, grab 8.4, let go 8.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | MillCreator v1.4.6 | open | 64 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | MillCreator v1.4.6 | gcode | 663 | 6 faces, 9476 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | MillCreator v1.4.6 | preview | 442 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | PenCreator v1.4.6 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.4, grab 5.2, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | PenCreator v1.4.6 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.6, grab 4.6, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | PenCreator v1.4.6 | drag | 2 | block: 944 shapes; a frame, without the painting 1.8, 95 % under 2.4, grab 2.6, let go 2.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | PenCreator v1.4.6 | turn | 2 | block: 944 shapes; a frame, without the painting 1.9, 95 % under 2.4, grab 2.5, let go 2.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | PenCreator v1.4.6 | open | 28 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | PenCreator v1.4.6 | gcode | 6 | 1 faces, 230 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-28 | PenCreator v1.4.6 | preview | 5 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | LightCreator v1.5.7 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.7, grab 5.0, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | LightCreator v1.5.7 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.8, grab 4.4, let go 4.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | LightCreator v1.5.7 | drag | 8 | block: 944 shapes; a frame, without the painting 5.5, 95 % under 9.2, grab 8.9, let go 8.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | LightCreator v1.5.7 | turn | 9 | block: 944 shapes; a frame, without the painting 6.3, 95 % under 10.8, grab 8.5, let go 9.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | LightCreator v1.5.7 | open | 62 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | LightCreator v1.5.7 | gcode | 517 | 6 faces, 5242 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | LightCreator v1.5.7 | preview | 336 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | MillCreator v1.4.7 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.4, grab 5.0, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | MillCreator v1.4.7 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.9, grab 4.6, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | MillCreator v1.4.7 | drag | 8 | block: 944 shapes; a frame, without the painting 5.4, 95 % under 8.1, grab 8.6, let go 7.8 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | MillCreator v1.4.7 | turn | 8 | block: 944 shapes; a frame, without the painting 5.6, 95 % under 8.2, grab 8.3, let go 7.8 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | MillCreator v1.4.7 | open | 59 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | MillCreator v1.4.7 | gcode | 651 | 6 faces, 9476 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | MillCreator v1.4.7 | preview | 443 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | PenCreator v1.4.7 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.5, grab 4.9, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | PenCreator v1.4.7 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.8, grab 4.8, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | PenCreator v1.4.7 | drag | 2 | block: 944 shapes; a frame, without the painting 1.8, 95 % under 2.3, grab 2.7, let go 2.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | PenCreator v1.4.7 | turn | 2 | block: 944 shapes; a frame, without the painting 1.9, 95 % under 2.3, grab 2.5, let go 2.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | PenCreator v1.4.7 | open | 28 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | PenCreator v1.4.7 | gcode | 5 | 1 faces, 230 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | PenCreator v1.4.7 | preview | 5 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | PenCreator v1.4.8 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.5, grab 4.9, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | PenCreator v1.4.8 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.9, grab 4.6, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | PenCreator v1.4.8 | drag | 2 | block: 944 shapes; a frame, without the painting 1.8, 95 % under 2.7, grab 2.7, let go 2.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | PenCreator v1.4.8 | turn | 2 | block: 944 shapes; a frame, without the painting 1.9, 95 % under 2.5, grab 2.5, let go 2.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | PenCreator v1.4.8 | open | 28 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | PenCreator v1.4.8 | gcode | 5 | 1 faces, 230 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | PenCreator v1.4.8 | preview | 5 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | LightCreator v1.5.8 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.9, grab 5.7, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | LightCreator v1.5.8 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 4.9, grab 4.5, let go 4.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | LightCreator v1.5.8 | drag | 8 | block: 944 shapes; a frame, without the painting 5.6, 95 % under 8.9, grab 8.4, let go 7.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | LightCreator v1.5.8 | turn | 8 | block: 944 shapes; a frame, without the painting 5.7, 95 % under 8.9, grab 8.2, let go 8.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | LightCreator v1.5.8 | open | 59 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | LightCreator v1.5.8 | gcode | 487 | 6 faces, 5242 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | LightCreator v1.5.8 | preview | 326 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | MillCreator v1.4.8 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.4, grab 4.7, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | MillCreator v1.4.8 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 4.8, grab 4.6, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | MillCreator v1.4.8 | drag | 8 | block: 944 shapes; a frame, without the painting 5.6, 95 % under 9.0, grab 8.4, let go 8.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | MillCreator v1.4.8 | turn | 9 | block: 944 shapes; a frame, without the painting 5.9, 95 % under 9.7, grab 8.9, let go 8.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | MillCreator v1.4.8 | open | 60 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | MillCreator v1.4.8 | gcode | 651 | 6 faces, 9476 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-29 | MillCreator v1.4.8 | preview | 453 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | LightCreator v1.5.9 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.2, grab 4.7, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | LightCreator v1.5.9 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 4.5, grab 4.5, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | LightCreator v1.5.9 | drag | 8 | block: 944 shapes; a frame, without the painting 5.6, 95 % under 8.0, grab 7.9, let go 8.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | LightCreator v1.5.9 | turn | 8 | block: 944 shapes; a frame, without the painting 5.5, 95 % under 8.2, grab 8.2, let go 8.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | LightCreator v1.5.9 | open | 53 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | LightCreator v1.5.9 | gcode | 468 | 6 faces, 5242 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | LightCreator v1.5.9 | preview | 314 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | MillCreator v1.4.9 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.3, grab 4.9, let go 3.8 | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | MillCreator v1.4.9 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 4.4, grab 4.3, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | MillCreator v1.4.9 | drag | 8 | block: 944 shapes; a frame, without the painting 5.3, 95 % under 7.9, grab 7.9, let go 7.7 | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | MillCreator v1.4.9 | turn | 8 | block: 944 shapes; a frame, without the painting 5.4, 95 % under 8.0, grab 8.0, let go 7.7 | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | MillCreator v1.4.9 | open | 52 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | MillCreator v1.4.9 | gcode | 619 | 6 faces, 9476 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | MillCreator v1.4.9 | preview | 419 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | PenCreator v1.4.9 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.3, grab 5.0, let go 4.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | PenCreator v1.4.9 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 4.5, grab 4.4, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | PenCreator v1.4.9 | drag | 2 | block: 944 shapes; a frame, without the painting 1.8, 95 % under 2.4, grab 2.6, let go 2.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | PenCreator v1.4.9 | turn | 2 | block: 944 shapes; a frame, without the painting 2.0, 95 % under 2.4, grab 2.5, let go 2.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | PenCreator v1.4.9 | open | 27 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | PenCreator v1.4.9 | gcode | 5 | 1 faces, 230 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-30 | PenCreator v1.4.9 | preview | 5 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | LightCreator v1.6.0 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.5, 95 % under 4.2, grab 5.2, let go 3.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | LightCreator v1.6.0 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.2, grab 4.2, let go 4.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | LightCreator v1.6.0 | drag | 7 | block: 944 shapes; a frame, without the painting 5.1, 95 % under 7.7, grab 7.7, let go 7.7 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | LightCreator v1.6.0 | turn | 8 | block: 944 shapes; a frame, without the painting 5.3, 95 % under 9.2, grab 7.8, let go 10.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | LightCreator v1.6.0 | open | 60 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | LightCreator v1.6.0 | gcode | 483 | 6 faces, 5242 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | LightCreator v1.6.0 | preview | 313 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | MillCreator v1.5.0 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.6, 95 % under 4.3, grab 5.1, let go 3.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | MillCreator v1.5.0 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 4.4, grab 4.2, let go 4.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | MillCreator v1.5.0 | drag | 8 | block: 944 shapes; a frame, without the painting 5.2, 95 % under 7.9, grab 7.9, let go 7.8 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | MillCreator v1.5.0 | turn | 8 | block: 944 shapes; a frame, without the painting 5.4, 95 % under 8.1, grab 8.4, let go 7.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | MillCreator v1.5.0 | open | 52 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | MillCreator v1.5.0 | gcode | 603 | 6 faces, 9476 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | MillCreator v1.5.0 | preview | 411 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | PenCreator v1.5.0 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.3, grab 5.0, let go 3.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | PenCreator v1.5.0 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.5, grab 4.4, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | PenCreator v1.5.0 | drag | 2 | block: 944 shapes; a frame, without the painting 1.8, 95 % under 2.4, grab 2.7, let go 2.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | PenCreator v1.5.0 | turn | 2 | block: 944 shapes; a frame, without the painting 1.9, 95 % under 2.5, grab 2.5, let go 2.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | PenCreator v1.5.0 | open | 27 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | PenCreator v1.5.0 | gcode | 5 | 1 faces, 230 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | PenCreator v1.5.0 | preview | 5 | 1 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | LightCreator v1.6.1 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.7, 95 % under 4.5, grab 4.9, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | LightCreator v1.6.1 | turn | 5 | traced: 332 shapes; a frame, without the painting 2.9, 95 % under 4.8, grab 4.6, let go 4.4 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | LightCreator v1.6.1 | drag | 8 | block: 944 shapes; a frame, without the painting 5.6, 95 % under 8.4, grab 8.2, let go 8.1 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | LightCreator v1.6.1 | turn | 8 | block: 944 shapes; a frame, without the painting 5.7, 95 % under 8.6, grab 8.4, let go 8.5 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | LightCreator v1.6.1 | open | 54 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | LightCreator v1.6.1 | gcode | 490 | 6 faces, 5242 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | LightCreator v1.6.1 | preview | 319 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | MillCreator v1.5.1 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 4.6, grab 5.0, let go 4.2 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | MillCreator v1.5.1 | turn | 4 | traced: 332 shapes; a frame, without the painting 2.9, 95 % under 4.7, grab 4.6, let go 4.5 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | MillCreator v1.5.1 | drag | 8 | block: 944 shapes; a frame, without the painting 5.5, 95 % under 8.3, grab 8.2, let go 7.9 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | MillCreator v1.5.1 | turn | 8 | block: 944 shapes; a frame, without the painting 5.5, 95 % under 8.7, grab 8.5, let go 8.0 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | MillCreator v1.5.1 | open | 55 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | MillCreator v1.5.1 | gcode | 648 | 6 faces, 9476 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | MillCreator v1.5.1 | preview | 434 | 6 faces | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | PenCreator v1.5.1 | drag | 4 | traced: 332 shapes; a frame, without the painting 2.8, 95 % under 4.5, grab 4.9, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | PenCreator v1.5.1 | turn | 4 | traced: 332 shapes; a frame, without the painting 3.0, 95 % under 4.7, grab 4.6, let go 4.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | PenCreator v1.5.1 | drag | 2 | block: 944 shapes; a frame, without the painting 1.9, 95 % under 2.5, grab 2.8, let go 2.3 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | PenCreator v1.5.1 | turn | 2 | block: 944 shapes; a frame, without the painting 2.0, 95 % under 2.5, grab 2.6, let go 2.5 | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | PenCreator v1.5.1 | open | 28 | 944 shapes on face A | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | PenCreator v1.5.1 | gcode | 5 | 1 faces, 230 kB | Apple M4 Pro | ff181ee7443a |
| 2026-12-31 | PenCreator v1.5.1 | preview | 5 | 1 faces | Apple M4 Pro | ff181ee7443a |
