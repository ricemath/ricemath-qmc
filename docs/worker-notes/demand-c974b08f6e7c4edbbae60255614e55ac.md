Start: inspect gate.sh C# section; failing: package lacks runtimes/linux-x64/native/libricemath_qmc_capi.so
Fixed csproj glob (runtimes/**/*) so native file lands in package; verified with dummy stage.
