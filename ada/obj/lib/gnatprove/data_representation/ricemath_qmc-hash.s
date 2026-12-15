	.file	"ricemath_qmc-hash.adb"
	.text
	.align 2
	.globl	ricemath_qmc__hash__mix64
	.type	ricemath_qmc__hash__mix64, @function
ricemath_qmc__hash__mix64:
.LFB2:
	.cfi_startproc
	movabsq	$-7046029254386353131, %rax
	addq	%rdi, %rax
	movq	%rax, %rdi
	shrq	$30, %rdi
	xorq	%rax, %rdi
	movabsq	$-4658895280553007687, %rax
	imulq	%rax, %rdi
	movq	%rdi, %rdx
	shrq	$27, %rdx
	xorq	%rdi, %rdx
	movabsq	$-7723592293110705685, %rax
	imulq	%rax, %rdx
	movq	%rdx, %rax
	shrq	$31, %rax
	xorq	%rdx, %rax
	ret
	.cfi_endproc
.LFE2:
	.size	ricemath_qmc__hash__mix64, .-ricemath_qmc__hash__mix64
	.align 2
	.globl	ricemath_qmc__hash__dimension_seed
	.type	ricemath_qmc__hash__dimension_seed, @function
ricemath_qmc__hash__dimension_seed:
.LFB3:
	.cfi_startproc
	pushq	%rbx
	.cfi_def_cfa_offset 16
	.cfi_offset 3, -16
	movq	%rdi, %rbx
	leaq	1(%rsi), %rdi
	call	ricemath_qmc__hash__mix64
	xorq	%rax, %rbx
	movq	%rbx, %rdi
	call	ricemath_qmc__hash__mix64
	popq	%rbx
	.cfi_def_cfa_offset 8
	ret
	.cfi_endproc
.LFE3:
	.size	ricemath_qmc__hash__dimension_seed, .-ricemath_qmc__hash__dimension_seed
	.globl	ricemath_qmc__hash_E
	.data
	.align 2
	.type	ricemath_qmc__hash_E, @object
	.size	ricemath_qmc__hash_E, 2
ricemath_qmc__hash_E:
	.zero	2
	.ident	"GCC: (GNAT-FSF-builds) 16.1.0"
	.section	.note.GNU-stack,"",@progbits
