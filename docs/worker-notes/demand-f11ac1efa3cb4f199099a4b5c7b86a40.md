I will add the CPAN release workflow and the requested install guidance.
I will inspect existing Perl packaging tests, docs, and CI conventions first.
I will keep the workflow testable offline and ensure manual runs cannot publish.
I will run the Perl focused checks and project gate before finishing.
Inspected the CPAN package, current workflow pins, gate steps, and docs test constraints.
I will add exact workflow assertions to the existing dist test and then update install text.
The dist regression test now passes. The docs test needs a built C library in this offline checkout; its first run stopped before exercising the documentation example.
Next I will run the project gate, which builds the library and runs the Perl suite in the intended order.
