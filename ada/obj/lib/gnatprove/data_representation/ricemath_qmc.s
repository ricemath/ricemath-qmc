	.file	"ricemath_qmc.adb"
	.text
	.align 2
	.globl	ricemath_qmc__errorD2
	.type	ricemath_qmc__errorD2, @function
ricemath_qmc__errorD2:
.LFB2:
	.cfi_startproc
	testb	%dil, %dil
	setne	%al
	ret
	.cfi_endproc
.LFE2:
	.size	ricemath_qmc__errorD2, .-ricemath_qmc__errorD2
	.align 2
	.globl	ricemath_qmc__errorD3
	.type	ricemath_qmc__errorD3, @function
ricemath_qmc__errorD3:
.LFB3:
	.cfi_startproc
	cmpb	$1, %dil
	setne	%al
	ret
	.cfi_endproc
.LFE3:
	.size	ricemath_qmc__errorD3, .-ricemath_qmc__errorD3
	.align 2
	.globl	ricemath_qmc__errorEQ
	.type	ricemath_qmc__errorEQ, @function
ricemath_qmc__errorEQ:
.LFB4:
	.cfi_startproc
	pushq	%r15
	.cfi_def_cfa_offset 16
	.cfi_offset 15, -16
	pushq	%r14
	.cfi_def_cfa_offset 24
	.cfi_offset 14, -24
	pushq	%r13
	.cfi_def_cfa_offset 32
	.cfi_offset 13, -32
	pushq	%r12
	.cfi_def_cfa_offset 40
	.cfi_offset 12, -40
	pushq	%rbp
	.cfi_def_cfa_offset 48
	.cfi_offset 6, -48
	pushq	%rbx
	.cfi_def_cfa_offset 56
	.cfi_offset 3, -56
	subq	$24, %rsp
	.cfi_def_cfa_offset 80
	movl	4(%rsi), %r12d
	movl	8(%rsi), %r15d
	movl	4(%rdi), %ecx
	movl	8(%rdi), %r13d
	movzbl	(%rdi), %r14d
	cmpb	%r14b, (%rsi)
	setne	%al
	cmpl	%ecx, %r12d
	setne	%dl
	orl	%edx, %eax
	cmpl	%r13d, %r15d
	setne	%dl
	orb	%dl, %al
	movb	%al, 7(%rsp)
	je	.L15
	movb	$0, 7(%rsp)
.L3:
	movzbl	7(%rsp), %eax
	addq	$24, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 56
	popq	%rbx
	.cfi_def_cfa_offset 48
	popq	%rbp
	.cfi_def_cfa_offset 40
	popq	%r12
	.cfi_def_cfa_offset 32
	popq	%r13
	.cfi_def_cfa_offset 24
	popq	%r14
	.cfi_def_cfa_offset 16
	popq	%r15
	.cfi_def_cfa_offset 8
	ret
.L15:
	.cfi_restore_state
	movq	%rdi, %rbp
	movq	%rsi, %rbx
	movslq	%ecx, %rax
	movq	%rax, 8(%rsp)
	testl	%r12d, %r12d
	jg	.L12
	testl	%ecx, %ecx
	jle	.L5
.L12:
	leaq	12(%rbx), %rsi
	leaq	12(%rbp), %rdi
	movq	8(%rsp), %rdx
	call	memcmp@PLT
	testl	%eax, %eax
	jne	.L3
.L5:
	movslq	%r12d, %r12
	addq	$15, %r12
	movq	8(%rsp), %rdi
	addq	$15, %rdi
	testb	%r14b, %r14b
	jne	.L7
	testl	%r15d, %r15d
	jg	.L13
	movb	$1, 7(%rsp)
	testl	%r13d, %r13d
	jle	.L3
.L13:
	movslq	%r13d, %rdx
	andq	$-4, %r12
	leaq	(%rbx,%r12), %rsi
	andq	$-4, %rdi
	addq	%rbp, %rdi
	call	memcmp@PLT
	testl	%eax, %eax
	sete	7(%rsp)
	jmp	.L3
.L7:
	shrq	$2, %rdi
	shrq	$2, %r12
	movl	(%rbx,%r12,4), %eax
	cmpl	%eax, 0(%rbp,%rdi,4)
	jne	.L3
	movl	4(%rbx,%r12,4), %eax
	cmpl	%eax, 4(%rbp,%rdi,4)
	sete	7(%rsp)
	jmp	.L3
	.cfi_endproc
.LFE4:
	.size	ricemath_qmc__errorEQ, .-ricemath_qmc__errorEQ
	.align 2
	.globl	ricemath_qmc__errorIP
	.type	ricemath_qmc__errorIP, @function
ricemath_qmc__errorIP:
.LFB5:
	.cfi_startproc
	movb	%sil, (%rdi)
	movl	%edx, 4(%rdi)
	movl	%ecx, 8(%rdi)
	ret
	.cfi_endproc
.LFE5:
	.size	ricemath_qmc__errorIP, .-ricemath_qmc__errorIP
	.section	.rodata.str1.8,"aMS",@progbits,1
	.align 8
.LC2:
	.string	"failed precondition from ricemath_qmc.ads:37"
	.section	.rodata
	.align 8
.LC0:
	.long	1
	.long	44
	.text
	.align 2
	.globl	ricemath_qmc__invalid_input_error
	.type	ricemath_qmc__invalid_input_error, @function
ricemath_qmc__invalid_input_error:
.LFB6:
	.cfi_startproc
	pushq	%r15
	.cfi_def_cfa_offset 16
	.cfi_offset 15, -16
	pushq	%r14
	.cfi_def_cfa_offset 24
	.cfi_offset 14, -24
	pushq	%r13
	.cfi_def_cfa_offset 32
	.cfi_offset 13, -32
	pushq	%r12
	.cfi_def_cfa_offset 40
	.cfi_offset 12, -40
	pushq	%rbp
	.cfi_def_cfa_offset 48
	.cfi_offset 6, -48
	pushq	%rbx
	.cfi_def_cfa_offset 56
	.cfi_offset 3, -56
	subq	$24, %rsp
	.cfi_def_cfa_offset 80
	movq	%rdi, (%rsp)
	movq	%rdx, 8(%rsp)
	cmpl	$1, (%rsi)
	jne	.L29
	movq	%rsi, %r12
	movq	%rcx, %r13
	cmpl	$1, (%rcx)
	jne	.L30
	movl	4(%rsi), %edx
	testl	%edx, %edx
	movl	$0, %r15d
	cmovns	%edx, %r15d
	movslq	%r15d, %r15
	movl	4(%rcx), %eax
	testl	%eax, %eax
	movl	$0, %r14d
	cmovns	%eax, %r14d
	movslq	%r14d, %r14
	movslq	%edx, %rbx
	addq	$15, %rbx
	andq	$-4, %rbx
	testl	%edx, %edx
	movl	$12, %edx
	cmovle	%rdx, %rbx
	movslq	%eax, %rdi
	addq	$3, %rdi
	andq	$-4, %rdi
	testl	%eax, %eax
	movl	$0, %eax
	cmovle	%rax, %rdi
	addq	%rbx, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %rbp
	movb	$0, (%rax)
	movl	4(%r12), %ecx
	movl	(%r12), %edx
	leal	1(%rcx), %eax
	subl	%edx, %eax
	cmpl	%edx, %ecx
	movl	$0, %edx
	cmovl	%edx, %eax
	movl	%eax, 4(%rbp)
	movl	4(%r13), %ecx
	movl	0(%r13), %edx
	leal	1(%rcx), %eax
	subl	%edx, %eax
	cmpl	%edx, %ecx
	movl	$0, %edx
	cmovl	%edx, %eax
	movl	%eax, 8(%rbp)
	leaq	12(%rbp), %rdi
	movq	%r15, %rdx
	movq	(%rsp), %rsi
	call	memcpy@PLT
	leaq	0(%rbp,%rbx), %rdi
	movq	%r14, %rdx
	movq	8(%rsp), %rsi
	call	memcpy@PLT
	movq	%rbp, %rax
	addq	$24, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 56
	popq	%rbx
	.cfi_def_cfa_offset 48
	popq	%rbp
	.cfi_def_cfa_offset 40
	popq	%r12
	.cfi_def_cfa_offset 32
	popq	%r13
	.cfi_def_cfa_offset 24
	popq	%r14
	.cfi_def_cfa_offset 16
	popq	%r15
	.cfi_def_cfa_offset 8
	ret
.L29:
	.cfi_restore_state
	leaq	.LC2(%rip), %rdi
	leaq	.LC0(%rip), %rsi
	call	system__assertions__raise_assert_failure@PLT
.L30:
	leaq	.LC2(%rip), %rdi
	leaq	.LC0(%rip), %rsi
	call	system__assertions__raise_assert_failure@PLT
	.cfi_endproc
.LFE6:
	.size	ricemath_qmc__invalid_input_error, .-ricemath_qmc__invalid_input_error
	.section	.rodata.str1.8
	.align 8
.LC3:
	.string	"failed precondition from ricemath_qmc.ads:47"
	.section	.rodata
.LC4:
	.ascii	"ricemath_qmc.ads"
	.zero	1
	.text
	.align 2
	.globl	ricemath_qmc__length_mismatch_error
	.type	ricemath_qmc__length_mismatch_error, @function
ricemath_qmc__length_mismatch_error:
.LFB7:
	.cfi_startproc
	pushq	%r15
	.cfi_def_cfa_offset 16
	.cfi_offset 15, -16
	pushq	%r14
	.cfi_def_cfa_offset 24
	.cfi_offset 14, -24
	pushq	%r13
	.cfi_def_cfa_offset 32
	.cfi_offset 13, -32
	pushq	%r12
	.cfi_def_cfa_offset 40
	.cfi_offset 12, -40
	pushq	%rbp
	.cfi_def_cfa_offset 48
	.cfi_offset 6, -48
	pushq	%rbx
	.cfi_def_cfa_offset 56
	.cfi_offset 3, -56
	subq	$24, %rsp
	.cfi_def_cfa_offset 80
	movq	%rdi, (%rsp)
	cmpl	$1, (%rsi)
	jne	.L40
	movq	%rsi, %rbp
	movl	%edx, %r12d
	movl	%ecx, %r13d
	movl	4(%rsi), %r14d
	testl	%r14d, %r14d
	jle	.L37
	movslq	%r14d, %r14
	leaq	15(%r14), %r15
	andq	$-4, %r15
	leaq	4(%r15), %rax
	movq	%rax, 8(%rsp)
	leaq	8(%r15), %rdi
.L33:
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %rbx
	movb	$1, (%rax)
	movl	4(%rbp), %ecx
	movl	0(%rbp), %edx
	leal	1(%rcx), %eax
	subl	%edx, %eax
	cmpl	%edx, %ecx
	movl	$0, %edx
	cmovl	%edx, %eax
	movl	%eax, 4(%rbx)
	movl	$0, 8(%rbx)
	leaq	12(%rbx), %rdi
	movq	%r14, %rdx
	movq	(%rsp), %rsi
	call	memcpy@PLT
	testl	%r12d, %r12d
	js	.L41
	movl	%r12d, (%rbx,%r15)
	testl	%r13d, %r13d
	js	.L42
	movq	8(%rsp), %rax
	movl	%r13d, (%rbx,%rax)
	movq	%rbx, %rax
	addq	$24, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 56
	popq	%rbx
	.cfi_def_cfa_offset 48
	popq	%rbp
	.cfi_def_cfa_offset 40
	popq	%r12
	.cfi_def_cfa_offset 32
	popq	%r13
	.cfi_def_cfa_offset 24
	popq	%r14
	.cfi_def_cfa_offset 16
	popq	%r15
	.cfi_def_cfa_offset 8
	ret
.L40:
	.cfi_restore_state
	leaq	.LC3(%rip), %rdi
	leaq	.LC0(%rip), %rsi
	call	system__assertions__raise_assert_failure@PLT
.L37:
	movq	$16, 8(%rsp)
	movl	$12, %r15d
	movl	$0, %r14d
	movl	$20, %edi
	jmp	.L33
.L41:
	movl	$45, %esi
	leaq	.LC4(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L42:
	movl	$46, %esi
	leaq	.LC4(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
	.cfi_endproc
.LFE7:
	.size	ricemath_qmc__length_mismatch_error, .-ricemath_qmc__length_mismatch_error
	.section	.rodata
.LC5:
	.ascii	"ricemath_qmc.adb"
	.zero	1
	.text
	.align 2
	.globl	ricemath_qmc__image
	.type	ricemath_qmc__image, @function
ricemath_qmc__image:
.LFB8:
	.cfi_startproc
	pushq	%r12
	.cfi_def_cfa_offset 16
	.cfi_offset 12, -16
	pushq	%rbp
	.cfi_def_cfa_offset 24
	.cfi_offset 6, -24
	pushq	%rbx
	.cfi_def_cfa_offset 32
	.cfi_offset 3, -32
	subq	$16, %rsp
	.cfi_def_cfa_offset 48
	movabsq	$3472328296227680304, %rax
	movq	%rax, (%rsp)
	movw	$12336, 8(%rsp)
	testl	%edi, %edi
	js	.L44
	movq	%rsp, %rcx
	movl	$10, %ebx
	jmp	.L45
.L44:
	movl	$7, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
	.p2align 6
.L56:
	movq	%rax, %rbx
.L45:
	movslq	%edi, %rax
	imulq	$1717986919, %rax, %rax
	sarq	$34, %rax
	movl	%edi, %edx
	sarl	$31, %edx
	subl	%edx, %eax
	leal	(%rax,%rax,4), %edx
	addl	%edx, %edx
	subl	%edx, %edi
	addl	$48, %edi
	movb	%dil, 9(%rcx)
	movl	%eax, %edi
	testl	%eax, %eax
	je	.L46
	subq	$1, %rcx
	movq	%rbx, %rax
	subq	$1, %rax
	jne	.L56
.L46:
	movl	$11, %r12d
	subl	%ebx, %r12d
	movl	$0, %ebp
	cmovns	%r12d, %ebp
	movslq	%ebp, %rdi
	addq	$11, %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movl	$1, (%rax)
	movl	%r12d, 4(%rax)
	leaq	8(%rax), %rdx
	leaq	-1(%rsp,%rbx), %rsi
	cmpl	$64, %ebp
	jnb	.L47
	testb	$32, %bpl
	jne	.L59
	testb	$16, %bpl
	jne	.L60
	testb	$8, %bpl
	jne	.L61
	testb	$4, %bpl
	jne	.L62
	testl	%ebp, %ebp
	je	.L48
	movzbl	(%rsi), %ecx
	movb	%cl, 8(%rax)
	testb	$2, %bpl
	jne	.L63
.L48:
	xchgq	%rdx, %rax
	addq	$16, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 32
	popq	%rbx
	.cfi_def_cfa_offset 24
	popq	%rbp
	.cfi_def_cfa_offset 16
	popq	%r12
	.cfi_def_cfa_offset 8
	ret
.L59:
	.cfi_restore_state
	movdqu	(%rsi), %xmm0
	movups	%xmm0, 8(%rax)
	movdqu	16(%rsi), %xmm0
	movups	%xmm0, 16(%rdx)
	movl	%ebp, %ebp
	leaq	32(%rdx,%rbp), %rcx
	leaq	32(%rsi,%rbp), %rsi
	movdqu	-64(%rsi), %xmm0
	movups	%xmm0, -64(%rcx)
	movdqu	-48(%rsi), %xmm0
	movups	%xmm0, -48(%rcx)
	jmp	.L48
.L60:
	movdqu	(%rsi), %xmm0
	movups	%xmm0, 8(%rax)
	movl	%ebp, %ebp
	movdqu	-16(%rsi,%rbp), %xmm0
	movups	%xmm0, -16(%rdx,%rbp)
	jmp	.L48
.L61:
	movq	(%rsi), %rcx
	movq	%rcx, 8(%rax)
	movl	%ebp, %ebp
	movq	-8(%rsi,%rbp), %rcx
	movq	%rcx, -8(%rdx,%rbp)
	jmp	.L48
.L62:
	movl	(%rsi), %ecx
	movl	%ecx, 8(%rax)
	movl	%ebp, %ebp
	movl	-4(%rsi,%rbp), %ecx
	movl	%ecx, -4(%rdx,%rbp)
	jmp	.L48
.L63:
	movl	%ebp, %ebp
	movzwl	-2(%rsi,%rbp), %ecx
	movw	%cx, -2(%rdx,%rbp)
	jmp	.L48
.L47:
	movl	%ebp, %ecx
	leaq	(%rdx,%rcx), %rdi
	addq	%rsi, %rcx
	movdqu	-64(%rcx), %xmm0
	movups	%xmm0, -64(%rdi)
	movdqu	-48(%rcx), %xmm0
	movups	%xmm0, -48(%rdi)
	movdqu	-32(%rcx), %xmm0
	movups	%xmm0, -32(%rdi)
	movdqu	-16(%rcx), %xmm0
	movups	%xmm0, -16(%rdi)
	subl	$1, %ebp
	cmpl	$64, %ebp
	jb	.L48
	andl	$-64, %ebp
	movl	$0, %edi
.L54:
	movl	%edi, %ecx
	movdqu	(%rsi,%rcx), %xmm3
	movdqu	16(%rsi,%rcx), %xmm2
	movdqu	32(%rsi,%rcx), %xmm1
	movdqu	48(%rsi,%rcx), %xmm0
	movups	%xmm3, (%rdx,%rcx)
	movups	%xmm2, 16(%rdx,%rcx)
	movups	%xmm1, 32(%rdx,%rcx)
	movups	%xmm0, 48(%rdx,%rcx)
	addl	$64, %edi
	cmpl	%ebp, %edi
	jb	.L54
	jmp	.L48
	.cfi_endproc
.LFE8:
	.size	ricemath_qmc__image, .-ricemath_qmc__image
	.align 2
	.globl	ricemath_qmc__message
	.type	ricemath_qmc__message, @function
ricemath_qmc__message:
.LFB10:
	.cfi_startproc
	pushq	%rbp
	.cfi_def_cfa_offset 16
	.cfi_offset 6, -16
	movq	%rsp, %rbp
	.cfi_def_cfa_register 6
	pushq	%r15
	pushq	%r14
	pushq	%r13
	pushq	%r12
	pushq	%rbx
	subq	$40, %rsp
	.cfi_offset 15, -24
	.cfi_offset 14, -32
	.cfi_offset 13, -40
	.cfi_offset 12, -48
	.cfi_offset 3, -56
	movzbl	(%rdi), %eax
	cmpb	$1, %al
	ja	.L81
	movq	%rdi, %rbx
	movl	4(%rdi), %r14d
	testb	%al, %al
	je	.L82
	movslq	%r14d, %r14
	addq	$15, %r14
	shrq	$2, %r14
	movl	4(%rdi,%r14,4), %edi
	testl	%edi, %edi
	js	.L83
	cmpl	$0, (%rbx,%r14,4)
	js	.L84
	call	ricemath_qmc__image
	movq	%rax, -80(%rbp)
	movq	%rdx, %r12
	movslq	4(%rbx), %rax
	addq	$15, %rax
	shrq	$2, %rax
	movl	(%rbx,%rax,4), %edi
	call	ricemath_qmc__image
	movq	%rax, -72(%rbp)
	movq	%rdx, %rax
	movl	4(%rbx), %r13d
	testl	%r13d, %r13d
	movl	$0, %edx
	cmovs	%edx, %r13d
	leal	10(%r13), %edx
	leal	14(%r13), %edi
	movl	4(%r12), %esi
	movl	(%r12), %ecx
	movl	%esi, %r12d
	subl	%ecx, %r12d
	addl	$1, %r12d
	cmpl	%ecx, %esi
	movl	$0, %ecx
	cmovl	%ecx, %r12d
	movl	%edi, -56(%rbp)
	addl	%edi, %r12d
	leal	13(%r12), %r8d
	movl	4(%rax), %esi
	movl	(%rax), %ecx
	movl	%esi, %r9d
	subl	%ecx, %r9d
	movl	%r9d, %eax
	addl	$1, %eax
	cmpl	%ecx, %esi
	movl	$0, %ecx
	cmovl	%ecx, %eax
	movl	%r8d, -60(%rbp)
	leal	(%rax,%r8), %ecx
	movl	%ecx, -64(%rbp)
	movslq	%ecx, %r15
	leaq	15(%r15), %rax
	andq	$-16, %rax
	subq	%rax, %rsp
	movabsq	$8007514986625525100, %r10
	movq	%r10, (%rsp)
	movw	$8294, 8(%rsp)
	leaq	10(%rsp), %rdi
	movl	$10, %eax
	cmpl	%eax, %edx
	cmovl	%eax, %edx
	movslq	%edx, %rdx
	subq	$10, %rdx
	leaq	12(%rbx), %rsi
	call	memcpy@PLT
	leal	11(%r13), %eax
	cltq
	movl	$544434464, -1(%rsp,%rax)
	movl	$0, %edx
	leal	15(%r13), %ecx
	movslq	%ecx, %rcx
	movl	$1, %eax
	subq	%rcx, %rax
	movslq	%r12d, %rcx
	addq	%rcx, %rax
	cmpl	%r12d, -56(%rbp)
	cmovl	%rax, %rdx
	movslq	%r13d, %r13
	leaq	14(%rsp,%r13), %rdi
	movq	-80(%rbp), %rsi
	call	memcpy@PLT
	leal	1(%r12), %eax
	cltq
	movabsq	$8319675872796287020, %rdx
	movq	%rdx, -1(%rsp,%rax)
	movabsq	$2334379873393669485, %rdx
	movq	%rdx, 4(%rsp,%rax)
	movl	$0, %edx
	leal	14(%r12), %eax
	cltq
	movq	%r15, %rdi
	subq	%rax, %rdi
	leaq	1(%rdi), %rax
	movl	-64(%rbp), %ebx
	cmpl	%ebx, -60(%rbp)
	cmovl	%rax, %rdx
	movslq	%r12d, %r12
	leaq	13(%rsp,%r12), %rdi
	movq	-72(%rbp), %rsi
	call	memcpy@PLT
	leaq	11(%r15), %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %r12
	movl	$1, (%rax)
	movl	%ebx, 4(%rax)
	leaq	8(%rax), %r13
	movq	%r15, %rdx
	movq	%rsp, %rsi
	movq	%r13, %rdi
	call	memcpy@PLT
.L68:
	movq	%r13, %rax
	movq	%r12, %rdx
	leaq	-40(%rbp), %rsp
	popq	%rbx
	popq	%r12
	popq	%r13
	popq	%r14
	popq	%r15
	popq	%rbp
	.cfi_remember_state
	.cfi_def_cfa 7, 8
	ret
.L81:
	.cfi_restore_state
	movl	$25, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L82:
	testl	%r14d, %r14d
	movl	$0, %eax
	cmovs	%eax, %r14d
	leal	16(%r14), %esi
	movl	8(%rdi), %r15d
	testl	%r15d, %r15d
	cmovs	%eax, %r15d
	movl	%esi, -60(%rbp)
	addl	%esi, %r15d
	movslq	%r15d, %rax
	movq	%rax, -56(%rbp)
	leaq	11(%rax), %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %r12
	movl	$1, (%rax)
	movl	%r15d, 4(%rax)
	leaq	8(%rax), %r13
	movabsq	$2334106421097295465, %rcx
	movq	%rcx, 8(%rax)
	movabsq	$2338623232261300324, %rcx
	movq	%rcx, 14(%rax)
	leaq	22(%rax), %rdi
	leal	14(%r14), %edx
	movl	$14, %eax
	cmpl	%eax, %edx
	cmovl	%eax, %edx
	movslq	%edx, %rdx
	subq	$14, %rdx
	leaq	12(%rbx), %rsi
	call	memcpy@PLT
	leal	15(%r14), %eax
	cltq
	movw	$8250, 7(%r12,%rax)
	movl	$0, %edx
	leal	17(%r14), %ecx
	movslq	%ecx, %rcx
	movq	-56(%rbp), %rax
	subq	%rcx, %rax
	addq	$1, %rax
	cmpl	%r15d, -60(%rbp)
	cmovl	%rax, %rdx
	movslq	%r14d, %r14
	leaq	24(%r12,%r14), %rdi
	movslq	4(%rbx), %rsi
	addq	$15, %rsi
	andq	$-4, %rsi
	addq	%rbx, %rsi
	call	memcpy@PLT
	jmp	.L68
.L83:
	movl	$34, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L84:
	movl	$36, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
	.cfi_endproc
.LFE10:
	.size	ricemath_qmc__message, .-ricemath_qmc__message
	.globl	ricemath_qmc__error_kindN
	.section	.rodata
	.align 4
	.type	ricemath_qmc__error_kindN, @object
	.size	ricemath_qmc__error_kindN, 4
ricemath_qmc__error_kindN:
	.byte	1
	.byte	14
	.byte	29
	.zero	1
	.globl	ricemath_qmc__error_kindS
	.align 16
	.type	ricemath_qmc__error_kindS, @object
	.size	ricemath_qmc__error_kindS, 28
ricemath_qmc__error_kindS:
	.ascii	"INVALID_INPUTLENGTH_MISMATCH"
	.globl	ricemath_qmc__version
	.align 8
	.type	ricemath_qmc__version, @object
	.size	ricemath_qmc__version, 8
ricemath_qmc__version:
	.ascii	"0.1.1"
	.zero	3
	.globl	ricemath_qmc_E
	.data
	.align 2
	.type	ricemath_qmc_E, @object
	.size	ricemath_qmc_E, 2
ricemath_qmc_E:
	.zero	2
	.ident	"GCC: (GNAT-FSF-builds) 16.1.0"
	.section	.note.GNU-stack,"",@progbits
