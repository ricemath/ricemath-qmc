      *> Replays the rows of tests/data/lms_sobol.tsv, interlaced.tsv,
      *> permuted_halton.tsv and embedded_lattice.tsv (single precision files too)
      *> through the COBOL calls of the C library. Error rows must give a status
      *> that is not 0 and must not stop the program.
      *> The data folder is the environment variable RICEMATH_DATA.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAYDATA.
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
       01 WS-PATH                 PIC X(1100).
       01 WS-DIR                  PIC X(1024).
       01 WS-FS                   PIC XX.
       01 WS-FIELDS.
          05 F                    PIC X(1024) OCCURS 12 TIMES.
       01 WS-NAME                 PIC X(40).
       01 WS-TXT                  PIC X(1024).
       01 WS-N20                  PIC 9(20).
       01 WS-LEN                  PIC 9(4) COMP-5.
       01 WS-I                    PIC 9(4) COMP-5.
       01 WS-J                    PIC S9(9) COMP-5.
       01 WS-PTR                  PIC 9(4) COMP-5.
       01 WS-NU                   BINARY-DOUBLE UNSIGNED.
       01 WS-AU                   BINARY-DOUBLE UNSIGNED.
       01 WS-BU                   BINARY-DOUBLE UNSIGNED.
       01 WS-EXPECT               BINARY-DOUBLE UNSIGNED.
       01 WS-ALPHA                BINARY-LONG UNSIGNED.
       01 WS-BASE                 BINARY-LONG UNSIGNED.
       01 WS-MMAX                 BINARY-LONG UNSIGNED.
       01 WS-SZ                   BINARY-C-LONG UNSIGNED.
       01 WS-GLEN                 BINARY-C-LONG UNSIGNED.
       01 WS-STATUS               BINARY-LONG.
       01 WS-ERR                  PIC 9 VALUE 0.
       01 WS-F32                  PIC 9 VALUE 0.
       01 WS-KIND                 PIC 9 VALUE 0.
       01 WS-HANDLED              PIC 9 VALUE 0.
       01 WS-O                    COMP-2.
       01 WS-X                    COMP-2.
       01 WS-DIFF                 COMP-2.
       01 WS-TOL                  COMP-2.
       01 WS-REL                  COMP-2.
       01 OUT-D.
          05 OD                   COMP-2 OCCURS 1024 TIMES.
       01 OUT-S.
          05 OS                   COMP-1 OCCURS 1024 TIMES.
       01 OUT-U.
          05 OU                   BINARY-DOUBLE UNSIGNED OCCURS 1024 TIMES.
       01 GEN-T.
          05 GEN                  BINARY-DOUBLE UNSIGNED OCCURS 1024 TIMES.
       01 WGT-T.
          05 WGT                  COMP-2 OCCURS 1024 TIMES.
       01 WORK-T.
          05 WRK                  COMP-2 OCCURS 1048577 TIMES.
       01 WS-WLEN                 BINARY-C-LONG UNSIGNED.
       01 WS-WKLEN                BINARY-C-LONG UNSIGNED.
       01 WS-CRIT                 COMP-2.
       01 WS-LIST                 PIC X(1024).
       01 WS-CHECKED              PIC 9(9) COMP-5 VALUE 0.
       01 WS-REJECTED             PIC 9(9) COMP-5 VALUE 0.
       01 WS-FAILURES             PIC 9(9) COMP-5 VALUE 0.
       01 WS-SHOW                 PIC Z(8)9.
       01 WS-SHOW2                PIC Z(8)9.
       01 WS-SHOW3                PIC Z(8)9.
       01 WS-EOF                  PIC 9 VALUE 0.

       PROCEDURE DIVISION.
       MAIN.
           ACCEPT WS-DIR FROM ENVIRONMENT "RICEMATH_DATA"
           IF WS-DIR = SPACES
               MOVE "tests/data" TO WS-DIR
           END-IF
           MOVE 1 TO WS-KIND
           MOVE 0 TO WS-F32
           MOVE "lms_sobol.tsv" TO WS-TXT PERFORM REPLAY-FILE
           MOVE "interlaced.tsv" TO WS-TXT PERFORM REPLAY-FILE
           MOVE "permuted_halton.tsv" TO WS-TXT PERFORM REPLAY-FILE
           MOVE 1 TO WS-F32
           MOVE "lms_sobol_f32.tsv" TO WS-TXT PERFORM REPLAY-FILE
           MOVE "interlaced_f32.tsv" TO WS-TXT PERFORM REPLAY-FILE
           MOVE "permuted_halton_f32.tsv" TO WS-TXT PERFORM REPLAY-FILE
           MOVE 2 TO WS-KIND
           MOVE 0 TO WS-F32
           MOVE "embedded_lattice.tsv" TO WS-TXT PERFORM REPLAY-FILE
           MOVE 3 TO WS-KIND
           MOVE "cbc.tsv" TO WS-TXT PERFORM REPLAY-FILE
           MOVE 4 TO WS-KIND
           MOVE "lattice_criterion.tsv" TO WS-TXT PERFORM REPLAY-FILE
           MOVE 2 TO WS-KIND
           MOVE 1 TO WS-F32
           MOVE "embedded_lattice_f32.tsv" TO WS-TXT PERFORM REPLAY-FILE
           MOVE WS-CHECKED TO WS-SHOW
           MOVE WS-REJECTED TO WS-SHOW2
           MOVE WS-FAILURES TO WS-SHOW3
           DISPLAY "replay_data: " FUNCTION TRIM(WS-SHOW) " values checked, "
               FUNCTION TRIM(WS-SHOW2) " rejections checked, "
               FUNCTION TRIM(WS-SHOW3) " failures"
           IF WS-CHECKED < 1000 OR WS-REJECTED < 1
               DISPLAY "replay_data: too few rows were replayed"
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

       REPLAY-FILE.
           MOVE SPACES TO WS-PATH
           STRING FUNCTION TRIM(WS-DIR) "/" FUNCTION TRIM(WS-TXT)
               DELIMITED BY SIZE INTO WS-PATH
           OPEN INPUT TSV
           IF WS-FS NOT = "00"
               MOVE "cannot open data file" TO WS-TXT
               PERFORM FAIL
               EXIT PARAGRAPH
           END-IF
           MOVE 0 TO WS-EOF
           PERFORM UNTIL WS-EOF = 1
               READ TSV AT END MOVE 1 TO WS-EOF
               NOT AT END
                   IF TSV-LINE(1:1) NOT = "#" AND TSV-LINE(1:8) NOT = "function"
                       MOVE SPACES TO WS-FIELDS
                       UNSTRING TSV-LINE DELIMITED BY X"09"
                           INTO F(1) F(2) F(3) F(4) F(5) F(6) F(7) F(8)
                                F(9) F(10) F(11) F(12)
                       END-UNSTRING
                       EVALUATE WS-KIND
                       WHEN 1 PERFORM DO-GENERIC-ROW
                       WHEN 2 PERFORM DO-EMBEDDED-ROW
                       WHEN 3 PERFORM DO-CBC-ROW
                       WHEN 4 PERFORM DO-CRIT-ROW
                       END-EVALUATE
                   END-IF
               END-READ
           END-PERFORM
           CLOSE TSV.

      *> WS-TXT (decimal text) to WS-NU (unsigned 64 bit).
       PARSE-U64.
           MOVE 0 TO WS-N20
           IF WS-TXT NOT = "-"
               MOVE FUNCTION TRIM(WS-TXT) TO WS-N20
           END-IF
           MOVE WS-N20 TO WS-NU.

      *> Columns: function case n dim a b j o exact ulps x error.
       DO-GENERIC-ROW.
           MOVE F(1) TO WS-NAME
           MOVE 0 TO WS-ERR WS-HANDLED
           IF F(12) NOT = "-" MOVE 1 TO WS-ERR END-IF
           MOVE F(5) TO WS-TXT PERFORM PARSE-U64
           MOVE WS-NU TO WS-AU
           MOVE F(6) TO WS-TXT PERFORM PARSE-U64
           MOVE WS-NU TO WS-BU
           MOVE F(3) TO WS-TXT PERFORM PARSE-U64
           MOVE WS-AU TO WS-ALPHA
           MOVE WS-AU TO WS-BASE
           MOVE FUNCTION NUMVAL(F(4)) TO WS-SZ
           MOVE -1 TO WS-J
           IF F(7) NOT = "-" MOVE FUNCTION NUMVAL(F(7)) TO WS-J END-IF
           IF WS-SZ > 1024
               EXIT PARAGRAPH
           END-IF
           PERFORM CLEAR-OUT
           IF WS-F32 = 1
               PERFORM CALL-GENERIC-F32
           ELSE
               PERFORM CALL-GENERIC-F64
           END-IF
           IF WS-HANDLED = 0 PERFORM CHECK-RESULT END-IF.

       CLEAR-OUT.
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > WS-SZ + 1 OR WS-I > 1024
               MOVE 0 TO OD(WS-I) OS(WS-I) OU(WS-I)
           END-PERFORM.

      *> a column is the first number of the function, b column the second.
       CALL-GENERIC-F64.
           EVALUATE FUNCTION TRIM(WS-NAME)
           WHEN "digital_shift_sobol_point"
               CALL "rm_qmc_digital_shift_sobol_point" USING BY VALUE WS-NU
                   WS-AU BY REFERENCE OD(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "lms_sobol_point"
               CALL "rm_qmc_lms_sobol_point" USING BY VALUE WS-NU
                   WS-AU BY REFERENCE OD(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "lms_sobol_point_u64"
               CALL "rm_qmc_lms_sobol_point_u64" USING BY VALUE WS-NU
                   WS-AU BY REFERENCE OU(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "interlaced_sobol_point"
               CALL "rm_qmc_interlaced_sobol_point" USING BY VALUE WS-NU
                   WS-ALPHA BY REFERENCE OD(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "interlaced_sobol_point_u64"
               CALL "rm_qmc_interlaced_sobol_point_u64" USING BY VALUE WS-NU
                   WS-ALPHA BY REFERENCE OU(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "permuted_radical_inverse"
               CALL "rm_qmc_permuted_radical_inverse" USING BY VALUE WS-NU
                   WS-BASE WS-BU BY REFERENCE OD(1)
                   RM-QMC-ERROR-DETAIL RETURNING WS-STATUS
           WHEN "permuted_halton_point"
               CALL "rm_qmc_permuted_halton_point" USING BY VALUE WS-NU
                   WS-BU BY REFERENCE OD(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN OTHER
               MOVE 1 TO WS-HANDLED
           END-EVALUATE.

       CALL-GENERIC-F32.
           EVALUATE FUNCTION TRIM(WS-NAME)
           WHEN "digital_shift_sobol_point"
               CALL "rm_qmc_digital_shift_sobol_point_f32" USING BY VALUE WS-NU
                   WS-AU BY REFERENCE OS(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "lms_sobol_point"
               CALL "rm_qmc_lms_sobol_point_f32" USING BY VALUE WS-NU
                   WS-AU BY REFERENCE OS(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "interlaced_sobol_point"
               CALL "rm_qmc_interlaced_sobol_point_f32" USING BY VALUE WS-NU
                   WS-ALPHA BY REFERENCE OS(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN "permuted_radical_inverse"
               CALL "rm_qmc_permuted_radical_inverse_f32" USING BY VALUE WS-NU
                   WS-BASE WS-BU BY REFERENCE OS(1)
                   RM-QMC-ERROR-DETAIL RETURNING WS-STATUS
           WHEN "permuted_halton_point"
               CALL "rm_qmc_permuted_halton_point_f32" USING BY VALUE WS-NU
                   WS-BU BY REFERENCE OS(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           WHEN OTHER
               MOVE 1 TO WS-HANDLED
           END-EVALUATE.

      *> Columns: function i m_max generator dim variant j o x numerator ulps.
       DO-EMBEDDED-ROW.
           MOVE F(1) TO WS-NAME
           MOVE 0 TO WS-ERR
           IF F(6) = "error" MOVE 1 TO WS-ERR END-IF
           MOVE F(2) TO WS-TXT PERFORM PARSE-U64
           MOVE WS-NU TO WS-AU
           MOVE FUNCTION NUMVAL(F(3)) TO WS-MMAX
           MOVE FUNCTION NUMVAL(F(5)) TO WS-SZ
           MOVE -1 TO WS-J
           IF F(7) NOT = "-" MOVE FUNCTION NUMVAL(F(7)) TO WS-J END-IF
           IF WS-SZ > 1024
               EXIT PARAGRAPH
           END-IF
           PERFORM PARSE-GEN
           PERFORM CLEAR-OUT
           MOVE WS-AU TO WS-NU
           MOVE 0 TO WS-HANDLED
           IF WS-F32 = 1
               CALL "rm_qmc_embedded_lattice_point_f32" USING BY VALUE WS-NU
                   WS-MMAX BY REFERENCE GEN(1) BY VALUE WS-GLEN
                   BY REFERENCE OS(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           ELSE
               CALL "rm_qmc_embedded_lattice_point" USING BY VALUE WS-NU
                   WS-MMAX BY REFERENCE GEN(1) BY VALUE WS-GLEN
                   BY REFERENCE OD(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
           END-IF
           IF WS-ERR = 1
               PERFORM CHECK-RESULT
           ELSE
               PERFORM CHECK-EMBEDDED
           END-IF.

       CHECK-EMBEDDED.
      *> o is column 8; the u64 numerator (column 10) is checked on the u64 call.
           PERFORM CHECK-RESULT
           IF WS-F32 = 0 AND WS-STATUS = 0 AND WS-J >= 0
               MOVE F(10) TO WS-TXT PERFORM PARSE-U64
               MOVE WS-NU TO WS-EXPECT
               MOVE WS-AU TO WS-NU
               CALL "rm_qmc_embedded_lattice_point_u64" USING BY VALUE WS-NU
                   WS-MMAX BY REFERENCE GEN(1) BY VALUE WS-GLEN
                   BY REFERENCE OU(1) BY VALUE WS-SZ
                   BY REFERENCE RM-QMC-ERROR-DETAIL
                   RETURNING WS-STATUS
               IF WS-STATUS NOT = 0 OR OU(WS-J + 1) NOT = WS-EXPECT
                   MOVE "u64 numerator differs" TO WS-TXT PERFORM FAIL
               ELSE
                   ADD 1 TO WS-CHECKED
               END-IF
           END-IF.

       PARSE-GEN.
           MOVE 1 TO WS-PTR
           MOVE 0 TO WS-I
           MOVE FUNCTION LENGTH(FUNCTION TRIM(F(4))) TO WS-LEN
           IF F(4) = "-" MOVE 0 TO WS-LEN END-IF
           PERFORM UNTIL WS-PTR > WS-LEN OR WS-I >= 1024
               ADD 1 TO WS-I
               MOVE SPACES TO WS-TXT
               UNSTRING F(4) DELIMITED BY "," OR SPACE
                   INTO WS-TXT WITH POINTER WS-PTR
               END-UNSTRING
               MOVE 0 TO WS-N20
               MOVE FUNCTION TRIM(WS-TXT) TO WS-N20
               MOVE WS-N20 TO GEN(WS-I)
           END-PERFORM
           MOVE WS-I TO WS-GLEN.

      *> Error rows: status must not be 0. Other rows: status 0 and the value
      *> matches column o (u64 rows: equal; floats: relative 1e-15 or 1e-6 for f32).
       CHECK-RESULT.
           IF WS-ERR = 1
               ADD 1 TO WS-REJECTED
               IF WS-STATUS = 0
                   MOVE "error row gave status 0" TO WS-TXT PERFORM FAIL
               END-IF
               EXIT PARAGRAPH
           END-IF
           IF WS-STATUS NOT = 0
               MOVE "status not 0" TO WS-TXT PERFORM FAIL
               EXIT PARAGRAPH
           END-IF
           IF WS-J < 0 EXIT PARAGRAPH END-IF
           IF FUNCTION TRIM(WS-NAME)(FUNCTION LENGTH(FUNCTION TRIM(WS-NAME)) - 3:4) = "_u64"
               MOVE F(8) TO WS-TXT PERFORM PARSE-U64
               ADD 1 TO WS-CHECKED
               IF OU(WS-J + 1) NOT = WS-NU
                   MOVE "u64 value differs" TO WS-TXT PERFORM FAIL
               END-IF
               EXIT PARAGRAPH
           END-IF
           COMPUTE WS-O = FUNCTION NUMVAL-F(F(8))
           IF WS-F32 = 1
               MOVE OS(WS-J + 1) TO WS-X
               MOVE 1.0E-6 TO WS-REL
           ELSE
               MOVE OD(WS-J + 1) TO WS-X
               MOVE 1.0E-15 TO WS-REL
           END-IF
           ADD 1 TO WS-CHECKED
           COMPUTE WS-DIFF = WS-X - WS-O
           IF WS-DIFF < 0 COMPUTE WS-DIFF = 0 - WS-DIFF END-IF
           IF WS-O < 0 COMPUTE WS-TOL = (0 - WS-O) * WS-REL
           ELSE COMPUTE WS-TOL = WS-O * WS-REL END-IF
           IF WS-TOL < 1.0E-300 MOVE 1.0E-300 TO WS-TOL END-IF
           IF WS-DIFF > WS-TOL
               MOVE "value differs" TO WS-TXT
               PERFORM FAIL
           END-IF.

      *> WS-LIST (comma list of floats) to WGT, count in WS-WLEN. A list with
      *> a word that is not a number (nan, inf) sets WS-HANDLED to 1.
       PARSE-WEIGHTS.
           MOVE 0 TO WS-WLEN
           MOVE 1 TO WS-PTR
           MOVE FUNCTION LENGTH(FUNCTION TRIM(WS-LIST)) TO WS-LEN
           IF WS-LIST = SPACES MOVE 0 TO WS-LEN END-IF
           PERFORM UNTIL WS-PTR > WS-LEN OR WS-WLEN >= 1024
               ADD 1 TO WS-WLEN
               MOVE SPACES TO WS-TXT
               UNSTRING WS-LIST DELIMITED BY "," OR SPACE
                   INTO WS-TXT WITH POINTER WS-PTR
               END-UNSTRING
               IF WS-TXT(1:1) NOT = "-" AND WS-TXT(1:1) NOT NUMERIC
                   MOVE 1 TO WS-HANDLED
               ELSE
                   COMPUTE WGT(WS-WLEN) = FUNCTION NUMVAL-F(WS-TXT)
               END-IF
           END-PERFORM.

      *> |y - o| <= k * epsilon * scale with epsilon 2.220446049250313E-16.
       CHECK-BOUND.
           COMPUTE WS-DIFF = WS-X - WS-O
           IF WS-DIFF < 0 COMPUTE WS-DIFF = 0 - WS-DIFF END-IF
           COMPUTE WS-TOL = FUNCTION NUMVAL(F(WS-I)) * 2.220446049250313E-16
               * FUNCTION NUMVAL-F(F(WS-I + 1))
           ADD 1 TO WS-CHECKED
           IF WS-DIFF > WS-TOL
               MOVE "value differs" TO WS-TXT
               PERFORM FAIL
           END-IF.

      *> Columns: function n_points weights variant j o k scale.
       DO-CBC-ROW.
           MOVE F(1) TO WS-NAME
           MOVE 0 TO WS-ERR WS-HANDLED
           IF F(4) = "error" MOVE 1 TO WS-ERR END-IF
           MOVE F(2) TO WS-TXT PERFORM PARSE-U64
           MOVE F(3) TO WS-LIST PERFORM PARSE-WEIGHTS
           IF WS-HANDLED = 1 EXIT PARAGRAPH END-IF
           MOVE WS-WLEN TO WS-SZ
           MOVE WS-NU TO WS-WKLEN
           IF WS-WKLEN > 1048577 MOVE 1048577 TO WS-WKLEN END-IF
           MOVE 0 TO WS-J
           IF F(5) NOT = "-" MOVE FUNCTION NUMVAL(F(5)) TO WS-J END-IF
           PERFORM CLEAR-OUT
           CALL "rm_qmc_cbc_generator" USING BY VALUE WS-NU
               BY REFERENCE WGT(1) BY VALUE WS-WLEN
               BY REFERENCE OU(1) BY VALUE WS-WLEN
               BY REFERENCE WRK(1) BY VALUE WS-WKLEN
               BY REFERENCE WS-CRIT RM-QMC-ERROR-DETAIL
               RETURNING WS-STATUS
           IF WS-ERR = 1
               MOVE 1 TO WS-ERR
               PERFORM CHECK-RESULT
               EXIT PARAGRAPH
           END-IF
           IF WS-STATUS NOT = 0
               MOVE "status not 0" TO WS-TXT PERFORM FAIL
               EXIT PARAGRAPH
           END-IF
           IF F(4) = "z"
               MOVE F(6) TO WS-TXT PERFORM PARSE-U64
               ADD 1 TO WS-CHECKED
               IF OU(WS-J + 1) NOT = WS-NU
                   MOVE "generator differs" TO WS-TXT PERFORM FAIL
               END-IF
           ELSE
               MOVE WS-CRIT TO WS-X
               COMPUTE WS-O = FUNCTION NUMVAL-F(F(6))
               MOVE 7 TO WS-I
               PERFORM CHECK-BOUND
           END-IF.

      *> Columns: function n_points generator weights variant o k scale.
       DO-CRIT-ROW.
           MOVE F(1) TO WS-NAME
           MOVE 0 TO WS-ERR WS-HANDLED
           IF F(5) = "error" MOVE 1 TO WS-ERR END-IF
           MOVE F(2) TO WS-TXT PERFORM PARSE-U64
           MOVE F(4) TO WS-LIST PERFORM PARSE-WEIGHTS
           IF WS-HANDLED = 1 EXIT PARAGRAPH END-IF
           MOVE WS-WLEN TO WS-SZ
           MOVE F(3) TO F(4)
           PERFORM PARSE-GEN
           IF F(4) = SPACES MOVE 0 TO WS-GLEN END-IF
           CALL "rm_qmc_lattice_criterion" USING BY VALUE WS-NU
               BY REFERENCE GEN(1) BY VALUE WS-GLEN
               BY REFERENCE WGT(1) BY VALUE WS-SZ
               BY REFERENCE WS-CRIT RM-QMC-ERROR-DETAIL
               RETURNING WS-STATUS
           IF WS-ERR = 1
               PERFORM CHECK-RESULT
               EXIT PARAGRAPH
           END-IF
           IF WS-STATUS NOT = 0
               MOVE "status not 0" TO WS-TXT PERFORM FAIL
               EXIT PARAGRAPH
           END-IF
           MOVE WS-CRIT TO WS-X
           COMPUTE WS-O = FUNCTION NUMVAL-F(F(6))
           MOVE 7 TO WS-I
           PERFORM CHECK-BOUND.
