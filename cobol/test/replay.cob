      *> Replays the rows of tests/fixtures/points.tsv, points_f32.tsv and integers.tsv
      *> through the COBOL calls of the C library, and checks that input the C
      *> library rejects gives a status and does not stop the program.
      *> The fixture folder is the environment variable RICEMATH_FIXTURES.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT TSV ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD TSV.
       01 TSV-LINE                PIC X(4096).
       WORKING-STORAGE SECTION.
       COPY "ricemath-qmc-const.cpy".
       COPY "ricemath-qmc-detail.cpy".
       COPY "ricemath-qmc-fraction.cpy".
       COPY "ricemath-qmc-sobol-table.cpy".
       01 WS-PATH                 PIC X(1100).
       01 WS-DIR                  PIC X(1024).
       01 WS-FS                   PIC XX.
       01 WS-FIELDS.
          05 F                    PIC X(1024) OCCURS 12 TIMES.
       01 WS-NAME                 PIC X(40).
       01 WS-MODE                 PIC 9 VALUE 0.
          88 MODE-F64             VALUE 0.
          88 MODE-F32             VALUE 1.
          88 MODE-INT             VALUE 2.
       01 WS-TXT                  PIC X(1024).
       01 WS-N20                  PIC 9(20).
       01 WS-N20B                 PIC 9(20).
       01 WS-LEN                  PIC 9(4) COMP-5.
       01 WS-I                    PIC 9(4) COMP-5.
       01 WS-J                    PIC S9(9) COMP-5.
       01 WS-DIM                  PIC 9(9) COMP-5.
       01 WS-PTR                  PIC 9(4) COMP-5.
       01 WS-NU                   BINARY-DOUBLE UNSIGNED.
       01 WS-AU                   BINARY-DOUBLE UNSIGNED.
       01 WS-BU                   BINARY-DOUBLE UNSIGNED.
       01 WS-BASE                 BINARY-LONG UNSIGNED.
       01 WS-SZ                   BINARY-C-LONG UNSIGNED.
       01 WS-GLEN                 BINARY-C-LONG UNSIGNED.
       01 WS-SLEN                 BINARY-C-LONG UNSIGNED.
       01 WS-SKIP                 PIC 9 VALUE 0.
       01 WS-STATUS               BINARY-LONG.
       01 WS-NULL                 USAGE POINTER.
       01 WS-VP                   USAGE POINTER.
       01 WS-ERR                  PIC 9 VALUE 0.
       01 WS-HAVE-O               PIC 9 VALUE 0.
       01 WS-O                    COMP-2.
       01 WS-X                    COMP-2.
       01 WS-DIFF                 COMP-2.
       01 WS-TOL                  COMP-2.
       01 WS-X32                  COMP-1.
       01 WS-1U                   BINARY-DOUBLE UNSIGNED.
       01 WS-1P                   BINARY-LONG UNSIGNED.
       01 OUT-D.
          05 OD                   COMP-2 OCCURS 1024 TIMES.
       01 OUT-S.
          05 OS                   COMP-1 OCCURS 1024 TIMES.
       01 OUT-U.
          05 OU                   BINARY-DOUBLE UNSIGNED OCCURS 1024 TIMES.
       01 GEN-T.
          05 GEN                  BINARY-DOUBLE UNSIGNED OCCURS 1024 TIMES.
       01 SHIFT-T.
          05 SHF                  COMP-2 OCCURS 1024 TIMES.
       01 SHIFT-S.
          05 SHF32                COMP-1 OCCURS 1024 TIMES.
       01 CASE-COUNT              PIC 9(4) COMP-5 VALUE 0.
       01 CASE-T.
          05 CASE-E OCCURS 32 TIMES.
             10 CASE-NAME         PIC X(40).
             10 CASE-GEN          PIC X(1024).
             10 CASE-SHIFT        PIC X(1024).
       01 WS-CASE-IX              PIC 9(4) COMP-5.
       01 WS-CHECKED              PIC 9(9) COMP-5 VALUE 0.
       01 WS-REJECTED             PIC 9(9) COMP-5 VALUE 0.
       01 WS-FAILURES             PIC 9(9) COMP-5 VALUE 0.
       01 WS-SHOW                 PIC Z(8)9.
       01 WS-SHOW2                PIC Z(8)9.
       01 WS-SHOW3                PIC Z(8)9.
       01 WS-EOF                  PIC 9 VALUE 0.
       01 WS-KIND-NAME            PIC X(20).
       01 WS-HANDLED              PIC 9 VALUE 0.

       PROCEDURE DIVISION.
       MAIN.
           SET WS-NULL TO NULL
           ACCEPT WS-DIR FROM ENVIRONMENT "RICEMATH_FIXTURES"
           IF WS-DIR = SPACES
               MOVE "tests/fixtures" TO WS-DIR
           END-IF
           PERFORM LOAD-CASES
           MOVE 0 TO WS-MODE
           PERFORM REPLAY-FILE-POINTS
           MOVE 1 TO WS-MODE
           PERFORM REPLAY-FILE-POINTS32
           MOVE 2 TO WS-MODE
           PERFORM REPLAY-FILE-INTS
           PERFORM CHECK-ERRORS
           PERFORM CHECK-VERSION
           MOVE WS-CHECKED TO WS-SHOW
           MOVE WS-REJECTED TO WS-SHOW2
           MOVE WS-FAILURES TO WS-SHOW3
           DISPLAY "replay: " FUNCTION TRIM(WS-SHOW) " values checked, "
               FUNCTION TRIM(WS-SHOW2) " rejections checked, "
               FUNCTION TRIM(WS-SHOW3) " failures"
           IF WS-CHECKED < 1000 OR WS-REJECTED < 1
               DISPLAY "replay: too few rows were replayed"
               MOVE 1 TO RETURN-CODE
           END-IF
           IF WS-FAILURES > 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       FAIL.
           ADD 1 TO WS-FAILURES
           IF WS-FAILURES <= 20
               DISPLAY "FAIL: " FUNCTION TRIM(WS-NAME) " " FUNCTION TRIM(WS-TXT)
           END-IF.

       OPEN-FIXTURE.
           MOVE SPACES TO WS-PATH
           STRING FUNCTION TRIM(WS-DIR) "/" FUNCTION TRIM(WS-TXT)
               DELIMITED BY SIZE INTO WS-PATH
           OPEN INPUT TSV
           IF WS-FS NOT = "00"
               MOVE "cannot open fixture" TO WS-TXT
               PERFORM FAIL
               MOVE 1 TO WS-EOF
           ELSE
               MOVE 0 TO WS-EOF
           END-IF.

       LOAD-CASES.
           MOVE "cases.tsv" TO WS-TXT
           PERFORM OPEN-FIXTURE
           PERFORM UNTIL WS-EOF = 1
               READ TSV AT END MOVE 1 TO WS-EOF
               NOT AT END
                   IF TSV-LINE(1:1) NOT = "#" AND TSV-LINE(1:4) NOT = "case"
                       PERFORM SPLIT-LINE
                       ADD 1 TO CASE-COUNT
                       MOVE F(1) TO CASE-NAME(CASE-COUNT)
                       MOVE F(2) TO CASE-GEN(CASE-COUNT)
                       MOVE F(3) TO CASE-SHIFT(CASE-COUNT)
                   END-IF
               END-READ
           END-PERFORM
           CLOSE TSV.

       SPLIT-LINE.
           MOVE SPACES TO WS-FIELDS
           UNSTRING TSV-LINE DELIMITED BY X"09"
               INTO F(1) F(2) F(3) F(4) F(5) F(6) F(7) F(8) F(9)
                    F(10) F(11) F(12)
           END-UNSTRING.

      *> WS-TXT (decimal text) to WS-NU (unsigned 64 bit); WS-N20 is the display form.
       PARSE-U64.
           MOVE 0 TO WS-N20
           IF WS-TXT NOT = "-"
               MOVE FUNCTION TRIM(WS-TXT) TO WS-N20
           END-IF
           MOVE WS-N20 TO WS-NU.

       REPLAY-FILE-POINTS.
           MOVE "points.tsv" TO WS-TXT
           PERFORM OPEN-FIXTURE
           PERFORM READ-ROWS
           CLOSE TSV.

       REPLAY-FILE-POINTS32.
           MOVE "points_f32.tsv" TO WS-TXT
           PERFORM OPEN-FIXTURE
           PERFORM READ-ROWS
           CLOSE TSV.

       REPLAY-FILE-INTS.
           MOVE "integers.tsv" TO WS-TXT
           PERFORM OPEN-FIXTURE
           PERFORM READ-ROWS
           CLOSE TSV.

       READ-ROWS.
           PERFORM UNTIL WS-EOF = 1
               READ TSV AT END MOVE 1 TO WS-EOF
               NOT AT END
                   IF TSV-LINE(1:1) NOT = "#" AND TSV-LINE(1:8) NOT = "function"
                       PERFORM SPLIT-LINE
                       PERFORM DO-ROW
                   END-IF
               END-READ
           END-PERFORM.

       DO-ROW.
           MOVE F(1) TO WS-NAME
           MOVE 0 TO WS-ERR WS-HANDLED WS-HAVE-O
           IF MODE-INT
               IF F(9) NOT = "-" MOVE 1 TO WS-ERR END-IF
           ELSE
               IF F(12) NOT = "-" MOVE 1 TO WS-ERR END-IF
           END-IF
           MOVE F(3) TO WS-TXT PERFORM PARSE-U64
           MOVE WS-NU TO WS-1U
           MOVE F(5) TO WS-TXT PERFORM PARSE-U64
           MOVE WS-NU TO WS-AU
           MOVE F(6) TO WS-TXT PERFORM PARSE-U64
           MOVE WS-NU TO WS-BU
           MOVE WS-1U TO WS-NU
           MOVE FUNCTION NUMVAL(F(4)) TO WS-DIM
           MOVE WS-DIM TO WS-SZ
           MOVE WS-DIM TO WS-GLEN
           MOVE -1 TO WS-J
           IF F(7) NOT = "-"
               MOVE FUNCTION NUMVAL(F(7)) TO WS-J
           END-IF
           IF WS-DIM > 1024
               MOVE "dimension above 1024" TO WS-TXT
               PERFORM FAIL
               EXIT PARAGRAPH
           END-IF
           MOVE WS-AU TO WS-BASE
           IF MODE-INT
               PERFORM DO-INT-ROW
           ELSE
               IF NOT WS-ERR = 1 AND F(8) NOT = "-"
                   MOVE FUNCTION NUMVAL-F(F(8)) TO WS-O
                   MOVE 1 TO WS-HAVE-O
               END-IF
               MOVE 0 TO WS-SKIP
               PERFORM FIND-CASE
               IF WS-SKIP = 1
                   EXIT PARAGRAPH
               END-IF
               IF MODE-F32
                   PERFORM DO-F32-ROW
               ELSE
                   PERFORM DO-F64-ROW
               END-IF
           END-IF.

       FIND-CASE.
           MOVE 0 TO WS-CASE-IX
           IF F(2) NOT = "-"
               PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > CASE-COUNT
                   IF CASE-NAME(WS-I) = F(2) MOVE WS-I TO WS-CASE-IX END-IF
               END-PERFORM
               IF WS-CASE-IX = 0
                   MOVE "unknown case" TO WS-TXT PERFORM FAIL
               ELSE
                   PERFORM PARSE-GEN
                   PERFORM PARSE-SHIFT
               END-IF
           END-IF.

       PARSE-GEN.
           MOVE 1 TO WS-PTR
           MOVE 0 TO WS-I
           MOVE FUNCTION LENGTH(FUNCTION TRIM(CASE-GEN(WS-CASE-IX))) TO WS-LEN
           PERFORM UNTIL WS-PTR > WS-LEN OR WS-I >= 1024
               ADD 1 TO WS-I
               MOVE SPACES TO WS-TXT
               UNSTRING CASE-GEN(WS-CASE-IX) DELIMITED BY "," OR SPACE
                   INTO WS-TXT WITH POINTER WS-PTR
               END-UNSTRING
               MOVE 0 TO WS-N20
               MOVE FUNCTION TRIM(WS-TXT) TO WS-N20
               MOVE WS-N20 TO GEN(WS-I)
           END-PERFORM
           MOVE WS-I TO WS-GLEN.

       PARSE-SHIFT.
           MOVE 0 TO WS-I
           IF CASE-SHIFT(WS-CASE-IX) NOT = "-"
               MOVE 1 TO WS-PTR
               MOVE FUNCTION LENGTH(FUNCTION TRIM(CASE-SHIFT(WS-CASE-IX)))
                   TO WS-LEN
               PERFORM UNTIL WS-PTR > WS-LEN OR WS-I >= 1024
                   ADD 1 TO WS-I
                   MOVE SPACES TO WS-TXT
                   UNSTRING CASE-SHIFT(WS-CASE-IX) DELIMITED BY "," OR SPACE
                       INTO WS-TXT WITH POINTER WS-PTR
                   END-UNSTRING
      *> A not-a-number shift cannot be written in COBOL: that row is skipped.
                   IF WS-TXT(1:3) = "nan"
                       MOVE 1 TO WS-SKIP
                   ELSE
                       COMPUTE SHF(WS-I) = FUNCTION NUMVAL-F(WS-TXT)
                       MOVE SHF(WS-I) TO SHF32(WS-I)
                   END-IF
               END-PERFORM
           END-IF
           MOVE WS-I TO WS-SLEN.

       DO-F64-ROW.
           MOVE 0 TO WS-STATUS
           MOVE 0 TO WS-X
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 1024
               MOVE 0 TO OD(WS-I)
           END-PERFORM
           EVALUATE FUNCTION TRIM(WS-NAME)
           WHEN "radical_inverse"
               CALL "rm_qmc_radical_inverse" USING BY VALUE WS-NU WS-BASE
                   BY REFERENCE OD(1) RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "van_der_corput"
               CALL "rm_qmc_van_der_corput" USING BY VALUE WS-NU
                   BY REFERENCE OD(1) RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "unit_from_u64"
               CALL "rm_qmc_unit_from_u64" USING BY VALUE WS-NU
                   BY REFERENCE OD(1) RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "scrambled_radical_inverse"
               CALL "rm_qmc_scrambled_radical_inverse" USING BY VALUE WS-NU
                   WS-BASE WS-BU BY REFERENCE OD(1) RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "owen_van_der_corput"
               CALL "rm_qmc_owen_van_der_corput" USING BY VALUE WS-NU WS-BU
                   BY REFERENCE OD(1) RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "halton_point"
               CALL "rm_qmc_halton_point" USING BY VALUE WS-NU
                   BY REFERENCE OD(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "scrambled_halton_point"
               CALL "rm_qmc_scrambled_halton_point" USING BY VALUE WS-NU WS-BU
                   BY REFERENCE OD(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "leaped_halton_point"
               CALL "rm_qmc_leaped_halton_point" USING BY VALUE WS-NU WS-AU
                   BY REFERENCE OD(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "hammersley_point"
               CALL "rm_qmc_hammersley_point" USING BY VALUE WS-NU WS-AU
                   BY REFERENCE OD(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "owen_sobol_point"
               CALL "rm_qmc_owen_sobol_point" USING BY VALUE WS-NU WS-BU
                   BY REFERENCE OD(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "sobol_point"
               CALL "rm_qmc_sobol_point" USING BY VALUE WS-NU
                   BY REFERENCE OD(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "lattice_point"
               CALL "rm_qmc_lattice_point" USING BY VALUE WS-NU WS-AU
                   BY REFERENCE GEN(1) BY VALUE WS-GLEN
                   BY REFERENCE OD(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "shifted_lattice_point"
               CALL "rm_qmc_shifted_lattice_point" USING BY VALUE WS-NU WS-AU
                   BY REFERENCE GEN(1) BY VALUE WS-GLEN
                   BY REFERENCE SHF(1) BY VALUE WS-SLEN
                   BY REFERENCE OD(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN OTHER
               MOVE 1 TO WS-HANDLED
           END-EVALUATE
           IF WS-HANDLED = 1 EXIT PARAGRAPH END-IF
           IF WS-ERR = 1
               ADD 1 TO WS-REJECTED
               IF WS-STATUS = 0
                   MOVE "error row gave status 0" TO WS-TXT PERFORM FAIL
               END-IF
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO WS-CHECKED
           IF WS-STATUS NOT = 0
               MOVE "status not 0" TO WS-TXT PERFORM FAIL
           ELSE
               IF WS-J >= 0 AND WS-HAVE-O = 1
                   MOVE OD(WS-J + 1) TO WS-X
                   PERFORM CHECK-NEAR
               END-IF
           END-IF.

      *> Agree within 4 units in the last place (relative 1e-15, or 1e-300).
       CHECK-NEAR.
           COMPUTE WS-DIFF = WS-X - WS-O
           IF WS-DIFF < 0 COMPUTE WS-DIFF = 0 - WS-DIFF END-IF
           IF WS-O < 0 COMPUTE WS-TOL = (0 - WS-O) * 1.0E-15
           ELSE COMPUTE WS-TOL = WS-O * 1.0E-15 END-IF
           IF WS-TOL < 1.0E-300 MOVE 1.0E-300 TO WS-TOL END-IF
           IF WS-DIFF > WS-TOL
               MOVE "value differs" TO WS-TXT
               PERFORM FAIL
           END-IF.

       DO-F32-ROW.
           MOVE 0 TO WS-STATUS
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 1024
               MOVE 0 TO OS(WS-I)
           END-PERFORM
           EVALUATE FUNCTION TRIM(WS-NAME)
           WHEN "radical_inverse"
               CALL "rm_qmc_radical_inverse_f32" USING BY VALUE WS-NU WS-BASE
                   BY REFERENCE OS(1) RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "van_der_corput"
               CALL "rm_qmc_van_der_corput_f32" USING BY VALUE WS-NU
                   BY REFERENCE OS(1) RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "unit_from_u64"
               CALL "rm_qmc_unit_from_u64_f32" USING BY VALUE WS-NU
                   BY REFERENCE OS(1) RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "scrambled_radical_inverse"
               CALL "rm_qmc_scrambled_radical_inverse_f32" USING BY VALUE
                   WS-NU WS-BASE WS-BU BY REFERENCE OS(1) RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "owen_van_der_corput"
               CALL "rm_qmc_owen_van_der_corput_f32" USING BY VALUE WS-NU
                   WS-BU BY REFERENCE OS(1) RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "halton_point"
               CALL "rm_qmc_halton_point_f32" USING BY VALUE WS-NU
                   BY REFERENCE OS(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "scrambled_halton_point"
               CALL "rm_qmc_scrambled_halton_point_f32" USING BY VALUE
                   WS-NU WS-BU BY REFERENCE OS(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "leaped_halton_point"
               CALL "rm_qmc_leaped_halton_point_f32" USING BY VALUE WS-NU
                   WS-AU BY REFERENCE OS(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "hammersley_point"
               CALL "rm_qmc_hammersley_point_f32" USING BY VALUE WS-NU
                   WS-AU BY REFERENCE OS(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "owen_sobol_point"
               CALL "rm_qmc_owen_sobol_point_f32" USING BY VALUE WS-NU
                   WS-BU BY REFERENCE OS(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "sobol_point"
               CALL "rm_qmc_sobol_point_f32" USING BY VALUE WS-NU
                   BY REFERENCE OS(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "lattice_point"
               CALL "rm_qmc_lattice_point_f32" USING BY VALUE WS-NU WS-AU
                   BY REFERENCE GEN(1) BY VALUE WS-GLEN
                   BY REFERENCE OS(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "shifted_lattice_point"
               CALL "rm_qmc_shifted_lattice_point_f32" USING BY VALUE WS-NU
                   WS-AU BY REFERENCE GEN(1) BY VALUE WS-GLEN
                   BY REFERENCE SHF32(1) BY VALUE WS-SLEN
                   BY REFERENCE OS(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN OTHER
               MOVE 1 TO WS-HANDLED
           END-EVALUATE
           IF WS-HANDLED = 1 EXIT PARAGRAPH END-IF
           IF WS-ERR = 1
               ADD 1 TO WS-REJECTED
               IF WS-STATUS = 0
                   MOVE "error row gave status 0" TO WS-TXT PERFORM FAIL
               END-IF
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO WS-CHECKED
           IF WS-STATUS NOT = 0
               MOVE "status not 0" TO WS-TXT PERFORM FAIL
           ELSE
               IF WS-J >= 0 AND WS-HAVE-O = 1
                   MOVE OS(WS-J + 1) TO WS-X
                   COMPUTE WS-DIFF = WS-X - WS-O
                   IF WS-DIFF < 0 COMPUTE WS-DIFF = 0 - WS-DIFF END-IF
                   COMPUTE WS-TOL = WS-O * 4.0E-7
                   IF WS-TOL < 1.0E-30 MOVE 1.0E-30 TO WS-TOL END-IF
                   IF WS-DIFF > WS-TOL
                       MOVE "f32 value differs" TO WS-TXT
                       PERFORM FAIL
                   END-IF
               END-IF
           END-IF.

       DO-INT-ROW.
           MOVE 0 TO WS-STATUS
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 1024
               MOVE 0 TO OU(WS-I)
           END-PERFORM
           MOVE 0 TO RM-FRACTION-NUM-LO RM-FRACTION-NUM-HI
               RM-FRACTION-DEN-LO RM-FRACTION-DEN-HI
           EVALUATE FUNCTION TRIM(WS-NAME)
           WHEN "mix64"
               CALL "rm_qmc_mix64" USING BY VALUE WS-NU
                   BY REFERENCE OU(1) RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "dimension_seed"
               MOVE WS-AU TO WS-SZ
               CALL "rm_qmc_dimension_seed" USING BY VALUE WS-NU WS-SZ
                   BY REFERENCE OU(1) RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "nth_prime"
               MOVE WS-NU TO WS-SZ
               CALL "rm_qmc_nth_prime" USING BY VALUE WS-SZ
                   BY REFERENCE WS-1P RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE WS-1P TO OU(1)
           WHEN "owen_scramble_u64"
               CALL "rm_qmc_owen_scramble_u64" USING BY VALUE WS-NU WS-BU
                   BY REFERENCE OU(1) RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "sobol_point_u64"
               CALL "rm_qmc_sobol_point_u64" USING BY VALUE WS-NU
                   BY REFERENCE OU(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "korobov_generator"
               CALL "rm_qmc_korobov_generator" USING BY VALUE WS-AU WS-BU
                   BY REFERENCE OU(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "radical_inverse_exact"
               CALL "rm_qmc_radical_inverse_exact" USING BY VALUE WS-NU
                   WS-BASE BY REFERENCE RM-QMC-FRACTION RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
               IF WS-J = 0 MOVE RM-FRACTION-NUM-LO TO OU(1) END-IF
               IF WS-J = 1 MOVE RM-FRACTION-DEN-LO TO OU(1) END-IF
               IF WS-STATUS = 0 AND (RM-FRACTION-NUM-HI NOT = 0
                   OR RM-FRACTION-DEN-HI NOT = 0)
                   EXIT PARAGRAPH
               END-IF
               IF WS-STATUS = 0 AND WS-ERR = 0
                   MOVE F(8) TO WS-TXT
                   PERFORM PARSE-U64
                   ADD 1 TO WS-CHECKED
                   MOVE OU(1) TO WS-N20B
                   IF WS-N20B NOT = WS-N20
                       MOVE "exact value differs" TO WS-TXT PERFORM FAIL
                   END-IF
                   EXIT PARAGRAPH
               END-IF
           WHEN OTHER
               EXIT PARAGRAPH
           END-EVALUATE
           IF WS-ERR = 1
               ADD 1 TO WS-REJECTED
               IF WS-STATUS = 0
                   MOVE "error row gave status 0" TO WS-TXT PERFORM FAIL
               END-IF
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO WS-CHECKED
           IF WS-STATUS NOT = 0
               MOVE "status not 0" TO WS-TXT PERFORM FAIL
           ELSE
               IF WS-J >= 0
                   MOVE F(8) TO WS-TXT
                   PERFORM PARSE-U64
                   MOVE OU(WS-J + 1) TO WS-N20B
                   IF WS-N20B NOT = WS-N20
                       MOVE "integer differs" TO WS-TXT PERFORM FAIL
                   END-IF
               END-IF
           END-IF.

       CHECK-ERRORS.
           MOVE "check-errors" TO WS-NAME
      *> base 1 and base 0: invalid_input, no stop
           MOVE 5 TO WS-NU
           MOVE 1 TO WS-BASE
           CALL "rm_qmc_radical_inverse" USING BY VALUE WS-NU WS-BASE
               BY REFERENCE WS-X RM-QMC-ERROR-DETAIL
               RETURNING WS-STATUS
           IF WS-STATUS = 0 MOVE "base 1 must fail" TO WS-TXT PERFORM FAIL END-IF
           CALL "rm_qmc_error_kind" USING BY VALUE WS-STATUS
               RETURNING WS-I
           IF WS-I NOT = RM-QMC-INVALID-INPUT
               MOVE "base 1 kind" TO WS-TXT PERFORM FAIL
           END-IF
           IF RM-DETAIL-CODE NOT = WS-STATUS
               MOVE "detail was not filled" TO WS-TXT PERFORM FAIL
           END-IF
           MOVE 0 TO WS-BASE
           CALL "rm_qmc_radical_inverse" USING BY VALUE WS-NU WS-BASE
               BY REFERENCE WS-X BY VALUE WS-NULL
               RETURNING WS-STATUS
           IF WS-STATUS = 0 MOVE "base 0 must fail" TO WS-TXT PERFORM FAIL END-IF
      *> null output pointer: null_pointer, no stop
           MOVE 1 TO WS-SZ
           CALL "rm_qmc_halton_point" USING BY VALUE WS-NU
               BY VALUE WS-NULL BY VALUE WS-SZ BY VALUE WS-NULL
               RETURNING WS-STATUS
           IF WS-STATUS = 0 MOVE "null out must fail" TO WS-TXT PERFORM FAIL END-IF
      *> empty out: fail; three values: pass
           MOVE 0 TO WS-SZ
           CALL "rm_qmc_halton_point" USING BY VALUE WS-NU
               BY REFERENCE OD(1) BY VALUE WS-SZ BY VALUE WS-NULL
               RETURNING WS-STATUS
           IF WS-STATUS = 0 MOVE "empty out must fail" TO WS-TXT PERFORM FAIL END-IF
           MOVE 3 TO WS-SZ
           CALL "rm_qmc_halton_point" USING BY VALUE WS-NU
               BY REFERENCE OD(1) BY VALUE WS-SZ BY VALUE WS-NULL
               RETURNING WS-STATUS
           IF WS-STATUS NOT = 0 MOVE "3 values must pass" TO WS-TXT PERFORM FAIL
           END-IF
      *> discrepancy: length that is not a multiple of dim fails
           MOVE 0.5 TO OD(1) OD(2) OD(3) OD(4) OD(5) OD(6)
           MOVE 4 TO WS-SZ
           MOVE 3 TO WS-GLEN
           CALL "rm_qmc_l2_star_discrepancy_squared" USING
               BY REFERENCE OD(1) BY VALUE WS-SZ WS-GLEN
               BY REFERENCE WS-X BY VALUE WS-NULL
               RETURNING WS-STATUS
           IF WS-STATUS = 0 MOVE "bad points length must fail" TO WS-TXT
               PERFORM FAIL END-IF
           MOVE 3 TO WS-SZ
           CALL "rm_qmc_l2_star_discrepancy_squared" USING
               BY REFERENCE OD(1) BY VALUE WS-SZ WS-GLEN
               BY REFERENCE WS-X BY VALUE WS-NULL
               RETURNING WS-STATUS
           IF WS-STATUS NOT = 0 MOVE "2 points in 3 dim must pass"
               TO WS-TXT PERFORM FAIL END-IF
           ADD 6 TO WS-REJECTED
           ADD 2 TO WS-CHECKED.

       CHECK-VERSION.
           MOVE "version" TO WS-NAME
           CALL "rm_qmc_version" RETURNING WS-VP
           IF WS-VP = NULL
               MOVE "version is null" TO WS-TXT PERFORM FAIL
           ELSE
               DISPLAY "C library version loaded"
           END-IF.
