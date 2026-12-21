TARGET := x86_64-unknown-none
BUILD := build
RUSTC := rustc
RUSTFLAGS := --target $(TARGET) --crate-type=staticlib -C opt-level=2 -C debuginfo=0 -C relocation-model=static
SOURCES := $(wildcard src/*.rs)

.PHONY: all kernel iso preview run run-headless test clean

all: kernel

$(BUILD):
	mkdir -p $(BUILD)

$(BUILD)/kernel.a: $(SOURCES) | $(BUILD)
	$(RUSTC) $(RUSTFLAGS) src/lib.rs -o $@

$(BUILD)/boot.o: boot/boot.S | $(BUILD)
	as --64 $< -o $@

$(BUILD)/kernel.elf: $(BUILD)/boot.o $(BUILD)/kernel.a boot/linker.ld
	ld -m elf_x86_64 --gc-sections --strip-debug -T boot/linker.ld -o $@ $(BUILD)/boot.o $(BUILD)/kernel.a

kernel: $(BUILD)/kernel.elf

iso: kernel
	mkdir -p $(BUILD)/iso/boot/grub
	cp $(BUILD)/kernel.elf $(BUILD)/iso/boot/grub/kernel.elf
	printf '%s\n' 'set timeout=0' 'set default=0' 'menuentry MistralOS {' '  multiboot2 /boot/grub/kernel.elf' '  boot' '}' > $(BUILD)/iso/boot/grub/grub.cfg
	grub-mkrescue -o $(BUILD)/mistralos.iso $(BUILD)/iso

preview:
	cargo run --bin preview -- --demo --output docs/preview.png
	cargo run --bin preview -- --desktop --output docs/desktop.png

run: iso
	qemu-system-x86_64 -cdrom $(BUILD)/mistralos.iso -m 256M -boot d $(QEMU_ACCEL) -serial stdio -no-reboot

run-headless: iso
	qemu-system-x86_64 -cdrom $(BUILD)/mistralos.iso -m 256M -boot d $(QEMU_ACCEL) -display none -serial stdio -no-reboot

test:
	cargo test

clean:
	rm -rf $(BUILD)
