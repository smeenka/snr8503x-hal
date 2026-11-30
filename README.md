# snr8503x-hal

A hal layer for the chip LKS32MC03x as found on cheap chinese motordriver boards.
Note that the name for this hall is very likely incorrect, as it is the name of the board, and not the name of the chip.
The stm32g0xx-hal is taken as example.

The data sheet used, to create this Hal is LKS32MC03x_User_Manual_EN_v1.81.pdf

The pac layer is copied from https://github.com/qnnnnez/snr8503x-rs.
Adapted is file SNR850-pac/src/lib.rs: Added support for interupts.
Possible this change should be made to the source file, which does generate the pac.

This hal library does not have the pretention of being complete. 
Only a minimal set, needed to the get the target board snr8503 up and running is available.

Not yet implemented:
* DMA
* Channels
* Advanced motor configuration with the mcpwm timer
* Emergency setup for the motor
--------

## Build

### Starting:

    > rustup target add thumbv6m-none-eabi
    > rustup component add llvm-tools-preview
    > cargo install cargo-binutils

### Building

    > cargo build --release 

### Examples

In the github reposirtory there are several binaries eamples which can be run on the snr8503 target board.
See readme in the examples directory for more info.
