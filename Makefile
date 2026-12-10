.RECIPEPREFIX := >

KERNEL := target/x86_64-unknown-none/release/boredos
LIMINE := boot/limine
ISO_ROOT := build/iso_root
ISO := build/boredos.iso

OVMF_CODE := /usr/share/OVMF/OVMF_CODE_4M.fd
OVMF_VARS := /usr/share/OVMF/OVMF_VARS_4M.fd
OVMF_VARS_LOCAL := build/OVMF_VARS.fd

QEMU := qemu-system-x86_64

QEMU_FLAGS := \
    -machine q35 \
    -cpu qemu64 \
    -m 256M \
    -smp 1 \
    -drive if=pflash,format=raw,unit=0,readonly=on,file=$(OVMF_CODE) \
    -drive if=pflash,format=raw,unit=1,file=$(OVMF_VARS_LOCAL) \
    -cdrom $(ISO) \
    -boot d \
    -serial stdio \
    -monitor none \
    -no-reboot \
    -no-shutdown

.PHONY: all build iso firmware run headless debug clean

all: iso

build:
> cargo build --release

iso: build
> mkdir -p $(ISO_ROOT)/boot/limine
> mkdir -p $(ISO_ROOT)/EFI/BOOT
> cp $(KERNEL) $(ISO_ROOT)/boot/boredos
> cp boot/limine.conf $(ISO_ROOT)/boot/limine/limine.conf
> cp $(LIMINE)/limine-uefi-cd.bin $(ISO_ROOT)/boot/limine/
> cp $(LIMINE)/BOOTX64.EFI $(ISO_ROOT)/EFI/BOOT/
> xorriso -as mkisofs -R -J \
>     -e boot/limine/limine-uefi-cd.bin \
>     -no-emul-boot \
>     -o $(ISO) $(ISO_ROOT)

firmware:
> mkdir -p build
> test -f $(OVMF_VARS_LOCAL) || cp $(OVMF_VARS) $(OVMF_VARS_LOCAL)

run: iso firmware
> $(QEMU) $(QEMU_FLAGS)

headless: iso firmware
> $(QEMU) $(QEMU_FLAGS) -display none

debug: iso firmware
> $(QEMU) $(QEMU_FLAGS) -s -S

clean:
> cargo clean
> rm -rf build
