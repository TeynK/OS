ENTRY(_start)

SECTIONS {
    . = 0x40000000;

    .text : { *(.text._start) *(.text*) }
    .rodata : { *(.rodata*) }
    .data : { *(.data*) }

    . = ALIGN(16);
    __bss_start = .;
    .bss : { 
        *(.bss*) 
        *(COMMON)
        . = ALIGN(16);
        __stack_bottom = .;
        . += 0x4000;
        __stack_top = .; }
    . = ALIGN(8);
    __bss_end = .;

    /DISCARD/ : { *(.eh_frame*) *(.comment) }
}