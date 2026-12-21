.section .multiboot,"a"
.align 8
multiboot_header_start:
    .long 0xE85250D6
    .long 0
    .long multiboot_header_end - multiboot_header_start
    .long -(0xE85250D6 + (multiboot_header_end - multiboot_header_start))

    .align 8
    .short 1
    .short 0
    .long 16
    .long 6
    .long 8

    .align 8
    .short 5
    .short 0
    .long 20
    .long 1024
    .long 768
    .long 32

    .align 8
    .short 0
    .short 0
    .long 8
multiboot_header_end:

.section .text
.code32
.global _start
.type _start,@function
_start:
    cli
    cld
    cmp $0x36D76289, %eax
    jne .Lhalt32
    mov %ebx, mb_info

    mov %cr0, %eax
    and $0x7FFFFFFF, %eax
    mov %eax, %cr0

    mov $pml4, %edi
    xor %eax, %eax
    mov $1024, %ecx
    rep stosl

    mov $pdpt, %edi
    xor %eax, %eax
    mov $5120, %ecx
    rep stosl

    mov $pdpt, %eax
    or $0x3, %eax
    mov %eax, pml4

    xor %esi, %esi
    xor %ebp, %ebp
    mov $pd0, %edi
.Lpd_outer:
    mov %edi, %eax
    or $0x3, %eax
    mov %eax, pdpt(,%esi,8)
    xor %ecx, %ecx
    xor %edx, %edx
.Lpd_inner:
    mov %edx, %eax
    add %ebp, %eax
    or $0x83, %eax
    mov %eax, (%edi,%ecx,8)
    add $0x200000, %edx
    incl %ecx
    cmp $512, %ecx
    jne .Lpd_inner
    add $4096, %edi
    incl %esi
    add $0x40000000, %ebp
    cmp $4, %esi
    jne .Lpd_outer

    lgdt gdt_descriptor
    mov $0x10, %ax
    mov %ax, %ds
    mov %ax, %es
    mov %ax, %fs
    mov %ax, %gs
    mov %ax, %ss

    mov $pml4, %eax
    mov %eax, %cr3
    mov %cr4, %eax
    or $0x20, %eax
    mov %eax, %cr4

    mov $0xC0000080, %ecx
    rdmsr
    or $0x100, %eax
    wrmsr

    mov %cr0, %eax
    or $0x80000001, %eax
    mov %eax, %cr0
    ljmp $0x08, $long_mode_start

.Lhalt32:
    cli
    hlt
    jmp .Lhalt32

.code64
long_mode_start:
    mov $0x10, %ax
    mov %ax, %ds
    mov %ax, %es
    mov %ax, %fs
    mov %ax, %gs
    mov %ax, %ss
    lea stack_top(%rip), %rsp
    cld
    mov mb_info(%rip), %edi
    call kernel_main
.Lhalt64:
    cli
    hlt
    jmp .Lhalt64

.align 8
gdt:
    .quad 0
    .quad 0x00AF9A000000FFFF
    .quad 0x00CF92000000FFFF
gdt_end:
gdt_descriptor:
    .word gdt_end - gdt - 1
    .long gdt

.section .bss,"aw",@nobits
.p2align 12
pml4:
    .skip 4096
.p2align 12
pdpt:
    .skip 4096
.p2align 12
pd0:
    .skip 4096
.p2align 12
pd1:
    .skip 4096
.p2align 12
pd2:
    .skip 4096
.p2align 12
pd3:
    .skip 4096
.p2align 4
mb_info:
    .skip 4
.p2align 4
stack_bottom:
    .skip 65536
stack_top:

.section .note.GNU-stack,"",@progbits
