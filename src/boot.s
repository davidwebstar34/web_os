.section .text._start, "ax"
.global _start
.type _start, %function
_start:
    ldr x0, =__boot_stack_end
    mov sp, x0
    bl rust_main
    b wait_forever

.size _start, . - _start

.global uart_write_byte
.type uart_write_byte, %function
uart_write_byte:
    ldr x1, =0x09000000
1:
    ldr w2, [x1, #0x18]
    tst w2, #0x20
    b.ne 1b
    str w0, [x1]
    ret

.global uart_write
.type uart_write, %function
uart_write:
    cbz x1, 3f
    ldr x3, =0x09000000
2:
    ldrb w2, [x0], #1
1:
    ldr w4, [x3, #0x18]
    tst w4, #0x20
    b.ne 1b
    str w2, [x3]
    subs x1, x1, #1
    b.ne 2b
3:
    ret

.global psci_system_off
.type psci_system_off, %function
psci_system_off:
    ldr x0, =0x84000008
    hvc #0
    smc #0
    b wait_forever

.global wait_forever
.type wait_forever, %function
wait_forever:
2:
    wfe
    b 2b

.section .boot_stack, "aw", %nobits
.align 12
.global __boot_stack_start
__boot_stack_start:
    .skip 0x4000
.global __boot_stack_end
__boot_stack_end:
