      *> rm_qmc_sobol_table: caller-owned storage of 4097 words of 64 bits.
      *> Fill it only with rm_qmc_sobol_table_init.
       01 RM-QMC-SOBOL-TABLE.
          05 RM-SOBOL-STORAGE          USAGE BINARY-DOUBLE UNSIGNED
                                       OCCURS 4097 TIMES.
