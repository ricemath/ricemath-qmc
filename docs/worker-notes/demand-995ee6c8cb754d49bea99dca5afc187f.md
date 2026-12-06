I will document the existing Perl binding and add a runnable example.
I will add tests that compare the example with the document and build a distribution in a temporary copy.
I will keep changes within the task paths and this required progress record.
I will run focused Perl checks and the declared project gate, without publishing or writing git metadata.
The documentation test fails on the missing guide and example as intended; make distcheck reports missing files without failing, so the tarball test will also verify packaged example and test members.
